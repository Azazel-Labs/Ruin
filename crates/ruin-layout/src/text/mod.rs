//! Ruin's text: fonts, shaping and paragraph layout through Glyphux, and glyph outlines for rendering.
//!
//! [`TextEngine`] owns the fonts and a shaper. Layout asks it to measure and lay out paragraphs (styled runs of
//! text); paint asks it for glyph outlines. Inter (variable weight, upright and italic) is built in, so every
//! machine renders the same page the same way; hosts add their own fonts by family name. With
//! [`TextEngine::set_system_fonts`], families are also found among the fonts installed on the machine, as a browser
//! finds them, and characters no chosen font has are drawn from the platform's fallback fonts.
//!
//! Shaping is the expensive part of text, so the engine keeps every paragraph's unwrapped layout: laying it out
//! again at any width it fits in, aligned any way, reuses it without shaping. Only text that changed, or that
//! actually wraps, is shaped again. [`TextEngine::trim`] forgets paragraphs that are no longer laid out.

pub use crate::hash::{Few, SmallString};

use std::collections::VecDeque;
use std::hash::{Hash, Hasher};

use crate::hash::{FastHasher, FastMap};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use glyphux_gpu::paragraph::{self, ParagraphStyle, Paragraphs, Span};
pub use glyphux_gpu::paragraph::{Band, LineStrut};
use glyphux_gpu::text::Align;
use glyphux_gpu::{Shaper, ShapingFont};

use crate::style::computed::{FontDetails, Language};

mod cells;
mod chain;
mod emoji;
mod features;
mod field;
mod fonts;
mod glyphs;
mod ink;
#[cfg(feature = "math")]
mod math;
mod palette;
mod shaping;
mod system;
mod trim;
mod tuned;
mod woff2;

pub use cells::{CellChar, cells_of};
pub use features::FontFeatures;
pub use field::{
    FIELD_EM, FIELD_FROM, FIELD_RANGE, GlyphField, draws_from_fields, field_coverage, glyph_field, median,
    merged_outline, outline_field, stroke_field,
};
pub use glyphs::{ColorArt, ColorPicture, GlyphFont, GlyphSource, Glyphs};
pub use glyphux_gpu::paragraph::{
    BreakWords, INLINE_BOX, InlineBox, LineBreaking, SpaceHandling, Strictness, VerticalAlign, WordBreaking,
    line_breaks,
};
pub use ink::{Crossings, crossings};
#[cfg(feature = "math")]
pub(crate) use math::{MathConstants, MathShape};
pub use system::describe_font;
pub use trim::{FontEdges, LineTrim, TrimEdge};
pub use woff2::font_file;

/// Inter 4.1, the built-in font: variable weight 100 to 900, optical size pinned at text size, subset to Latin,
/// Greek, punctuation, currency, arrows, math, box drawing, shapes and symbols. SIL Open Font License
/// (`fonts/Inter-OFL.txt`).
pub const INTER: &[u8] = include_bytes!("../../../ruin/fonts/InterVariable.ttf");

/// Inter's italic, subset the same way.
pub const INTER_ITALIC: &[u8] = include_bytes!("../../../ruin/fonts/InterVariable-Italic.ttf");

/// Family names that resolve to the built-in font when no font of that name is registered.
const GENERIC: &[&str] = &[
    "sans-serif",
    "serif",
    "monospace",
    "system-ui",
    "ui-sans-serif",
    "ui-serif",
    "ui-monospace",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
    "helvetica",
    "helvetica neue",
    "arial",
    "roboto",
    "inter",
];

/// The families of [`GENERIC`] the built-in font is one of, or alike enough to stand for.
const SANS: &[&str] = &[
    "sans-serif",
    "system-ui",
    "ui-sans-serif",
    "-apple-system",
    "blinkmacsystemfont",
    "segoe ui",
    "helvetica",
    "helvetica neue",
    "arial",
    "roboto",
    "inter",
];

/// A font instance: a face at a weight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FontId(u32);

impl FontId {
    /// The id as a number, for a record that outlives the engine (a frame capture): [`FontId::from_bits`] makes
    /// it again. It names the same font only in the engine it came from.
    pub fn to_bits(self) -> u32 {
        self.0
    }

    /// The id [`FontId::to_bits`] made `bits` of.
    pub fn from_bits(bits: u32) -> FontId {
        FontId(bits)
    }
}

/// A font for characters no font a page chose has (see [`TextEngine::add_fallback_face`]): its file's bytes,
/// shared, so every page a host opens takes the same copy, and what face it is.
#[derive(Clone, PartialEq)]
pub struct FallbackFont {
    pub data: Arc<Vec<u8>>,
    pub info: FaceInfo,
}

impl FallbackFont {
    /// The font file `data`, its face (and its weight axis, if it has one) read from its tables.
    pub fn new(data: impl Into<Arc<Vec<u8>>>) -> FallbackFont {
        let data = data.into();
        let info = system::describe(&mut data.as_slice())
            .into_iter()
            .next()
            .map_or_else(FaceInfo::default, |(_, _, info)| info);
        FallbackFont { data, info }
    }
}

impl std::fmt::Debug for FallbackFont {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FallbackFont")
            .field("bytes", &self.data.len())
            .field("info", &self.info)
            .finish()
    }
}

/// What a registered face is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FaceInfo {
    /// The weight of a static face; ignored when `variable_weight` is set.
    pub weight: u16,
    pub italic: bool,
    /// The face has a `wght` axis spanning this range.
    pub variable_weight: Option<(u16, u16)>,
}

impl Default for FaceInfo {
    fn default() -> Self {
        FaceInfo {
            weight: 400,
            italic: false,
            variable_weight: None,
        }
    }
}

#[derive(Clone)]
struct Face {
    family: String,
    data: Arc<Vec<u8>>,
    index: u32,
    info: FaceInfo,
    /// Found among the installed fonts, so chosen only while they're used.
    system: bool,
    /// The characters it draws (CSS `unicode-range`), inclusive ranges in order; every one it has when `None`.
    ranges: Option<Ranges>,
    /// What it's picked for, and a variable font's axes.
    reach: tuned::FaceReach,
}

/// Inclusive ranges of characters, in order.
pub(crate) type Ranges = Arc<[(u32, u32)]>;

/// Whether `ranges` (every character when `None`) has `c`.
pub(crate) fn in_ranges(ranges: &Option<Ranges>, c: char) -> bool {
    ranges.as_ref().is_none_or(|r| {
        let c = c as u32;
        let i = r.partition_point(|&(_, hi)| hi < c);
        r.get(i).is_some_and(|&(lo, _)| lo <= c)
    })
}

/// The font chosen for a run of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontChoice {
    pub font: FontId,
    /// No italic face matched, so glyphs are slanted when drawn.
    pub synthetic_italic: bool,
}

