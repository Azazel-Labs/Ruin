//! Leaves: boxes of text or replaced content, measured for the box layout.

use super::*;
use crate::text::{Band, InlineBox};
use ruin_css::sort::Sort as _;

/// What a `ruin::flow` node stands for. Leaves are counted in `u32`s, which keeps it to 16 bytes.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Document,
    Element(NodeId),
    /// An anonymous text leaf.
    Text(u32),
    /// A block element whose content is one text leaf, laid out as that leaf (`ruin::flow` measures it directly,
    /// inside the element's padding and border) instead of as a block holding it. Also a flex row whose only
    /// item would be that text (a button's label, say): see [`Place`].
    TextBox(NodeId, u32),
    /// A cell or a table with no element, around what needs one (see [`boxes::TableBox`]).
    Anon,
}

/// Where the text of a flex row with no other items goes in its content box, which is where flex layout would
/// put it as the row's one item: shrunk to fit, but not below its min-content width, then aligned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// How much of the free width goes before the text (`justify-content`).
    pub(crate) justify: Before,
    /// How much of the free height goes above it (`align-items`), or `None` to stretch it.
    pub(crate) align: Option<Before>,
}

/// How much of the free room goes before what's in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Before {
    None,
    Half,
    All,
}

impl Before {
    pub(crate) fn share(self) -> f32 {
        match self {
            Before::None => 0.0,
            Before::Half => 0.5,
            Before::All => 1.0,
        }
    }
}

/// How a flex container places a lone text item, when it's a row that a [`Place`] describes.
pub(crate) fn flex_place(style: &ComputedStyle) -> Option<Place> {
    if style.display.inner() != Display::Flex
        || style.flex_direction != FlexDirection::Row
        || style.flex_wrap != FlexWrap::NoWrap
    {
        return None;
    }
    // A safe alignment falls back to the start when the text overflows: left to flex layout.
    let safe = |a: Option<AlignSafety>| a == Some(AlignSafety::Safe);
    if safe(style.justify_content.map(|a| a.safety)) || safe(style.align_items.map(|a| a.safety)) {
        return None;
    }
    let justify = match style.justify_content.map(|a| a.keyword) {
        None | Some(ContentAlign::Start | ContentAlign::FlexStart | ContentAlign::Stretch) => Before::None,
        Some(ContentAlign::Center) => Before::Half,
        Some(ContentAlign::End | ContentAlign::FlexEnd) => Before::All,
        Some(ContentAlign::SpaceBetween | ContentAlign::SpaceAround | ContentAlign::SpaceEvenly) => return None,
    };
    // A right-to-left row starts at its right edge.
    let justify = match (style.direction, justify) {
        (TextDirection::Rtl, Before::None) => Before::All,
        (TextDirection::Rtl, Before::All) => Before::None,
        _ => justify,
    };
    let align = match style.align_items.map(|a| a.keyword) {
        None | Some(ItemAlign::Stretch) => None,
        // The block axis has no direction of its own, so the self- keywords match the plain ones there.
        Some(ItemAlign::Start | ItemAlign::SelfStart | ItemAlign::FlexStart) => Some(Before::None),
        Some(ItemAlign::Center | ItemAlign::AnchorCenter) => Some(Before::Half),
        Some(ItemAlign::End | ItemAlign::SelfEnd | ItemAlign::FlexEnd) => Some(Before::All),
        Some(ItemAlign::Baseline) => return None,
    };
    Some(Place { justify, align })
}

/// A text leaf, kept between passes.
pub(crate) struct Leaf {
    pub(crate) owner: NodeId,
    /// Its `ruin::flow` node: its own, or its owner's when the owner is a [`Kind::TextBox`].
    pub(crate) node: crate::flow::NodeId,
    /// The first and last of the nodes it was made from (see [`Leaf::run`]).
    pub(crate) nodes: (NodeId, NodeId),
    pub(crate) content: Arc<InlineText>,
    /// Whether the lane left it without its content, which is in its layout (see [`Lane`]).
    pub(crate) stale: bool,
    pub(crate) wrap: bool,
    pub(crate) words: Words,
    pub(crate) align: crate::text::TextAlign,
    pub(crate) metrics: crate::text::LineMetrics,
    pub(crate) base_rtl: bool,
    /// Its owner's `line-clamp`: the most lines it keeps.
    pub(crate) max_lines: Option<u16>,
    /// Its owner's `text-wrap-style`.
    pub(crate) wrap_style: crate::text::WrapStyle,
    /// What few leaves have (see [`Rare`]).
    pub(crate) rare: Option<Box<Rare>>,
    pub(crate) min_content: Option<f32>,
    /// Its paragraph laid out unwrapped, with its key in the engine's cache (`None` when made afresh), once
    /// asked (see [`TextEngine::unwrapped`]): what it measures and lays out as wherever it fits unbroken, without
    /// asking the engine again. `Some(None)` when the engine has none to give.
    pub(crate) unwrapped: Option<Option<(Option<u64>, Arc<Paragraph>)>>,
    /// The unwrapped paragraph's content width, height and lines, kept beside it when it's found (it doesn't
    /// change while it's held): each walk asks them of every text, which needn't read the paragraph to tell.
    pub(crate) unwrapped_size: (f32, f32, u32),
    /// Whether its content changed since the tree was built: text that changes lays out afresh, out of the
    /// engine's cache (see [`TextEngine::unwrapped_fresh`]).
    pub(crate) fresh: bool,
    /// Whether it asked the engine's cache since it took its content, so has something there to forget.
    pub(crate) cached: bool,
    /// Its last two unwrapped paragraphs, newest first, to lay the next out in once nothing else holds them.
    pub(crate) retired: [Option<Arc<Paragraph>>; 2],
    /// Recent measurements: wrap width to size.
    pub(crate) cache: Measures,
    /// Set when the leaf is a flex row's lone item, laid out as the row.
    pub(crate) place: Option<Place>,
    /// Where the last pass put its text.
    pub(crate) walked: Walked,
    /// Where in its layout's texts its text was last read out (even placed by its own widths), or [`NO_TEXT`].
    pub(crate) read: u32,
    /// Whether its nodes were removed (see [`Built::splice`]): nothing reaches it.
    pub(crate) dead: bool,
    /// Whether `unwrapped` is its character drawn at another size, as a formula stretches an operator.
    #[cfg(feature = "math")]
    pub(crate) stretched: bool,
}

