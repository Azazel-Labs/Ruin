//! Ruin's layout: computed styles and text into CSS boxes (block, flex, grid, tables) with `ruin::flow`.
//!
//! [`layout`] builds a `ruin::flow` tree from the document: one node per rendered element, plus one anonymous leaf
//! for each run of inline content (text and inline elements). A leaf is measured by shaping its text with
//! the [`TextEngine`], so block, flex and grid containers size around real glyphs. The result holds every
//! box in absolute page coordinates, each text leaf's final [`Paragraph`], and the order to paint them in.
//!
//! A [`Layouter`] keeps the `ruin::flow` tree and text leaves between passes. Told which elements' styles and which
//! texts changed, it updates those nodes in place, so `ruin::flow` re-measures only what they reach; a change it can't
//! take in place (a different `display`, a leaf appearing or going away) builds the tree again.
//!
//! Inline elements do not get boxes of their own: their text joins the surrounding leaf as styled runs, and
//! their extent is kept as an [`InlineSpan`] so backgrounds and borders can be painted line by line.

use std::collections::VecDeque;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::dom::{Atom, Atoms, NodeId, NodeKind, Tree};
use crate::flow::AvailableSpace;
use crate::jobs::{Jobs, Pool};
use crate::style::Styles;
use crate::style::computed::{
    AlignSafety, Aligned, BoxSizing, Clear, ComputedStyle, ContentAlign, Display, FlexDirection, FlexWrap, Float,
    GridAutoFlow, ItemAlign, Language, LineBreak, Overflow, OverflowWrap, Position, TextAlign, TextDirection,
    TextTransform, UnicodeBidi, VerticalAlign, WhiteSpace, WhiteSpaceCollapse, WordBreak, holds_fixed, may_fade,
    stacks,
};
use crate::style::corner;
use crate::style::transition::layout::{LayoutSamples, MARGINS, PADDINGS, non_negative};
use crate::style::transition::{Animatable, LayoutSample, LayoutValue};
use crate::style::values::{
    Breadth, Calc, GridAreas, GridLine, Length, LengthAuto, LengthCtx, Repeat, Root, Size, Track, TrackSize,
};
use crate::text::{FontId, Line, Paragraph, ParagraphParams, TextEngine, TextRun};

mod again;
mod alike;
#[doc(hidden)]
pub mod basic_shape;
mod boxes;
mod builder;
mod built;
mod columns;
mod convert;
pub mod custom;
mod edged;
mod ellipsis;
mod first_line;
mod font_features;
mod frame;
mod gaps;
mod held;
mod inline_builder;
mod lanes;
mod layouter;
mod leaf;
mod markers;
mod moves;
mod of_width;
mod sizing;
mod skipping;
mod spacing;
mod split;
mod table;
mod text_box;
mod vertical;
mod visual;
mod walk;

pub(crate) use gaps::{ColumnGaps, ColumnSet};
#[doc(hidden)]
pub use gaps::{Gap, GapKind, GapSegment, Gaps, Joint, MOST_CELLS};
#[doc(hidden)]
pub use table::{TableLine, TableLines, TableMark};

#[cfg(feature = "math")]
#[doc(hidden)]
pub use boxes::Marks;
#[cfg(feature = "math")]
pub(crate) use boxes::MathSpec;

use again::Steps;
use alike::Alike;
#[doc(hidden)]
pub use alike::{AlignOf, own_align};
pub use boxes::Anchored;
use builder::*;
use convert::*;
use ellipsis::Ending;
use first_line::FirstLine;
pub use font_features::font_features;
pub use frame::Frame;
use held::{Holder, Holders};
pub use inline_builder::{EMPTY, MAY_BREAK, ends_at, is_control, is_unsaid};
use inline_builder::{InlineBuilder, Sided, block_embed, embed, reads_from_right};
pub use layouter::*;
use leaf::*;
use moves::Move;
pub use moves::Moved;
use of_width::{OfWidth, WideEdge, in_64ths, widen};
#[doc(hidden)]
pub use of_width::{inline_padding, inline_side};
use sizing::*;
use split::{At, How, Run};
use visual::Side;
pub use walk::*;