/// A run of text in one font and size.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// Byte range in the paragraph's text.
    pub range: Range<usize>,
    pub font: FontId,
    /// Pixels per em.
    pub size: f32,
    /// Absolute line height for this run; None uses the paragraph default or the font metrics.
    pub line_height: Option<f32>,
    /// The caller's style index, carried to the run's glyphs.
    pub style: u32,
    /// Pixels added after each character (a cluster: a ligature or a letter with its marks takes it once), but for
    /// those of scripts whose letters join, such as Arabic: they stay joined.
    pub letter_spacing: f32,
    /// The language it's in, for the shapes a font has for it.
    pub language: Language,
    /// A box laid out in the line as one glyph, if the run is one: its text is one U+FFFC, and it's laid out as a
    /// glyph of id [`INLINE_BOX`] (CSS `inline-block`). Boxed: few runs are one, and the rest stay small.
    pub inline_box: Option<Box<InlineBox>>,
    /// Where the run sits up and down in its line (CSS `vertical-align`).
    pub vertical_align: VerticalAlign,
    /// Pixels before its first character and after its last, in logical order: the margins, borders and padding
    /// of the inline elements it starts and ends (CSS's inline-start and inline-end edges). Lines break as if they
    /// were glyphs.
    pub edges: [f32; 2],
    /// Whether the spaces a line ends with hang past it, always or only where they don't fit, count toward its width, or
    /// wrap one by one.
    pub spaces: SpaceHandling,
    /// OpenType features it enables, disables or selects beyond the font's defaults.
    pub features: FontFeatures,
    /// How its words and tabs are spaced, and what a line broken at one of its soft hyphens ends with.
    pub spacing: RunSpacing,
}

/// Physical alignment; the layout caller resolves CSS start/end using the containing block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Right,
    Center,
    /// Each line spread out to fill its width at its justification opportunities (see [`distribute`]), as a
    /// ruby's base or annotation is under `ruby-align: space-between`; a line with none is centered.
    SpaceBetween,
    /// As [`TextAlign::SpaceBetween`], with half a share of the space before the line's first character and after
    /// its last (`ruby-align: space-around`).
    SpaceAround,
    /// Lines justified, or the last aligned apart from the rest (CSS `text-align: justify` and
    /// `text-align-last`).
    Justify(Justify),
}

impl TextAlign {
    /// Whether it spreads a line's characters apart, which moves each glyph by its own amount: such a paragraph is
    /// never left for its lines to be moved by [`Line::shift`], but comes aligned.
    pub fn distributes(self) -> bool {
        matches!(
            self,
            TextAlign::SpaceBetween | TextAlign::SpaceAround | TextAlign::Justify(_)
        )
    }
}

/// How a paragraph is set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParagraphParams {
    /// Paragraph base direction: explicit for CSS; None infers it from each paragraph (plaintext).
    pub base_rtl: Option<bool>,
    /// Width to wrap and align in; `None` for the widest line's.
    pub width: Option<f32>,
    pub wrap: bool,
    /// Where a word too wide for its line may break when wrapping (CSS `overflow-wrap` and `word-break`).
    pub break_words: BreakWords,
    pub align: TextAlign,
    /// Default run line height and the containing block's minimum baseline extents.
    pub metrics: LineMetrics,
    /// The most lines to keep (CSS `line-clamp`, at least 1): those after are dropped, and the paragraph is
    /// [`Paragraph::clamped`]. `None` keeps them all.
    pub max_lines: Option<u16>,
    /// How its lines are scaled to fit [`ParagraphParams::width`] once broken (CSS `text-fit`); `None`, or with
    /// no width, as they are.
    pub fit: Option<TextFit>,
    /// How its wrapped lines are balanced (CSS `text-wrap-style`).
    pub wrap_style: WrapStyle,
}

/// How a paragraph's lines are scaled to fit their width once broken (CSS `text-fit`): glyphs grow or shrink
/// about each line's start until it fills the room, inline boxes kept as they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFit {
    /// Whether lines grow to fill their room (`grow`), or only shrink to fit it (`shrink`).
    pub grow: bool,
    pub lines: FitLines,
    /// The most a line grows, or the least it shrinks to, as a factor; `None` for no limit.
    pub limit: Option<f32>,
    /// Whether a line's height scales with its text (a line height from the font size), rather than keeping
    /// its height with the text centered as it was.
    pub scale_height: bool,
    /// For [`FitLines::Box`], the height of the box its text fits in; `None` for any height.
    pub height: Option<f32>,
}

/// Which lines [`TextFit`] scales, and by how much.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitLines {
    /// Every line by one factor: the smallest any line takes.
    #[default]
    Consistent,
    /// Each line by its own, except the last and those ending in a forced break.
    PerLine,
    /// Each line by its own, the last and those ending in a forced break too.
    PerLineAll,
    /// The whole text by one factor, wrapped again at each size: the largest at which every line fits the width
    /// and the lines fit [`TextFit::height`] (Ruin's own, not CSS's). Inline boxes keep their size.
    Box,
}

impl TextFit {
    /// Bits that tell two fits apart, for a cache key: the fit's, and its box height's.
    pub(crate) fn key(fit: Option<TextFit>) -> (u64, u32) {
        fit.map_or((0, 0), |f| {
            let bits = 1
                | u64::from(f.grow) << 1
                | (f.lines as u64) << 2
                | u64::from(f.scale_height) << 4
                | u64::from(f.limit.map_or(0, f32::to_bits)) << 32;
            (bits, f.height.map_or(u32::MAX, f32::to_bits))
        })
    }
}

/// Default text line height and an independent containing-block strut.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LineMetrics {
    /// Default absolute height in pixels for runs without an override. None uses each font's natural height.
    pub height: Option<f32>,
    /// Minimum extents above and below the shared baseline, independent of the first run's font.
    pub strut: Option<LineStrut>,
    /// How the first line's top and the last line's bottom are trimmed (CSS `text-box-trim`).
    pub trim: LineTrim,
}

impl From<Option<f32>> for LineMetrics {
    fn from(height: Option<f32>) -> Self {
        Self {
            height,
            ..Self::default()
        }
    }
}

impl LineMetrics {
    fn bits(self) -> MetricBits {
        let [kinds, start, end] = self.trim.bits();
        [
            line_bits(self.height),
            line_bits(self.strut.map(|s| s.above)),
            line_bits(self.strut.map(|s| s.below)),
            kinds,
            start,
            end,
        ]
    }
}

/// [`LineMetrics`] as a cache key has them.
type MetricBits = [u32; 6];

/// A laid out glyph: its origin on the baseline, in pixels from the paragraph's top-left, y down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub font: FontId,
    pub glyph: u32,
    pub x: f32,
    pub y: f32,
    /// Advance and size, in pixels.
    pub advance: f32,
    pub size: f32,
    pub style: u32,
    /// Byte offset of its cluster in the text.
    pub cluster: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub range: Range<usize>,
    pub glyphs: Range<usize>,
    pub x: f32,
    pub width: f32,
    pub top: f32,
    pub baseline: f32,
    pub height: f32,
    /// How far in from the paragraph's left and right edges the room the line is set in starts: 0 unless floats
    /// beside it narrow it (see [`TextEngine::layout_around`]).
    pub inset: [f32; 2],
    /// Whether its paragraph runs right to left: a line too long for its room starts at the right then.
    pub rtl: bool,
}

impl Line {
    /// How far aligning the line in `width` moves its glyphs: what [`TextEngine::layout_unaligned`] leaves to
    /// add to their x. A line too long for its room starts at its start edge, the left or (in right-to-left text)
    /// the right, and reaches past its end, whatever the alignment (CSS Text 3, `text-align`).
    pub fn shift(&self, width: f32, align: TextAlign) -> f32 {
        // The same sums the line breaker makes, so the glyphs land on the same pixels.
        let [left, right] = self.inset;
        let x = match align {
            TextAlign::Left if !self.rtl => return 0.0,
            TextAlign::Left => left,
            TextAlign::Right => width - right - self.width,
            // Spread lines are aligned as they're laid out (see `TextAlign::distributes`): centered here, which is
            // where one without justification opportunities goes.
            TextAlign::Center | TextAlign::SpaceBetween | TextAlign::SpaceAround => {
                left + 0.5 * (width - left - right - self.width)
            }
            TextAlign::Justify(j) => return self.shift(width, j.lines.whole(j.start)),
        };
        let x = self.start_if_too_long(x, width);
        if align == TextAlign::Left && x == left {
            return 0.0;
        }
        x - self.x
    }

