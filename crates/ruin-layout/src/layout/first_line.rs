//! `::first-line`: a text's first line in the styles it has there, over the rest in its own. Which text that is
//! depends on where the line breaks, so both are kept: the text is laid out in the first line's styles for its first
//! line, and what's after it in its own. And `text-indent`, and paddings and margins of inline elements, that are a part of
//! the block's width, known only then.

use super::*;
use crate::text::{Band, LineTrim, TextAlign, clip, paragraph_id};

/// How many layouts of a text with a first line are kept: at the widths it's measured at, then laid out at.
const KEPT: usize = 4;

/// A text leaf's content in its block's first line, and in the others.
#[derive(Clone)]
pub(crate) struct FirstLine {
    /// Its text as the first line has it, as long as `rest`'s.
    pub(crate) line: Arc<InlineText>,
    /// Its text as the other lines have it.
    pub(crate) rest: Arc<InlineText>,
    /// The first line's own strut.
    pub(crate) metrics: crate::text::LineMetrics,
    /// What the line itself is styled by, whose background is behind its text: `None` when it's as the others are, and
    /// `line` is `rest`.
    pub(crate) node: Option<NodeId>,
    pub(crate) indent: Indent,
    /// The edges in it that are a part of the block's width.
    wide: Vec<WideEdge>,
    laid: Vec<Laid>,
}

/// `text-indent` that's a part of the block's width, beside its pixels, which the runs have.
#[derive(Clone, Copy, Default)]
pub(crate) struct Indent {
    /// How much of the width: a fraction.
    of_width: f32,
    /// Whether the text starts with its block's first line.
    first: bool,
    /// Whether the lines after a forced break are indented too.
    each: bool,
}

impl Indent {
    /// The indent in a text as wide as `params` says: 0 where its width isn't known yet, as CSS has it.
    fn px(self, params: &ParagraphParams) -> f32 {
        in_64ths(self.of_width * params.width.unwrap_or(0.0))
    }

    fn within(self, content: &Arc<InlineText>, by: f32, wide: &[WideEdge], width: f32) -> Arc<InlineText> {
        let mut c = InlineText::clone(content);
        widen(&mut c.runs, wide, width);
        spacing::indent(&mut c.runs, &c.text, by, self.first, self.each);
        Arc::new(c)
    }
}

/// The text laid out one way.
#[derive(Clone)]
struct Laid {
    width: Option<f32>,
    align: TextAlign,
    breaks: crate::text::BreakWords,
    lines: Option<u16>,
    bands: Vec<Band>,
    paragraph: Arc<Paragraph>,
    content: Arc<InlineText>,
}

impl FirstLine {
    pub(crate) fn new(
        line: Arc<InlineText>,
        rest: Arc<InlineText>,
        metrics: crate::text::LineMetrics,
        node: Option<NodeId>,
        indent: Indent,
        wide: Vec<WideEdge>,
    ) -> FirstLine {
        FirstLine {
            line,
            rest,
            metrics,
            node,
            indent,
            wide,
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
        bands: &[Band],
    ) -> (Arc<Paragraph>, Arc<InlineText>) {
        let kept = |l: &Laid| {
            let how = (params.width, params.align, params.break_words, params.max_lines);
            (l.width, l.align, l.breaks, l.lines) == how && l.bands[..] == *bands
        };
        if let Some(l) = self.laid.iter().find(|l| kept(l)) {
            return (l.paragraph.clone(), l.content.clone());
        }
        let by = self.indent.px(params);
        let width = params.width.unwrap_or(0.0);
        let (p, content) = if by == 0.0 && (self.wide.is_empty() || width == 0.0) {
            self.fresh(engine, params, bands)
        } else {
            let line = self.indent.within(&self.line, by, &self.wide, width);
            let rest = match self.node {
                Some(_) => self.indent.within(&self.rest, by, &self.wide, width),
                None => line.clone(),
            };
            let laid = FirstLine::new(line, rest, self.metrics, self.node, Indent::default(), Vec::new());
            laid.fresh(engine, params, bands)
        };
        if self.laid.len() == KEPT {
            self.laid.remove(0);
        }
        self.laid.push(Laid {
            width: params.width,
            align: params.align,
            breaks: params.break_words,
            lines: params.max_lines,
            bands: bands.to_vec(),
            paragraph: p.clone(),
            content: content.clone(),
        });
        (p, content)
    }

    /// [`FirstLine::lay`] of its runs as they are, laid out afresh.
    fn fresh(
        &self,
        engine: &mut TextEngine,
        params: &ParagraphParams,
        bands: &[Band],
    ) -> (Arc<Paragraph>, Arc<InlineText>) {
        if self.node.is_none() {
            let p = engine.layout_around(&self.line.text, &self.line.runs, params, bands);
            return (p, self.line.clone());
        }
        // Lines fitted to their width are first broken as they are, then fitted together.
        let fitted = params.fit.is_some() && params.width.is_some() && bands.is_empty();
        let mut each = *params;
        if fitted {
            (each.fit, each.align) = (None, TextAlign::Left);
            each.metrics.trim = LineTrim::default();
        }
        let first = ParagraphParams {
            metrics: crate::text::LineMetrics {
                trim: each.metrics.trim,
                ..self.metrics
            },
            // One more than the first, which says where that ends.
            max_lines: each.max_lines.map(|m| m.max(2)),
            ..each
        };
        let mut p = engine.layout_around(&self.line.text, &self.line.runs, &first, bands);
        let end = p.lines.get(1).map_or(self.rest.text.len(), |l| l.range.start);
        if end < self.rest.text.len() {
            p = Arc::new(self.others(engine, &each, bands, &p, end));
        }
        if fitted {
            p = Arc::new(engine.fitted(&p, &self.rest.text, params));
        }
        (p, Arc::new(self.content(end)))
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
            max_lines: params.max_lines.map(|m| m.saturating_sub(1)),
            ..*params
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
        c.spans.extend(self.node.map(|node| InlineSpan {
            node,
            // Not under the space the line was broken at.
            range: 0..line.text[..end].trim_end().len(),
        }));
        c.spans.extend_from_slice(&rest.spans);
        c
    }
}

impl Leaf {
    /// Its paragraph as `params` has it, beside `bands`, its lines aligned, when it has a first line of its own style; its
    /// content is then as that has it when `keep`.
    pub(crate) fn first_lines(
        &mut self,
        engine: &mut TextEngine,
        params: &ParagraphParams,
        bands: &[Band],
        keep: bool,
    ) -> Option<Arc<Paragraph>> {
        // With no lines kept, there's no first one.
        if params.max_lines == Some(0) {
            return None;
        }
        let first = self.rare.as_mut()?.first.as_mut()?;
        let bands = if params.wrap { bands } else { &[] };
        let (p, content) = first.lay(engine, params, bands);
        let indent = first.indent;
        let p = self.sided_first(p, &content, params, indent);
        if keep {
            self.content = content;
        }
        Some(p)
    }

