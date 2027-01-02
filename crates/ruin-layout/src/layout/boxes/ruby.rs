//! Ruby (`display: ruby`): an inline box of columns, each a base (the text before an annotation) with its
//! annotations (`ruby-text` boxes) over or under it, sitting in its line on its bases' baseline.
//!
//! A ruby's children are its bases (anonymous text leaves, or block-level children) and annotations, in the
//! document's order. Each annotation goes with the base before it, unless that base already has one on its side;
//! one without a base gets a column of its own. Each column is as wide as its widest member, and the others are
//! laid out that wide, their text spread or placed in it by `ruby-align` (see [`crate::text::distribute`]). Merged
//! annotations (`ruby-merge: merge`, or `auto` where one is wider than its base) are laid out side by side as
//! one, over the bases side by side, each row placed in the ruby's width as `ruby-align` places its items.
//!
//! Ruin keeps a ruby on one line: it isn't broken between its columns.

use crate::flow::{Line, ResolveOrZero, SizingMode};
use crate::style::computed::{ComputedStyle, Display, RubyAlign, RubyMerge};

use super::view::{Measure, View};
use super::*;

/// What a box is in a ruby's layout, by its element (see [`Boxes::set_ruby`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum RubyRole {
    #[default]
    None,
    /// A ruby, laid out as this module lays it out: whether it merges its annotations, and how it places its
    /// items when it does.
    Ruby { merge: RubyMerge, align: RubyAlign },
    /// An annotation, which goes over its base (or `under` it) when it's a ruby's child.
    Annotation { under: bool },
}

impl RubyRole {
    pub(crate) fn of(style: &ComputedStyle) -> RubyRole {
        match style.display {
            Display::Ruby => RubyRole::Ruby {
                merge: style.ruby.merge,
                align: style.ruby.align,
            },
            Display::RubyText => RubyRole::Annotation {
                under: style.ruby.position.under(),
            },
            _ => RubyRole::None,
        }
    }
}

impl Boxes {
    /// Sets the ruby role of element `dom`'s box.
    pub(crate) fn set_ruby(&mut self, dom: usize, role: RubyRole) {
        if role == RubyRole::None && self.rubies.len() <= dom {
            return;
        }
        if self.rubies.len() <= dom {
            self.rubies.resize(dom + 1, RubyRole::None);
        }
        self.rubies[dom] = role;
    }

    /// Box `n`'s ruby role.
    pub(crate) fn ruby_role(&self, n: NodeId) -> RubyRole {
        match self.kind(n) {
            Kind::Element(dom) | Kind::TextBox(dom, _) => self.rubies.get(dom.index()).copied().unwrap_or_default(),
            _ => RubyRole::None,
        }
    }

    /// How a box laid out as a ruby merges its annotations and places their items, if it's one: an element (not a
    /// text box: a ruby of text alone has no annotations) with the ruby role.
    pub(crate) fn ruby(&self, n: NodeId) -> Option<(RubyMerge, RubyAlign)> {
        match (self.kind(n), self.ruby_role(n)) {
            (Kind::Element(_), RubyRole::Ruby { merge, align }) => Some((merge, align)),
            _ => None,
        }
    }
}

/// One of a ruby's columns: its base and its annotations over and under it, by index in the ruby's items.
#[derive(Clone, Copy, Default)]
struct Column {
    base: Option<usize>,
    over: Option<usize>,
    under: Option<usize>,
}

/// One of a ruby's items as it's measured: its box, its margins, and its margin box's width.
struct Item {
    k: NodeId,
    margin: crate::flow::Rect<f32>,
    width: f32,
}