    /// Where a line aligned to start at `x` in `width` starts: there, unless it's too long for its room, when it
    /// starts at the room's start edge instead.
    pub(crate) fn start_if_too_long(&self, x: f32, width: f32) -> f32 {
        let [left, right] = self.inset;
        if self.rtl {
            x.min(width - right - self.width)
        } else {
            x.max(left)
        }
    }
}

mod distribute;
mod spacing;
pub use distribute::{Justify, JustifyBy, LineAlign, align_paragraph, distribute};
pub use spacing::{Breaking, RunSpacing, TabSize, WrapStyle};

/// Laid out text, its lines aligned in the width it was laid out in (or the widest line's).
#[derive(Clone, Debug, Default)]
pub struct Paragraph {
    pub glyphs: Vec<Glyph>,
    /// Mostly one line: held in place then.
    pub lines: Few<Line>,
    /// The lines' height.
    pub height: f32,
    /// The widest line's ink advance, trailing spaces excluded: what the text needs.
    pub content_width: f32,
    /// Which laying out made it: a new one each time it's laid out (0 for none), and a copy's is its original's.
    /// Two paragraphs with the same id are the same, so what's drawn from one can be drawn again for the other.
    pub id: u64,
    /// Whether every glyph is known to be in the first's font, size and style (it was laid out as one run of
    /// ASCII): false says nothing either way.
    pub one_style: bool,
    /// Whether lines were dropped from its end to keep [`ParagraphParams::max_lines`]: the last kept line is
    /// where a clamp's ellipsis goes.
    pub clamped: bool,
}

impl Paragraph {
    /// It with its lines' order down it reversed, the first at the bottom, each line as it was: vertical-lr text
    /// turned as vertical-rl text is has its first line at the left. A paragraph of its own (another id).
    pub fn flip_lines(&self) -> Paragraph {
        let mut p = self.clone();
        p.id = paragraph_id();
        for line in p.lines.iter_mut() {
            let top = self.height - line.top - line.height;
            let by = top - line.top;
            line.top = top;
            line.baseline += by;
            for g in &mut p.glyphs[line.glyphs.clone()] {
                g.y += by;
            }
        }
        p
    }

    /// It with each line and its glyphs moved by what `by` says of it, `(x, y)`, and `height` tall: a paragraph
    /// of its own (another id). Multi-column layout moves the lines of a paragraph broken across columns into
    /// them.
    pub fn move_lines(&self, height: f32, mut by: impl FnMut(&Line) -> (f32, f32)) -> Paragraph {
        let mut p = self.clone();
        p.id = paragraph_id();
        p.height = height;
        for line in p.lines.iter_mut() {
            let (x, y) = by(line);
            line.x += x;
            line.top += y;
            line.baseline += y;
            for g in &mut p.glyphs[line.glyphs.clone()] {
                g.x += x;
                g.y += y;
            }
        }
        p
    }
}

/// Paragraphs are equal when they lay out the same, whichever laying out made them.
impl PartialEq for Paragraph {
    fn eq(&self, other: &Paragraph) -> bool {
        self.glyphs == other.glyphs
            && self.lines == other.lines
            && self.height == other.height
            && self.content_width == other.content_width
            && self.clamped == other.clamped
    }
}

/// A [`Paragraph::id`] not given before.
///
/// Each thread takes a block of ids at a time, and gives them out without an atomic operation, which every
/// changed text would otherwise pay for.
#[inline]
fn paragraph_id() -> u64 {
    use std::cell::Cell;
    use std::sync::atomic::Ordering;

    use crate::atomic::AtomicU64;
    const BLOCK: u64 = 1 << 16;
    static NEXT_BLOCK: AtomicU64 = AtomicU64::new(1);
    thread_local! {
        // The next id to give, and the end of the block it's in.
        static IDS: Cell<(u64, u64)> = const { Cell::new((0, 0)) };
    }
    IDS.with(|ids| {
        let (mut next, mut end) = ids.get();
        if next == end {
            next = NEXT_BLOCK.fetch_add(BLOCK, Ordering::Relaxed);
            end = next + BLOCK;
        }
        ids.set((next + 1, end));
        next
    })
}

/// A glyph outline segment in em units, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OutlineSegment {
    Line([[f32; 2]; 2]),
    Quad([[f32; 2]; 3]),
    Cubic([[f32; 2]; 4]),
}

/// A glyph's closed contours.
pub type Outline = Arc<[Vec<OutlineSegment>]>;

/// `language` as the shaper has it.
fn spoken(language: Language) -> Option<glyphux_gpu::shaping::harfrust::Language> {
    glyphux_gpu::shaping::harfrust::Language::new(language.as_str())
}

/// Lays out a single run of printable ASCII on one line straight into `out`, when `run`'s font has every
/// character: false otherwise, with `out` holding nothing to use.
fn ascii_line(
    fonts: &[ShapingFont],
    shaper: &mut Shaper,
    text: &str,
    run: &TextRun,
    metrics: LineMetrics,
    out: &mut Paragraph,
) -> bool {
    if !run.features.is_empty() || run.spacing.word != 0.0 || run.spacing.tab.is_some() {
        return false;
    }
    // The standalone Glyphux shortcut hangs trailing spaces. Other policies use paragraph layout.
    if run.spaces != SpaceHandling::Hang && text.ends_with(' ') {
        return false;
    }
    // The built-in font is made the first time the general way lays out with it.
    let Some(font) = fonts.get(run.font.0 as usize) else {
        return false;
    };
    let fm = font.metrics();
    let height = run
        .line_height
        .or(metrics.height)
        .unwrap_or(fm.line_height as f32 * run.size);
    let own = LineStrut::new(fm.ascender as f32 * run.size, -fm.descender as f32 * run.size, height);
    let strut = metrics.strut.unwrap_or(own);
    let metrics = LineStrut {
        above: own.above.max(strut.above),
        below: own.below.max(strut.below),
    };
    out.glyphs.clear();
    let (id, size, style) = (run.font, run.size, run.style);
    // Shaped straight into the glyphs, one a character, made room for at once (and none left on failure).
    shaper.language = spoken(run.language);
    let laid = paragraph::ascii_line_into_with_metrics(
        shaper,
        text,
        font,
        size,
        run.letter_spacing,
        metrics,
        &mut out.glyphs,
        |glyph, x, y, advance, cluster| Glyph {
            font: id,
            glyph,
            x,
            y,
            advance,
            size,
            style,
            cluster,
        },
    );
    shaper.language = None;
    let Some(line) = laid else { return false };
    out.id = paragraph_id();
    out.one_style = true;
    out.lines.clear();
    out.lines.push(Line {
        range: 0..text.len(),
        glyphs: 0..out.glyphs.len(),
        x: 0.0,
        width: line.width,
        top: 0.0,
        baseline: line.baseline,
        height: line.height,
        inset: [0.0; 2],
        rtl: false,
    });
    out.content_width = line.width;
    out.height = line.height;
    true
}