#[cfg(target_pointer_width = "64")]
const _: () = assert!(size_of::<Leaf>() <= 232, "a page has one for each of its texts");

/// What few leaves have, apart from them: a page has thousands, and each pass reads every one.
#[derive(Default)]
pub(crate) struct Rare {
    /// Its owner's `text-fit`: how its lines are scaled to their width.
    fit: Option<crate::text::TextFit>,
    /// The height text fitted to its box fits, when that isn't its own (an anonymous text alone in a box that
    /// clips: the box's content height), as the last walk found it. Only of text with a `fit`.
    pub(crate) room: Option<f32>,
    /// See [`LeafContent::floats`].
    floats: Option<Arc<[u32]>>,
    /// See [`LeafContent::held`].
    held: Option<Arc<[u32]>>,
    /// See [`LeafContent::sides`].
    sides: Option<Arc<[Side]>>,
    /// See [`LeafContent::moves`].
    moves: Option<Arc<[Move]>>,
    /// Where floats beside it narrow its lines, as the last pass laid it out: then it's laid out afresh, past
    /// what's kept of it, each time.
    bands: Option<Arc<[Band]>>,
    /// See [`LeafContent::first`]. The leaf's content is then what the first line and the others have, as they were
    /// last laid out.
    pub(crate) first: Option<Box<FirstLine>>,
    /// How it comes by its nodes, when it goes into or out of an element split around a block.
    how: How,
}

impl Rare {
    /// What's rare of new leaf content `c`, if anything is, and of how the leaf comes by it.
    pub(crate) fn of(c: &mut LeafContent, how: How) -> Option<Box<Rare>> {
        let any = c.fit.is_some()
            || c.floats.is_some()
            || c.held.is_some()
            || c.sides.is_some()
            || c.moves.is_some()
            || c.first.is_some()
            || how.is_cut();
        any.then(|| {
            Box::new(Rare {
                fit: c.fit,
                floats: c.floats.take(),
                held: c.held.take(),
                sides: c.sides.take(),
                moves: c.moves.take(),
                first: c.first.take(),
                how,
                ..Rare::default()
            })
        })
    }
}

/// Where a pass put a leaf's text: at `index` in its texts, laid out in `rect`. [`Walked::NONE`] for text placed by
/// its own widths, such as a flex row's.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Walked {
    /// [`NO_TEXT`] for none, which takes less room than an enum's tag.
    index: u32,
    rect: Rect,
}

impl Walked {
    pub(crate) const NONE: Walked = Walked {
        index: NO_TEXT,
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        },
    };

    pub(crate) fn text(index: u32, rect: Rect) -> Walked {
        debug_assert!(index != NO_TEXT);
        Walked { index, rect }
    }

    /// Where its text is in the texts, and the rect it was laid out in, if a pass put it there.
    #[inline]
    pub(crate) fn get(self) -> Option<(u32, Rect)> {
        (self.index != NO_TEXT).then_some((self.index, self.rect))
    }
}

/// A leaf's last few measurements: the width it wrapped at (as bits, [`UNWRAPPED`] for none, [`EMPTY`] for a slot
/// not filled) to its size, 12 bytes each rather than an `Option` pair's 16.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Measures {
    entries: [(u32, f32, f32); 4],
}

/// [`Measures`]' key for a slot not filled, and for text not wrapped: bits of NaNs, which no width kept has.
const EMPTY: u32 = 0x7fc0_0001;
const UNWRAPPED: u32 = 0x7fc0_0002;

impl Measures {
    pub(crate) const NONE: Measures = Measures {
        entries: [(EMPTY, 0.0, 0.0); 4],
    };

    /// The key of a measurement wrapped at `limit`, or `None` for a width that's NaN, which isn't kept.
    fn key(limit: Option<f32>) -> Option<u32> {
        match limit {
            None => Some(UNWRAPPED),
            Some(l) if l.is_nan() => None,
            Some(l) => Some(l.to_bits()),
        }
    }

    /// The size measured wrapped at `limit`, if it's kept.
    #[inline]
    pub(crate) fn get(&self, limit: Option<f32>) -> Option<(f32, f32)> {
        let key = Self::key(limit)?;
        self.entries.iter().find(|e| e.0 == key).map(|e| (e.1, e.2))
    }

    /// Keeps a size measured wrapped at `limit`, in place of the oldest.
    pub(crate) fn put(&mut self, limit: Option<f32>, width: f32, height: f32) {
        if let Some(key) = Self::key(limit) {
            self.entries.copy_within(..3, 1);
            self.entries[0] = (key, width, height);
        }
    }
}

/// [`Leaf::read`] for a leaf whose text wasn't read out.
pub(crate) const NO_TEXT: u32 = u32::MAX;

/// How many replaced leaf contents a layout keeps to fill again.
pub(crate) const SPARE_TEXTS: usize = 4096;

/// Keeps a leaf's content that was replaced in `spare`, to fill again. One that other leaves hold too (see [`SizedBoxes`])
/// isn't kept: only a layout may hold it still.
pub(crate) fn keep_spare(spare: &mut VecDeque<Arc<InlineText>>, content: Arc<InlineText>) {
    if spare.len() < SPARE_TEXTS && (Arc::strong_count(&content) <= 2 || !content.is_box()) {
        spare.push_back(content);
    }
}

/// The last few contents of nothing but an inline box that were given its size in a layout, each with what it was made
/// from: a page of cards has thousands of buttons alone on their lines, as big as each other, and they share one.
#[derive(Default)]
pub(crate) struct SizedBoxes(VecDeque<(Arc<InlineText>, Arc<InlineText>)>);

impl SizedBoxes {
    /// How many are kept: about as many as there are kinds of button on a card or a form.
    const KEPT: usize = 8;

