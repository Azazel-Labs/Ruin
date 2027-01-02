//! Spacing words and tabs, ending a line broken at a soft hyphen with a hyphen, and balancing wrapped lines (CSS
//! `word-spacing`, `tab-size`, `hyphens`, `hyphenate-character` and `text-wrap-style`).

use super::*;

/// How a run's words and tabs are spaced, and what a line broken at one of its soft hyphens ends with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunSpacing {
    /// Pixels added after each word separator (CSS `word-spacing`): a space, a no-break space, and the few
    /// scripts' own word separators.
    pub word: f32,
    /// If the run is tabs (each byte of it a space standing for one), how far apart their stops are (CSS
    /// `tab-size`). Lines break as if each tab were as wide as that; then each reaches only to the next stop,
    /// measured from its line's start (the one after when that's less than half a `ch` away, which may leave a
    /// line that much wider than it was).
    pub tab: Option<TabSize>,
    /// What a line broken at one of its soft hyphens (U+00AD) ends with, shown in the font of the character
    /// before: `None` for nothing (CSS `hyphenate-character`, and `hyphens` that break at them).
    pub hyphen: Option<char>,
    /// Keeps the run on one line of text that wraps (CSS `text-wrap-mode: nowrap`, or `white-space: nowrap`, on part of
    /// it): a line may break beside it, and after a space when the space's own run doesn't have this.
    pub nowrap: bool,
    /// On the last run: a line break that ends the text ends its line, with no empty line after it, as in a block of
    /// CSS. Otherwise there's one, where a text field's caret goes.
    pub ends_at_break: bool,
    /// Where lines may break in it (CSS `line-break` and `word-break`).
    pub breaking: Breaking,
    /// How its characters stand, in a line that's turned down the page (CSS `text-orientation` and
    /// `text-combine-upright`): those upright take their height along it.
    pub standing: Standing,
}

/// A [`LineBreaking`] in one byte, as every run laid out is kept with one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Breaking(u8);

impl Breaking {
    pub(crate) fn manual(self, manual: bool) -> Self {
        Self(self.0 | u8::from(manual) << 5)
    }

    pub(super) fn is_manual(self) -> bool {
        self.0 & 32 != 0
    }

    pub(crate) fn anywhere(self, anywhere: bool) -> Self {
        Self(self.0 | u8::from(anywhere) << 6)
    }

    #[cfg(feature = "word-breaks")]
    pub(super) fn compounds(self) -> bool {
        self.0 & (32 | 64) == 0 && LineBreaking::from(self).words == WordBreaking::Normal
    }
}

/// Letters and marks in the scripts with automatic word detection. Spaces, explicit
/// break opportunities and punctuation between runs keep their usual line breaks.
pub(super) fn unspaced(c: char) -> bool {
    matches!(c, '\u{e01}'..='\u{e3a}' | '\u{e40}'..='\u{e4e}' | '\u{e81}'..='\u{edf}'
        | '\u{1780}'..='\u{17d3}' | '\u{17d7}' | '\u{17dc}'..='\u{17dd}'
        | '\u{1000}'..='\u{103f}' | '\u{1050}'..='\u{108f}' | '\u{109a}'..='\u{109f}'
        | '\u{a9e0}'..='\u{a9ef}' | '\u{a9fa}'..='\u{a9fe}' | '\u{aa60}'..='\u{aa7f}')
}

impl From<LineBreaking> for Breaking {
    fn from(b: LineBreaking) -> Breaking {
        let strictness = match b.strictness {
            Strictness::Strict => 0,
            Strictness::Normal => 1,
            Strictness::Loose => 2,
        };
        let words = match b.words {
            WordBreaking::Normal => 0,
            WordBreaking::KeepAll => 1,
            WordBreaking::BreakAll => 2,
        };
        Breaking(strictness | words << 2 | u8::from(b.chinese_or_japanese) << 4)
    }
}

impl From<Breaking> for LineBreaking {
    fn from(b: Breaking) -> LineBreaking {
        LineBreaking {
            strictness: match b.0 & 3 {
                0 => Strictness::Strict,
                1 => Strictness::Normal,
                _ => Strictness::Loose,
            },
            words: match b.0 >> 2 & 3 {
                0 => WordBreaking::Normal,
                1 => WordBreaking::KeepAll,
                _ => WordBreaking::BreakAll,
            },
            chinese_or_japanese: b.0 & 16 != 0,
        }
    }
}

/// How far apart tab stops are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabSize {
    /// That many spaces of the run's font, with its letter and word spacing. A block's text says it in pixels, as
    /// its stops go by the block's own spaces.
    Spaces(f32),
    Px(f32),
}