/// Lays out `run`, all of its text, on one line into `out` when it's an inline box, as
/// [`TextEngine::layout_uncached_into`] would with no width: the line is as tall as the box and the strut are around
/// their baseline. False, with `out` as it was, when it isn't one, or there's no strut.
fn box_line(run: &TextRun, metrics: LineMetrics, out: &mut Paragraph) -> bool {
    let (Some(b), Some(strut)) = (run.inline_box.as_deref(), metrics.strut) else {
        return false;
    };
    let tall = b.ascent + b.descent;
    // The line's baseline and height, and how far the box's baseline is below the line's top.
    let (above, height, at) = match run.vertical_align {
        VerticalAlign::Raise(r) => {
            let above = strut.above.max(b.ascent + r);
            (above, above + strut.below.max(b.descent - r), above - r)
        }
        VerticalAlign::Top => {
            let above = strut.above;
            (above, (above + strut.below).max(tall), above + (b.ascent - above))
        }
        VerticalAlign::Bottom => {
            let own = strut.above + strut.below;
            let height = own.max(tall);
            // A taller box makes the line taller up from its bottom.
            let above = if tall > own {
                strut.above + (tall - own)
            } else {
                strut.above
            };
            // As the general way adds them up.
            (above, height, above + (height - b.descent - above))
        }
    };
    let [before, after] = run.edges;
    let width = (before + b.width + after).max(0.0);
    out.id = paragraph_id();
    out.one_style = false;
    out.glyphs.clear();
    out.glyphs.push(Glyph {
        font: run.font,
        glyph: INLINE_BOX,
        x: before,
        y: at,
        advance: b.width,
        size: run.size,
        style: run.style,
        cluster: 0,
    });
    out.lines.clear();
    out.lines.push(Line {
        range: run.range.clone(),
        glyphs: 0..1,
        x: 0.0,
        width,
        top: 0.0,
        baseline: above,
        height,
        inset: [0.0; 2],
        rtl: false,
    });
    out.content_width = width;
    out.height = height;
    true
}

/// What text in `font` at `size` takes up on its lines, whichever fonts draw it: CSS's inline box, the line height
/// (`None` for the font's own) set around its primary font.
fn line_box(font: &ShapingFont, size: f32, line_height: Option<f32>) -> LineStrut {
    let m = font.metrics();
    let height = line_height.unwrap_or(m.line_height as f32 * size);
    LineStrut::new(m.ascender as f32 * size, -m.descender as f32 * size, height)
}

/// Sets `out` to what `laid` laid out, each glyph's font by `pick(list, place in it)`. Returns whether a line
/// runs right to left.
fn fill_paragraph(laid: &Paragraphs, pick: impl Fn(usize, usize) -> FontId, out: &mut Paragraph) -> bool {
    out.id = paragraph_id();
    out.one_style = false;
    out.glyphs.clear();
    out.glyphs.extend(laid.glyphs.iter().map(|g| Glyph {
        font: pick(g.fonts, g.font),
        glyph: g.glyph,
        x: g.x,
        y: g.y,
        advance: g.advance,
        size: g.size,
        style: g.style,
        cluster: g.cluster as u32,
    }));
    out.lines.clear();
    out.lines.extend(laid.lines.iter().map(|l| Line {
        range: l.range.clone(),
        glyphs: l.glyphs.clone(),
        x: l.x,
        width: l.width,
        top: l.top,
        baseline: l.baseline,
        height: l.height,
        inset: l.inset,
        rtl: l.rtl,
    }));
    out.content_width = out.lines.iter().map(|l| l.width).fold(0.0, f32::max);
    out.height = laid.height;
    laid.lines.iter().any(|l| l.rtl)
}

/// Drops the lines of `p` after its first `max` (at least 1), with their glyphs, so it's as tall as those it
/// keeps, and marks it [`Paragraph::clamped`] if any went. Its content width stays all its lines': as in
/// browsers, the lines a clamp hides still size the box.
fn clamp_lines(p: &mut Paragraph, max: Option<u16>) {
    p.clamped = false;
    let Some(max) = max.map(|m| usize::from(m.max(1))) else {
        return;
    };
    if p.lines.len() <= max {
        return;
    }
    let mut lines: Vec<Line> = p.lines.iter().take(max).cloned().collect();
    let last = lines.last().expect("at least one line").clone();
    let end = lines.iter().map(|l| l.glyphs.end).max().unwrap_or(0);
    p.glyphs.truncate(end);
    p.lines.clear();
    p.lines.extend(lines.drain(..));
    p.height = last.top + last.height;
    p.clamped = true;
}

/// Scales the lines of `p`, broken in `width`, as `fit` asks (see [`TextFit`]); `text` is what it was laid out
/// from, for the lines that end in a forced break. Returns the factors its first and last lines took.
fn fit_lines(p: &mut Paragraph, text: &str, width: f32, fit: TextFit) -> [f32; 2] {
    let n = p.lines.len();
    let forced = |l: &Line| {
        let ends = |s: &str| s.ends_with(['\n', '\r', '\u{2028}', '\u{2029}']);
        let starts = |s: &str| s.starts_with(['\n', '\r', '\u{2028}', '\u{2029}']);
        text.get(l.range.clone()).is_some_and(ends) || text.get(l.range.end..).is_some_and(starts)
    };
    let factor = |(i, l): (usize, &Line)| -> f32 {
        if fit.lines == FitLines::PerLine && (i + 1 == n || forced(l)) {
            return 1.0;
        }
        let boxes: f32 = p.glyphs[l.glyphs.clone()]
            .iter()
            .filter(|g| g.glyph == INLINE_BOX)
            .map(|g| g.advance)
            .sum();
        let scalable = l.width - boxes;
        if scalable <= 0.0 {
            return 1.0;
        }
        let s = ((width - l.inset[0] - l.inset[1] - boxes) / scalable).max(1e-3);
        match (fit.grow, fit.limit) {
            (true, limit) => s.max(1.0).min(limit.unwrap_or(f32::INFINITY)),
            (false, limit) => s.min(1.0).max(limit.unwrap_or(0.0)),
        }
    };
    let mut scales: Vec<f32> = p.lines.iter().enumerate().map(factor).collect();
    if fit.lines == FitLines::Consistent {
        let least = scales.iter().copied().fold(f32::INFINITY, f32::min);
        scales.fill(least);
    }
    let (Some(first), Some(&from), Some(&to)) = (p.lines.first(), scales.first(), scales.last()) else {
        return [1.0; 2];
    };
    if scales.iter().all(|&s| s == 1.0) {
        return [1.0; 2];
    }
    p.one_style = false;
    let (mut top, bottom) = (first.top, p.lines.last().map_or(0.0, |l| l.top + l.height));
    for (line, &s) in p.lines.iter_mut().zip(&scales) {
        let height = line.height * if fit.scale_height { s } else { 1.0 };
        let center = line.top + 0.5 * line.height;
        let baseline = top + 0.5 * height + (line.baseline - center) * s;
        let mut boxes = 0.0;
        for g in &mut p.glyphs[line.glyphs.clone()] {
            let x = g.x - line.x - boxes;
            if g.glyph == INLINE_BOX {
                g.x = line.x + x * s + boxes;
                g.y = baseline + (g.y - line.baseline);
                boxes += g.advance;
            } else {
                g.x = line.x + x * s + boxes;
                g.y = baseline + (g.y - line.baseline) * s;
                g.size *= s;
                g.advance *= s;
            }
        }
        line.width = (line.width - boxes) * s + boxes;
        (line.top, line.height, line.baseline) = (top, height, baseline);
        top += height;
    }
    p.height += top - bottom;
    p.content_width = p.lines.iter().map(|l| l.width).fold(0.0, f32::max);
    [from, to]
}

