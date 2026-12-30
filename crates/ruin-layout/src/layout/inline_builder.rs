//! The text of a run of inline content as it's put together, node by node.

use super::*;

/// Collects the text of an inline run, collapsing whitespace the way `white-space` asks.
#[derive(Default)]
pub(crate) struct InlineBuilder {
    pub(crate) text: String,
    /// Run starts: byte offset, style index and font size.
    pub(crate) starts: Vec<(usize, u32, f32)>,
    pub(crate) styles: Vec<InlineStyle>,
    pub(crate) spans: Vec<InlineSpan>,
    /// Where its inline boxes are: the byte offset of each one's U+FFFC, in order.
    pub(crate) boxes: Vec<usize>,
    /// Its inline boxes' elements, in order, for the builder to make their boxes.
    pub(crate) objects: Vec<NodeId>,
    /// The floats and positioned boxes in it, in order, and the byte offset of each in the text, with
    /// [`BLOCK_LEVEL`] set for a positioned box that was a block, and the inline element in it that is a positioned
    /// box's containing block, if one is.
    pub(crate) floats: Vec<(NodeId, u32, Option<NodeId>)>,
    /// The positioned inline elements being read, innermost last: the containing blocks of absolutely positioned
    /// boxes in them.
    pub(crate) holders: Vec<NodeId>,
    /// Where its preserved tabs are: the byte offset of the space standing for each, in order.
    pub(crate) tabs: Vec<usize>,
    /// Whether a letter or digit came since the last whitespace, for `text-transform: capitalize`.
    pub(crate) in_word: bool,
    /// Only a collapsible trailing space can be removed. Preserved spaces in adjacent inlines stay.
    collapsible_tail: bool,
    /// Where the inline elements it's in put its text up and down (`vertical-align`), added up.
    pub(crate) align: RunAlign,
    /// The inline elements' edges ([`TextRun::edges`]): at which byte, whether it's an end edge, and how wide.
    pub(crate) edges: Vec<(usize, bool, f32)>,
}

impl InlineBuilder {
    pub(crate) fn begin(&mut self, (s, size): (InlineStyle, f32)) {
        let i = match self.styles.iter().position(|x| *x == s) {
            Some(i) => i,
            None => {
                self.styles.push(s);
                self.styles.len() - 1
            }
        } as u32;
        let at = self.text.len();
        match self.starts.last_mut() {
            Some(last) if last.1 == i && last.2 == size => {}
            Some(last) if last.0 == at => *last = (at, i, size),
            _ => self.starts.push((at, i, size)),
        }
    }

    pub(crate) fn text(&mut self, t: &str, ws: WhiteSpace, case: TextTransform, style: (InlineStyle, f32)) {
        // With `hyphens: none` a soft hyphen is no break: a combining grapheme joiner, as long and as invisible.
        let soft_hyphens = style.0.spacing.hyphen.is_some();
        let letter = |b: &mut InlineBuilder, c: char| match c {
            '\u{ad}' if !soft_hyphens => b.text.push('\u{34f}'),
            c => case.push(c, &mut b.in_word, &mut b.text),
        };
        self.begin(style.clone());
        match ws.collapse {
            WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks | WhiteSpaceCollapse::Discard => {
                for c in t.chars() {
                    if c == '\n' && ws.collapse == WhiteSpaceCollapse::PreserveBreaks {
                        self.line_break(style.clone());
                    } else if matches!(c, ' ' | '\t' | '\n' | '\r') {
                        self.in_word = false;
                        if ws.collapse != WhiteSpaceCollapse::Discard
                            && !self.text.is_empty()
                            && !self.text.ends_with('\n')
                            && !self.collapsible_tail
                        {
                            self.text.push(' ');
                            self.collapsible_tail = true;
                        } else if ws.wrap && self.collapsible_tail {
                            self.wrap_after_tail();
                        }
                    } else {
                        letter(self, c);
                        self.collapsible_tail = false;
                    }
                }
            }
            WhiteSpaceCollapse::Preserve | WhiteSpaceCollapse::BreakSpaces | WhiteSpaceCollapse::PreserveSpaces => {
                // `preserve-spaces` keeps spaces, its tabs and newlines made spaces.
                let spaces = ws.collapse == WhiteSpaceCollapse::PreserveSpaces;
                for c in t.chars() {
                    // Raw HTML newlines are normalized by the parser. A CR introduced by an entity or
                    // document edit is a space in CSS, not a newline and not discarded.
                    let c = if c == '\r' || spaces && matches!(c, '\n' | '\t') {
                        ' '
                    } else {
                        c
                    };
                    match c {
                        '\n' => {
                            self.trim_collapsible_tail();
                            self.in_word = false;
                            self.text.push('\n');
                        }
                        // A space that is a run of its own, as wide as its tab stops are apart (see `finish_into`).
                        '\t' => {
                            self.in_word = false;
                            self.tabs.push(self.text.len());
                            self.text.push(' ');
                        }
                        c if c.is_whitespace() => {
                            self.in_word = false;
                            self.text.push(c);
                        }
                        c => letter(self, c),
                    }
                    self.collapsible_tail = false;
                }
            }
        }
    }

