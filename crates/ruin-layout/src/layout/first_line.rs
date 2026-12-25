//! `::first-line`: a text's first line in the styles it has there, over the rest in its own. Which text that is
//! depends on where the line breaks, so both are kept: the text is laid out in the first line's styles for its first
//! line, and what's after it in its own.

use super::*;
use crate::text::{Band, LineTrim, TextAlign, paragraph_id};

/// How many layouts of a text with a first line are kept: at the widths it's measured at, then laid out at.
const KEPT: usize = 4;

/// A text leaf's content in its block's first line, and in the others.
pub(crate) struct FirstLine {
    /// Its text as the first line has it, as long as `rest`'s.
    pub(crate) line: Arc<InlineText>,
    /// Its text as the other lines have it.
    pub(crate) rest: Arc<InlineText>,
    /// The first line's own strut.
    pub(crate) metrics: crate::text::LineMetrics,
    /// What the line itself is styled by, whose background is behind its text.
    pub(crate) node: NodeId,
    laid: Vec<Laid>,
}

/// The text laid out one way.
struct Laid {
    width: Option<f32>,
    align: TextAlign,
    words: Words,
    bands: Vec<Band>,
    paragraph: Arc<Paragraph>,
    content: Arc<InlineText>,
}

impl FirstLine {
    pub(crate) fn new(
        line: Arc<InlineText>,
        rest: Arc<InlineText>,
        metrics: crate::text::LineMetrics,
        node: NodeId,
    ) -> FirstLine {
        FirstLine {
            line,
            rest,
            metrics,
            node,
            laid: Vec::new(),
        }
    }

    /// Takes the sizes of the inline boxes in the text, dropping what was laid out if they changed.
    pub(crate) fn set_boxes(&mut self, boxes: &[crate::text::InlineBox]) {
        let now = self.rest.runs.iter().filter_map(|r| r.inline_box.as_deref());
        if now.eq(boxes.iter()) {
            return;
        }
        for content in [&mut self.line, &mut self.rest] {
            let runs = Arc::make_mut(content).runs.iter_mut();
            for (b, size) in runs.filter_map(|r| r.inline_box.as_deref_mut()).zip(boxes) {
                *b = *size;
            }
        }
        self.laid.clear();
    }

    /// The text laid out as `params` says, beside `bands`, its lines aligned; and its content as it's laid out: the
    /// first line's runs, then the others'.
    pub(crate) fn lay(
        &mut self,
        engine: &mut TextEngine,
        params: &ParagraphParams,
        words: Words,
        bands: &[Band],
    ) -> (Arc<Paragraph>, Arc<InlineText>) {
        let kept =
            |l: &Laid| l.width == params.width && l.align == params.align && l.words == words && l.bands[..] == *bands;
        if let Some(l) = self.laid.iter().find(|l| kept(l)) {
            return (l.paragraph.clone(), l.content.clone());
        }
        let first = ParagraphParams {
            metrics: self.metrics,
            ..params.clone()
        };
        let mut p = engine.layout_around(&self.line.text, &self.line.runs, &first, bands);
        let end = p.lines.get(1).map_or(self.rest.text.len(), |l| l.range.start);
        if end < self.rest.text.len() {
            p = Arc::new(self.others(engine, params, bands, &p, end));
        }
        let content = Arc::new(self.content(end));
        if self.laid.len() == KEPT {
            self.laid.remove(0);
        }
        self.laid.push(Laid {
            width: params.width,
            align: params.align,
            words,
            bands: bands.to_vec(),
            paragraph: p.clone(),
            content: content.clone(),
        });
        (p, content)
    }

    /// `first`'s first line, which ends at byte `end` of the text, with the rest of the text laid out under it.
    fn others(
        &self,
        engine: &mut TextEngine,
        params: &ParagraphParams,
        bands: &[Band],
        first: &Paragraph,
        end: usize,
    ) -> Paragraph {
        let line = first.lines[0].clone();
        let bottom = line.top + line.height;
        let bands: Vec<Band> = bands
            .iter()
            .filter(|b| b.bottom > bottom)
            .map(|b| Band {
                top: b.top - bottom,
                bottom: b.bottom - bottom,
                ..*b
            })
            .collect();
        let mut runs = Few::default();
        clip(&self.rest.runs, end..self.rest.text.len(), end, 0, &mut runs);
        let params = ParagraphParams {
            metrics: crate::text::LineMetrics {
                trim: LineTrim {
                    start: None,
                    ..params.metrics.trim
                },
                ..params.metrics
            },
            max_lines: params.max_lines.map(|m| m.saturating_sub(1).max(1)),
            ..params.clone()
        };
        let under = engine.layout_around(&self.rest.text[end..], &runs, &params, &bands);
        let mut out = Paragraph {
            glyphs: first.glyphs[line.glyphs.clone()].to_vec(),
            height: bottom + under.height,
            content_width: under.content_width.max(line.width),
            id: paragraph_id(),
            one_style: false,
            clamped: under.clamped,
            ..Paragraph::default()
        };
        let glyphs = out.glyphs.len();
        let styles = self.line.run_styles.len() as u32;
        out.glyphs.extend(under.glyphs.iter().map(|g| crate::text::Glyph {
            y: g.y + bottom,
            cluster: g.cluster + end as u32,
            style: g.style + styles,
            ..*g
        }));
        out.lines.push(Line {
            glyphs: 0..glyphs,
            ..line
        });
        for l in under.lines.iter() {
            out.lines.push(Line {
                range: l.range.start + end..l.range.end + end,
                glyphs: l.glyphs.start + glyphs..l.glyphs.end + glyphs,
                top: l.top + bottom,
                baseline: l.baseline + bottom,
                ..l.clone()
            });
        }
        out
    }