/// A shaper of its own for a thread laying out text alongside others, on fonts they share (see
/// [`TextEngine::workers`]).
pub struct TextWorker {
    shaper: Shaper,
    laid: Paragraphs,
}

/// An engine's fonts, shared by threads laying out text at once, each with a [`TextWorker`] (see
/// [`TextEngine::workers`]).
#[derive(Clone, Copy)]
pub struct SharedFonts<'a> {
    fonts: &'a [ShapingFont],
    /// The built-in font: every run's fallback.
    fallback: FontId,
    /// Whether characters no font of a run has are looked for in fallback fonts (the host's or the platform's),
    /// which the engine does.
    falls_back: bool,
    /// Each font's [`TextEngine`] `own_way`.
    own_way: &'a [bool],
    /// The fonts more comes after than the built-in: the engine finds what they lack.
    chain_of: &'a FastMap<FontId, usize>,
}

impl SharedFonts<'_> {
    /// [`TextEngine::unwrapped_into`] on `worker`, for a single run covering `text`. False, with `out` holding
    /// nothing to use, for text the engine lays out itself: with characters neither the run's font nor the
    /// built-in has, when it looks for them in fallback fonts, with emoji, or with right-to-left lines.
    pub fn unwrapped_into(
        &self,
        worker: &mut TextWorker,
        text: &str,
        run: &TextRun,
        metrics: impl Into<LineMetrics>,
        base_rtl: Option<bool>,
        out: &mut Paragraph,
    ) -> bool {
        let metrics = metrics.into();
        // Lines trimmed to their ink are the engine's to lay out, which reads glyphs' outlines.
        if run.range != (0..text.len())
            || run.vertical_align != VerticalAlign::default()
            || run.edges != [0.0; 2]
            || run.spacing.word != 0.0
            || run.spacing.tab.is_some()
            || self.own_way.get(run.font.0 as usize).copied().unwrap_or(true)
            || metrics.trim.inks()
        {
            return false;
        }
        let trim = |out: &mut Paragraph| trim::trim_lines(out, metrics.trim, |_, _| None);
        if base_rtl != Some(true) && ascii_line(self.fonts, &mut worker.shaper, text, run, metrics, out) {
            trim(out);
            return true;
        }
        if emoji::emoji(text).next().is_some() {
            return false;
        }
        // The general way, as the engine's, which also measures the pairs of characters the shortcut lacked.
        let (Some(font), Some(builtin)) = (
            self.fonts.get(run.font.0 as usize),
            self.fonts.get(self.fallback.0 as usize),
        ) else {
            return false;
        };
        let line_height = run.line_height.or(metrics.height);
        let spans = [Span {
            range: run.range.clone(),
            fonts: 0,
            size: run.size,
            style: run.style,
            language: spoken(run.language),
            letter_spacing: run.letter_spacing,
            inline_box: None,
            vertical_align: run.vertical_align,
            edges: run.edges,
            spaces: run.spaces,
            nowrap: false,
            breaking: LineBreaking::default(),
            line_height,
            line_box: Some(line_box(font, run.size, line_height)),
        }];
        let pair = [font, builtin];
        let list = &pair[..if run.font == self.fallback { 1 } else { 2 }];
        let style = ParagraphStyle {
            width: None,
            wrap: false,
            break_words: BreakWords::Overflowing,
            align: Align::Start,
            line_spacing: 1.0,
            strut: metrics.strut,
            base_rtl,
        };
        let has = |f: &ShapingFont, c| f.has_glyph(c);
        run.features.append_to(&mut worker.shaper, run.range.clone());
        paragraph::layout_into(&mut worker.shaper, text, &spans, &[list], &style, has, &mut worker.laid);
        worker.shaper.features.clear();
        if self.falls_back && worker.laid.glyphs.iter().any(|g| g.glyph == 0) {
            return false;
        }
        if self.chain_of.contains_key(&run.font) && worker.laid.glyphs.iter().any(|g| g.glyph == 0 || g.font != 0) {
            return false;
        }
        let (font, fallback) = (run.font, self.fallback);
        let laid = !fill_paragraph(&worker.laid, |_, i| if i == 0 { font } else { fallback }, out);
        trim(out);
        laid
    }
}

/// Fonts, a shaper and caches.
pub struct TextEngine {
    faces: Vec<Face>,
    fonts: Vec<ShapingFont>,
    instances: FastMap<(usize, u16), FontId>,
    /// The instances that are more than a face at a weight.
    tuned: FastMap<(usize, tuned::Tuned), FontId>,
    /// What the instances bigger or smaller than their files have them are drawn as (see [`TextEngine::drawn`]).
    drawn: FastMap<FontId, (FontId, f32)>,
    /// Each font instance's face and weight, in `fonts`' order.
    instance_of: Vec<(usize, u16)>,
    /// Each font instance's face's characters (CSS `unicode-range`), in `fonts`' order.
    ranges: Vec<Option<Ranges>>,
    /// The other faces of a font's family with the same weight and style, each for its own characters (CSS
    /// `unicode-range`), newest first, then those of what comes after it in the text's list (see [`chain`]): looked
    /// in after it, before the built-in.
    segments: FastMap<FontId, Arc<[FontId]>>,
    /// The fonts with more after them than the built-in, and which of `chains` each has.
    chains: Vec<chain::Chain>,
    chain_of: FastMap<FontId, usize>,
    /// Whether a font, in `fonts`' order, is laid out only the general way: it draws only some characters, or
    /// shares its family's characters with others.
    own_way: Vec<bool>,
    shaper: Shaper,
    /// Shapers for laying out on other threads at once (see [`TextEngine::workers`]).
    workers: Vec<TextWorker>,
    /// The first of the faces of a character grid ([`TextEngine::add_cells`]), once they're added.
    cells: Option<usize>,
    /// Every font instance's outline source, in `fonts`' order, and the outlines loaded.
    glyphs: Glyphs,
    builtin: usize,
    /// Shaped paragraphs, by a hash of their text, runs and line height: where each is in `entries`. (The map
    /// keeps room for more than it holds, so it holds only an index.)
    shaped: FastMap<u64, u32>,
    entries: Vec<Shaped>,
    /// What each of `entries` is: free, or laid out since the last [`TextEngine::trim`] or not. Apart from the
    /// entries, so a trim reads one byte for each.
    marks: Vec<Mark>,
    /// The places in `entries` no paragraph has, to fill again.
    free_entries: Vec<u32>,
    /// Entries [`TextEngine::trim`] dropped, oldest first, kept to fill again: their buffers, and their
    /// paragraphs once nothing else holds them (by the next pass, when the last layout is gone).
    spare: VecDeque<Shaped>,
    /// Laying out's working memory: the distinct fonts of the runs, their spans, and the layout.
    ids: Vec<FontId>,
    spans: Vec<Span>,
    laid: Paragraphs,
    /// Paragraphs let go of, to lay out into again once nothing else holds them (see
    /// [`TextEngine::spare_paragraph`]).
    paragraphs: Vec<Arc<Paragraph>>,
    /// The last few lines of one inline box and nothing else, each with what it was laid out from, the newest last:
    /// alike buttons, each alone on its line, share one (see [`TextEngine::unwrapped_fresh`]).
    boxed: Vec<Boxed>,
    /// A paragraph to lay out into when only its size is kept, and text to set it from.
    scratch: Paragraph,
    /// What [`TextEngine::layout_around`] sets lines beside while it lays out.
    bands: Vec<Band>,
    /// Recent [`TextEngine::choose`] calls and what they chose, the newest last: elements styled alike ask with
    /// the same family list.
    chosen: Vec<Chosen>,
    /// Whether families are looked for among the installed fonts, and which have been, by lowercase name, with
    /// whether any face was found.
    system_fonts: bool,
    looked_up: FastMap<String, bool>,
    /// Fonts the host added for characters no font of a run nor the built-in has, in the order added (see
    /// [`TextEngine::add_fallback_face`]), at weight 400: looked in before the platform's, at the weight of the
    /// text they stand in for.
    added_fallbacks: Vec<FontId>,
    /// The fonts emoji are drawn in, in order, once some text has had one.
    emoji_fonts: Option<Vec<FontId>>,
    /// The platform's fallback fonts loaded so far, in its order, and how many of its families were tried.
    fallback_fonts: Vec<FontId>,
    fallbacks_tried: usize,
    /// The installed fonts looked in: the machine's unless a test gives others.
    installed: Option<&'static system::Fonts>,
    /// Each font's edges for trimming lines, and each glyph's ink from its baseline (NaNs for none), as they're
    /// asked for (see [`TextEngine::font_edges`] and [`TextEngine::glyph_ink`]).
    edges: FastMap<FontId, FontEdges>,
    inks: FastMap<(FontId, u32), [f32; 2]>,
    /// Where glyphs' ink crosses bands across them, by glyph and band (see [`TextEngine::ink_crossings`]).
    ink: FastMap<(FontId, u32, i32, i32), Crossings>,
    /// What each font says of setting math, as it's asked for (see [`TextEngine::font_math`]).
    #[cfg(feature = "math")]
    maths: FastMap<FontId, Arc<math::FontMath>>,
}