    /// `content` with its one box `size` big.
    fn sized(&mut self, content: &mut Arc<InlineText>, size: InlineBox) {
        let has = |c: &InlineText| c.runs[0].inline_box.as_deref() == Some(&size);
        if let Some((_, made)) = self
            .0
            .iter()
            .find(|(from, made)| Arc::ptr_eq(from, content) && has(made))
        {
            *content = made.clone();
            return;
        }
        let from = content.clone();
        if let Some(b) = Arc::make_mut(content).runs[0].inline_box.as_deref_mut() {
            *b = size;
        }
        if self.0.len() == Self::KEPT {
            self.0.pop_front();
        }
        self.0.push_back((from, content.clone()));
    }
}

/// How a text's words break, from its `overflow-wrap` and `word-break`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Words {
    /// Where a word too wide for its line breaks, as the lines are broken.
    pub(crate) breaks: crate::text::BreakWords,
    /// Whether its min-content width is its widest cluster rather than its widest word: when its words may break
    /// anywhere (`overflow-wrap: anywhere`, `word-break: break-word` or `line-break: anywhere`).
    pub(crate) clusters: bool,
}

impl Words {
    pub(crate) fn of(style: &ComputedStyle) -> Words {
        use crate::text::BreakWords;
        let (breaks, clusters) = match (style.word_break, style.overflow_wrap) {
            _ if style.text_spacing().line_break == LineBreak::Anywhere => (BreakWords::Anywhere, true),
            (WordBreak::BreakWord, _) | (_, OverflowWrap::Anywhere) => (BreakWords::Overflowing, true),
            (_, OverflowWrap::BreakWord) => (BreakWords::Overflowing, false),
            _ => (BreakWords::Never, false),
        };
        Words { breaks, clusters }
    }
}

/// See [`Leaf::line_at`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineAt {
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    /// How wide the text on it before the float is, less the spaces it ends with.
    pub(crate) used: f32,
    /// How wide the line may be, between the floats it's beside already.
    pub(crate) room: f32,
    /// Where on it, aligned, the text before the box ends: its left from the text's left, or in right-to-left
    /// text (`rtl`) its right. An absolutely positioned box that was inline goes there if nothing else places it.
    pub(crate) x: f32,
    pub(crate) rtl: bool,
    /// Whether the box starts its line, with no text before it there.
    pub(crate) fresh: bool,
}

/// A text leaf's settings, before it has a `ruin::flow` node.
#[derive(Clone)]
pub(crate) struct LeafContent {
    pub(crate) content: Arc<InlineText>,
    pub(crate) wrap: bool,
    pub(crate) words: Words,
    pub(crate) align: crate::text::TextAlign,
    pub(crate) metrics: crate::text::LineMetrics,
    pub(crate) base_rtl: bool,
    /// Its owner's `line-clamp`: the most lines it keeps.
    pub(crate) max_lines: Option<u16>,
    /// Its owner's `text-fit`: how its lines are scaled to their width.
    pub(crate) fit: Option<crate::text::TextFit>,
    /// Its owner's `text-wrap-style`: how its wrapped lines are balanced.
    pub(crate) wrap_style: crate::text::WrapStyle,
    /// The byte offset in the text of each float or positioned box in it (see [`Leaf::line_at`]).
    pub(crate) floats: Option<Arc<[u32]>>,
    /// For each of `floats`, the index in its text's spans of the inline element that is the positioned box's
    /// containing block, or `u32::MAX`. `None` when no inline element in it holds one.
    pub(crate) held: Option<Arc<[u32]>>,
    /// The edges of its inline elements, when some of its text may go another way than they do (see [`visual`]).
    pub(crate) sides: Option<Arc<[Side]>>,
    /// Its inline elements that `position: relative` moves, if any (see [`moves`]).
    pub(crate) moves: Option<Arc<[Move]>>,
    /// Its text in its block's `::first-line`, if it starts one: then it's laid out in that and its own. Or how much of its
    /// width its first line is indented (see [`FirstLine`]).
    pub(crate) first: Option<Box<FirstLine>>,
}

impl Leaf {
    /// The inline content it was made from.
    pub(crate) fn run(&self) -> Run {
        Run::kept(self.nodes, self.rare.as_ref().map_or(How::WHOLE, |r| r.how))
    }

    /// Its owner's `text-fit`: how its lines are scaled to their width.
    pub(crate) fn fit(&self) -> Option<crate::text::TextFit> {
        self.rare.as_ref()?.fit
    }

    /// See [`LeafContent::floats`].
    pub(crate) fn floats(&self) -> Option<&Arc<[u32]>> {
        self.rare.as_ref()?.floats.as_ref()
    }

    /// See [`LeafContent::sides`].
    pub(crate) fn sides(&self) -> Option<&Arc<[Side]>> {
        self.rare.as_ref()?.sides.as_ref()
    }

    /// See [`LeafContent::moves`].
    pub(crate) fn moves(&self) -> Option<&Arc<[Move]>> {
        self.rare.as_ref()?.moves.as_ref()
    }

    /// Its paragraph `p`, just laid out in lines with `room`, with the edges of its inline elements where they go, and what
    /// moves off its line moved.
    fn sided(&self, mut p: Arc<Paragraph>, room: f32) -> Arc<Paragraph> {
        if let Some(sides) = self.sides() {
            p = visual::place(p, &self.content.text, &self.content.runs, self.base_rtl, sides);
        }
        match self.moves() {
            Some(moves) => moves::place(p, moves, room),
            None => p,
        }
    }

    /// See [`LeafContent::held`].
    pub(crate) fn held(&self) -> Option<&Arc<[u32]>> {
        self.rare.as_ref()?.held.as_ref()
    }

    /// Where floats beside it narrow its lines, as the last pass laid it out.
    pub(crate) fn bands(&self) -> Option<&Arc<[Band]>> {
        self.rare.as_ref()?.bands.as_ref()
    }

    /// See [`LeafContent::first`].
    pub(crate) fn first(&self) -> Option<&FirstLine> {
        self.rare.as_ref()?.first.as_deref()
    }