pub use crate::dom::SmallString;
pub use crate::text::Few;
use boxes::{Area, Boxes, Col, CustomBox, Frag, Part, RubyRole, Scrolled, ShapeSpec, SpanNames, part_of, tries_of};
pub use boxes::{ImageRows, OpaqueRows};
use columns::Cols;

/// A rectangle in page pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    #[inline]
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    /// This rectangle shrunk by `[top, right, bottom, left]`.
    pub fn inset(self, s: [f32; 4]) -> Rect {
        Rect {
            x: self.x + s[3],
            y: self.y + s[0],
            w: (self.w - s[1] - s[3]).max(0.0),
            h: (self.h - s[0] - s[2]).max(0.0),
        }
    }

    #[inline]
    pub fn right(self) -> f32 {
        self.x + self.w
    }

    #[inline]
    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    #[inline]
    pub fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.right() && y < self.bottom()
    }
}

/// A rectangle with rounded corners, `[top-left, top-right, bottom-right, bottom-left]`: each a circle's radius, or
/// negative for an ellipse's two, which [`corner::radii`] reads.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RRect {
    pub rect: Rect,
    pub radii: [f32; 4],
}

impl RRect {
    #[inline]
    pub fn new(rect: Rect, radii: [f32; 4]) -> RRect {
        RRect { rect, radii }
    }

    #[inline]
    pub fn is_rect(&self) -> bool {
        self.radii == [0.0; 4]
    }

    /// Whether any corner is an ellipse's (see [`corner`]).
    #[inline]
    pub fn is_elliptical(&self) -> bool {
        corner::elliptical(&self.radii)
    }

    /// Shrinks by `[top, right, bottom, left]`, shrinking each radius by its larger neighboring side, or an ellipse's
    /// each by its own.
    pub fn inset(&self, s: [f32; 4]) -> RRect {
        let r = self.radii;
        // The usual border: as wide on each side, around corners alike.
        if r == [r[0]; 4] && s == [s[0]; 4] {
            return RRect {
                rect: self.rect.inset(s),
                radii: [corner::grow(r[0], [-s[0]; 2]); 4],
            };
        }
        RRect {
            rect: self.rect.inset(s),
            radii: [
                corner::grow(r[0], [-s[3], -s[0]]),
                corner::grow(r[1], [-s[1], -s[0]]),
                corner::grow(r[2], [-s[1], -s[2]]),
                corner::grow(r[3], [-s[3], -s[2]]),
            ],
        }
    }

    /// Grows by `d` on every side (shrinks for negative `d`), keeping square corners square.
    pub fn outset(&self, d: f32) -> RRect {
        let rect = Rect::new(
            self.rect.x - d,
            self.rect.y - d,
            (self.rect.w + 2.0 * d).max(0.0),
            (self.rect.h + 2.0 * d).max(0.0),
        );
        let r = self.radii;
        let radii = if r == [r[0]; 4] {
            [corner::grow(r[0], [d; 2]); 4]
        } else {
            r.map(|r| corner::grow(r, [d; 2]))
        };
        RRect { rect, radii }
    }

    #[inline]
    pub fn translate(&self, dx: f32, dy: f32) -> RRect {
        RRect {
            rect: Rect::new(self.rect.x + dx, self.rect.y + dy, self.rect.w, self.rect.h),
            radii: self.radii,
        }
    }
}

/// Something to paint, in order: an element's box or a text leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Box(usize),
    Text(usize),
}

/// One element's laid-out box.
#[derive(Clone, Debug)]
pub struct BoxLayout {
    pub node: NodeId,
    /// The border box, in page coordinates.
    pub rect: Rect,
    /// Used border widths, `[top, right, bottom, left]`.
    pub border: [f32; 4],
    /// Used padding, `[top, right, bottom, left]`.
    pub padding: [f32; 4],
    /// Its children in the layout's items (see [`LayoutResult::children`]).
    pub children: Range<u32>,
}

impl BoxLayout {
    #[inline]
    pub fn padding_box(&self) -> Rect {
        self.rect.inset(self.border)
    }

    #[inline]
    pub fn content_box(&self) -> Rect {
        self.padding_box().inset(self.padding)
    }
}

