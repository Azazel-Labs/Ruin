//! What a plain row and a plain column have alike: a few items one after another that fit, sized by their content or by
//! set lengths, and nothing about them that takes more working out. Most of the rows in lists, menus and cards are one,
//! and most of the cards.
//!
//! Both come out as the whole algorithm has them, to the bit, the numbers worked out in the same order; the whole
//! algorithm runs several times as much code, which has to be fetched again for each that's laid out between other
//! things.

use super::*;
use crate::flow::CompactLength;

/// The most items a plain row or column has.
pub(super) const MOST: usize = 8;

/// What isn't set.
const AUTO: usize = CompactLength::AUTO_TAG;
/// What's set in pixels.
const LENGTH: usize = CompactLength::LENGTH_TAG;

#[cfg(test)]
thread_local! {
    /// Lays everything out with the whole algorithm, as the tests do to compare.
    pub(crate) static THE_LONG_WAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How many rows were laid out the short way.
    pub(crate) static PLAIN_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How many columns were.
    pub(crate) static PLAIN_COLUMNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether every one of `l` is a `tag`.
#[inline(always)]
fn all<const N: usize>(l: [CompactLength; N], tag: usize) -> bool {
    l.iter().fold(0, |odd, l| odd | (l.tag() ^ tag)) == 0
}

/// `r` in pixels, if that's what it's set in.
#[inline(always)]
fn pixels(r: Rect<CompactLength>) -> Option<Rect<f32>> {
    all([r.left, r.right, r.top, r.bottom], LENGTH).then(|| r.map(CompactLength::value))
}

/// A plain container, its width known.
pub(super) struct Container {
    /// How many items it has.
    pub count: usize,
    /// Its width, its padding and border in it.
    pub outer_width: f32,
    /// Its height, if it's known before its items'.
    pub outer_height: Option<f32>,
    /// Its borders' widths.
    pub border: Rect<f32>,
    /// Its padding and border.
    pub inset: Rect<f32>,
    /// Between two of its items.
    pub gap: f32,
    /// Where its items go across it, if they don't say.
    pub align_items: AlignItems,
    /// Where the room its items leave goes.
    pub justify: JustifyContent,
}

impl Container {
    /// `node`, if it may be plain, going `direction`, which is its style's.
    #[inline(always)]
    pub(super) fn of(
        tree: &impl LayoutFlexboxContainer,
        node: NodeId,
        inputs: &LayoutInput,
        direction: FlexDirection,
    ) -> Option<Self> {
        let outer_width = inputs.known_dimensions.width?;
        let count = tree.child_count(node);
        if count > MOST || count == 0 || tree.notes_flex_lines(node) {
            return None;
        }
        let style = tree.get_flexbox_container_style(node);
        let (size, min, max) = (style.size(), style.min_size(), style.max_size());
        let gap = style.gap().main(direction).into_raw();
        let overflow = style.overflow();
        // A line as wide as its column, whose width is known, has nowhere else to be.
        let aligned = direction == FlexDirection::Column
            || matches!(
                style.align_content().keyword,
                AlignContentKeyword::Normal | AlignContentKeyword::Stretch
            );
        if !aligned
            || style.flex_wrap().is_multi_line()
            || style.direction() != Direction::Ltr
            || style.aspect_ratio().is_some()
            || style.contain().suppresses_baseline()
            || overflow.x == Overflow::Scroll
            || overflow.y == Overflow::Scroll
            || !all(
                [min.width, min.height, max.width, max.height].map(LengthPercentageAuto::into_raw),
                AUTO,
            )
            || gap.tag() != LENGTH
        {
            return None;
        }
        let padding = pixels(style.padding().map(|l| l.into_raw()))?;
        let border = pixels(style.border().map(|l| l.into_raw()))?;
        let justify = match style.justify_content() {
            JustifyContent {
                keyword: AlignContentKeyword::Normal,
                ..
            } => JustifyContent::FLEX_START,
            justify_content => justify_content,
        };
        let edges = padding.sum_axes() + border.sum_axes();
        let outer_height = match (inputs.known_dimensions.height, inputs.sizing_mode) {
            (Some(height), _) => Some(height),
            (None, SizingMode::ContentSize) => None,
            (None, SizingMode::InherentSize) => {
                let height = size.height.into_raw();
                match height.tag() {
                    AUTO => None,
                    LENGTH if style.box_sizing() == BoxSizing::ContentBox => {
                        Some((height.value() + edges.height).max(edges.height))
                    }
                    LENGTH => Some(height.value().max(edges.height)),
                    _ => return None,
                }
            }
        };
        Some(Self {
            count,
            outer_width,
            outer_height,
            border,
            inset: padding + border,
            gap: gap.value(),
            align_items: style.align_items(),
            justify,
        })
    }

    /// Its size, if that's what's asked for and it's known without its items.
    #[inline(always)]
    pub(super) fn known(&self, inputs: &LayoutInput) -> Option<LayoutOutput> {
        if inputs.run_mode != RunMode::ComputeSize {
            return None;
        }
        let height = match self.outer_height {
            None if inputs.axis == RequestedAxis::Horizontal => 0.0,
            height => height?,
        };
        Some(LayoutOutput::from_outer_size(Size {
            width: self.outer_width,
            height,
        }))
    }

    /// Its layout, once its items have theirs.
    #[inline(always)]
    pub(super) fn laid_out(&self, size: Size<f32>, baselines: Baselines, candidates: OofCandidates) -> LayoutOutput {
        let mut output = LayoutOutput::from_sizes_and_baselines(size, baselines);
        output.oof_candidates = candidates;
        output.oof_positioning_area = Some(OofPositioningArea {
            size: size - self.border.sum_axes(),
            offset: Point {
                x: self.border.left,
                y: self.border.top,
            },
        });
        output
    }
}

/// What's known of an item from its style, and then from one step to the next.
#[derive(Clone, Copy)]
pub(super) struct Item {
    /// How big it is, as far as that's known yet.
    pub size: Size<f32>,
    /// What it's set to, its padding and border in it.
    pub set: Size<Option<f32>>,
    /// The least its style lets it be along the way the items go.
    pub least: Option<f32>,
    /// Whether it scrolls what doesn't fit it (`hidden` too), across and down.
    pub scrolls: Point<bool>,
    /// Its padding.
    pub padding: Rect<f32>,
    /// Its borders' widths.
    pub border: Rect<f32>,
    /// Its margins.
    pub margin: Rect<f32>,
    /// Its share of the room that's left.
    pub grow: f32,
    /// Its share of the room that's lacking.
    pub shrink: f32,
    /// Where it goes across its container.
    pub align: AlignItemsKeyword,
    /// Whether it's as wide as its content where it has room for it: `fit-content`.
    pub fits: bool,
    /// Whether it's a control, whose own width gives way to a column's.
    pub gives_way: bool,
}

impl Item {
    /// No item.
    pub(super) const NONE: Item = Item {
        size: Size::ZERO,
        set: Size::NONE,
        least: None,
        scrolls: Point { x: false, y: false },
        padding: Rect::ZERO,
        border: Rect::ZERO,
        margin: Rect::ZERO,
        grow: 0.0,
        shrink: 0.0,
        align: AlignItemsKeyword::Stretch,
        fits: false,
        gives_way: false,
    };

    /// `child` in a container that goes `direction`, if it's plain.
    #[inline(always)]
    pub(super) fn of(
        tree: &impl LayoutFlexboxContainer,
        child: NodeId,
        align_items: AlignItems,
        direction: FlexDirection,
    ) -> Option<Self> {
        const FIT_CONTENT: usize = CompactLength::FIT_CONTENT_KEYWORD_TAG;
        let column = direction == FlexDirection::Column;
        let style = tree.get_flexbox_child_style(child);
        let (size, min, max, basis) = (style.size(), style.min_size(), style.max_size(), style.flex_basis());
        let overflow = style.overflow();
        let align = resolve_normal_alignment(style.align_self().unwrap_or(align_items));
        let placed = match style.position() {
            Position::Static => true,
            Position::Relative => {
                let inset = style.inset().map(LengthPercentageAuto::into_raw);
                all([inset.left, inset.right, inset.top, inset.bottom], AUTO)
            }
            _ => false,
        };
        let least = match min.height.into_raw() {
            least if least.tag() == AUTO => None,
            least if column && least.tag() == LENGTH => Some(least.value()),
            _ => return None,
        };
        if !placed
            || style.box_generation_mode() == BoxGenerationMode::None
            || style.order() != 0
            || style.aspect_ratio().is_some()
            || overflow.x == Overflow::Scroll
            || overflow.y == Overflow::Scroll
            || align.is_safe()
            || matches!(
                align.keyword,
                AlignItemsKeyword::Baseline
                    | AlignItemsKeyword::LastBaseline
                    | AlignItemsKeyword::SelfStart
                    | AlignItemsKeyword::SelfEnd
            )
            || !all(
                [
                    min.width.into_raw(),
                    max.width.into_raw(),
                    max.height.into_raw(),
                    basis.into_raw(),
                ],
                AUTO,
            )
        {
            return None;
        }
        let padding = pixels(style.padding().map(|l| l.into_raw()))?;
        let border = pixels(style.border().map(|l| l.into_raw()))?;
        let excluded = if style.box_sizing() == BoxSizing::ContentBox {
            (padding + border).sum_axes()
        } else {
            Size::ZERO
        };
        let set = |l: Dimension, excluded: f32| match l.into_raw().tag() {
            AUTO => Some(None),
            LENGTH => Some(Some(l.into_raw().value() + excluded)),
            _ => None,
        };
        let fits = column && size.width.into_raw().tag() == FIT_CONTENT;
        Some(Self {
            size: Size::ZERO,
            set: Size {
                width: if fits { None } else { set(size.width, excluded.width)? },
                height: set(size.height, excluded.height)?,
            },
            least: least.map(|l| l + excluded.height),
            scrolls: Point {
                x: overflow.x.is_scroll_container(),
                y: overflow.y.is_scroll_container(),
            },
            padding,
            border,
            margin: pixels(style.margin().map(|l| l.into_raw()))?,
            grow: style.flex_grow(),
            shrink: style.flex_shrink(),
            align: align.keyword,
            fits,
            gives_way: column && style.stretches_auto_width(),
        })
    }

    /// Whether it neither grows nor shrinks.
    #[inline(always)]
    pub(super) fn rigid(&self) -> bool {
        self.grow == 0.0 && self.shrink == 0.0
    }

    /// Its padding and border.
    #[inline(always)]
    pub(super) fn edges(&self) -> Size<f32> {
        (self.padding + self.border).sum_axes()
    }

    /// How far across the line it goes when `spare` is left there.
    #[inline(always)]
    pub(super) fn across(&self, spare: f32) -> f32 {
        match self.align {
            AlignItemsKeyword::End | AlignItemsKeyword::FlexEnd => spare,
            AlignItemsKeyword::Center => spare / 2.0,
            _ => 0.0,
        }
    }

    /// Lays `child`, which this is, out in its size, putting it with [`Item::put`] next.
    #[inline(always)]
    pub(super) fn lay_out(
        &self,
        tree: &mut impl LayoutFlexboxContainer,
        child: NodeId,
        container: Size<f32>,
        inner: Size<Option<f32>>,
        definite: Size<bool>,
    ) -> LayoutOutput {
        tree.compute_child_layout(
            child,
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                sizing_mode: SizingMode::ContentSize,
                axis: RequestedAxis::Both,
                known_dimensions: self.size.map(Some),
                known_dimensions_are_definite: definite,
                parent_size: inner,
                available_space: (container - self.margin.sum_axes()).map(|s| s.max(0.0).into()),
                vertical_margins_are_collapsible: Line::FALSE,
            },
        )
    }

    /// Puts `child`, which this is and is the `order`th, at `location`, handing on the boxes in it that are placed
    /// from outside. Gives where its first and last baselines are.
    #[inline(always)]
    pub(super) fn put(
        &self,
        tree: &mut impl LayoutFlexboxContainer,
        child: NodeId,
        order: usize,
        location: Point<f32>,
        output: &mut LayoutOutput,
        candidates: &mut OofCandidates,
    ) -> [f32; 2] {
        let size = output.size;
        tree.set_unrounded_layout(
            child,
            &Layout {
                order: order as u32,
                size,
                scrollbar_size: Size::ZERO,
                location,
                padding: self.padding,
                border: self.border,
                margin: self.margin,
            },
        );
        if !output.oof_candidates.is_empty() {
            output.oof_candidates.translate(location);
            candidates.append(&mut output.oof_candidates);
        }
        let overflow = match self.scrolls.y {
            true => Overflow::Hidden,
            false => Overflow::Visible,
        };
        let Baselines { first, last } = child_baselines(output.baselines, size.height, overflow);
        [first, last].map(|baseline| location.y + baseline.unwrap_or(size.height))
    }
}
