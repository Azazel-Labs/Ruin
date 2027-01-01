//! The text of a run of inline content as it's put together, node by node.

use unicode_bidi::BidiClass;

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
    /// [`BLOCK_LEVEL`] set for a positioned box that was a block, and the inline element in it that is the containing
    /// block of a positioned box, or of those in a float, if one is.
    pub(crate) floats: Vec<(NodeId, u32, Option<Holder>)>,
    /// The positioned inline elements being read, innermost last: the containing blocks of absolutely positioned
    /// boxes in them.
    pub(crate) holders: Vec<Holder>,
    /// Which of `objects` are in one of those, and which it is.
    pub(crate) boxes_held: Vec<(usize, Holder)>,
    /// Where its preserved tabs are: the byte offset of the space standing for each, in order.
    pub(crate) tabs: Vec<usize>,
    /// Whether a letter or digit came since the last whitespace, for `text-transform: capitalize`.
    pub(crate) in_word: bool,
    /// The byte of the last space when it's one a line that ends there loses. Only a collapsible one can be removed:
    /// preserved spaces in adjacent inlines stay.
    tail: Option<usize>,
    /// Collapsed spaces that include a source newline. Their neighbors can be in different inline elements.
    segments: Vec<usize>,
    /// The Unicode controls that put the text of the inline elements it's in in order (`unicode-bidi`), innermost last:
    /// those before an element's text and those after it.
    embeds: Vec<Embed>,
    /// How many of `embeds` have theirs in the text. Each is written with the first letter in it.
    opened: usize,
    /// Where the inline elements it's in put its text up and down (`vertical-align`), added up.
    pub(crate) align: RunAlign,
    /// The inline elements' edges ([`TextRun::edges`]): at which byte, whether it's an end edge, and how wide.
    pub(crate) edges: Vec<(usize, bool, OfWidth)>,
    /// The inline elements that have edges.
    pub(crate) sided: Vec<Sided>,
    /// The inline elements that don't both start and end in it.
    pub(crate) cuts: Vec<Cut>,
    /// The inline elements that `position: relative` moves.
    pub(crate) moves: Vec<Move>,
    /// Where [`EMPTY`] stands for inline elements with nothing in them that only make a line taller: each byte offset.
    pub(crate) fillers: Vec<usize>,
    /// Whether an inline element with nothing in it has edges, so its line is there whatever else is on it.
    edged_empty: bool,
    /// How the lines of the block it's in go, and whether they start at the right.
    pub(crate) goes: (Frame, bool),
}

/// An inline element split around a block, by its place in [`InlineBuilder::spans`]: whether it started before the text, and
/// whether it goes on after it.
pub(crate) struct Cut {
    pub(crate) node: NodeId,
    pub(crate) span: usize,
    pub(crate) sides: [bool; 2],
}

/// An inline element with edges, by its place in [`InlineBuilder::spans`] and theirs in [`InlineBuilder::edges`].
pub(crate) struct Sided {
    pub(crate) span: usize,
    pub(crate) first: Option<usize>,
    pub(crate) last: Option<usize>,
    /// Whether it starts at the right.
    pub(crate) rtl: bool,
}

/// The controls before and after a text that `unicode-bidi` puts in an order of its own.
pub(crate) type Embed = (&'static str, &'static str);

/// The controls `unicode-bidi: how` writes around the text of an inline element, as CSS Writing Modes has them, for one
/// that reads from the right (`rtl`) or the left.
pub(crate) fn embed(how: UnicodeBidi, rtl: bool) -> Option<Embed> {
    Some(match (how, rtl) {
        (UnicodeBidi::Normal, _) => return None,
        (UnicodeBidi::Embed, false) => ("\u{202a}", "\u{202c}"),
        (UnicodeBidi::Embed, true) => ("\u{202b}", "\u{202c}"),
        (UnicodeBidi::Isolate, false) => ("\u{2066}", "\u{2069}"),
        (UnicodeBidi::Isolate, true) => ("\u{2067}", "\u{2069}"),
        (UnicodeBidi::BidiOverride, false) => ("\u{202d}", "\u{202c}"),
        (UnicodeBidi::BidiOverride, true) => ("\u{202e}", "\u{202c}"),
        (UnicodeBidi::IsolateOverride, false) => ("\u{2068}\u{202d}", "\u{202c}\u{2069}"),
        (UnicodeBidi::IsolateOverride, true) => ("\u{2068}\u{202e}", "\u{202c}\u{2069}"),
        (UnicodeBidi::Plaintext, _) => ("\u{2068}", "\u{2069}"),
    })
}