/// What drawing a run of a text needs of its style beside what's in the run ([`TextRun`]): every text on a page keeps
/// one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunStyle {
    /// The element whose computed style gives the run its color, unless it's the text's [owner](TextLayout::owner):
    /// see [`TextLayout::node_of`]. Texts that differ in nothing but whose they are share one record so.
    pub(crate) node: Option<NodeId>,
    /// Of an inline box: the shares of its ascent and descent it's raised by once it's sized (see [`RunAlign`]).
    pub(crate) shares: [f32; 2],
    pub synthetic_italic: bool,
}

impl RunStyle {
    /// The element whose computed style gives the run its color, in text `t`.
    #[inline]
    pub fn of(&self, t: &TextLayout) -> NodeId {
        self.node.unwrap_or(t.owner)
    }
}

/// The style of a run of inline content, as its text is put together.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct InlineStyle {
    /// The element whose computed style gives the run its color.
    pub node: NodeId,
    pub font: FontId,
    pub synthetic_italic: bool,
    pub spaces: crate::text::SpaceHandling,
    pub letter_spacing: f32,
    pub language: Language,
    /// Its resolved OpenType feature settings.
    pub features: crate::text::FontFeatures,
    /// In pixels; `None` for `normal`, the natural height of each font its text is drawn in.
    pub line_height: Option<f32>,
    /// Where the run sits up and down in its line: its elements' `vertical-align`, added up.
    pub align: RunAlign,
    /// How its words and tabs are spaced (its tab size kept for its tabs' runs) and where it hyphenates.
    pub spacing: crate::text::RunSpacing,
}

impl InlineStyle {
    /// What's kept of it with a text of `owner`'s.
    pub(crate) fn kept(&self, owner: NodeId) -> RunStyle {
        RunStyle {
            node: Some(self.node).filter(|&n| n != owner),
            shares: [self.align.ascent, self.align.descent],
            synthetic_italic: self.synthetic_italic,
        }
    }
}

/// How `style`'s `text-fit` scales its lines; `None` for `none`.
pub fn text_fit(style: &ComputedStyle) -> Option<crate::text::TextFit> {
    use crate::style::computed::{FitLines, FitMode, LineHeight};
    let fit = style.text_fit;
    let grow = match fit.mode {
        FitMode::None => return None,
        FitMode::Grow => true,
        FitMode::Shrink => false,
    };
    Some(crate::text::TextFit {
        grow,
        lines: match fit.lines {
            FitLines::Consistent => crate::text::FitLines::Consistent,
            FitLines::PerLine => crate::text::FitLines::PerLine,
            FitLines::PerLineAll => crate::text::FitLines::PerLineAll,
            FitLines::Box => crate::text::FitLines::Box,
        },
        limit: fit.limit,
        // A line height from the font size (`normal`, or a number of it) is the scaled text's.
        scale_height: !matches!(style.line_height, LineHeight::Px(_)),
        // A box's height is the leaf's to give, where it's laid out.
        height: None,
    })
}

/// Where a run sits up and down in its line (CSS `vertical-align`): raised, or at the line's top or bottom.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RunAlign {
    /// Pixels above the line's baseline (below it if negative).
    pub raise: f32,
    /// For an inline box, raised by these shares of its ascent and descent too, once it's sized: `middle`,
    /// `text-top` and `text-bottom` go by its height. Text has them added into `raise`.
    pub ascent: f32,
    pub descent: f32,
    /// At the line's top or bottom instead, if not `None`.
    pub edge: Edge,
}

/// The edge of its line a run sits at: [`RunAlign::edge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edge {
    #[default]
    None,
    Top,
    Bottom,
}

impl RunAlign {
    /// The run's alignment as its text is laid out: an inline box's shares of its height are left to its size.
    pub fn text(&self) -> crate::text::VerticalAlign {
        match self.edge {
            Edge::None => crate::text::VerticalAlign::Raise(self.raise),
            Edge::Top => crate::text::VerticalAlign::Top,
            Edge::Bottom => crate::text::VerticalAlign::Bottom,
        }
    }

    /// `own`, an element's alignment against its parent, inside this one, its parent's.
    fn within(self, own: RunAlign) -> RunAlign {
        match (own.edge, self.edge) {
            (Edge::None, Edge::None) => RunAlign {
                raise: self.raise + own.raise,
                ..own
            },
            (Edge::None, _) => self,
            _ => own,
        }
    }
}

/// An inline element's share of a text leaf, for painting its background and borders line by line.
#[derive(Clone, Debug, PartialEq)]
pub struct InlineSpan {
    pub node: NodeId,
    pub range: Range<usize>,
}