/// A [`TextEngine::choose`] call and what it chose.
struct Chosen {
    families: Box<[Arc<str>]>,
    wanted: tuned::Wanted,
    details: Option<Arc<FontDetails>>,
    /// The text's size, when the font is drawn for it.
    size: Option<f32>,
    choice: FontChoice,
}

/// How many [`TextEngine::choose`] calls are remembered.
const CHOSEN_KEPT: usize = 8;

/// The installed families a generic family stands for on this platform, in order, as browsers choose them; `None`
/// for any other name.
fn platform_families(family: &str) -> Option<&'static [&'static str]> {
    let (windows, mac) = (cfg!(windows), cfg!(target_os = "macos"));
    let (android, ios) = (cfg!(target_os = "android"), cfg!(target_os = "ios"));
    let harmony = cfg!(target_env = "ohos");
    Some(match family {
        "sans-serif" | "ui-sans-serif" if windows => &["arial"],
        "sans-serif" | "ui-sans-serif" if mac => &["helvetica", "arial"],
        "sans-serif" | "ui-sans-serif" | "system-ui" if android => &["roboto"],
        "sans-serif" | "ui-sans-serif" | "system-ui" if harmony => &["harmonyos sans", "noto sans"],
        // San Francisco, New York and San Francisco Mono, whose names start with a dot as apps aren't meant to pick
        // them by name.
        "ui-sans-serif" | "system-ui" | "-apple-system" | "blinkmacsystemfont" if ios => &[".sf ui", "helvetica neue"],
        "ui-serif" if ios => &[".new york", "times new roman"],
        "ui-monospace" if ios => &[".sf ui mono", "menlo"],
        "sans-serif" if ios => &["helvetica", "helvetica neue"],
        "serif" if ios => &["times new roman"],
        "monospace" if ios => &["menlo", "courier new"],
        "sans-serif" | "ui-sans-serif" => &["dejavu sans", "liberation sans", "noto sans", "freesans"],
        "serif" | "ui-serif" if windows => &["times new roman"],
        "serif" | "ui-serif" if mac => &["times", "times new roman"],
        "serif" | "ui-serif" if android => &["noto serif"],
        "serif" | "ui-serif" => &["dejavu serif", "liberation serif", "noto serif", "freeserif"],
        "monospace" | "ui-monospace" if windows => &["consolas", "courier new"],
        "monospace" | "ui-monospace" if mac => &["sf mono", "menlo", "courier"],
        "monospace" | "ui-monospace" if android => &["droid sans mono", "roboto mono"],
        "monospace" | "ui-monospace" => &["dejavu sans mono", "liberation mono", "noto sans mono", "freemono"],
        "system-ui" if windows => &["segoe ui"],
        "system-ui" | "-apple-system" | "blinkmacsystemfont" if mac => &["sf pro", "sf pro text", "helvetica neue"],
        "system-ui" => &["cantarell", "ubuntu", "noto sans", "dejavu sans"],
        _ => return None,
    })
}

/// The installed families characters are looked for in when no chosen font has them, in order.
fn fallback_families() -> &'static [&'static str] {
    if cfg!(windows) {
        &[
            "segoe ui",
            "segoe ui symbol",
            "segoe ui emoji",
            "segoe ui historic",
            "microsoft yahei",
            "microsoft jhenghei",
            "yu gothic",
            "malgun gothic",
            "nirmala ui",
            "ebrima",
            "gadugi",
            "leelawadee ui",
            "myanmar text",
            "javanese text",
            "mongolian baiti",
            "microsoft himalaya",
            "sylfaen",
            "cambria math",
            "arial unicode ms",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "helvetica neue",
            "apple symbols",
            "pingfang sc",
            "hiragino sans",
            "apple sd gothic neo",
            "kohinoor devanagari",
            "thonburi",
            "geeza pro",
            "kohinoor bangla",
            "tamil sangam mn",
            "kohinoor telugu",
            "kohinoor gujarati",
            "gurmukhi mn",
            "kannada sangam mn",
            "malayalam sangam mn",
            "oriya sangam mn",
            "sinhala sangam mn",
            "lao sangam mn",
            "khmer sangam mn",
            "myanmar sangam mn",
            "mshtakan",
            "kefa",
            "arial unicode ms",
            "apple color emoji",
        ]
    } else if cfg!(target_os = "ios") {
        // Chinese has only what Japanese shares with it: PingFang's outlines are in a table of Apple's own.
        &[
            ".sf ui",
            "apple symbols",
            "hiragino kaku gothic pron",
            "apple sd gothic neo",
            ".sf arabic",
            ".sf hebrew",
            "kohinoor devanagari",
            "thonburi",
            "kohinoor bangla",
            "kohinoor gujarati",
            "kohinoor telugu",
            "tamil sangam mn",
            ".sf armenian",
            ".sf georgian",
            "kefa iii",
            "gurmukhi mn",
            "noto sans kannada",
            "malayalam sangam mn",
            "noto sans oriya",
            "sinhala sangam mn",
        ]
    } else if cfg!(target_os = "android") {
        &[
            "roboto",
            "noto sans symbols",
            "noto color emoji",
            "noto sans cjk jp",
            "noto naskh arabic",
            "noto sans hebrew",
            "noto sans devanagari",
            "noto sans thai",
            "noto sans bengali",
            "noto sans tamil",
            "noto sans armenian",
            "noto sans georgian",
            "noto sans ethiopic",
            "noto sans telugu",
            "noto sans gujarati",
            "noto sans gurmukhi",
            "noto sans kannada",
            "noto sans malayalam",
            "noto sans oriya",
            "noto sans sinhala",
            "noto sans lao",
            "noto sans khmer",
            "noto sans myanmar",
        ]
    } else if cfg!(target_env = "ohos") {
        &[
            "harmonyos sans",
            "noto sans",
            "noto sans symbols",
            "noto sans symbols2",
            "hmos color emoji",
            "harmonyos sans sc",
            "noto sans cjk jp",
            "harmonyos sans naskh arabic",
            "noto sans hebrew",
            "noto sans devanagari",
            "noto sans thai",
            "noto sans bengali",
            "noto sans tamil",
            "noto sans armenian",
            "noto sans georgian",
            "noto sans ethiopic",
        ]
    } else {
        &[
            "dejavu sans",
            "noto sans",
            "noto sans cjk sc",
            "noto sans symbols",
            "noto sans symbols2",
            "noto color emoji",
            "droid sans fallback",
            "wenquanyi micro hei",
            "noto sans arabic",
            "noto naskh arabic",
            "noto sans hebrew",
            "noto sans devanagari",
            "noto sans bengali",
            "noto sans tamil",
            "noto sans telugu",
            "noto sans gujarati",
            "noto sans gurmukhi",
            "noto sans kannada",
            "noto sans malayalam",
            "noto sans oriya",
            "noto sans sinhala",
            "noto sans thai",
            "noto sans lao",
            "noto sans khmer",
            "noto sans myanmar",
            "noto sans armenian",
            "noto sans georgian",
            "noto sans ethiopic",
            "lohit devanagari",
            "lohit bengali",
            "lohit tamil",
            "abyssinica sil",
            "freesans",
            "unifont",
        ]
    }
}