/// Whether `c` is one of the controls that `unicode-bidi` puts around text.
pub fn is_control(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// Where in `text` an inline element of bytes `range` ends on the last line it has something on: one that ends with a line
/// break ends on the line that it breaks, before the break and the controls that end with that line.
#[doc(hidden)]
pub fn ends_at(text: &str, range: &Range<usize>) -> usize {
    let on_line = text[range.clone()]
        .strip_suffix('\n')
        .map(|line| line.trim_end_matches(is_control))
        .filter(|line| !line.is_empty() && !line.ends_with('\n'));
    on_line.map_or(range.end, |line| range.start + line.len())
}

/// Stands in the text for an inline element with nothing in it, whose edges or line height its line has all the same: a
/// letter that isn't drawn and has no width, which a line may break before and after as if it wasn't there.
pub const EMPTY: char = '\u{200c}';

/// Stands in the text between an inline box and a character that Unicode keeps on its line, where a line may break all the
/// same: it has no width.
pub const MAY_BREAK: char = '\u{200b}';

/// Whether `c` is in the text for the elements in it, not for what they say, or may be.
pub fn is_unsaid(c: char) -> bool {
    is_control(c) || c == EMPTY || c == MAY_BREAK
}

/// The controls around the text of a block, which are its own lines': only what says every letter's direction.
pub(crate) fn block_embed(how: UnicodeBidi, rtl: bool) -> Option<Embed> {
    match how {
        UnicodeBidi::BidiOverride | UnicodeBidi::IsolateOverride => embed(UnicodeBidi::BidiOverride, rtl),
        _ => None,
    }
}

/// Whether the first letter of `text` that has a direction reads from the right, for `unicode-bidi: plaintext`.
pub(crate) fn reads_from_right(text: &str) -> bool {
    let mut apart = 0u32;
    for c in text.chars() {
        match unicode_bidi::bidi_class(c) {
            // What's isolated has a direction of its own.
            BidiClass::LRI | BidiClass::RLI | BidiClass::FSI => apart += 1,
            BidiClass::PDI => apart = apart.saturating_sub(1),
            BidiClass::L if apart == 0 => return false,
            BidiClass::R | BidiClass::AL if apart == 0 => return true,
            _ => {}
        }
    }
    false
}

/// Whether Unicode keeps `c` on the line of an inline box beside it, where CSS lets the line break (CSS Text 3, 5.1). It may
/// say so of a character that a line breaks beside anyway.
fn sticks_to_boxes(c: char) -> bool {
    c.is_ascii_punctuation()
        || matches!(c, '\u{a0}' | '\u{a1}' | '\u{ab}' | '\u{bb}' | '\u{bf}')
        || matches!(c, '\u{2012}'..='\u{2027}' | '\u{2030}'..='\u{205e}')
        || matches!(c, '\u{3001}'..='\u{301f}' | '\u{ff01}'..='\u{ff0f}' | '\u{ff1a}'..='\u{ff20}')
        || matches!(c, '\u{ff3b}'..='\u{ff3d}' | '\u{ff5b}'..='\u{ff65}')
}

/// Whether Unicode keeps `c` on the line of what's after it even with spaces between them: what opens brackets and quotes.
fn sticks_past_spaces(c: char) -> bool {
    matches!(
        c,
        '(' | '[' | '{' | '\u{a1}' | '\u{ab}' | '\u{bf}' | '\u{2018}' | '\u{201a}'..='\u{201c}'
    ) || matches!(
        c,
        '\u{201e}' | '\u{201f}' | '\u{2039}' | '\u{3008}' | '\u{300a}' | '\u{300c}' | '\u{300e}' | '\u{3010}'
    ) || matches!(c, '\u{ff08}' | '\u{ff3b}' | '\u{ff5b}' | '\u{ff5f}' | '\u{ff62}')
}

/// CSS Text, segment break transformation. Look through default-ignorables (including variation
/// selectors, bidi controls and soft hyphens), except for the zero-width space which joins either way.
fn joins(text: &str, at: usize) -> bool {
    fn neighbor(c: &char) -> bool {
        !matches!(*c as u32,
            0xad | 0x34f | 0x61c | 0x115f..=0x1160 | 0x17b4..=0x17b5 | 0x180b..=0x180f |
            0x200c..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0x3164 | 0xfe00..=0xfe0f |
            0xfeff | 0xffa0 | 0xfff0..=0xfff8 | 0x1bca0..=0x1bca3 | 0x1d173..=0x1d17a | 0xe0000..=0xe0fff)
    }
    fn hangul(c: char) -> bool {
        matches!(c as u32, 0x1100..=0x11ff | 0x302e..=0x302f | 0x3130..=0x318f | 0x3200..=0x321e |
            0x3260..=0x327e | 0xa960..=0xa97f | 0xac00..=0xd7ff | 0xffa0..=0xffdc)
    }
    fn east_asian(c: char) -> bool {
        matches!(c as u32, 0xff61..=0xff9f | 0xffe8..=0xffee) || crate::text::wide(c)
    }
    // CJK punctuation also joins a neighboring Latin word. An ideographic space already separates them.
    fn punctuation(c: char) -> bool {
        matches!(c as u32, 0x3000..=0x3003 | 0x3008..=0x3011 | 0x3014..=0x301f | 0x30fb |
            0xff01..=0xff03 | 0xff05..=0xff0a | 0xff0c..=0xff0f | 0xff1a..=0xff1b |
            0xff1f..=0xff20 | 0xff3b..=0xff3d | 0xff5b..=0xff65)
    }
    debug_assert_eq!(text.as_bytes()[at], b' ');
    let before = text[..at].chars().rev().find(neighbor);
    let after = text[at + 1..].chars().find(neighbor);
    match (before, after) {
        (Some(MAY_BREAK), _) | (_, Some(MAY_BREAK)) => true,
        (Some(a), Some(b)) if !a.is_ascii() || !b.is_ascii() => {
            !hangul(a)
                && !hangul(b)
                && a != OBJECT
                && b != OBJECT
                && (punctuation(a) || punctuation(b) || (east_asian(a) && east_asian(b)))
        }
        _ => false,
    }
}

impl InlineBuilder {
    /// Starts an element whose text is put in order by `embed`.
    pub(crate) fn embed(&mut self, embed: Embed) {
        self.embeds.push(embed);
    }

    /// Ends the innermost element [`InlineBuilder::embed`] started.
    pub(crate) fn end_embed(&mut self) {
        if self.opened == self.embeds.len() {
            self.close();
        }
        self.embeds.pop();
    }

    /// Writes the controls that go before what comes next, of the elements that hadn't any of their text yet.
    pub(crate) fn open(&mut self) {
        if self.opened == self.embeds.len() {
            return;
        }
        let at = self.text.len();
        for (before, _) in &self.embeds[self.opened..] {
            self.text.push_str(before);
        }
        self.opened = self.embeds.len();
        // Those are in no element's box.
        for span in &mut self.spans {
            if span.range.start == at {
                span.range = self.text.len()..self.text.len();
            }
        }
    }

    /// Whether nothing is on the text's last line yet, but for controls.
    fn starts_line(&self) -> bool {
        matches!(
            self.text
                .trim_end_matches(|c| is_control(c) || c == EMPTY)
                .as_bytes()
                .last(),
            None | Some(b'\n')
        )
    }

    /// Whether there's no text but controls, and nothing that needs a line.
    pub(crate) fn is_blank(&self) -> bool {
        !self.edged_empty && self.text.trim_end_matches(is_control).is_empty()
    }

    /// An inline element with nothing in it, in style `s`: with edges of its own if `edged`, or only as tall a line.
    pub(crate) fn empty(&mut self, mut s: (InlineStyle, f32), edged: bool) {
        s.0.letter_spacing = 0.0;
        self.begin(s);
        self.open();
        if edged {
            self.edged_empty = true;
        } else {
            self.fillers.push(self.text.len());
        }
        self.text.push(EMPTY);
    }

    /// Takes out what stands for empty elements on the last line, if that has nothing else: it's no line then (CSS 2.2
    /// 9.4.2).
    fn end_fillers(&mut self) {
        let at = self.text.rfind('\n').map_or(0, |i| i + 1);
        let on = self.fillers.len() - self.fillers.partition_point(|&f| f < at);
        if on > 0 && self.text[at..].chars().filter(|&c| !is_control(c)).count() == on {
            self.text.truncate(at);
        }
    }

    /// Writes the controls after the text of the innermost element that has any.
    fn close(&mut self) {
        self.opened -= 1;
        self.text.push_str(self.embeds[self.opened].1);
    }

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

    pub(crate) fn text(
        &mut self,
        t: &str,
        ws: WhiteSpace,
        mut case: impl FnMut(char, &mut bool, &mut String),
        style: (InlineStyle, f32),
    ) {
        // With `hyphens: none` a soft hyphen is no break: a combining grapheme joiner, as long and as invisible.
        let soft_hyphens = style.0.spacing.hyphen.is_some();
        let mut letter = |b: &mut InlineBuilder, c: char| match c {
            '\u{ad}' if !soft_hyphens => b.text.push('\u{34f}'),
            c => case(c, &mut b.in_word, &mut b.text),
        };
        self.begin(style.clone());
        if ws.wrap && self.text.ends_with(OBJECT) && t.starts_with(sticks_to_boxes) {
            self.open();
            self.text.push(MAY_BREAK);
        }
        match ws.collapse {
            WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks | WhiteSpaceCollapse::Discard => {
                for c in t.chars() {
                    if c == '\n' && ws.collapse == WhiteSpaceCollapse::PreserveBreaks {
                        self.line_break(style.clone());
                    } else if matches!(c, ' ' | '\t' | '\n' | '\r') {
                        self.in_word = false;
                        if ws.collapse != WhiteSpaceCollapse::Discard && self.tail.is_none() && !self.starts_line() {
                            self.open();
                            self.tail = Some(self.text.len());
                            self.text.push(' ');
                        } else if ws.wrap && self.tail.is_some() {
                            self.wrap_after_tail();
                        }
                        if c == '\n'
                            && ws.collapse == WhiteSpaceCollapse::Collapse
                            && let Some(at) = self.tail
                            && self.segments.last() != Some(&at)
                        {
                            self.segments.push(at);
                        }
                    } else {
                        self.open();
                        letter(self, c);
                        // Spaces collapse as if the controls between them weren't there (CSS Text 3, 4.1.1).
                        if !is_control(c) && !matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}') {
                            self.tail = None;
                        }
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
                            self.end_line();
                        }
                        // A space that is a run of its own, as wide as its tab stops are apart (see `finish_into`).
                        '\t' => {
                            // It goes in the block's own order, whatever its element's is (Unicode's rule L1), and what's
                            // after it in the element is in order by itself.
                            while self.opened > 0 {
                                self.close();
                            }
                            self.in_word = false;
                            self.tabs.push(self.text.len());
                            self.text.push(' ');
                        }
                        c if c.is_whitespace() => {
                            self.open();
                            self.in_word = false;
                            self.text.push(c);
                        }
                        c => {
                            self.open();
                            letter(self, c);
                        }
                    }
                    self.tail = None;
                }
            }
        }
    }

    /// An inline box, in the font and size of the text it's in (its line is at least as tall as that text's): a
    /// U+FFFC that is a run of its own.
    pub(crate) fn inline_box(&mut self, node: NodeId, style: (InlineStyle, f32)) {
        if !style.0.spacing.nowrap {
            if self.text.ends_with(sticks_to_boxes) {
                self.text.push(MAY_BREAK);
            } else if let Some(at) = self.tail.filter(|&at| self.text[..at].ends_with(sticks_past_spaces)) {
                // Before the space, which still ends its line and so has no width there.
                // The added break opportunity isn't part of the source text. Keep the space before the box.
                self.forget_segment(at);
                self.text.insert(at, MAY_BREAK);
                self.shift(|i| if i > at { i + MAY_BREAK.len_utf8() } else { i });
            }
        }
        self.begin(style);
        self.open();
        self.objects.push(node);
        self.boxes.push(self.text.len());
        self.text.push(OBJECT);
        self.tail = None;
        self.in_word = false;
    }

    /// A `wbr` allows wrapping without adding a space, ending the word for
    /// capitalization, or starting a new bidi paragraph.
    pub(crate) fn word_break(&mut self, style: (InlineStyle, f32)) {
        if !style.0.spacing.nowrap {
            self.begin(style);
            self.open();
            self.text.push(MAY_BREAK);
        }
    }

    pub(crate) fn line_break(&mut self, style: (InlineStyle, f32)) {
        self.trim_collapsible_tail();
        self.begin(style);
        self.end_line();
    }

    /// A line break in the text. The controls end with their line, and start again with the next.
    fn end_line(&mut self) {
        self.trim_collapsible_tail();
        while self.opened > 0 {
            self.close();
        }
        self.in_word = false;
        self.text.push('\n');
    }

    /// A space that wraps was collapsed into the one the text ends with. A line may break at it still, even when the
    /// one that stays is in an element that doesn't wrap: then that one is a run of its own.
    fn wrap_after_tail(&mut self) {
        let Some(at) = self.tail else {
            return;
        };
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
        let Some(at) = self.tail.take() else {
            return;
        };
        debug_assert_eq!(self.text.as_bytes()[at], b' ');
        // It's the last byte, but for controls after it.
        self.forget_segment(at);
        self.text.remove(at);
        self.shift(|i| if i > at { i - 1 } else { i });
    }

    fn forget_segment(&mut self, at: usize) {
        if self.segments.last() == Some(&at) {
            self.segments.pop();
        }
    }

    /// Decide at the end so inline boundaries don't hide either neighbor. Remove all the spaces together,
    /// then adjust each run and inline box once, even in a paragraph with many breaks.
    fn join_segments(&mut self) {
        let mut remove = std::mem::take(&mut self.segments);
        remove.retain(|&at| joins(&self.text, at));
        if !remove.is_empty() {
            let mut at = 0;
            let mut next = remove.iter().copied().peekable();
            self.text.retain(|c| {
                let keep = next.next_if_eq(&at).is_none();
                at += c.len_utf8();
                keep
            });
            let moved = |i: usize| i - remove.partition_point(|&at| at < i);
            self.shift(moved);
            for at in self.tabs.iter_mut().chain(&mut self.boxes) {
                *at = moved(*at);
            }
        }
        remove.clear();
        self.segments = remove;
    }

    /// Has all it knows by its place in the text where `moved` says that place is now.
    fn shift(&mut self, moved: impl Fn(usize) -> usize) {
        for start in &mut self.starts {
            start.0 = moved(start.0);
        }
        for filler in &mut self.fillers {
            *filler = moved(*filler);
        }
        for edge in &mut self.edges {
            edge.0 = moved(edge.0);
        }
        for float in &mut self.floats {
            let flag = float.1 & (BLOCK_LEVEL | EDGED);
            float.1 = moved((float.1 & !(BLOCK_LEVEL | EDGED)) as usize) as u32 | flag;
        }
        for span in &mut self.spans {
            span.range = moved(span.range.start)..moved(span.range.end);
        }
        for m in &mut self.moves {
            m.range = moved(m.range.start)..moved(m.range.end);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.in_word = false;
        self.tail = None;
        self.segments.clear();
        self.embeds.clear();
        self.opened = 0;
        self.align = RunAlign::default();
        self.text.clear();
        self.starts.clear();
        self.styles.clear();
        self.spans.clear();
        self.boxes.clear();
        self.objects.clear();
        self.floats.clear();
        self.holders.clear();
        self.boxes_held.clear();
        self.tabs.clear();
        self.edges.clear();
        self.sided.clear();
        self.fillers.clear();
        self.edged_empty = false;
        self.cuts.clear();
        self.moves.clear();
    }

    /// Whether an inline element's edge is on the line that the text is at the end of, which then is a line even before
    /// there's text on it.
    pub(crate) fn edged_line(&self) -> bool {
        let start = self.text.rfind('\n').map_or(0, |i| i + 1);
        self.edges.last().is_some_and(|e| e.0 >= start)
    }

    /// An inline element's start edge, `width` wide, where the text is: a run starts there.
    pub(crate) fn start_edge(&mut self, width: OfWidth) {
        self.edge(self.text.len(), false, width);
    }

    /// The end edge, `width` wide, of an inline element whose text starts at `from` and that ends where the text does: a
    /// run ends there. One that ends with a line break ends on the line that it breaks, not on the next, before the
    /// controls that end with that line. When it has nothing else on that line, its edge goes around something that
    /// stands for that.
    pub(crate) fn end_edge(&mut self, from: usize, width: OfWidth) {
        let Some(line) = self.text.strip_suffix('\n') else {
            return self.edge(self.text.len(), true, width);
        };
        let from = from.max(line.rfind('\n').map_or(0, |i| i + 1));
        if line[from..].chars().all(is_control) {
            self.text.insert(from, EMPTY);
            self.shift(|i| if i > from { i + EMPTY.len_utf8() } else { i });
            self.edged_empty = true;
            return self.edge(from + EMPTY.len_utf8(), true, width);
        }
        // The controls of the elements around it, the outermost's last, and its own.
        let around = self.embeds.iter().try_fold(line, |line, (_, after)| {
            line.strip_suffix(after).filter(|l| l.len() >= from).ok_or(line)
        });
        let at = around.unwrap_or_else(|line| line).len();
        self.edge(at, true, width);
    }

    fn edge(&mut self, at: usize, end: bool, width: OfWidth) {
        self.edges.push((at, end, width));
        if let Some(&last) = self.starts.last()
            && last.0 < at
        {
            self.starts.push((at, last.1, last.2));
        }
    }

    /// The edges in its text, now that it's ended, in a block styled `style` that starts at the right if `rtl` and whose
    /// `text-indent` indents its first line if `first`: `None` when they're where the line breaker puts them.
    pub(crate) fn sides(&self, style: &ComputedStyle, first: bool, rtl: bool) -> Option<Arc<[Side]>> {
        let spacing = style.text_spacing();
        let indent = spacing.indent != 0.0 && (first || spacing.indent_each_line);
        if self.sided.is_empty() && !indent {
            return None;
        }
        if !rtl && self.sided.iter().all(|s| !s.rtl) && !visual::may_turn(&self.text) {
            return None;
        }
        let len = self.text.len();
        let mut sides = Vec::with_capacity(self.sided.len() + 1);
        for s in &self.sided {
            let range = self.spans[s.span].range.clone();
            // One with no text is where it is in the text.
            if range.is_empty() {
                continue;
            }
            let edge = |k: Option<usize>| {
                k.map_or((usize::MAX, OfWidth::ZERO), |k| {
                    (self.edges[k].0.min(len), self.edges[k].2)
                })
            };
            let (start, end) = (edge(s.first), edge(s.last));
            sides.push(Side {
                range,
                at: [start.0, end.0],
                edges: [start.1.px, end.1.px],
                of_width: [start.1.of, end.1.of],
                rtl: s.rtl,
            });
        }
        if indent {
            visual::indents(
                &self.text,
                spacing.indent,
                first,
                spacing.indent_each_line,
                rtl,
                &mut sides,
            );
        }
        (!sides.is_empty()).then(|| sides.into())
    }

    /// The edges in its text, now that it's ended, that are a part of its block's width.
    pub(crate) fn wide_edges(&self) -> Vec<WideEdge> {
        let len = self.text.len();
        let wide = self.edges.iter().filter(|e| e.2.of != 0.0);
        wide.map(|&(at, end, width)| WideEdge {
            at: at.min(len),
            end,
            of: width.of,
        })
        .collect()
    }

    /// Ends the text (only collapsible trailing spaces are removed) and writes its runs into `runs`.
    pub(crate) fn finish_into(&mut self, runs: &mut Few<TextRun>) {
        self.trim_collapsible_tail();
        while self.opened > 0 {
            self.close();
        }
        if !self.segments.is_empty() {
            self.join_segments();
        }
        if !self.fillers.is_empty() {
            self.end_fillers();
        }
        let len = self.text.len();
        for float in &mut self.floats {
            let flag = float.1 & (BLOCK_LEVEL | EDGED);
            float.1 = (float.1 & !(BLOCK_LEVEL | EDGED)).min(len as u32) | flag;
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
                    e[end as usize] += width.px;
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