/// How a paragraph's wrapped lines are balanced (CSS `text-wrap-style`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WrapStyle {
    /// As many words on each line as fit.
    #[default]
    Auto,
    /// Its lines (up to ten) as near the same width as they go: set in the narrowest width that
    /// keeps them as many.
    Balance,
    /// No last line of one word when narrowing the lines (by up to a quarter) gives it two, in as many lines.
    Pretty,
}

/// The most lines balanced: more are set as they come.
pub(crate) const BALANCED_LINES: usize = 10;

impl RunSpacing {
    pub(crate) fn hash_into(&self, h: &mut impl Hasher) {
        (self.nowrap, self.ends_at_break, self.breaking).hash(h);
        self.word.to_bits().hash(h);
        match self.tab {
            None => 0u8.hash(h),
            Some(TabSize::Spaces(n)) => (1u8, n.to_bits()).hash(h),
            Some(TabSize::Px(px)) => (2u8, px.to_bits()).hash(h),
        }
        self.hyphen.hash(h);
        self.standing.hash(h);
    }
}

/// Whether `c` separates words, taking `word-spacing`.
pub(crate) fn separates_words(c: char) -> bool {
    matches!(
        c,
        ' ' | '\u{a0}' | '\u{1361}' | '\u{10100}' | '\u{10101}' | '\u{1039f}' | '\u{1091f}'
    )
}

impl TextEngine {
    /// Adds the spans of run `r` (of `text`), whose span is `span`: as it is, or split so that its word separators
    /// take its word spacing, or with its tabs as wide as their stops are apart.
    pub(crate) fn push_spans(&mut self, spans: &mut Vec<Span>, text: &str, r: &TextRun, mut span: Span) {
        if let Some(tab) = r.spacing.tab {
            let space = self.space_advance(r.font, r.size);
            let interval = match tab {
                TabSize::Px(px) => px,
                TabSize::Spaces(n) => n * (space + r.letter_spacing + r.spacing.word),
            };
            span.letter_spacing = interval.max(0.0) - space;
            spans.push(span);
            return;
        }
        let manual = r.spacing.breaking.is_manual() && !span.nowrap;
        if r.inline_box.is_some() || (span.nowrap && r.spacing.word == 0.0) {
            spans.push(span);
            return;
        }
        let Some(t) = text.get(r.range.clone()) else {
            spans.push(span);
            return;
        };
        let joins = thai::joins(t, r.spacing.breaking);
        if r.spacing.word == 0.0 && !manual && joins.is_empty() {
            spans.push(span);
            return;
        }
        let mut joined = joins.iter().copied().peekable();
        let [start_edge, end_edge] = span.edges;
        let base = span.letter_spacing;
        let first = spans.len();
        let mut from = r.range.start;
        let mut previous = None;
        for (i, c) in t.char_indices() {
            // Protect only the two letters at a join. Adjacent compounds can
            // still break between their words.
            let keep =
                manual && unspaced(c) || joined.next_if_eq(&i).is_some() || joined.peek() == Some(&(i + c.len_utf8()));
            let part = (r.spacing.word != 0.0 && separates_words(c), keep);
            if let Some((space, keep)) = previous
                && (space, keep) != part
            {
                let mut piece = span.clone();
                piece.range = from..r.range.start + i;
                piece.edges = [0.0; 2];
                piece.nowrap |= keep;
                piece.letter_spacing = if space { base + r.spacing.word } else { base };
                spans.push(piece);
                from = r.range.start + i;
            }
            previous = Some(part);
        }
        span.range = from..r.range.end;
        span.edges = [0.0; 2];
        let (space, keep) = previous.unwrap_or_default();
        span.nowrap |= keep;
        span.letter_spacing = if space { base + r.spacing.word } else { base };
        spans.push(span);
        spans[first].edges[0] = start_edge;
        spans.last_mut().expect("a span").edges[1] = end_edge;
    }

    /// The advance of a space in `font` at `size` pixels per em.
    pub(crate) fn space_advance(&mut self, font: FontId, size: f32) -> f32 {
        match self.fonts.get(font.0 as usize) {
            Some(f) => self.shaper.shape_line(f, " ").width * size,
            None => 0.25 * size,
        }
    }

    /// The advance of `0` in `font`, in em (CSS `ch`).
    fn zero_advance(&mut self, font: FontId) -> f32 {
        let default = crate::style::values::FontUnits::DEFAULT.ch;
        self.fonts
            .get(font.0 as usize)
            .filter(|f| f.has_glyph('0'))
            .map_or(default, |f| self.shaper.shape_line(f, "0").width)
    }