impl<M: Measure> View<'_, M> {
    /// Lays out ruby `n` (see the module's notes), merging its annotations as `merge` says and placing merged rows'
    /// items as `align` does.
    pub(crate) fn ruby_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        (merge, align): (RubyMerge, RubyAlign),
    ) -> LayoutOutput {
        let style = self.boxes.style_at(n);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding = style.padding.resolve_or_zero(inputs.parent_size, calc);
        let border = style.border.resolve_or_zero(inputs.parent_size, calc);
        let (left, top) = (padding.left + border.left, padding.top + border.top);
        let across = padding.left + padding.right + border.left + border.right;
        let down = padding.top + padding.bottom + border.top + border.bottom;
        let kids: Vec<NodeId> = self
            .boxes
            .kids_of(n)
            .iter()
            .copied()
            .filter(|&k| !self.boxes.out_of_flow(k) && self.boxes.style_at(k).display != crate::flow::Display::None)
            .collect();
        let within = Size {
            width: inputs.known_dimensions.width.map(|w| (w - across).max(0.0)),
            height: None,
        };
        // Each item's max-content width, margins and all: it isn't broken across lines.
        let mut items = Vec::with_capacity(kids.len());
        for &k in &kids {
            let margin = self
                .boxes
                .style_at(k)
                .margin
                .resolve_or_zero(within, |v, b| self.boxes.resolve_calc(v, b));
            let input = LayoutInput {
                run_mode: RunMode::ComputeSize,
                sizing_mode: SizingMode::InherentSize,
                axis: crate::flow::RequestedAxis::Horizontal,
                known_dimensions: Size::NONE,
                known_dimensions_are_definite: Size {
                    width: false,
                    height: false,
                },
                parent_size: within,
                available_space: Size {
                    width: AvailableSpace::MaxContent,
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let width = self.compute_child_layout(k, input).size.width + margin.left + margin.right;
            items.push(Item { k, margin, width });
        }
        let columns = self.columns(n, &items);
        let wider = |a: Option<usize>, b: Option<usize>| {
            a.is_some_and(|a| items[a].width > b.map_or(0.0, |b| items[b].width) + 0.01)
        };
        let merged = match merge {
            RubyMerge::Separate => false,
            RubyMerge::Merge => true,
            RubyMerge::Auto => columns.iter().any(|c| wider(c.over, c.base) || wider(c.under, c.base)),
        } && columns.len() > 1;
        // Where each item goes across, and how wide it's laid out: (x, width) by item, from the content box's left.
        let mut across_at = vec![(0.0f32, 0.0f32); items.len()];
        let width = if merged {
            let rows: [Vec<usize>; 3] = [
                columns.iter().filter_map(|c| c.over).collect(),
                columns.iter().filter_map(|c| c.base).collect(),
                columns.iter().filter_map(|c| c.under).collect(),
            ];
            let sum = |row: &Vec<usize>| row.iter().map(|&i| items[i].width).sum::<f32>();
            let width = rows.iter().map(sum).fold(0.0, f32::max);
            for row in &rows {
                let extra = width - sum(row);
                let (mut x, gap) = spread(align, extra, row.len());
                for &i in row {
                    across_at[i] = (x, items[i].width);
                    x += items[i].width + gap;
                }
            }
            width
        } else {
            let mut x = 0.0;
            for c in &columns {
                let members = [c.base, c.over, c.under];
                let w = members.iter().flatten().map(|&i| items[i].width).fold(0.0, f32::max);
                for &i in members.iter().flatten() {
                    across_at[i] = (x, w);
                }
                x += w;
            }
            x
        };
        // Each item laid out at its width, for its height and its baseline.
        let perform = inputs.run_mode == RunMode::PerformLayout;
        let heights_needed = perform || inputs.axis != crate::flow::RequestedAxis::Horizontal;
        let mut laid = vec![(Size::ZERO, 0.0f32); items.len()];
        if heights_needed {
            for (i, item) in items.iter().enumerate() {
                let w = (across_at[i].1 - item.margin.left - item.margin.right).max(0.0);
                let input = LayoutInput {
                    run_mode: if perform {
                        RunMode::PerformLayout
                    } else {
                        RunMode::ComputeSize
                    },
                    sizing_mode: SizingMode::InherentSize,
                    axis: crate::flow::RequestedAxis::Both,
                    known_dimensions: Size {
                        width: Some(w),
                        height: None,
                    },
                    known_dimensions_are_definite: Size {
                        width: true,
                        height: false,
                    },
                    parent_size: within,
                    available_space: Size {
                        width: AvailableSpace::Definite(w),
                        height: AvailableSpace::MaxContent,
                    },
                    vertical_margins_are_collapsible: Line::FALSE,
                };
                let out = self.compute_child_layout(item.k, input);
                let baseline = self.item_baseline(item.k, &out);
                laid[i] = (out.size, baseline);
            }
        }
        // The rows: the annotations over, sitting on the bases; the bases, on one baseline; those under, hanging
        // from them.
        let tall = |i: usize| items[i].margin.top + laid[i].0.height + items[i].margin.bottom;
        let over = columns.iter().filter_map(|c| c.over).map(tall).fold(0.0, f32::max);
        let under = columns.iter().filter_map(|c| c.under).map(tall).fold(0.0, f32::max);
        let bases = || columns.iter().filter_map(|c| c.base);
        let ascent = bases().map(|i| items[i].margin.top + laid[i].1).fold(0.0, f32::max);
        let descent = bases()
            .map(|i| tall(i) - items[i].margin.top - laid[i].1)
            .fold(0.0, f32::max);
        // CSS Ruby §3.6: the line height already includes leading. An annotation sits against its
        // base's font box, adding height only for the part that doesn't fit in that space.
        let mut above = ascent;
        let mut below = descent;
        for i in bases() {
            let kind = self.boxes.kind(items[i].k);
            if self.node(items[i].k).len != 0 || !matches!(kind, Kind::Text(_) | Kind::TextBox(..)) {
                above = 0.0;
                below = 0.0;
                break;
            }
            let (a, b) = self.measure.ruby_leading(kind, laid[i].0.height, laid[i].1);
            above = above.min(a);
            below = below.min(b);
        }
        let extra = (over - above).max(0.0);
        let height = extra + ascent + descent + (under - below).max(0.0);
        if perform {
            for c in &columns {
                let rows = [
                    (c.over, None),
                    (c.base, Some(extra + ascent)),
                    (c.under, Some(extra + ascent + descent - below)),
                ];
                for (row, (member, at)) in rows.into_iter().enumerate() {
                    let Some(i) = member else { continue };
                    let item = &items[i];
                    let y = match (row, at) {
                        (0, _) => extra + above - tall(i),
                        (1, Some(baseline)) => baseline - item.margin.top - laid[i].1,
                        (_, at) => at.unwrap_or(0.0),
                    };
                    let ks = self.boxes.style_at(item.k);
                    let calc = |v, basis| self.boxes.resolve_calc(v, basis);
                    let layout = Layout {
                        order: i as u32,
                        location: Point {
                            x: left + across_at[i].0 + item.margin.left,
                            y: top + y + item.margin.top,
                        },
                        size: laid[i].0,
                        scrollbar_size: Size::ZERO,
                        border: ks.border.resolve_or_zero(within, calc),
                        padding: ks.padding.resolve_or_zero(within, calc),
                        margin: item.margin,
                    };
                    self.set_unrounded_layout(item.k, &layout);
                }
            }
        }
        let size = Size {
            width: inputs.known_dimensions.width.unwrap_or(width + across),
            height: inputs.known_dimensions.height.unwrap_or(height + down),
        };
        let baseline = (heights_needed && bases().next().is_some()).then_some(top + extra + ascent);
        LayoutOutput::from_sizes_and_baselines(
            size,
            Baselines {
                first: baseline,
                last: baseline,
            },
        )
    }

    /// The ruby's items made into columns (see the module's notes).
    fn columns(&self, n: NodeId, items: &[Item]) -> Vec<Column> {
        // Rows are stored in block order. In vertical-lr, line-over is on the right,
        // at block-end rather than block-start (CSS Writing Modes, line-relative directions).
        let flipped = self.boxes.frame(n) == Frame::Lr;
        let mut columns: Vec<Column> = Vec::new();
        for (i, item) in items.iter().enumerate() {
            let last = columns.last_mut();
            match self.boxes.ruby_role(item.k) {
                RubyRole::Annotation { under } => {
                    let under = under ^ flipped;
                    match last {
                        Some(c) if !under && c.over.is_none() => c.over = Some(i),
                        Some(c) if under && c.under.is_none() => c.under = Some(i),
                        _ => columns.push(Column {
                            over: (!under).then_some(i),
                            under: under.then_some(i),
                            ..Column::default()
                        }),
                    }
                }
                _ => columns.push(Column {
                    base: Some(i),
                    ..Column::default()
                }),
            }
        }
        columns
    }

    /// Where item `k`'s first line of text sits, from the top of its border box, laid out as `out`: its own text's
    /// baseline, or the first it holds; its bottom edge when it has none.
    fn item_baseline(&mut self, k: NodeId, out: &LayoutOutput) -> f32 {
        if let Some(b) = out.baselines.first {
            return b;
        }
        let kind = self.boxes.nodes[index(k)].kind;
        if self.node(k).len == 0 && matches!(kind, Kind::Text(_) | Kind::TextBox(..)) {
            let ks = self.boxes.style_at(k);
            let calc = |v, basis| self.boxes.resolve_calc(v, basis);
            let padding = ks.padding.resolve_or_zero(Size::NONE, calc);
            let border = ks.border.resolve_or_zero(Size::NONE, calc);
            let inner = out.size.width - padding.left - padding.right - border.left - border.right;
            if let Some((first, _)) = self.measure.baselines(kind, inner.max(0.0), None) {
                return padding.top + border.top + first;
            }
        }
        out.size.height
    }
}

/// Where a row's first item goes and the gap between its items, for `count` items leaving `extra` room, placed as
/// `align` places a ruby's: at the start, centered, spread to the edges (one item centered), or spread with half
/// a gap at each end.
fn spread(align: RubyAlign, extra: f32, count: usize) -> (f32, f32) {
    let extra = extra.max(0.0);
    match align {
        RubyAlign::Start => (0.0, 0.0),
        RubyAlign::Center => (0.5 * extra, 0.0),
        RubyAlign::SpaceBetween if count > 1 => (0.0, extra / (count - 1) as f32),
        RubyAlign::SpaceBetween => (0.5 * extra, 0.0),
        RubyAlign::SpaceAround => {
            let gap = extra / count.max(1) as f32;
            (0.5 * gap, gap)
        }
    }
}