/// One run of inline content, shaped into lines.
#[derive(Clone, Debug)]
pub struct TextLayout {
    /// The block, flex or grid container the text flows in.
    pub owner: NodeId,
    /// The leaf's box, in page coordinates; the paragraph's origin is its top left.
    pub rect: Rect,
    /// Its text and styles, shared with the layout that keeps them between passes (or its own, while its text
    /// keeps changing).
    pub content: Held<InlineText>,
    /// Shared with the text engine's cache (or its own, likewise), so its lines may not be aligned yet: see
    /// [`TextLayout::shift`].
    pub paragraph: Held<Paragraph>,
    /// The alignment still to apply to the paragraph's lines, and the width to align them in.
    pub align: crate::text::TextAlign,
    pub align_width: f32,
    /// How its lines lie in `rect`: across, or turned as [`TextLayout::turn`] says.
    pub frame: Frame,
    /// In vertical text, the glyphs that stand upright rather than turned with their lines, in order: drawn on
    /// the page as they are, not through [`TextLayout::turn`].
    pub upright: Uprights,
}

/// The upright glyphs of a vertical text ([`TextLayout::upright`]), and what of a text is moved off its lines
/// ([`TextLayout::moved`]), of which most texts have neither: as small as it can be then, as every text on a page is
/// kept with one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uprights(Option<Arc<(Vec<Upright>, Vec<Moved>)>>);

impl Uprights {
    fn of(upright: Vec<Upright>, moved: Vec<Moved>) -> Uprights {
        Uprights((!upright.is_empty() || !moved.is_empty()).then(|| Arc::new((upright, moved))))
    }

    /// What inline elements with `position: relative` move.
    #[inline]
    fn moved(&self) -> &[Moved] {
        self.0.as_ref().map_or(&[], |u| &u.1)
    }

    /// Bits that differ, as good as always, when these do; 0 for none.
    #[doc(hidden)]
    #[inline]
    pub fn bits(&self) -> u64 {
        self.0.as_ref().map_or(0, |u| Uprights::hash(&u.0, &u.1))
    }

    fn hash(upright: &[Upright], moved: &[Moved]) -> u64 {
        let mix = |h: u64, x: u64| (h.rotate_left(5) ^ x).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let h = moved.iter().fold(0, |h, m| {
            let at = (m.range.start as u64) << 32 ^ m.range.end as u64;
            let by = u64::from(m.by.0.to_bits()) << 32 | u64::from(m.by.1.to_bits());
            mix(h, at.rotate_left(17) ^ by)
        });
        upright.iter().fold(h, |h, u| {
            mix(
                h,
                u64::from(u.glyph) << 32 | u64::from(u.x.to_bits() ^ u.y.to_bits().rotate_left(16)),
            )
        })
    }
}

impl From<Vec<Upright>> for Uprights {
    fn from(u: Vec<Upright>) -> Uprights {
        Uprights::of(u, Vec::new())
    }
}

impl std::ops::Deref for Uprights {
    type Target = [Upright];

    #[inline]
    fn deref(&self) -> &[Upright] {
        self.0.as_ref().map_or(&[], |u| &u.0)
    }
}

/// A glyph of vertical text that stands upright (CSS `text-orientation`, `text-combine-upright`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Upright {
    /// Its place in the paragraph's glyphs.
    pub glyph: u32,
    /// Its origin on the page, from the text's rect's top left, and how much it's squeezed across, but not down
    /// (combined text, into one em).
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

/// What a [`TextLayout`] holds of its text: shared with others, or its own. Text whose characters keep changing
/// (a counter, a clock) holds its own, changed in place without counting who else holds it each time.
#[derive(Debug)]
pub enum Held<T> {
    Shared(Arc<T>),
    Own(Box<T>),
    /// Handed on to the next layout, the same text there: only where it is is kept, for [`Held::ptr_eq`] to
    /// tell the next layout's text is the same. Found only in the layout before the last pass (see
    /// [`Layouter::update`]), where reading it panics.
    Lent(usize),
}

impl<T> Held<T> {
    /// Whether it's `other`, shared.
    #[inline]
    pub fn is(&self, other: &Arc<T>) -> bool {
        matches!(self, Held::Shared(a) if Arc::ptr_eq(a, other))
    }