    /// Its lines as `params` has them, beside `bands`, for something asked of them rather than to be painted.
    pub(crate) fn laid(&mut self, engine: &mut TextEngine, params: &ParagraphParams, bands: &[Band]) -> Arc<Paragraph> {
        if let Some(p) = self.first_lines(engine, params, bands, false) {
            return p;
        }
        let (text, runs) = (&self.content.text, &self.content.runs);
        let p = if bands.is_empty() {
            engine.layout_unaligned(text, runs, params).0
        } else {
            engine.layout_around(text, runs, params, bands)
        };
        self.sided(p, moves::room(params))
    }

    pub(crate) fn params(&self, width: Option<f32>, align: crate::text::TextAlign) -> ParagraphParams {
        ParagraphParams {
            width,
            wrap: self.wrap && width.is_some(),
            break_words: self.words.breaks,
            align,
            metrics: self.metrics,
            base_rtl: Some(self.base_rtl),
            max_lines: self.max_lines,
            fit: self.fit(),
            wrap_style: self.wrap_style,
        }
    }

    /// Its paragraph laid out in `rect`, and the alignment still to apply to its lines (see
    /// [`TextLayout::shift`]).
    pub(crate) fn paragraph(
        &mut self,
        engine: &mut TextEngine,
        rect: Rect,
    ) -> (Arc<Paragraph>, crate::text::TextAlign) {
        let width = rect.w + 1e-3;
        if self.first().is_some() {
            let params = self.params(Some(width), self.align);
            let bands = self.bands().cloned();
            if let Some(p) = self.first_lines(engine, &params, bands.as_deref().unwrap_or(&[]), true) {
                return (p, crate::text::TextAlign::Left);
            }
        }
        let (p, align) = self.set_in(engine, rect, width);
        (self.sided(p, rect.w), align)
    }

    /// [`Leaf::paragraph`] `width` wide, as the line breaker has it.
    fn set_in(&mut self, engine: &mut TextEngine, rect: Rect, width: f32) -> (Arc<Paragraph>, crate::text::TextAlign) {
        if let Some(bands) = self.bands() {
            let params = self.params(Some(width), self.align);
            let p = engine.layout_around(&self.content.text, &self.content.runs, &params, bands);
            return (p, crate::text::TextAlign::Left);
        }
        if let Some(p) = self.fitting(engine, Some(width)).cloned() {
            // Text spread across its width (a ruby's, by `ruby-align`) is spread here: placing its lines moves
            // them whole.
            if self.align.distributes() {
                let spread = crate::text::align_paragraph(&p, &self.content.text, Some(width), self.align);
                return (Arc::new(spread), crate::text::TextAlign::Left);
            }
            return (p, self.align);
        }
        let mut params = self.params(Some(width), self.align);
        self.cached = true;
        let laid = engine.layout_unaligned(&self.content.text, &self.content.runs, &params);
        // Text fitted to its box is as it's measured (fitted to the width alone) unless that's taller than the
        // box: then it's fitted to the box's height too. (Not with inline boxes, placed as it's measured.)
        let room = if rect.h > 0.0 {
            self.rare.as_ref().and_then(|r| r.room).unwrap_or(rect.h)
        } else {
            0.0
        };
        if let Some(fit) = &mut params.fit
            && fit.lines == crate::text::FitLines::Box
            && room > 0.0
            && laid.0.height > room + 1e-3
            && self.content.runs.iter().all(|r| r.inline_box.is_none())
        {
            fit.height = Some(room);
            return engine.layout_unaligned(&self.content.text, &self.content.runs, &params);
        }
        laid
    }

    /// Its unwrapped paragraph, if that's how it's laid out at `limit` (or unwrapped): when it doesn't wrap, or
    /// fits unbroken, as [`TextEngine`] has it.
    pub(crate) fn fitting(&mut self, engine: &mut TextEngine, limit: Option<f32>) -> Option<&Arc<Paragraph>> {
        // Beside floats, its lines are wherever they leave room: never the unwrapped ones as they are. Nor are they with
        // a first line of its own style, laid out apart.
        if let Some(rare) = &self.rare
            && (rare.first.is_some() || rare.bands.is_some() && limit.is_some())
        {
            return None;
        }
        if self.unwrapped.is_none() {
            let (text, runs, metrics) = (&self.content.text, &self.content.runs, self.metrics);
            self.unwrapped = Some(if self.fresh {
                let free = |p: &Option<Arc<Paragraph>>| {
                    p.as_ref()
                        .is_some_and(|p| Arc::strong_count(p) == 1 && Arc::weak_count(p) == 0)
                };
                let reuse = self.retired.iter_mut().find(|p| free(p)).and_then(Option::take);
                engine
                    .unwrapped_fresh(text, runs, metrics, Some(self.base_rtl), reuse)
                    .map(|p| (None, p))
            } else {
                self.cached = true;
                engine
                    .unwrapped(text, runs, metrics, Some(self.base_rtl))
                    .map(|(key, p)| (Some(key), p))
            });
            if let Some(Some((_, p))) = &self.unwrapped {
                self.unwrapped_size = (p.content_width, p.height, p.lines.len() as u32);
            }
        }
        let p = &self.unwrapped.as_ref()?.as_ref()?.1;
        let (width, _, lines) = self.unwrapped_size;
        let fits = !self.wrap || limit.is_none_or(|l| crate::text::fits_unbroken(l, width));
        // More lines than its clamp keeps (lines it breaks itself) are laid out clamped instead, and lines
        // fitted to a width are as that width has them.
        let kept = self.max_lines.is_none_or(|m| lines <= u32::from(m));
        let fitted = self.fit().is_some() && limit.is_some();
        (fits && kept && !fitted).then_some(p)
    }

    /// The content width and height of its unwrapped paragraph, if that's how it's laid out unwrapped (see
    /// [`Leaf::fitting`]).
    pub(crate) fn unwrapped_size(&mut self, engine: &mut TextEngine) -> Option<(f32, f32)> {
        self.fitting(engine, None)?;
        Some((self.unwrapped_size.0, self.unwrapped_size.1))
    }