/// The installed families of Nastaliq, the sloping style of Arabic's letters that Urdu is read in, in order: looked in
/// before [`fallback_families`] for text in a language that's written in it. Windows has the last, when it's added.
const NASTALIQ_FAMILIES: &[&str] = &["noto nastaliq urdu", "jameel noori nastaleeq", "urdu typesetting"];

/// Whether `language`, a tag, is one whose Arabic letters are read in Nastaliq: Urdu, and its neighbors Kashmiri,
/// Punjabi and Saraiki as they're written with those letters.
fn in_nastaliq(language: &str) -> bool {
    matches!(language.split('-').next(), Some("ur" | "ks" | "pnb" | "skr"))
}

/// Whether `c` is a letter of the Arabic script.
fn arabic_letter(c: char) -> bool {
    matches!(c, '\u{620}'..='\u{64a}' | '\u{66e}'..='\u{6d3}' | '\u{6d5}' | '\u{6fa}'..='\u{6ff}' | '\u{750}'..='\u{77f}' | '\u{8a0}'..='\u{8c7}')
}

/// Characters that draw nothing, which no font is expected to have: joiners, direction marks, variation
/// selectors and the like.
fn invisible(c: char) -> bool {
    matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{e0000}'..='\u{e0fff}')
}

/// How many distinct fonts a paragraph's font lists are kept on the stack for.
const STACK_FONTS: usize = 8;

/// A paragraph shaped once, kept for laying it out again.
///
/// There's one for every paragraph laid out, so it's kept small (192 bytes): its line height and min-content width
/// are kept with sentinels rather than as `Option`s, and its wrapped layouts, which most paragraphs never have,
/// behind a pointer.
pub(crate) struct Shaped {
    text: SmallString,
    runs: Few<TextRun>,
    /// Default height and strut extents as [`LineMetrics::bits`] has them.
    metrics: MetricBits,
    base_rtl: Option<bool>,
    /// Laid out unwrapped and left-aligned. The reusable layout cache currently accepts only left-to-right
    /// paragraphs; right-to-left paragraphs use the general layout path.
    unwrapped: Option<Arc<Paragraph>>,
    /// Its min-content width once worked out, NaN before.
    min_content: f32,
    /// Left-aligned layouts at widths it wraps at (as bits), the most recent last.
    wrapped: Option<Box<Wrapped>>,
}

/// What a place in the paragraph cache holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mark {
    /// No paragraph.
    Free,
    /// A paragraph not laid out since the last [`TextEngine::trim`].
    Kept,
    /// A paragraph laid out since then.
    Used,
}

impl Default for Shaped {
    fn default() -> Shaped {
        Shaped {
            text: SmallString::new(),
            runs: Few::default(),
            metrics: [NO_LINE_HEIGHT, NO_LINE_HEIGHT, NO_LINE_HEIGHT, 0, 0, 0],
            base_rtl: None,
            unwrapped: None,
            min_content: f32::NAN,
            wrapped: None,
        }
    }
}

impl Shaped {
    fn is(&self, text: &str, runs: &[TextRun], metrics: MetricBits, base_rtl: Option<bool>) -> bool {
        self.base_rtl == base_rtl && self.metrics == metrics && self.text == *text && *self.runs == *runs
    }

    /// Its key in the cache, worked out again.
    fn key(&self) -> u64 {
        shaped_key(&self.text, &self.runs, self.metrics, self.base_rtl)
    }

    /// Its wrapped layouts.
    fn wrapped(&self) -> &[((u128, u32), Arc<Paragraph>)] {
        self.wrapped.as_deref().map_or(&[], Vec::as_slice)
    }

    /// Its wrapped layouts, to change.
    fn wrapped_mut(&mut self) -> &mut Wrapped {
        self.wrapped.get_or_insert_default()
    }
}

/// A paragraph's left-aligned layouts at widths it wraps at (as bits, with a fitted box's height), the most
/// recent last.
type Wrapped = Vec<((u128, u32), Arc<Paragraph>)>;

/// [`Shaped::metrics`] for no line height.
const NO_LINE_HEIGHT: u32 = u32::MAX;

/// A line that is one inline box: its run, its metrics, its base direction and the line laid out.
type Boxed = (TextRun, LineMetrics, Option<bool>, Arc<Paragraph>);

/// How many lines of one inline box [`TextEngine::unwrapped_fresh`] keeps to share: rows with a few kinds of button
/// ask for each kind in turn.
const BOXED: usize = 4;

/// A line height as a cache key has it: its bits, every NaN alike (so none is [`NO_LINE_HEIGHT`]), or
/// [`NO_LINE_HEIGHT`] for none.
fn line_bits(line_height: Option<f32>) -> u32 {
    match line_height {
        None => NO_LINE_HEIGHT,
        Some(h) if h.is_nan() => f32::NAN.to_bits(),
        Some(h) => h.to_bits(),
    }
}

const _: () = assert!(size_of::<usize>() != 8 || size_of::<Shaped>() == 192);

fn shaped_key(text: &str, runs: &[TextRun], metrics: MetricBits, base_rtl: Option<bool>) -> u64 {
    let mut h = FastHasher::default();
    text.hash(&mut h);
    metrics.hash(&mut h);
    base_rtl.hash(&mut h);
    for r in runs {
        r.range.hash(&mut h);
        r.font.hash(&mut h);
        r.size.to_bits().hash(&mut h);
        line_bits(r.line_height).hash(&mut h);
        r.style.hash(&mut h);
        r.letter_spacing.to_bits().hash(&mut h);
        r.language.hash(&mut h);
        if let Some(b) = &r.inline_box {
            [b.width, b.ascent, b.descent].map(f32::to_bits).hash(&mut h);
        }
        r.edges.map(f32::to_bits).hash(&mut h);
        r.spaces.hash(&mut h);
        r.features.hash(&mut h);
        r.spacing.hash_into(&mut h);
        match r.vertical_align {
            VerticalAlign::Raise(by) => by.to_bits().hash(&mut h),
            VerticalAlign::Top => 1u8.hash(&mut h),
            VerticalAlign::Bottom => 2u8.hash(&mut h),
        }
    }
    h.finish()
}