    /// Whether `a` and `b` are the same one (one may be [lent](Held::Lent) to the other's layout).
    #[inline]
    pub fn ptr_eq(a: &Held<T>, b: &Held<T>) -> bool {
        a.addr() == b.addr()
    }

    /// Where what it holds is (or was, lent).
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        std::ptr::without_provenance(self.addr())
    }

    /// Where what it holds is (or was, lent), as a number.
    #[inline]
    fn addr(&self) -> usize {
        match self {
            Held::Shared(a) => Arc::as_ptr(a).addr(),
            Held::Own(b) => (&raw const **b).addr(),
            Held::Lent(at) => *at,
        }
    }

    /// What it holds, unless it was [lent](Held::Lent).
    #[inline]
    pub fn get(&self) -> Option<&T> {
        match self {
            Held::Shared(a) => Some(a),
            Held::Own(b) => Some(b),
            Held::Lent(_) => None,
        }
    }

    /// It, for the next layout: [`Held::Lent`] is left in its place.
    #[inline]
    fn lend(&mut self) -> Held<T> {
        let at = self.addr();
        std::mem::replace(self, Held::Lent(at))
    }
}

impl<T: Clone + Default> Held<T> {
    /// What it holds, to change: made its own first, if it's shared, in a box from `boxes`, with the shared one
    /// put in `arcs` for [`Held::share`] to fill again.
    #[inline]
    fn own(&mut self, boxes: &mut Vec<Box<T>>, arcs: &mut Vec<Arc<T>>) -> &mut T {
        if let Held::Shared(a) = self {
            let mut own = boxes.pop().unwrap_or_default();
            (*own).clone_from(&**a);
            if let Held::Shared(a) = std::mem::replace(self, Held::Own(own)) {
                arcs.push(a);
            }
        }
        match self {
            Held::Own(own) => own,
            Held::Shared(_) | Held::Lent(_) => unreachable!("made its own"),
        }
    }

    /// It, shared: one of its own is copied into an `Arc` from `arcs` that nothing else holds (or a new one), and
    /// its box put in `boxes` for [`Held::own`].
    fn share(&mut self, boxes: &mut Vec<Box<T>>, arcs: &mut Vec<Arc<T>>) -> Arc<T> {
        if let Held::Own(own) = self {
            let mut shared = arcs.pop().unwrap_or_default();
            match Arc::get_mut(&mut shared) {
                Some(c) => c.clone_from(own),
                None => shared = Arc::new((**own).clone()),
            }
            if let Held::Own(own) = std::mem::replace(self, Held::Shared(shared)) {
                boxes.push(own);
            }
        }
        match self {
            Held::Shared(a) => a.clone(),
            Held::Own(_) | Held::Lent(_) => unreachable!("shared"),
        }
    }
}

impl<T> std::ops::Deref for Held<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T {
        match self {
            Held::Shared(a) => a,
            Held::Own(b) => b,
            Held::Lent(_) => panic!("a text lent to the next layout is read from the one before"),
        }
    }
}

impl<T: Clone> Clone for Held<T> {
    fn clone(&self) -> Self {
        match self {
            Held::Shared(a) => Held::Shared(a.clone()),
            Held::Own(b) => Held::Own(b.clone()),
            Held::Lent(at) => Held::Lent(*at),
        }
    }
}

impl<T> From<Arc<T>> for Held<T> {
    fn from(a: Arc<T>) -> Self {
        Held::Shared(a)
    }
}

impl TextLayout {
    /// The element whose computed style colors its runs of style `style`.
    #[inline]
    pub fn node_of(&self, style: u32) -> Option<NodeId> {
        self.content.run_styles.get(style as usize).map(|r| r.of(self))
    }