    /// Lets the engine forget its paragraph: it's laid out no more (unless another leaf has it). A flex row's
    /// text was measured from the cache as the row was laid out (see [`Walk::flex_text`]).
    pub(crate) fn forget(&self, engine: &mut TextEngine) {
        if self.first().is_some() {
            return;
        }
        match &self.unwrapped {
            Some(Some((Some(key), p))) => engine.forget_unwrapped(*key, p),
            _ if self.fresh && !self.cached && self.place.is_none() => {}
            _ => engine.forget(
                &self.content.text,
                &self.content.runs,
                self.metrics,
                Some(self.base_rtl),
            ),
        }
    }

    /// Takes new content, dropping what was measured of the old, and keeping the old in `spare` to fill again.
    pub(crate) fn set(&mut self, mut c: LeafContent, spare: &mut VecDeque<Arc<InlineText>>) {
        // Where its box had room for it and where floats left it stay until it's laid out again.
        let old = self.rare.take();
        let how = old.as_ref().map_or(How::WHOLE, |r| r.how);
        self.rare = Rare::of(&mut c, how);
        if let Some(old) = old
            && (old.room.is_some() || old.bands.is_some())
        {
            let rare = self.rare.get_or_insert_default();
            (rare.room, rare.bands) = (old.room, old.bands);
        }
        keep_spare(spare, std::mem::replace(&mut self.content, c.content));
        self.wrap = c.wrap;
        self.words = c.words;
        self.align = c.align;
        self.metrics = c.metrics;
        self.base_rtl = c.base_rtl;
        self.max_lines = c.max_lines;
        self.wrap_style = c.wrap_style;
        self.min_content = None;
        if let Some(Some((_, p))) = self.unwrapped.take() {
            self.retired.rotate_right(1);
            self.retired[0] = Some(p);
        }
        self.fresh = true;
        self.cached = false;
        self.cache = Measures::NONE;
        #[cfg(feature = "math")]
        {
            self.stretched = false;
        }
    }

    /// Takes where floats narrow its lines (see [`Leaf::bands`]), and says whether that's elsewhere than before.
    pub(crate) fn set_bands(&mut self, bands: &[Band]) -> bool {
        if self.bands().map_or(&[][..], |b| b) == bands {
            return false;
        }
        if bands.is_empty() {
            if let Some(rare) = &mut self.rare {
                rare.bands = None;
            }
        } else {
            self.rare.get_or_insert_default().bands = Some(bands.into());
        }
        true
    }

    /// Takes the sizes of the inline boxes in its text, in the text's order, dropping what was measured if they
    /// changed.
    pub(crate) fn set_boxes(&mut self, boxes: &[InlineBox], sized: &mut SizedBoxes) {
        if let Some(first) = self.rare.as_mut().and_then(|r| r.first.as_mut()) {
            first.set_boxes(boxes);
        }
        let now = self.content.runs.iter().filter_map(|r| r.inline_box.as_deref());
        if now.eq(boxes.iter()) {
            return;
        }
        match boxes {
            &[size] if self.content.is_box() => sized.sized(&mut self.content, size),
            _ => {
                let runs = Arc::make_mut(&mut self.content).runs.iter_mut();
                for (b, &size) in runs.filter_map(|r| r.inline_box.as_deref_mut()).zip(boxes) {
                    *b = size;
                }
            }
        }
        // Laid out afresh at each new size, as new text is (see `Leaf::fitting`), rather than kept in the cache.
        self.min_content = None;
        self.unwrapped = None;
        self.fresh = true;
        self.cache = Measures::NONE;
    }

    /// Where its text laid out `width` wide puts its inline boxes: each one's left edge and baseline from the top
    /// left of the text, in the text's order (a right-to-left line has them in the other).
    pub(crate) fn places(&mut self, engine: &mut TextEngine, width: f32, out: &mut Vec<crate::flow::Point<f32>>) {
        let (p, align) = self.paragraph(engine, Rect::new(0.0, 0.0, width, 0.0));
        // In the text's order, which is the lines' unless right-to-left text reorders them: only then are they sorted,
        // so that laying out again allocates nothing.
        let start = out.len();
        let down = self.down();
        let moved = if down < 0.0 { self.moved(width) } else { Vec::new() };
        let at = |g: &crate::text::Glyph, shift: f32| crate::flow::Point {
            x: g.x + shift,
            y: g.y - 2.0 * moves::moved_at(&moved, g.cluster as usize).1,
        };
        let mut last = None;
        let mut sorted = true;
        for line in &p.lines {
            let shift = line.shift(width + 1e-3, align);
            for g in &p.glyphs[line.glyphs.clone()] {
                if g.glyph == crate::text::INLINE_BOX {
                    sorted &= last.replace(g.cluster) <= Some(g.cluster);
                    out.push(at(g, shift));
                }
            }
        }
        if !sorted {
            out.truncate(start);
            let mut found = Vec::new();
            for line in &p.lines {
                let shift = line.shift(width + 1e-3, align);
                for g in &p.glyphs[line.glyphs.clone()] {
                    if g.glyph == crate::text::INLINE_BOX {
                        found.push((g.cluster, at(g, shift)));
                    }
                }
            }
            found.order_by_key(|f| f.0);
            out.extend(found.iter().map(|f| f.1));
        }
    }