    /// An inline box, in the font and size of the text it's in (its line is at least as tall as that text's): a
    /// U+FFFC that is a run of its own.
    pub(crate) fn inline_box(&mut self, node: NodeId, style: (InlineStyle, f32)) {
        self.begin(style);
        self.objects.push(node);
        self.boxes.push(self.text.len());
        self.text.push(OBJECT);
        self.collapsible_tail = false;
        self.in_word = false;
    }

    pub(crate) fn line_break(&mut self, style: (InlineStyle, f32)) {
        self.trim_collapsible_tail();
        self.begin(style);
        self.text.push('\n');
        self.in_word = false;
    }

    /// A space that wraps was collapsed into the one the text ends with. A line may break at it still, even when the
    /// one that stays is in an element that doesn't wrap: then that one is a run of its own.
    fn wrap_after_tail(&mut self) {
        let at = self.text.len() - 1;
        let Some(k) = self.starts.iter().rposition(|s| s.0 <= at) else {
            return;
        };
        let (from, style, size) = self.starts[k];
        if !self.styles[style as usize].spacing.nowrap {
            return;
        }
        let mut s = self.styles[style as usize].clone();
        s.spacing.nowrap = false;
        let i = self.styles.iter().position(|x| *x == s).unwrap_or_else(|| {
            self.styles.push(s);
            self.styles.len() - 1
        }) as u32;
        if from == at {
            self.starts[k].1 = i;
        } else {
            self.starts.insert(k + 1, (at, i, size));
        }
    }

    fn trim_collapsible_tail(&mut self) {
        if !std::mem::take(&mut self.collapsible_tail) {
            return;
        }
        debug_assert!(self.text.ends_with(' '));
        self.text.pop();
        let len = self.text.len();
        for start in &mut self.starts {
            start.0 = start.0.min(len);
        }
        for edge in &mut self.edges {
            edge.0 = edge.0.min(len);
        }
        for span in &mut self.spans {
            span.range = span.range.start.min(len)..span.range.end.min(len);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.in_word = false;
        self.collapsible_tail = false;
        self.align = RunAlign::default();
        self.text.clear();
        self.starts.clear();
        self.styles.clear();
        self.spans.clear();
        self.boxes.clear();
        self.objects.clear();
        self.floats.clear();
        self.holders.clear();
        self.tabs.clear();
        self.edges.clear();
    }

    /// An inline element's start (or `end`) edge, `width` wide, where the text is: a run starts (or ends) there.
    pub(crate) fn edge(&mut self, end: bool, width: f32) {
        let at = self.text.len();
        self.edges.push((at, end, width));
        if let Some(&last) = self.starts.last()
            && last.0 < at
        {
            self.starts.push((at, last.1, last.2));
        }
    }

    /// Ends the text (only collapsible trailing spaces are removed) and writes its runs into `runs`.
    pub(crate) fn finish_into(&mut self, runs: &mut Few<TextRun>) {
        self.trim_collapsible_tail();
        let len = self.text.len();
        for float in &mut self.floats {
            let flag = float.1 & BLOCK_LEVEL;
            float.1 = (float.1 & !BLOCK_LEVEL).min(len as u32) | flag;
        }
        runs.clear();
        let mut boxes = self.boxes.iter().copied().peekable();
        let mut tabs = self.tabs.iter().copied().peekable();
        let edges = &self.edges;
        // The edges a run of bytes `range` starts and ends with.
        let edged = |range: &Range<usize>| {
            let mut e = [0.0; 2];
            for &(at, end, width) in edges {
                if (!end && at == range.start) || (end && at.min(len) == range.end) {
                    e[end as usize] += width;
                }
            }
            e
        };
        for (k, &(start, style, size)) in self.starts.iter().enumerate() {
            let start = start.min(len);
            let end = self.starts.get(k + 1).map_or(len, |n| n.0.min(len));
            if start < end {
                let s = &self.styles[style as usize];
                let run = |range: Range<usize>, inline_box, tab: bool| TextRun {
                    features: s.features.clone(),
                    line_height: s.line_height,
                    edges: if edges.is_empty() { [0.0; 2] } else { edged(&range) },
                    range,
                    font: s.font,
                    spaces: s.spaces,
                    size,
                    style,
                    letter_spacing: s.letter_spacing,
                    language: s.language,
                    inline_box,
                    vertical_align: s.align.text(),
                    spacing: crate::text::RunSpacing {
                        tab: s.spacing.tab.filter(|_| tab),
                        ..s.spacing
                    },
                };
                // Each inline box is a run of its own, sized when it's laid out, and so is each tab.
                let mut at = start;
                loop {
                    let (b, t) = (boxes.peek().filter(|&&b| b < end), tabs.peek().filter(|&&t| t < end));
                    let (from, boxed) = match (b, t) {
                        (Some(&b), Some(&t)) if t < b => (t, false),
                        (Some(&b), _) => (b, true),
                        (None, Some(&t)) => (t, false),
                        (None, None) => break,
                    };
                    if boxed {
                        boxes.next();
                    } else {
                        tabs.next();
                    }
                    if at < from {
                        runs.push(run(at..from, None, false));
                    }
                    at = from + if boxed { OBJECT.len_utf8() } else { 1 };
                    runs.push(run(from..at, boxed.then(Box::default), !boxed));
                }
                if at < end {
                    runs.push(run(at..end, None, false));
                }
            }
        }
        for s in &mut self.spans {
            s.range = s.range.start.min(len)..s.range.end.min(len);
        }
    }
}