    /// The elements that [`TextLayout::node_of`] has, by style.
    #[inline]
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + Clone + '_ {
        self.content.run_styles.iter().map(|r| r.of(self))
    }

    /// Where what's written on `line` ends in the text: the spaces a line ends with aren't there, unless they're
    /// preserved.
    #[doc(hidden)]
    pub fn written(&self, line: &Line) -> usize {
        let runs = &self.content.runs;
        let collapses = |at: usize| {
            let run = runs.get(runs.partition_point(|r| r.range.end <= at));
            run.is_none_or(|r| r.spaces == crate::text::SpaceHandling::Hang)
        };
        let gone = self.content.text[line.range.clone()]
            .char_indices()
            .rev()
            .take_while(|&(at, c)| is_control(c) || c == ' ' && collapses(line.range.start + at));
        gone.last().map_or(line.range.end, |(at, _)| line.range.start + at)
    }

    /// How far to move a line's glyphs (from the paragraph) right to align them.
    #[inline]
    pub fn shift(&self, line: &Line) -> f32 {
        line.shift(self.align_width, self.align)
    }

    /// The lines of the column nearest `x` (in the text's own coordinates), of text broken across a
    /// multi-column box's columns: each column's lines go down it, and the next column's start back up. All
    /// its lines, for text in one column.
    pub fn column_lines(&self, x: f32) -> &[Line] {
        let lines: &[Line] = &self.paragraph.lines;
        let starts = |i: usize| i == 0 || lines[i].top < lines[i - 1].top;
        // Vertical-lr text's lines go up its paragraph (see [`Paragraph::flip_lines`]); none is in columns.
        if !matches!(self.frame, Frame::Page) || !(1..lines.len()).any(starts) {
            return lines;
        }
        let away = |run: &[Line]| {
            let (a, b) = run.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), l| {
                let left = l.x + self.shift(l);
                (a.min(left), b.max(left + l.width))
            });
            (a - x).max(x - b).max(0.0)
        };
        let mut best: (f32, &[Line]) = (f32::INFINITY, &[]);
        let mut from = 0;
        for i in 1..=lines.len() {
            if i == lines.len() || starts(i) {
                let run = &lines[from..i];
                let d = away(run);
                if d < best.0 {
                    best = (d, run);
                }
                from = i;
            }
        }
        best.1
    }

    /// Where vertical text's paragraph goes on the page: `[a, b, c, d, e, f]`, a point `(x, y)` of the paragraph
    /// at `(a x + c y + e, b x + d y + f)` from the rect's top left. `None` for text across the page, whose
    /// paragraph is there as it is. (Vertical-lr text's lines are in the paragraph last first, so that it turns
    /// as vertical-rl's does: see [`Paragraph::flip_lines`].)
    pub fn turn(&self) -> Option<[f32; 6]> {
        match self.frame {
            Frame::Page => None,
            Frame::Rl => Some([0.0, 1.0, -1.0, 0.0, self.rect.w, 0.0]),
            Frame::Lr => Some([0.0, 1.0, -1.0, 0.0, self.paragraph.height, 0.0]),
            Frame::Up => Some([0.0, -1.0, 1.0, 0.0, 0.0, self.rect.h]),
        }
    }

    /// Point `(x, y)` of the paragraph on the page, from the rect's top left.
    pub fn to_page(&self, x: f32, y: f32) -> (f32, f32) {
        match self.turn() {
            None => (x, y),
            Some([a, b, c, d, e, f]) => (a * x + c * y + e, b * x + d * y + f),
        }
    }

    /// Point `(x, y)` on the page, from the rect's top left, in the paragraph.
    pub fn from_page(&self, x: f32, y: f32) -> (f32, f32) {
        match self.turn() {
            None => (x, y),
            // Each turn is a quarter turn, undone by its transpose.
            Some([a, b, c, d, e, f]) => {
                let (x, y) = (x - e, y - f);
                (a * x + b * y, c * x + d * y)
            }
        }
    }

    /// A rect of the paragraph (`x`, `y`, `w`, `h` from its origin) on the page, from the rect's top left.
    pub fn rect_to_page(&self, r: Rect) -> Rect {
        let (x0, y0) = self.to_page(r.x, r.y);
        let (x1, y1) = self.to_page(r.x + r.w, r.y + r.h);
        Rect::new(x0.min(x1), y0.min(y1), (x1 - x0).abs(), (y1 - y0).abs())
    }

    /// Whether glyph `g` of the paragraph is one of the [`TextLayout::upright`] ones.
    pub fn is_upright(&self, g: usize) -> bool {
        !self.upright.is_empty() && self.upright.binary_search_by_key(&(g as u32), |u| u.glyph).is_ok()
    }
}