    /// The box that span `span` of its text takes, laid out `width` wide beside `bands`, as the containing block
    /// of an absolutely positioned box in it: from where its first line's part starts to where its last line's
    /// ends, across its lines' heights. `None` for one with no text, which has no box to hold anything.
    pub(crate) fn span_area(
        &mut self,
        engine: &mut TextEngine,
        width: f32,
        bands: &[Band],
        span: usize,
    ) -> Option<crate::flow::Rect<f32>> {
        // Of its own spans, without what styles its first line.
        let own = self.first().map_or(&self.content, |f| &f.rest);
        let range = own.spans.get(span)?.range.clone();
        let moved = self.moved(width);
        let by = moves::moved_span(&moved, &own.spans, span);
        let params = self.params(Some(width + 1e-3), crate::text::TextAlign::Left);
        let p = self.laid(engine, &params, bands);
        // Each line it's on, and how far across that line its part reaches.
        // Its glyphs' own `position: relative` doesn't move its box, but its own and that of those around it do.
        let mut parts = p.lines.iter().filter_map(|line| {
            let shift = line.shift(width + 1e-3, self.align) + by.0;
            let glyphs = p.glyphs[line.glyphs.clone()].iter();
            let mine = glyphs.filter(|g| range.contains(&(g.cluster as usize)));
            let (left, right) = mine.fold((f32::INFINITY, f32::NEG_INFINITY), |(l, r), g| {
                let x = g.x + shift - moves::moved_at(&moved, g.cluster as usize).0;
                (l.min(x), r.max(x + g.advance))
            });
            (left <= right).then_some((line, left, right))
        });
        let (first, start, first_end) = parts.next()?;
        let (last, last_start, end) = parts.next_back().unwrap_or((first, start, first_end));
        // Its start is the first part's, and its end the last's, at the right in right-to-left text.
        let (left, right) = if first.rtl {
            (last_start, first_end)
        } else {
            (start, end)
        };
        Some(crate::flow::Rect {
            left,
            right: right.max(left),
            top: first.top + by.1 * self.down(),
            bottom: last.top + last.height + by.1 * self.down(),
        })
    }

    /// The line a float or a positioned box at byte `at` of the text is met in, laid out `width` wide beside
    /// `bands`: the one the text before it ends on, or the next after a line break.
    pub(crate) fn line_at(&mut self, engine: &mut TextEngine, width: f32, bands: &[Band], at: usize) -> LineAt {
        let params = self.params(Some(width + 1e-3), crate::text::TextAlign::Left);
        let p = self.laid(engine, &params, bands);
        let before = self.content.text[..at].trim_end_matches(' ');
        let fresh = before.is_empty() || before.ends_with('\n');
        let line = if fresh {
            p.lines.iter().find(|l| l.range.start >= before.len())
        } else {
            p.lines.iter().rev().find(|l| l.range.start < before.len())
        };
        let Some(line) = line else {
            // After a line break that ends the text, or a line that a clamp left out.
            return LineAt {
                top: p.height,
                bottom: p.height,
                used: 0.0,
                room: width,
                x: if self.base_rtl { width } else { 0.0 },
                rtl: self.base_rtl,
                fresh: true,
            };
        };
        // How far the text before it reaches along the line, spaces and all.
        let reach: f32 = if fresh {
            0.0
        } else {
            let glyphs = p.glyphs[line.glyphs.clone()].iter();
            glyphs.filter(|g| (g.cluster as usize) < at).map(|g| g.advance).sum()
        };
        let start = line.x + line.shift(width + 1e-3, self.align);
        let x = if line.rtl {
            start + line.width - reach
        } else {
            start + reach
        };
        let used = if fresh {
            0.0
        } else if !self.wrap {
            // What comes after the float is on its line too.
            line.width
        } else {
            // So is what comes after it in an element whose text doesn't wrap.
            let runs = self.content.runs.iter().skip_while(|r| r.range.end <= at);
            let end = runs
                .take_while(|r| r.spacing.nowrap)
                .last()
                .map_or(before.len(), |r| r.range.end);
            let glyphs = p.glyphs[line.glyphs.clone()].iter();
            glyphs.filter(|g| (g.cluster as usize) < end).map(|g| g.advance).sum()
        };
        LineAt {
            top: line.top,
            bottom: line.top + line.height,
            used,
            room: width - line.inset[0] - line.inset[1],
            x,
            rtl: line.rtl,
            fresh,
        }
    }

    /// The bottom of its last line laid out `width` wide, from its top; 0 with no lines.
    pub(crate) fn text_bottom(&mut self, engine: &mut TextEngine, width: f32) -> f32 {
        let (p, _) = self.paragraph(engine, Rect::new(0.0, 0.0, width, 0.0));
        p.lines.last().map_or(0.0, |l| l.top + l.height)
    }

    /// How far down a content box as big as `room` its text starts, as `align-items` places a flex row's lone item.
    pub(crate) fn lowered(&mut self, engine: &mut TextEngine, room: crate::flow::Size<f32>) -> f32 {
        match self.place.and_then(|p| p.align).filter(|a| *a != Before::None) {
            Some(before) => before.share() * (room.height - self.text_bottom(engine, room.width)),
            None => 0.0,
        }
    }

    /// The first and last baselines of its text laid out `width` wide, from its top; `None` with no lines.
    pub(crate) fn baselines(&mut self, engine: &mut TextEngine, width: f32) -> Option<(f32, f32)> {
        let (p, _) = self.paragraph(engine, Rect::new(0.0, 0.0, width, 0.0));
        Some((p.lines.first()?.baseline, p.lines.last()?.baseline))
    }

    /// The top and bottom of each of its lines laid out `width` wide, from its top, into `out`.
    pub(crate) fn lines(&mut self, engine: &mut TextEngine, width: f32, out: &mut Vec<(f32, f32)>) {
        let (p, _) = self.paragraph(engine, Rect::new(0.0, 0.0, width, 0.0));
        out.extend(p.lines.iter().map(|l| (l.top, l.top + l.height)));
    }