    /// `p`, just laid out as `params` says by its first line's [`FirstLine::lay`], with the edges of its inline elements and
    /// its `indent` where they go, and what moves off its line moved.
    pub(crate) fn sided_first(
        &self,
        mut p: Arc<Paragraph>,
        content: &InlineText,
        params: &ParagraphParams,
        indent: Indent,
    ) -> Arc<Paragraph> {
        let by = indent.px(params);
        let sides = self.sides();
        let turns = || sides.is_some() || self.base_rtl || visual::may_turn(&content.text);
        let widened = |s: &Side| s.of_width != [0.0; 2];
        if (by != 0.0 || sides.is_some_and(|s| s.iter().any(widened))) && params.fit.is_none() && turns() {
            let mut sides = sides.map_or_else(Vec::new, |s| s.to_vec());
            for s in &mut sides {
                for (px, of) in s.edges.iter_mut().zip(s.of_width) {
                    *px += in_64ths(of * params.width.unwrap_or(0.0));
                }
            }
            visual::indents(&content.text, by, indent.first, indent.each, self.base_rtl, &mut sides);
            p = visual::place(p, &content.text, &content.runs, self.base_rtl, &sides);
        } else if let Some(sides) = sides {
            p = visual::place(p, &content.text, &content.runs, self.base_rtl, sides);
        }
        if let Some(moves) = self.moves() {
            p = moves::place(p, moves, moves::room(params));
        }
        p
    }
}

impl Builder<'_> {
    /// Leaf content `c`, made of `run` in `owner`, with the first line `owner`'s `::first-line` styles, if it has one
    /// and this text starts it, and with the lines `owner` indents by a part of its width and the edges `wide` that are one.
    pub(crate) fn with_first_line(
        &mut self,
        owner: NodeId,
        run: &Run,
        mut c: LeafContent,
        wide: Vec<WideEdge>,
    ) -> LeafContent {
        let mut indent = Indent::default();
        if let Some(style) = self.styles.get(owner)
            && style.text_spacing().indent_fraction != 0.0
        {
            indent = Indent {
                of_width: style.text_spacing().indent_fraction,
                first: self.indents(owner, run, style),
                each: style.text_spacing().indent_each_line,
            };
        }
        if !wide.is_empty() || indent.first || indent.each && c.content.text.contains('\n') {
            let content = c.content.clone();
            c.rare.get_or_insert_default().first = Some(Box::new(FirstLine::new(
                content.clone(),
                content,
                c.metrics,
                None,
                indent,
                wide.clone(),
            )));
        }
        let Some(node) = self.tree.generated(owner)[crate::dom::LINE] else {
            return c;
        };
        let fit = c.rare.as_ref().and_then(|r| r.fit);
        let boxed = fit.is_some_and(|f| f.lines == crate::text::FitLines::Box);
        let (Some(style), true) = (self.styles.get(node), !boxed && self.run_leads(owner, run, false)) else {
            return c;
        };
        let font = self.engine.choose_for(style).font;
        let metrics = crate::text::LineMetrics {
            // One that's moved up or down is a box in the block's line, which is still there.
            strut: match style.vertical_align {
                VerticalAlign::Baseline => Some(self.strut(style, font)),
                _ => c.metrics.strut,
            },
            ..c.metrics
        };
        // Broken by the first line's styles, the text goes on in the others': each byte of one is that of the other.
        let mut line = None;
        for case in [true, false] {
            self.first_line = Some(case);
            let text = self.read(owner, run, None).map(|r| r.content);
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
            c.rare.get_or_insert_default().first = Some(Box::new(FirstLine::new(
                line,
                c.content.clone(),
                metrics,
                Some(node),
                indent,
                wide,
            )));
        }
        c
    }

    /// Where the first line's text is by its own `vertical-align`, in block `owner`.
    pub(crate) fn line_align(&mut self, owner: NodeId) -> RunAlign {
        let styles = self.styles;
        match (styles.get(self.styling(owner)), styles.get(owner)) {
            (Some(line), Some(block)) if line.vertical_align != VerticalAlign::Baseline => {
                self.own_align(line, block, AlignOf::Text)
            }
            _ => RunAlign::default(),
        }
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