/// The text of a run of inline content and how it's styled.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct InlineText {
    pub text: SmallString,
    pub runs: Few<TextRun>,
    /// Indexed by each run's and glyph's `style`.
    pub run_styles: Few<RunStyle>,
    pub spans: Vec<InlineSpan>,
}

impl InlineText {
    /// Whether it holds inline boxes (`inline-block`, `inline-flex`, `inline-grid`), each an
    /// [`INLINE_BOX`](crate::text::INLINE_BOX) glyph that isn't drawn.
    #[inline]
    pub fn has_boxes(&self) -> bool {
        self.runs.iter().any(|r| r.inline_box.is_some())
    }

    /// Whether it's nothing but an inline box, such as a button alone on its line. A page can have thousands alike, so
    /// they share one, and none is kept to be filled with another text.
    #[inline]
    pub(crate) fn is_box(&self) -> bool {
        matches!(&self.runs[..], [run] if run.inline_box.is_some() && run.range.len() == self.text.len())
            && self.run_styles.len() == 1
            && self.spans.is_empty()
    }
}

/// No box at this node slot. Like a text's index, a box's fits in one word including the empty case.
const NO_BOX: u32 = u32::MAX;

/// A laid-out document.
#[derive(Clone, Debug, Default)]
pub struct LayoutResult {
    pub boxes: Vec<BoxLayout>,
    pub texts: Vec<TextLayout>,
    /// Every box's children, and the top-level items, each a run of items.
    items: Vec<Item>,
    /// The top-level items in `items`.
    top: Range<u32>,
    /// The page size: the viewport, grown to fit the content when the height is automatic.
    pub size: (f32, f32),
    /// The box index by node slot, or [`NO_BOX`].
    by_node: Vec<u32>,
    /// Where the gaps of each box with lines in them are, by box index (see [`LayoutResult::gaps`]).
    gaps: Vec<(u32, Gaps)>,
    /// Each continuation of a broken box relative to its first fragment, in box order.
    continuations: Vec<(u32, Rect)>,
    /// The first box that isn't in all its columns (see [`LayoutResult::cut_short`]).
    cut_short: Option<NodeId>,
    /// How many cells there are between those that aren't left out, and whether any are (see [`MOST_CELLS`]).
    cells: usize,
    lines_left_out: bool,
    /// Out-of-flow boxes, each with a box that it's in and may fade with, though it isn't drawn in it: in order (see
    /// [`LayoutResult::faded_with`]).
    faded: Vec<(NodeId, NodeId)>,
    /// How far what's in the flow of each scroll container goes past its content box, and the room of its bars, in order
    /// (see [`LayoutResult::past_content`] and [`LayoutResult::end_bars`]).
    overs: Vec<(NodeId, Scrolled)>,
    /// The lines and signs of formulas' boxes, by box index (see [`LayoutResult::math_marks`]).
    #[cfg(feature = "math")]
    math: Vec<(u32, Marks)>,
    /// What drawing each table and part of one goes by, by box index (see [`LayoutResult::table_mark`]).
    tables: Vec<(u32, TableMark)>,
    /// Which of its layouter's passes made it.
    pass: u64,
    /// Which of them made its lists, as a later one may only place what's in them (see [`LayoutResult::same_shape`]).
    shape: u64,
}

impl LayoutResult {
    /// The document's top-level items (normally just the `html` box), in paint order.
    pub fn root(&self) -> &[Item] {
        &self.items[self.top.start as usize..self.top.end as usize]
    }

    /// A box's children in paint order, and the boxes it holds that aren't its children (an out-of-flow box it's
    /// the containing block of, a box with a `z-index` in the stacking context it makes): those with a negative
    /// `z-index`, in-flow content, floats, positioned boxes, then those with a `z-index` of 0 or more.
    #[inline]
    pub fn children(&self, b: &BoxLayout) -> &[Item] {
        &self.items[b.children.start as usize..b.children.end as usize]
    }

    /// The box of an element, if it rendered.
    #[inline]
    pub fn box_of(&self, node: NodeId) -> Option<&BoxLayout> {
        Some(&self.boxes[self.box_index(node)?])
    }

    /// The index of an element's box in `boxes`, if it rendered.
    #[inline]
    pub fn box_index(&self, node: NodeId) -> Option<usize> {
        let i = *self.by_node.get(node.index())? as usize;
        (self.boxes.get(i)?.node == node).then_some(i)
    }

