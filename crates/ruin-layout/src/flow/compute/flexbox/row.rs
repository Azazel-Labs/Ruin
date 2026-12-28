//! A plain row: a few items side by side that fit, sized by their content or by set lengths, and nothing about them
//! that takes more working out. Most of the rows in lists, menus and cards are one.
//!
//! It comes out as the whole algorithm has it, to the bit, the numbers worked out in the same order; the whole
//! algorithm runs several times as much code, which has to be fetched again for each row that's laid out between other
//! things.

use super::*;
use crate::flow::CompactLength;

/// The most items a plain row has.
const MOST: usize = 8;

#[cfg(test)]
thread_local! {
    /// Lays every row out with the whole algorithm, as the tests do to compare.
    pub(crate) static THE_LONG_WAY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// How many rows were laid out here.
    pub(crate) static PLAIN_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What's known of an item from one step to the next.
#[derive(Clone, Copy)]
struct Held {
    /// Its flex base size, then its width.
    width: f32,
    /// The least it can be wide.
    least: f32,
    /// Its height, once it's known.
    height: f32,
    /// Its padding.
    padding: Rect<f32>,
    /// Its borders' widths.
    border: Rect<f32>,
    /// Its margins.
    margin: Rect<f32>,
    /// Its set height.
    set: Option<f32>,
    /// Its share of the room that's left.
    grow: f32,
    /// Where it goes across the row.
    align: AlignItemsKeyword,
    /// Whether it doesn't grow or shrink.
    rigid: bool,
}

impl Held {
    /// No item.
    const NONE: Held = Held {
        width: 0.0,
        least: 0.0,
        height: 0.0,
        padding: Rect::ZERO,
        border: Rect::ZERO,
        margin: Rect::ZERO,
        set: None,
        grow: 0.0,
        align: AlignItemsKeyword::Stretch,
        rigid: false,
    };

    /// Whether it's as tall as its line.
    fn stretched(&self) -> bool {
        self.align == AlignItemsKeyword::Stretch && self.set.is_none()
    }
}

/// Whether every one of `l` is a `tag`.
#[inline(always)]
fn all<const N: usize>(l: [CompactLength; N], tag: usize) -> bool {
    l.iter().fold(0, |odd, l| odd | (l.tag() ^ tag)) == 0
}

/// `r` in pixels, if that's what it's set in.
#[inline(always)]
fn pixels(r: Rect<CompactLength>) -> Option<Rect<f32>> {
    all([r.left, r.right, r.top, r.bottom], CompactLength::LENGTH_TAG).then(|| r.map(CompactLength::value))
}

/// Lays `node` out from `inputs` if it's a plain row.
#[inline(never)]
pub(crate) fn compute_plain_row(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
) -> Option<LayoutOutput> {
    const AUTO: usize = CompactLength::AUTO_TAG;
    const LENGTH: usize = CompactLength::LENGTH_TAG;
    #[cfg(test)]
    if THE_LONG_WAY.get() {
        return None;
    }

    let outer_width = inputs.known_dimensions.width?;
    let count = tree.child_count(node);
    if count > MOST || count == 0 || tree.notes_flex_lines(node) {
        return None;
    }
    let style = tree.get_flexbox_container_style(node);
    let (size, min, max, gap) = (style.size(), style.min_size(), style.max_size(), style.gap());
    let align_content = style.align_content();
    let overflow = style.overflow();
    if style.flex_direction() != FlexDirection::Row
        || style.flex_wrap().is_multi_line()
        || style.direction() != Direction::Ltr
        || style.aspect_ratio().is_some()
        || style.contain().suppresses_baseline()
        || overflow.x == Overflow::Scroll
        || overflow.y == Overflow::Scroll
        || !matches!(
            align_content.keyword,
            AlignContentKeyword::Normal | AlignContentKeyword::Stretch
        )
        || !all(
            [min.width, min.height, max.width, max.height].map(LengthPercentageAuto::into_raw),
            AUTO,
        )
        || gap.width.into_raw().tag() != LENGTH
    {
        return None;
    }
    let padding = pixels(style.padding().map(|l| l.into_raw()))?;
    let border = pixels(style.border().map(|l| l.into_raw()))?;
    let gap = gap.width.into_raw().value();
    let align_items = style.align_items();
    let justify_content = match style.justify_content() {
        JustifyContent {
            keyword: AlignContentKeyword::Normal,
            ..
        } => JustifyContent::FLEX_START,
        justify_content => justify_content,
    };
    let edges = padding.sum_axes() + border.sum_axes();
    let known_height = match (inputs.known_dimensions.height, inputs.sizing_mode) {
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
    drop(style);
    if inputs.run_mode == RunMode::ComputeSize {
        let height = match known_height {
            None if inputs.axis == RequestedAxis::Horizontal => Some(0.0),
            height => height,
        };
        if let Some(height) = height {
            return Some(LayoutOutput::from_outer_size(Size {
                width: outer_width,
                height,
            }));
        }
    }

    let inset = padding + border;
    let inset_sum = inset.sum_axes();
    let inner_width = outer_width - inset_sum.width;
    let inner_height = known_height.map(|h| h - inset_sum.height);
    let inner = Size {
        width: Some(inner_width),
        height: inner_height,
    };
    let available_height = match known_height {
        Some(h) => AvailableSpace::Definite((h - inset_sum.height).max(0.0)),
        None => inputs.available_space.height.maybe_sub(inset_sum.height).maybe_max(0.0),
    };

    // Every item is looked at before any is measured, so that a row that isn't plain is found out for little.
    let mut held = [Held::NONE; MOST];
    let held = &mut held[..count];
    for (i, item) in held.iter_mut().enumerate() {
        let style = tree.get_flexbox_child_style(tree.get_child_id(node, i));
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
        if !placed
            || style.box_generation_mode() == BoxGenerationMode::None
            || style.order() != 0
            || style.aspect_ratio().is_some()
            || overflow.x == Overflow::Scroll
            || overflow.y == Overflow::Scroll
            || align.is_safe()
            || matches!(
                align.keyword,
                AlignItemsKeyword::Baseline | AlignItemsKeyword::SelfStart | AlignItemsKeyword::SelfEnd
            )
            || !all(
                [min.width, min.height, max.width, max.height].map(LengthPercentageAuto::into_raw),
                AUTO,
            )
            || !all([basis.into_raw()], AUTO)
        {
            return None;
        }
        item.padding = pixels(style.padding().map(|l| l.into_raw()))?;
        item.border = pixels(style.border().map(|l| l.into_raw()))?;
        item.margin = pixels(style.margin().map(|l| l.into_raw()))?;
        let excluded = if style.box_sizing() == BoxSizing::ContentBox {
            (item.padding + item.border).sum_axes()
        } else {
            Size::ZERO
        };
        let set = |l: Dimension, excluded: f32| match l.into_raw().tag() {
            AUTO => Some(None),
            LENGTH => Some(Some(l.into_raw().value() + excluded)),
            _ => None,
        };
        item.width = set(size.width, excluded.width)?.unwrap_or(f32::NAN);
        item.set = set(size.height, excluded.height)?;
        // What scrolls its content can be as narrow as it's made; `NAN` is as narrow as its content.
        item.least = if overflow.x.is_scroll_container() {
            0.0
        } else {
            f32::NAN
        };
        item.align = align.keyword;
        item.grow = style.flex_grow();
        item.rigid = item.grow == 0.0 && style.flex_shrink() == 0.0;
    }

    // How wide each is by itself.
    let gaps = sum_axis_gaps(gap, count);
    let mut wanted = 0.0;
    for (i, item) in held.iter_mut().enumerate() {
        let child = tree.get_child_id(node, i);
        let edges = (item.padding + item.border).horizontal_axis_sum();
        let set = !item.width.is_nan();
        let across = match available_height {
            AvailableSpace::Definite(h) => {
                AvailableSpace::Definite((inner_height.unwrap_or(h) - item.margin.vertical_axis_sum()).max(0.0))
            }
            other => other,
        };
        let known = Size {
            width: None,
            height: match item.set {
                None if item.align == AlignItemsKeyword::Stretch => across.into_option(),
                set => set,
            },
        };
        let mut measure = |width| {
            tree.measure_child_size(
                child,
                known,
                Size {
                    width: None,
                    height: inner_height,
                },
                Size { width, height: across },
                SizingMode::ContentSize,
                crate::flow::AbsoluteAxis::Horizontal,
                Line::FALSE,
            )
        };
        if !set {
            item.width = measure(AvailableSpace::MaxContent);
        }
        item.width = item
            .width
            .max(item.padding.horizontal_axis_sum() + item.border.horizontal_axis_sum());
        // A set width is never less than the least it can be, which it holds too.
        item.least = match item.least.is_nan() {
            true if set => edges,
            true => measure(AvailableSpace::MinContent).max(edges),
            false => item.least,
        };
        wanted += item.width.max(item.least.max(edges)) + item.margin.horizontal_axis_sum();
    }
    if gaps + wanted > inner_width {
        return None;
    }

    // Those that grow share the room that's left.
    let growing = held.iter().filter(|i| !i.rigid).map(|i| i.grow).sum::<f32>();
    let mut free = 0.0;
    if growing > 0.0 && gaps + wanted < inner_width {
        if growing < 1.0 {
            return None;
        }
        let taken = held.iter().fold(0.0, |sum, i| {
            let width = if i.rigid { i.width.max(i.least) } else { i.width };
            sum + (width + i.margin.horizontal_axis_sum())
        });
        free = inner_width - (gaps + taken);
    }
    for item in held.iter_mut() {
        if free.is_normal() && !item.rigid {
            item.width += free * (item.grow / growing);
            if item.width < item.least {
                return None;
            }
        } else {
            let edges = (item.padding + item.border).horizontal_axis_sum();
            item.width = item.width.max(item.least.max(edges));
        }
    }
    #[cfg(test)]
    PLAIN_ROWS.set(PLAIN_ROWS.get() + 1);

    // How tall each is at its width, and the line.
    let container_width = inner_width + inset_sum.width;
    let definite = |item: &Held| Size {
        width: true,
        height: item.stretched() || item.set.is_some(),
    };
    let mut line = 0.0f32;
    for (i, item) in held.iter_mut().enumerate() {
        if known_height.is_some() && item.stretched() {
            continue;
        }
        let edges = (item.padding + item.border).vertical_axis_sum();
        let margins = item.margin.sum_axes();
        item.height = match item.set {
            Some(height) => height.max(edges),
            None => tree
                .compute_child_layout(
                    tree.get_child_id(node, i),
                    LayoutInput {
                        run_mode: RunMode::ComputeSize,
                        sizing_mode: SizingMode::ContentSize,
                        axis: RequestedAxis::Vertical,
                        known_dimensions: Size {
                            width: Some(item.width),
                            height: None,
                        },
                        known_dimensions_are_definite: definite(item),
                        parent_size: inner,
                        available_space: Size {
                            width: (container_width - margins.width).max(0.0).into(),
                            height: available_height
                                .map_definite_value(|h| (h - margins.height).max(0.0))
                                .maybe_max(edges),
                        },
                        vertical_margins_are_collapsible: Line::FALSE,
                    },
                )
                .size
                .height
                .max(edges),
        };
        line = line.max(item.height + margins.height);
    }
    if let Some(inner) = inner_height {
        line = inner.max(0.0);
    }
    let container = Size {
        width: container_width,
        height: known_height.unwrap_or(line + inset_sum.height).max(inset_sum.height),
    };
    if inputs.run_mode == RunMode::ComputeSize {
        return Some(LayoutOutput::from_outer_size(container));
    }

    // Where each goes.
    let taken: f32 = held
        .iter()
        .map(|i| i.width + i.margin.horizontal_axis_sum())
        .sum::<f32>();
    let free = inner_width - (gaps + taken);
    let justify = apply_alignment_fallback(free, count, justify_content);
    let mut x = inset.left;
    let mut baseline = None;
    let mut candidates = OofCandidates::new();
    for (i, item) in held.iter_mut().enumerate() {
        let child = tree.get_child_id(node, i);
        let margins = item.margin.sum_axes();
        if item.stretched() {
            item.height = (line - margins.height).max(0.0);
        }
        let spare = line - (item.height + margins.height);
        let down = match item.align {
            AlignItemsKeyword::End | AlignItemsKeyword::FlexEnd => spare,
            AlignItemsKeyword::Center => spare / 2.0,
            _ => 0.0,
        };
        let along = compute_alignment_offset(free, count, gap, justify, false, i == 0);
        let mut output = tree.compute_child_layout(
            child,
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                sizing_mode: SizingMode::ContentSize,
                axis: RequestedAxis::Both,
                known_dimensions: Size {
                    width: Some(item.width),
                    height: Some(item.height),
                },
                known_dimensions_are_definite: definite(item),
                parent_size: inner,
                available_space: (container - margins).map(|s| s.max(0.0).into()),
                vertical_margins_are_collapsible: Line::FALSE,
            },
        );
        let size = output.size;
        let location = Point {
            x: x + along + item.margin.left,
            y: inset.top + down + item.margin.top,
        };
        if i == 0 {
            let overflow = tree.get_flexbox_child_style(child).overflow().y;
            let first = child_first_baseline(output.baselines.first, size.height, overflow);
            baseline = Some(location.y + first.unwrap_or(size.height));
        }
        tree.set_unrounded_layout(
            child,
            &Layout {
                order: i as u32,
                size,
                scrollbar_size: Size::ZERO,
                location,
                padding: item.padding,
                border: item.border,
                margin: item.margin,
            },
        );
        if !output.oof_candidates.is_empty() {
            output.oof_candidates.translate(location);
            candidates.append(&mut output.oof_candidates);
        }
        x += along + margins.width + size.width;
    }

    let mut output = LayoutOutput::from_sizes_and_baselines(container, Baselines::from_first(baseline));
    output.oof_candidates = candidates;
    output.oof_positioning_area = Some(OofPositioningArea {
        size: container - border.sum_axes(),
        offset: Point {
            x: border.left,
            y: border.top,
        },
    });
    Some(output)
}