    /// [`TextEngine::lay_lines`], then each tab narrowed to its stop and each line broken at a soft hyphen ended
    /// with its hyphen; a hyphen that makes its line overflow sets the lines again a hyphen narrower. Then those past
    /// the most it may have are cut and, with a [`WrapStyle`], the others balanced. Returns whether any line is right to left.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn lay_spaced(
        &mut self,
        text: &str,
        ids: &[FontId],
        spans: &[Span],
        style: &ParagraphStyle,
        fallback: FontId,
        runs: &[TextRun],
        (wrap_style, most): (WrapStyle, Option<u16>),
        out: &mut Paragraph,
    ) -> bool {
        let rtl = self.lay_lines(text, ids, spans, style, fallback, out);
        let spaced = !rtl && (runs.iter().any(|r| r.spacing.tab.is_some()) || text.contains('\u{ad}'));
        if spaced {
            let over = self.space_lines(out, text, runs, style.width);
            if over > 0.0
                && style.wrap
                && let Some(width) = style.width
            {
                let narrower = ParagraphStyle {
                    width: Some((width - over).max(0.0)),
                    ..*style
                };
                self.lay_lines(text, ids, spans, &narrower, fallback, out);
                self.space_lines(out, text, runs, None);
            }
        }
        clamp_lines(out, most);
        // Cut, its last line isn't one to make longer.
        if wrap_style != WrapStyle::Auto
            && !(out.clamped && wrap_style == WrapStyle::Pretty)
            && style.wrap
            && self.bands.is_empty()
            && let Some(width) = style.width
        {
            self.balance(text, ids, spans, style, fallback, runs, wrap_style, width, spaced, out);
        }
        rtl
    }

    /// Narrows `out`'s tabs to their stops and ends its lines broken at soft hyphens with their hyphens; returns
    /// the widest hyphen that made a line that fitted `width` overflow it, or 0: laid out that much narrower,
    /// every line fits with its hyphen.
    fn space_lines(&mut self, out: &mut Paragraph, text: &str, runs: &[TextRun], width: Option<f32>) -> f32 {
        let tabs: Vec<(Range<usize>, f32)> = runs
            .iter()
            .filter(|r| r.spacing.tab.is_some())
            .map(|r| (r.range.clone(), 0.5 * self.zero_advance(r.font) * r.size))
            .collect();
        let mut changed = set_tabs(out, text, &tabs);
        let mut over = 0.0f32;
        if text.contains('\u{ad}') {
            let Paragraph { glyphs, lines, .. } = out;
            for line in lines.iter_mut() {
                let end = line.range.end.min(text.len());
                let rest = &text[end..];
                if !text[..end].ends_with('\u{ad}') || rest.is_empty() || rest.starts_with('\n') {
                    continue;
                }
                let at = end - '\u{ad}'.len_utf8();
                let run = runs.iter().find(|r| r.range.contains(&at));
                let Some((hyphen, standing)) = run.and_then(|r| Some((r.spacing.hyphen?, r.spacing.standing))) else {
                    continue;
                };
                let Some(g) = glyphs[line.glyphs.clone()]
                    .iter_mut()
                    .rev()
                    .find(|g| g.cluster as usize == at)
                else {
                    continue;
                };
                let Some((glyph, advance)) = self.hyphen_glyph(g.font, hyphen, g.size, standing) else {
                    continue;
                };
                (g.glyph, g.advance) = (glyph, advance);
                let before = line.width;
                line.width = line.width.max(g.x + advance - line.x);
                changed = true;
                if let Some(w) = width {
                    let room = w - line.inset[0] - line.inset[1];
                    if before <= room + 1e-3 && line.width > room + 1e-3 {
                        over = over.max(advance);
                    }
                }
            }
        }
        if changed {
            out.content_width = out.lines.iter().map(|l| l.width).fold(0.0, f32::max);
        }
        over
    }

    /// The glyph of hyphen `c` in `font` and its advance at `size`, along a line it stands in as `standing` says.
    fn hyphen_glyph(&mut self, font: FontId, c: char, size: f32, standing: Standing) -> Option<(u32, f32)> {
        self.fonts.get(font.0 as usize)?;
        let c = self.hyphen_in(font, c);
        let glyph = self.fonts[font.0 as usize].glyph(c)?;
        if self.stands(font, c, standing) {
            let f = self.formed(font, c, Form::Vertical);
            return Some((f.glyph, f.tall * size));
        }
        let f = &self.fonts[font.0 as usize];
        let advance = self.shaper.shape_line(f, c.encode_utf8(&mut [0; 4])).width * size;
        Some((glyph, advance))
    }

    /// `style` with lines that end between words alone, for text that may be broken in a word too wide for its line: made
    /// narrower to balance it, a line is never to break a word that fits `width`. `None` when one doesn't fit.
    fn between_words(
        &mut self,
        text: &str,
        ids: &[FontId],
        spans: &[Span],
        style: &ParagraphStyle,
        fallback: FontId,
        width: f32,
    ) -> Option<ParagraphStyle> {
        if style.break_words != BreakWords::Overflowing {
            return Some(*style);
        }
        let style = ParagraphStyle {
            break_words: BreakWords::Never,
            ..*style
        };
        let mut whole = Paragraph::default();
        self.lay_lines(text, ids, spans, &style, fallback, &mut whole);
        (whole.content_width <= width + 1e-3).then_some(style)
    }

    /// Sets `out`, laid out `width` wide, again as `wrap_style` balances it: the narrowest width that keeps its
    /// lines as many and none overflowing, found by halving; its content width stays the unbalanced one, which
    /// is what it's sized by.
    #[allow(clippy::too_many_arguments)]
    fn balance(
        &mut self,
        text: &str,
        ids: &[FontId],
        spans: &[Span],
        style: &ParagraphStyle,
        fallback: FontId,
        runs: &[TextRun],
        wrap_style: WrapStyle,
        width: f32,
        spaced: bool,
        out: &mut Paragraph,
    ) {
        let n = out.lines.len();
        if !(2..=BALANCED_LINES).contains(&n) {
            return;
        }
        let words = |p: &Paragraph| {
            p.lines.last().is_some_and(|l| {
                text.get(l.range.clone())
                    .is_some_and(|t| t.trim().contains(separates_words))
            })
        };
        // Between a width that keeps the lines as wanted and one that doesn't, halved toward the one that does.
        let (mut fails, mut works, iterations) = match wrap_style {
            WrapStyle::Auto => return,
            WrapStyle::Balance => {
                let total: f32 = out.lines.iter().map(|l| l.width).sum();
                ((total / n as f32 - 1.0).max(0.0), width, 8)
            }
            WrapStyle::Pretty if words(out) => return,
            WrapStyle::Pretty => (width, 0.75 * width, 6),
        };
        let Some(style) = self.between_words(text, ids, spans, style, fallback, width) else {
            return;
        };
        let unbalanced = out.content_width;
        // Cut, it's to have as much of the text in as many lines.
        let cut = out.clamped.then(|| out.lines.last().map_or(0, |l| l.range.end));
        let mut trial = Paragraph::default();
        let lay = |engine: &mut TextEngine, w: f32, p: &mut Paragraph| {
            let at = ParagraphStyle {
                width: Some(w),
                ..style
            };
            engine.lay_lines(text, ids, spans, &at, fallback, p);
            if spaced {
                engine.space_lines(p, text, runs, None);
            }
            if let Some(end) = cut {
                clamp_lines(p, Some(n as u16));
                if p.lines.last().is_none_or(|l| l.range.end < end) {
                    return false;
                }
                p.content_width = p.lines.iter().map(|l| l.width).fold(0.0, f32::max);
            }
            p.lines.len() == n && p.content_width <= w + 1e-3 && (wrap_style == WrapStyle::Balance || words(p))
        };
        // Narrowed by a quarter, a pretty paragraph's last line still has one word: it's left so.
        if wrap_style == WrapStyle::Pretty && !lay(self, works, &mut trial) {
            return;
        }
        for _ in 0..iterations {
            let mid = 0.5 * (fails + works);
            if lay(self, mid, &mut trial) {
                works = mid;
            } else {
                fails = mid;
            }
        }
        if works < width && lay(self, works, &mut trial) {
            std::mem::swap(out, &mut trial);
            out.content_width = out.content_width.max(unbalanced);
        }
    }
}