    /// Its size given `known` and `avail`. Only the width when `width_only` (a width `ruin::flow` asks for alone): at a
    /// min-content width, its widest word, without wrapping it there for a height nobody reads.
    pub(crate) fn measure(
        &mut self,
        engine: &mut TextEngine,
        known: crate::flow::Size<Option<f32>>,
        avail: crate::flow::Size<AvailableSpace>,
        width_only: bool,
        bands: &[Band],
    ) -> crate::flow::Size<f32> {
        if let (Some(width), Some(height)) = (known.width, known.height) {
            return crate::flow::Size { width, height };
        }
        // Beside floats, its lines are as the room they leave has them, laid out afresh.
        if !bands.is_empty()
            && !width_only
            && let (Some(w), _) | (None, AvailableSpace::Definite(w)) = (known.width, avail.width)
        {
            let params = self.params(Some(w), self.align);
            let height = match self.first_lines(engine, &params, bands, false) {
                Some(p) => p.height,
                None => {
                    engine
                        .measure_around(&self.content.text, &self.content.runs, &params, bands)
                        .1
                }
            };
            return crate::flow::Size {
                width: known.width.unwrap_or(w),
                height: known.height.unwrap_or(height),
            };
        }
        // Text that wraps to fit the room there is takes all of it (as CSS fit-content is), not its widest line's
        // width. A flex row's lone item does by a width that's known too, as flex layout makes it that wide.
        if self.wrap
            && (self.place.is_some() || known.width.is_none() && self.fit().is_none())
            && let (Some(w), _) | (None, AvailableSpace::Definite(w)) = (known.width, avail.width)
        {
            // Most text fits as it is, unwrapped.
            let outdented = known.width.is_none() && self.outdented();
            let fits = |p: &&Arc<Paragraph>| p.content_width <= w && !outdented;
            if let Some(p) = self.fitting(engine, Some(w)).filter(fits) {
                return crate::flow::Size {
                    width: known.width.unwrap_or(p.content_width),
                    height: known.height.unwrap_or(p.height),
                };
            }
            let width = self.flex_width(engine, w);
            // `w` may be the width its box is set to, narrower than its widest word: that's where its lines break.
            let height = match width_only {
                true => 0.0,
                false if self.place.is_some() => self.measured(engine, Some(width)).1,
                false => self.measured(engine, Some(w)).1,
            };
            return crate::flow::Size {
                width: known.width.unwrap_or(width),
                height: known.height.unwrap_or(height),
            };
        }
        // Text that doesn't wrap is measured unwrapped, unless its line is fitted to the width.
        let limit = if !self.wrap && self.fit().is_none() {
            None
        } else {
            match (known.width, avail.width) {
                (Some(w), _) | (None, AvailableSpace::Definite(w)) => Some(w),
                (None, AvailableSpace::MinContent) => {
                    let w = self.min_content(engine);
                    if width_only {
                        return crate::flow::Size {
                            width: w,
                            height: known.height.unwrap_or(0.0),
                        };
                    }
                    Some(w)
                }
                (None, AvailableSpace::MaxContent) => None,
            }
        };
        let (mut w, h) = self.measured(engine, limit);
        // Shrunk to fit room narrower than its longest word, it's as wide as that word, which overflows the room.
        if known.width.is_none() && self.wrap && (limit.is_some_and(|l| w >= l) || self.outdented()) {
            w = w.max(self.min_content(engine));
        }
        crate::flow::Size {
            width: known.width.unwrap_or(w),
            height: known.height.unwrap_or(h),
        }
    }

    /// How wide the text is where there's room for `width` (CSS fit-content): its max-content width, shrunk to the
    /// room but not past its min-content width.
    pub(crate) fn flex_width(&mut self, engine: &mut TextEngine, width: f32) -> f32 {
        let mut max = self.measured(engine, None).0;
        if self.outdented() {
            max = max.max(self.min_content(engine));
        }
        if max <= width {
            return max;
        }
        width.max(self.min_content(engine)).min(max)
    }

    /// Whether its first line starts before its box does, by a negative `text-indent` or margin: a later line can be wider
    /// than all of the text on one.
    fn outdented(&self) -> bool {
        let content = self.first().map_or(&self.content, |f| &f.rest);
        content.runs.first().is_some_and(|r| r.edges[0] < 0.0)
    }

    /// The size of the text wrapped at `limit` (or not wrapped), remembering the last few.
    pub(crate) fn measured(&mut self, engine: &mut TextEngine, limit: Option<f32>) -> (f32, f32) {
        if let Some(p) = self.fitting(engine, limit) {
            return (limit.map_or(p.content_width, |l| p.content_width.min(l)), p.height);
        }
        match self.cache.get(limit) {
            Some(size) => size,
            None if self.first().is_some() => {
                // As it's painted at a width, so that it's laid out once for both.
                let align = limit.map_or(crate::text::TextAlign::Left, |_| self.align);
                let params = self.params(limit, align);
                let p = self.first_lines(engine, &params, &[], false).unwrap_or_default();
                let w = limit.map_or(p.content_width, |l| p.content_width.min(l));
                self.cache.put(limit, w, p.height);
                (w, p.height)
            }
            None => {
                self.cached = true;
                let (content_width, height) = engine.measure(
                    &self.content.text,
                    &self.content.runs,
                    &self.params(limit, crate::text::TextAlign::Left),
                );
                let w = limit.map_or(content_width, |l| content_width.min(l));
                self.cache.put(limit, w, height);
                (w, height)
            }
        }
    }

    /// Its width unwrapped, when its min-content width is surely no more: `None` where a line it breaks into may be
    /// wider than it was in the whole (one that ends with a hyphen, say, or beside a space drawn in), or isn't known.
    pub(crate) fn unbroken(&mut self, engine: &mut TextEngine) -> Option<f32> {
        let content = &self.content;
        let grows = |r: &TextRun| {
            r.spaces != crate::text::SpaceHandling::Hang
                || r.spacing.nowrap
                || r.letter_spacing < 0.0
                || r.spacing.word < 0.0
                || r.spacing.standing == crate::text::Standing::Combined
                || r.inline_box.is_some()
        };
        let plain = !self.wrap
            || !self.outdented()
                && !content.runs.iter().any(grows)
                && crate::text::breaks_as_one(&content.runs)
                && (content.text.is_ascii() || !content.text.contains('\u{ad}'));
        if !plain || self.fit().is_some() {
            return None;
        }
        Some(self.fitting(engine, None)?.content_width)
    }

