//! A plain column (see [`super::plain`]).

use super::plain::{Container, Item, MOST};
use super::*;

/// Lays `node`, a column, out from `inputs` if it's a plain one.
#[inline(never)]
pub(super) fn compute_plain_column(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
) -> Option<LayoutOutput> {
    #[cfg(test)]
    if plain::THE_LONG_WAY.get() {
        return None;
    }
    let held = Container::of(tree, node, &inputs, FlexDirection::Column)?;
    if let Some(output) = held.known(&inputs) {
        return Some(output);
    }
    let Container {
        count,
        outer_height,
        inset,
        gap,
        ..
    } = held;

    let inset_sum = inset.sum_axes();
    let inner_width = held.outer_width - inset_sum.width;
    let line = inner_width.max(0.0);
    let available_height = match outer_height {
        Some(h) => AvailableSpace::Definite((h - inset_sum.height).max(0.0)),
        None => inputs.available_space.height.maybe_sub(inset_sum.height).maybe_max(0.0),
    };
    // Whether an item is as wide as the column.
    let stretched = |item: &Item| {
        item.align == AlignItemsKeyword::Stretch && (item.set.width.is_none() && !item.fits || item.gives_way)
    };

    // Every item is looked at before any is measured, so that a column that isn't plain is found out for little.
    let mut items = [Item::NONE; MOST];
    let items = &mut items[..count];
    for (i, item) in items.iter_mut().enumerate() {
        *item = Item::of(
            tree,
            tree.get_child_id(node, i),
            held.align_items,
            FlexDirection::Column,
        )?;
    }

    // How tall each is by itself. What an item's content could be squeezed into is never more than that, so it's not
    // asked for: a column whose items don't fit isn't plain.
    let gaps = sum_axis_gaps(gap, count);
    let mut wanted = 0.0;
    for (i, item) in items.iter_mut().enumerate() {
        let edges = item.padding.vertical_axis_sum() + item.border.vertical_axis_sum();
        let height = match item.set.height {
            Some(height) => height,
            None => {
                let across = (inner_width - item.margin.horizontal_axis_sum()).max(0.0);
                let whole = item.align == AlignItemsKeyword::Stretch && (item.set.width.is_none() || item.gives_way);
                tree.measure_child_size(
                    tree.get_child_id(node, i),
                    Size {
                        width: if whole { Some(across) } else { item.set.width },
                        height: None,
                    },
                    Size {
                        width: Some(inner_width),
                        height: None,
                    },
                    Size {
                        width: AvailableSpace::Definite(across),
                        height: match available_height {
                            AvailableSpace::MinContent => AvailableSpace::MinContent,
                            _ => AvailableSpace::MaxContent,
                        },
                    },
                    SizingMode::ContentSize,
                    crate::flow::AbsoluteAxis::Vertical,
                    Line::FALSE,
                )
            }
        };
        item.size.height = height.max(edges);
        wanted += item.size.height.max(least(item)) + item.margin.vertical_axis_sum();
    }

    // The column is as tall as they are together, if nothing else says.
    let size = Size {
        width: held.outer_width.max(inset_sum.width),
        height: match outer_height {
            Some(height) => height - inset_sum.height + inset_sum.height,
            None => {
                let content = items.iter().map(contributes).sum::<f32>();
                ((0.0f32).max(content + gaps) + inset_sum.height).max(inset_sum.height)
            }
        },
    };
    let inner_height = match outer_height {
        Some(height) => height - inset_sum.height,
        None => (size.height - inset_sum.height).max(0.0),
    };
    if gaps + wanted > inner_height {
        return None;
    }
    if inputs.run_mode == RunMode::ComputeSize {
        #[cfg(test)]
        plain::PLAIN_COLUMNS.set(plain::PLAIN_COLUMNS.get() + 1);
        return Some(LayoutOutput::from_outer_size(match inputs.axis {
            RequestedAxis::Vertical => Size { width: 0.0, ..size },
            _ => size,
        }));
    }

    // Those that grow share the room that's left.
    let growing = items.iter().filter(|i| !i.rigid()).map(|i| i.grow).sum::<f32>();
    let mut free = 0.0;
    if growing > 0.0 && gaps + wanted < inner_height {
        if growing < 1.0 {
            return None;
        }
        let taken = items.iter().fold(0.0, |sum, i| {
            let height = if i.rigid() {
                i.size.height.max(least(i))
            } else {
                i.size.height
            };
            sum + (height + i.margin.vertical_axis_sum())
        });
        free = inner_height - (gaps + taken);
    }
    for item in items.iter_mut() {
        if free.is_normal() && !item.rigid() {
            item.size.height += free * (item.grow / growing);
            if item.size.height < least(item) {
                return None;
            }
        } else {
            item.size.height = item.size.height.max(least(item));
        }
    }
    #[cfg(test)]
    plain::PLAIN_COLUMNS.set(plain::PLAIN_COLUMNS.get() + 1);

    // How wide each is at its height, and where it goes.
    let inner = Size {
        width: Some(inner_width),
        height: Some(inner_height),
    };
    let height_is_definite = outer_height.is_some()
        && (inputs.known_dimensions_are_definite.height || inputs.known_dimensions.height.is_none());
    let taken: f32 = items
        .iter()
        .map(|i| i.size.height + i.margin.vertical_axis_sum())
        .sum::<f32>();
    let free = match outer_height {
        Some(_) => inner_height,
        None => inner_height.max(0.0),
    } - (gaps + taken);
    let justify = apply_alignment_fallback(free, count, held.justify);
    let mut y = inset.top;
    let mut baseline = None;
    let mut candidates = OofCandidates::new();
    for (i, item) in items.iter_mut().enumerate() {
        let child = tree.get_child_id(node, i);
        let margins = item.margin.sum_axes();
        let definite = Size {
            width: true,
            height: height_is_definite || item.set.height.is_some(),
        };
        let edges = item.edges().width;
        item.size.width = match item.set.width {
            _ if stretched(item) => (line - margins.width).max(0.0),
            Some(width) => width.max(edges),
            None => {
                let room = (line - margins.width).max(0.0);
                tree.compute_child_layout(
                    child,
                    LayoutInput {
                        run_mode: RunMode::ComputeSize,
                        sizing_mode: SizingMode::ContentSize,
                        axis: RequestedAxis::Horizontal,
                        known_dimensions: Size {
                            width: None,
                            height: Some(item.size.height),
                        },
                        known_dimensions_are_definite: definite,
                        parent_size: inner,
                        available_space: Size {
                            width: if item.fits {
                                (inner_width - margins.width).max(0.0)
                            } else {
                                room.max(edges)
                            }
                            .into(),
                            height: (size.height - margins.height).max(0.0).into(),
                        },
                        vertical_margins_are_collapsible: Line::FALSE,
                    },
                )
                .size
                .width
                .max(edges)
            }
        };
        let aside = item.across(line - (item.size.width + margins.width));
        let along = compute_alignment_offset(free, count, gap, justify, false, i == 0);
        let mut output = item.lay_out(tree, child, size, inner, definite);
        let location = Point {
            x: inset.left + aside + item.margin.left,
            y: y + along + item.margin.top,
        };
        let first = item.put(tree, child, i, location, &mut output, &mut candidates);
        baseline = baseline.or(Some(first));
        y += along + margins.height + output.size.height;
    }
    Some(held.laid_out(size, baseline, candidates))
}

/// The least an item is tall, as its style has it, its padding and border held.
#[inline(always)]
fn least(item: &Item) -> f32 {
    item.least.unwrap_or(0.0).max(item.edges().height)
}

/// What an item adds to how tall its column is, worked out through its share as the whole algorithm does.
#[inline(always)]
fn contributes(item: &Item) -> f32 {
    let margins = item.margin.vertical_axis_sum();
    let basis = item.size.height;
    let content = match item.least {
        None => basis + margins,
        Some(least) if item.grow == 0.0 && (basis <= least || item.shrink == 0.0 || item.set.height >= Some(basis)) => {
            least.max(basis) + margins
        }
        Some(_) if item.scrolls.y => basis + margins,
        Some(least) => (basis + margins).max(least),
    };
    let more = content - margins - basis;
    let share = if more > 0.0 {
        let grow = item.grow.max(1.0);
        grow * (more / grow)
    } else if more < 0.0 {
        let scaled =
            item.shrink.max(1.0) * (basis - (item.padding.vertical_axis_sum() + item.border.vertical_axis_sum()));
        if scaled == 0.0 { 0.0 } else { scaled * (more / scaled) }
    } else {
        0.0
    };
    basis + share + margins
}