/// Narrows each tab of `out` (laid out from `text`, left to right) to reach only to its next stop, moving what follows
/// it on its line; says whether any did. `tabs` are the runs of tabs, each with half the `ch` of its font: a stop
/// nearer than that is passed over.
fn set_tabs(out: &mut Paragraph, text: &str, tabs: &[(Range<usize>, f32)]) -> bool {
    if tabs.is_empty() {
        return false;
    }
    let bytes = text.as_bytes();
    let Paragraph { glyphs, lines, .. } = out;
    let mut changed = false;
    for line in lines.iter_mut() {
        let (mut shift, mut ink_shift) = (0.0f32, 0.0f32);
        for g in &mut glyphs[line.glyphs.clone()] {
            g.x -= shift;
            let at = g.cluster as usize;
            if let Some((_, half)) = tabs.iter().find(|(r, _)| r.contains(&at)) {
                // A tab is as wide as its stops are apart, as it's laid out.
                let interval = g.advance;
                let pos = g.x - line.x;
                let to = if interval > 0.0 {
                    let mut stop = ((pos / interval).floor() + 1.0) * interval;
                    if stop - pos < *half {
                        stop += interval;
                    }
                    stop - pos
                } else {
                    0.0
                };
                shift += g.advance - to;
                g.advance = to;
                changed = true;
            } else if !matches!(bytes.get(at), Some(b' ' | b'\n')) {
                ink_shift = shift;
            }
        }
        line.width -= ink_shift;
    }
    changed
}