    pub(crate) fn min_content(&mut self, engine: &mut TextEngine) -> f32 {
        if let Some(w) = self.min_content {
            return w;
        }
        if self.first().is_some() {
            // Each word on a line of its own.
            let mut params = self.params(self.wrap.then_some(0.0), crate::text::TextAlign::Left);
            if self.words.clusters {
                params.break_words = crate::text::BreakWords::Anywhere;
            }
            let p = self.first_lines(engine, &params, &[], false).unwrap_or_default();
            self.min_content = Some(p.content_width);
            return p.content_width;
        }
        // A line that starts before the box may hold more than one word in no room at all: each word is taken by itself,
        // and the first is as much narrower.
        if self.wrap && self.outdented() {
            let mut runs = self.content.runs.clone();
            let by = std::mem::take(&mut runs[0].edges[0]);
            let mut params = self.params(Some(0.0), crate::text::TextAlign::Left);
            if self.words.clusters {
                params.break_words = crate::text::BreakWords::Anywhere;
            }
            let p = engine.layout_shared(&self.content.text, &runs, &params);
            let wide = |(i, l): (usize, &Line)| if i == 0 { l.width + by } else { l.width };
            let w = p.lines.iter().enumerate().map(wide).fold(0.0, f32::max);
            self.min_content = Some(w);
            return w;
        }
        // One box and nothing else is as wide as it is.
        if let [run] = &self.content.runs[..]
            && let Some(b) = run.inline_box.as_deref()
            && self.content.text.len() == run.range.len()
        {
            let w = (run.edges[0] + b.width + run.edges[1]).max(0.0);
            self.min_content = Some(w);
            return w;
        }
        // Its widest word, as its unwrapped paragraph has it: one word is as wide as the whole text.
        let one = !self.words.clusters && crate::text::one_word(self.content.text.as_bytes(), &self.content.runs);
        if self
            .content
            .runs
            .iter()
            .all(|r| r.spaces == crate::text::SpaceHandling::Hang && !r.spacing.nowrap)
            // A line broken at a soft hyphen is as wide as its hyphen makes it, and one may break beside an inline box.
            && (one || !self.content.text.contains(['\u{ad}', '\u{fffc}']))
            && (self.words.clusters || crate::text::breaks_as_one(&self.content.runs))
            && self.fitting(engine, None).is_some()
            && let Some(Some((_, p))) = &self.unwrapped
        {
            let text = &self.content.text;
            let w = if one {
                Some(p.content_width)
            } else if self.words.clusters {
                Some(crate::text::widest_cluster(text, p))
            } else {
                crate::text::widest_word(text, &self.content.runs, p)
            };
            if let Some(w) = w {
                self.min_content = Some(w);
                return w;
            }
        }
        self.cached = true;
        let w = min_content_width(engine, &self.content, self.metrics, self.words, self.base_rtl);
        self.min_content = Some(w);
        w
    }
}

#[cfg(feature = "math")]
impl Leaf {
    /// Its text as a formula has it, unwrapped: as it is, or its one character drawn at size `to` when the font has
    /// a way to, which is how it's then laid out until it's asked again.
    pub(crate) fn math_token(&mut self, engine: &mut TextEngine, to: Option<boxes::Stretched>) -> boxes::Token {
        // From its own shape, whatever it was stretched to before.
        let before = std::mem::take(&mut self.stretched)
            .then(|| self.unwrapped.take())
            .flatten();
        self.min_content = None;
        self.cache = Measures::NONE;
        let plain = match self.fitting(engine, None) {
            Some(p) => p.clone(),
            // Text the engine keeps no unwrapped paragraph of (right to left, or changed).
            None => {
                let params = self.params(None, crate::text::TextAlign::Left);
                let (p, _) = engine.layout_unaligned(&self.content.text, &self.content.runs, &params);
                self.hold(p.clone());
                p
            }
        };
        let one = match &plain.glyphs[..] {
            &[g] if g.glyph != crate::text::INLINE_BOX => Some(g),
            _ => None,
        };
        let baseline = plain.lines.first().map_or(0.0, |l| l.baseline);
        // A thin space in an `mtext` is there to be seen: it isn't left out as one at the end of a line is.
        let ends = plain.glyphs.iter().map(|g| g.x + g.advance);
        let mut token = boxes::Token {
            width: ends.fold(plain.content_width, f32::max),
            ascent: baseline,
            descent: plain.height - baseline,
            ..boxes::Token::default()
        };
        let Some(g) = one else { return token };
        let math = engine.glyph_math(g.font, g.glyph);
        (token.italic, token.accent) = (math.italic * g.size, math.accent.map(|a| a * g.size));
        let Some(to) = to else { return token };
        let Some(shape) = engine.stretch_glyph(g.font, g.glyph, g.size, to.target, to.vertical) else {
            return token;
        };
        let drop = to
            .lean
            .map_or(0.0, |lean| 0.5 * ((shape.ascent - shape.descent) - lean));
        let p = shape.paragraph(g.font, g.size, g.style, self.content.text.len(), drop);
        // The same shape as before keeps its paragraph, so that nothing after layout takes it for another.
        let p = match before {
            Some(Some((_, old))) if old.glyphs == p.glyphs && old.height == p.height => old,
            _ => Arc::new(p),
        };
        self.hold(p);
        self.stretched = true;
        boxes::Token {
            width: shape.width,
            ascent: shape.ascent - drop,
            descent: shape.descent + drop,
            italic: shape.italic,
            // In the middle of a character as wide as something else is.
            accent: token.accent.filter(|_| to.vertical),
        }
    }

    /// Lays its text out unwrapped as `p`, made for it alone.
    fn hold(&mut self, p: Arc<Paragraph>) {
        self.unwrapped_size = (p.content_width, p.height, p.lines.len() as u32);
        self.unwrapped = Some(Some((None, p)));
    }
}

/// The min-content width of `content`, worked out afresh: its widest word, or with `words.clusters` its widest
/// cluster, which is as wide as its lines are at no width when they break anywhere.
pub(crate) fn min_content_width(
    engine: &mut TextEngine,
    content: &InlineText,
    metrics: crate::text::LineMetrics,
    words: Words,
    base_rtl: bool,
) -> f32 {
    if !words.clusters {
        return engine.min_content_width(&content.text, &content.runs, metrics, Some(base_rtl));
    }
    let params = ParagraphParams {
        width: Some(0.0),
        wrap: true,
        break_words: crate::text::BreakWords::Anywhere,
        align: crate::text::TextAlign::Left,
        metrics,
        base_rtl: Some(base_rtl),
        max_lines: None,
        fit: None,
        wrap_style: Default::default(),
    };
    engine.measure(&content.text, &content.runs, &params).0
}