/// How many wrapped layouts a paragraph keeps: layout measures at one width and places at another.
const WRAPPED_KEPT: usize = 2;
/// How many dropped entries the cache keeps to fill again.
const SPARE_KEPT: usize = 4096;

/// How many paragraphs let go of are kept to lay out into again.
const PARAGRAPHS_KEPT: usize = 64;

/// Keeps an entry dropped from the cache, to fill again, its wrapped layouts going straight to `paragraphs` for
/// whatever text wraps next (rather than waiting for the entry to come round).
fn retire(spare: &mut VecDeque<Shaped>, paragraphs: &mut Vec<Arc<Paragraph>>, mut s: Shaped) {
    if let Some(wrapped) = s.wrapped.as_deref_mut() {
        let room = PARAGRAPHS_KEPT.saturating_sub(paragraphs.len()).min(wrapped.len());
        paragraphs.extend(wrapped.drain(..room).map(|(_, p)| p));
    }
    if spare.len() < SPARE_KEPT {
        spare.push_back(s);
    }
}

/// Whether nothing but the one holding it holds a paragraph, so it may be laid out into again.
fn unshared(p: &Arc<Paragraph>) -> bool {
    Arc::strong_count(p) == 1 && Arc::weak_count(p) == 0
}

/// How far past a line's width the box may be and still hold it: rounding in the line breaker's sums.
fn fit_slack(width: f32) -> f32 {
    1e-3 + width * 1e-6
}

/// Whether [`widest_word`] can tell the min-content width of text in `runs`: they break into lines alike, with no
/// edges between them.
pub fn breaks_as_one(runs: &[TextRun]) -> bool {
    let breaking = runs.first().map(|r| r.spacing.breaking);
    runs.iter()
        .all(|r| Some(r.spacing.breaking) == breaking && r.edges == [0.0; 2])
}

/// The widest run of glyphs between places a line may break, on any line of `p`: `text` in `runs`, laid out
/// unwrapped. Its widest word, as wide as the line breaking measures it, less the spaces it ends with, which is its
/// min-content width when the runs [break alike](breaks_as_one). None for text partly from right to left, whose words
/// aren't in order.
pub fn widest_word(text: &str, runs: &[TextRun], p: &Paragraph) -> Option<f32> {
    let breaking = LineBreaking::from(runs.first().map(|r| r.spacing.breaking).unwrap_or_default());
    let bytes = text.as_bytes();
    // A label's or a number's lines break after its spaces and nowhere else.
    let plain =
        breaking.words != WordBreaking::BreakAll && bytes.iter().all(|&b| b.is_ascii_alphanumeric() || b == b' ');
    let word_starts = |at: usize| at > 0 && bytes[at - 1] == b' ' && bytes[at] != b' ';
    let mut breaks = line_breaks(if plain { "" } else { text }, breaking).peekable();
    // One word: it's as wide as the whole text.
    let one = if plain {
        !(1..bytes.len()).any(word_starts)
    } else {
        breaks.peek().is_none_or(|&(at, _)| at == text.len())
    };
    if one {
        return Some(p.content_width);
    }
    let mut widest = 0.0f32;
    let mut last = 0;
    for line in &p.lines {
        // The word up to its last character that isn't a space, and the spaces since.
        let (mut word, mut spaces) = (0.0, 0.0);
        for g in &p.glyphs[line.glyphs.clone()] {
            let at = g.cluster as usize;
            if at < last {
                return None;
            }
            last = at;
            if plain && at < bytes.len() && word_starts(at) {
                widest = widest.max(word);
                (word, spaces) = (0.0, 0.0);
            }
            while let Some((b, letters)) = breaks.next_if(|&(b, _)| b <= at) {
                if b == at || !letters {
                    widest = widest.max(word);
                    (word, spaces) = (0.0, 0.0);
                }
            }
            if matches!(bytes.get(at), Some(b' ' | b'\t')) {
                spaces += g.advance;
            } else {
                word += spaces + g.advance;
                spaces = 0.0;
            }
        }
        widest = widest.max(word);
    }
    Some(widest)
}

/// The widest cluster (a character with its marks, or a ligature) on any line of `p`, laid out unwrapped from
/// `text`, spaces aside: the min-content width of text whose words may break anywhere.
pub fn widest_cluster(text: &str, p: &Paragraph) -> f32 {
    let bytes = text.as_bytes();
    let mut widest = 0.0f32;
    for line in &p.lines {
        let (mut at, mut width) = (u32::MAX, 0.0f32);
        for g in &p.glyphs[line.glyphs.clone()] {
            if g.cluster != at {
                widest = widest.max(width);
                (at, width) = (g.cluster, 0.0);
            }
            if !matches!(bytes.get(g.cluster as usize), Some(b' ' | b'\t')) {
                width += g.advance;
            }
        }
        widest = widest.max(width);
    }
    widest
}

/// Whether text whose widest line is `content_width` fits `width` unbroken, as the engine lays it out: then a
/// wrapping layout at `width` is the unwrapped one.
pub fn fits_unbroken(width: f32, content_width: f32) -> bool {
    width + fit_slack(width) >= content_width
}

impl Default for TextEngine {
    fn default() -> Self {
        TextEngine::new()
    }
}

impl TextEngine {
    /// An engine with the built-in font.
    pub fn new() -> TextEngine {
        let mut e = TextEngine {
            faces: Vec::new(),
            fonts: Vec::new(),
            instances: FastMap::default(),
            tuned: FastMap::default(),
            drawn: FastMap::default(),
            instance_of: Vec::new(),
            ranges: Vec::new(),
            segments: FastMap::default(),
            chains: Vec::new(),
            chain_of: FastMap::default(),
            own_way: Vec::new(),
            shaper: Shaper::new(),
            workers: Vec::new(),
            cells: None,
            glyphs: Glyphs::new(),
            builtin: 0,
            shaped: FastMap::default(),
            entries: Vec::new(),
            marks: Vec::new(),
            free_entries: Vec::new(),
            spare: VecDeque::new(),
            chosen: Vec::new(),
            ids: Vec::new(),
            spans: Vec::new(),
            laid: Paragraphs::default(),
            paragraphs: Vec::new(),
            boxed: Vec::new(),
            scratch: Paragraph::default(),
            bands: Vec::new(),
            system_fonts: false,
            looked_up: FastMap::default(),
            added_fallbacks: Vec::new(),
            emoji_fonts: None,
            fallback_fonts: Vec::new(),
            fallbacks_tried: 0,
            installed: None,
            edges: FastMap::default(),
            inks: FastMap::default(),
            ink: FastMap::default(),
            #[cfg(feature = "math")]
            maths: FastMap::default(),
        };
        // Every engine shares the built-in fonts' bytes, copied once.
        static BUILTIN: OnceLock<[Face; 2]> = OnceLock::new();
        let faces = BUILTIN.get_or_init(|| {
            [(INTER, false), (INTER_ITALIC, true)].map(|(font, italic)| {
                let info = FaceInfo {
                    italic,
                    variable_weight: Some((100, 900)),
                    ..FaceInfo::default()
                };
                Face {
                    family: "inter".into(),
                    data: Arc::new(font.to_vec()),
                    index: 0,
                    info,
                    reach: tuned::FaceReach::of(font, 0, &info),
                    system: false,
                    ranges: None,
                }
            })
        });
        e.faces.extend_from_slice(faces);
        e.builtin = 0;
        e
    }
}

#[cfg(test)]
mod tests;