    /// The text with its first line ending at byte `end`.
    fn content(&self, end: usize) -> InlineText {
        let (line, rest) = (&*self.line, &*self.rest);
        let mut c = InlineText {
            text: SmallString::from(&line.text[..end]),
            ..InlineText::default()
        };
        c.text.push_str(&rest.text[end..]);
        clip(&line.runs, 0..end, 0, 0, &mut c.runs);
        // Every style of either, whether or not it's in use, so that where the line breaks changes none of them.
        let styles = line.run_styles.len() as u32;
        clip(&rest.runs, end..rest.text.len(), 0, styles, &mut c.runs);
        c.run_styles
            .extend(line.run_styles.iter().chain(rest.run_styles.iter()).cloned());
        // Behind the inline elements in it.
        c.spans.push(InlineSpan {
            node: self.node,
            // Not under the space the line was broken at.
            range: 0..line.text[..end].trim_end().len(),
        });
        c.spans.extend_from_slice(&rest.spans);
        c
    }
}

/// Adds the parts of `runs` in bytes `within` of their text to `out`, moved back `back` bytes, their styles counted
/// from `styles`.
fn clip(runs: &[TextRun], within: Range<usize>, back: usize, styles: u32, out: &mut Few<TextRun>) {
    for r in runs {
        let range = r.range.start.max(within.start)..r.range.end.min(within.end);
        if range.start >= range.end {
            continue;
        }
        let mut edges = r.edges;
        if range.start > r.range.start {
            edges[0] = 0.0;
        }
        if range.end < r.range.end {
            edges[1] = 0.0;
        }
        out.push(TextRun {
            range: range.start - back..range.end - back,
            edges,
            style: r.style + styles,
            ..r.clone()
        });
    }
}

impl Leaf {
    /// Its paragraph `width` wide beside `bands` when it has a first line of its own style; its content is then as that
    /// has it when `keep`.
    pub(crate) fn first_lines(
        &mut self,
        engine: &mut TextEngine,
        width: Option<f32>,
        words: Words,
        bands: &[Band],
        keep: bool,
    ) -> Option<Arc<Paragraph>> {
        let mut params = self.params(width, if width.is_some() { self.align } else { TextAlign::Left });
        params.break_words = words.breaks;
        let bands = if params.wrap { bands } else { &[] };
        let (p, content) = self.first.as_mut()?.lay(engine, &params, words, bands);
        if keep {
            self.content = content;
        }
        Some(p)
    }
}

impl Builder<'_> {
    /// Leaf content `c`, made of `run` in `owner`, with the first line `owner`'s `::first-line` styles, if it has one
    /// and this text starts it.
    pub(crate) fn with_first_line(&mut self, owner: NodeId, run: (NodeId, NodeId), mut c: LeafContent) -> LeafContent {
        let Some(node) = self.tree.generated(owner)[crate::dom::LINE] else {
            return c;
        };
        let (Some(style), true) = (
            self.styles.get(node),
            c.fit.is_none() && self.leads(owner, run.0, false),
        ) else {
            return c;
        };
        let metrics = crate::text::LineMetrics {
            strut: Some(self.strut(style)),
            ..c.metrics
        };
        // Broken by the first line's styles, the text goes on in the others': each byte of one is that of the other.
        let mut line = None;
        for case in [true, false] {
            self.first_line = Some(case);
            let text = self.inline_text(owner, run);
            self.first_line = None;
            let ends = |t: &str| t.char_indices().map(|(i, _)| i).collect::<Vec<_>>();
            line = text.filter(|t| {
                t.text.len() == c.content.text.len()
                    && (t.text == c.content.text || ends(&t.text) == ends(&c.content.text))
            });
            if line.is_some() {
                break;
            }
        }
        if let Some(line) = line {
            c.first = Some(Box::new(FirstLine::new(line, c.content.clone(), metrics, node)));
        }
        c
    }

    /// The element whose style the text in inline element (or block) `node` has: its own, or what stands for it in the
    /// first line while that's being read.
    pub(crate) fn styling(&self, node: NodeId) -> NodeId {
        match self.first_line {
            Some(_) => self.tree.generated(node)[crate::dom::LINE].unwrap_or(node),
            None => node,
        }
    }
}
