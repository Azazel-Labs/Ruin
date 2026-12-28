//! A plain row (see [`super::plain`]).

use super::plain::{Container, Item, MOST};
use super::*;

/// Lays `node`, a row, out from `inputs` if it's a plain one.
#[inline(never)]
pub(super) fn compute_plain_row(
    tree: &mut impl LayoutFlexboxContainer,
    node: NodeId,
    inputs: LayoutInput,
) -> Option<LayoutOutput> {
    #[cfg(test)]
    if plain::THE_LONG_WAY.get() {
        return None;
    }
    let held = Container::of(tree, node, &inputs, FlexDirection::Row)?;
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
    let inner_height = outer_height.map(|h| h - inset_sum.height);
    let inner = Size {
        width: Some(inner_width),
        height: inner_height,
    };
    let available_height = match outer_height {
        Some(h) => AvailableSpace::Definite((h - inset_sum.height).max(0.0)),
        None => inputs.available_space.height.maybe_sub(inset_sum.height).maybe_max(0.0),
    };
    // Whether an item is as tall as the line.
    let stretched = |item: &Item| item.align == AlignItemsKeyword::Stretch && item.set.height.is_none();

    // Every item is looked at before any is measured, so that a row that isn't plain is found out for little.
    let mut items = [Item::NONE; MOST];
    let items = &mut items[..count];
    for (i, item) in items.iter_mut().enumerate() {
        *item = Item::of(tree, tree.get_child_id(node, i), held.align_items, FlexDirection::Row)?;
    }

    // How wide each is by itself, and the least it can be.
    let gaps = sum_axis_gaps(gap, count);
    let mut leasts = [0.0; MOST];
    let leasts = &mut leasts[..count];
    let mut wanted = 0.0;
    for (i, (item, least)) in items.iter_mut().zip(leasts.iter_mut()).enumerate() {
        let child = tree.get_child_id(node, i);
        let edges = item.edges().width;
        let across = match available_height {
            AvailableSpace::Definite(h) => {
                AvailableSpace::Definite((inner_height.unwrap_or(h) - item.margin.vertical_axis_sum()).max(0.0))
            }
            other => other,
        };
        let known = Size {
            width: None,
            height: match item.set.height {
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
        item.size.width = match item.set.width {
            Some(width) => width,
            None => measure(AvailableSpace::MaxContent),
        }
        .max(item.padding.horizontal_axis_sum() + item.border.horizontal_axis_sum());
        // What scrolls its content can be as narrow as it's made. A set width is never less than the least it can be,
        // which it holds too.
        *least = match item.set.width {
            _ if item.scrolls.x => 0.0,
            Some(_) => edges,
            None => measure(AvailableSpace::MinContent).max(edges),
        };
        wanted += item.size.width.max(least.max(edges)) + item.margin.horizontal_axis_sum();
    }
    if gaps + wanted > inner_width {
        return None;
    }

    // Those that grow share the room that's left.
    let growing = items.iter().filter(|i| !i.rigid()).map(|i| i.grow).sum::<f32>();
    let mut free = 0.0;
    if growing > 0.0 && gaps + wanted < inner_width {
        if growing < 1.0 {
            return None;
        }
        let taken = items.iter().zip(leasts.iter()).fold(0.0, |sum, (i, least)| {
            let width = if i.rigid() {
                i.size.width.max(*least)
            } else {
                i.size.width
            };
            sum + (width + i.margin.horizontal_axis_sum())
        });
        free = inner_width - (gaps + taken);
    }
    for (item, least) in items.iter_mut().zip(leasts.iter()) {
        if free.is_normal() && !item.rigid() {
            item.size.width += free * (item.grow / growing);
            if item.size.width < *least {
                return None;
            }
        } else {
            let edges = item.edges().width;
            item.size.width = item.size.width.max(least.max(edges));
        }
    }
    #[cfg(test)]
    plain::PLAIN_ROWS.set(plain::PLAIN_ROWS.get() + 1);

    // How tall each is at its width, and the line.
    let container_width = inner_width + inset_sum.width;
    let definite = |item: &Item| Size {
        width: true,
        height: stretched(item) || item.set.height.is_some(),
    };
    let mut line = 0.0f32;
    for (i, item) in items.iter_mut().enumerate() {
        if outer_height.is_some() && stretched(item) {
            continue;
        }
        let edges = item.edges().height;
        let margins = item.margin.sum_axes();
        item.size.height = match item.set.height {
            Some(height) => height.max(edges),
            None => tree
                .compute_child_layout(
                    tree.get_child_id(node, i),
                    LayoutInput {
                        run_mode: RunMode::ComputeSize,
                        sizing_mode: SizingMode::ContentSize,
                        axis: RequestedAxis::Vertical,
                        known_dimensions: Size {
                            width: Some(item.size.width),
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
        line = line.max(item.size.height + margins.height);
    }
    if let Some(inner) = inner_height {
        line = inner.max(0.0);
    }
    let size = Size {
        width: container_width,
        height: outer_height.unwrap_or(line + inset_sum.height).max(inset_sum.height),
    };
    if inputs.run_mode == RunMode::ComputeSize {
        return Some(LayoutOutput::from_outer_size(size));
    }

    // Where each goes.
    let taken: f32 = items
        .iter()
        .map(|i| i.size.width + i.margin.horizontal_axis_sum())
        .sum::<f32>();
    let free = inner_width - (gaps + taken);
    let justify = apply_alignment_fallback(free, count, held.justify);
    let mut x = inset.left;
    let mut baseline = None;
    let mut candidates = OofCandidates::new();
    for (i, item) in items.iter_mut().enumerate() {
        let child = tree.get_child_id(node, i);
        let margins = item.margin.sum_axes();
        if stretched(item) {
            item.size.height = (line - margins.height).max(0.0);
        }
        let down = item.across(line - (item.size.height + margins.height));
        let along = compute_alignment_offset(free, count, gap, justify, false, i == 0);
        let mut output = item.lay_out(tree, child, size, inner, definite(item));
        let location = Point {
            x: x + along + item.margin.left,
            y: inset.top + down + item.margin.top,
        };
        let first = item.put(tree, child, i, location, &mut output, &mut candidates);
        baseline = baseline.or(Some(first));
        x += along + margins.width + output.size.width;
    }
    Some(held.laid_out(size, baseline, candidates))
}