    /// How far what's in the flow of scroll container `node` goes past its content box, across and down, its end padding
    /// being after that; `None` when it isn't known, as of one in columns. What overflows what's in it isn't in this.
    #[doc(hidden)]
    pub fn past_content(&self, node: NodeId) -> Option<[f32; 2]> {
        self.scrolled(node)?.past
    }

    /// The room scroll container `node` keeps for its scrollbars at the right and at the bottom, inside its border:
    /// what's in it ends before them once it's scrolled to its end. Bars drawn over the content have none.
    #[doc(hidden)]
    pub fn end_bars(&self, node: NodeId) -> [f32; 2] {
        self.scrolled(node).map_or([0.0; 2], |s| s.bars)
    }

    fn scrolled(&self, node: NodeId) -> Option<Scrolled> {
        let at = self.overs.binary_search_by_key(&node, |&(n, _)| n).ok()?;
        Some(self.overs[at].1)
    }

    /// The boxes whose opacity box `node` takes on though it isn't drawn in them: those it's in that may fade, but
    /// clip or scroll what's in them, or are in a box that does, or in columns, when `node` is out of flow and placed
    /// against a box further out, which none of that happens to.
    #[doc(hidden)]
    pub fn faded_with(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let at = self.faded.partition_point(|&(n, _)| n < node);
        self.faded[at..]
            .iter()
            .take_while(move |&&(n, _)| n == node)
            .map(|&(_, by)| by)
    }

    /// The boxes that take on `node`'s opacity (see [`LayoutResult::faded_with`]).
    #[doc(hidden)]
    pub fn fades_too(&self, node: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.faded.iter().filter(move |&&(_, by)| by == node).map(|&(n, _)| n)
    }

    /// Whether any box takes on the opacity of one it isn't drawn in.
    #[doc(hidden)]
    pub fn fades_apart(&self) -> bool {
        !self.faded.is_empty()
    }

    /// The boxes that take on the opacity of others in `new` than here.
    #[doc(hidden)]
    pub fn faded_otherwise<'a>(&'a self, new: &'a LayoutResult) -> impl Iterator<Item = NodeId> + 'a {
        let (old, new) = (&self.faded, &new.faded);
        let gone = old.iter().filter(|f| new.binary_search(f).is_err());
        let came = new.iter().filter(|f| old.binary_search(f).is_err());
        gone.chain(came).map(|&(n, _)| n)
    }
}

#[cfg(feature = "math")]
impl LayoutResult {
    /// What box `b` draws of a formula besides its text and children, from its border box's top left: a fraction's
    /// bar, a root's sign and the line over what's under it.
    #[doc(hidden)]
    pub fn math_marks(&self, b: usize) -> Option<&Marks> {
        Some(&self.math[self.math_at(b)?].1)
    }

    fn math_marks_mut(&mut self, b: usize) -> Option<&mut Marks> {
        let at = self.math_at(b)?;
        Some(&mut self.math[at].1)
    }

    fn math_at(&self, b: usize) -> Option<usize> {
        self.math.binary_search_by_key(&b, |(at, _)| *at as usize).ok()
    }

    /// The boxes with [`LayoutResult::math_marks`].
    #[doc(hidden)]
    pub fn marked(&self) -> impl Iterator<Item = usize> + '_ {
        self.math.iter().map(|(at, _)| *at as usize)
    }

    /// Whether box `i` draws the same of a formula as box `j` in `new` does.
    #[doc(hidden)]
    pub fn same_marks(&self, i: usize, new: &LayoutResult, j: usize) -> bool {
        if self.math.is_empty() && new.math.is_empty() {
            return true;
        }
        match (self.math_marks(i), new.math_marks(j)) {
            (Some(a), Some(b)) => a.same(b),
            (None, None) => true,
            _ => false,
        }
    }
}

/// The page to lay out into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    pub width: f32,
    /// The height; `vh` units and percentage heights at the root resolve against it.
    pub height: f32,
    /// Grow the page to fit the content instead of fixing it at `height`. The root's percentage heights and
    /// positioned boxes still resolve against `height`, as in a browser's window, and the page is at least as
    /// tall as its root element's margin box.
    pub auto_height: bool,
}

#[cfg(test)]
mod tests;
