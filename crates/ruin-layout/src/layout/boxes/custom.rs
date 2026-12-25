//! Custom layouts (`display: layout(<name>)`, see [`crate::layout::custom`]): a box whose items an app's layout
//! places, laid out here, where `ruin::flow` would lay a flow root out.
//!
//! The box sizes itself as a leaf does (its own `width`, `height`, their minimums and maximums, padding and
//! border), asking the layout for its content's size where its own isn't known. Laid out for real, it asks again
//! with the size it ended up with, and each item is laid out at the width the layout placed it at, where it put
//! it. Its children positioned out of flow aren't items: their static position is its content box's top left
//! corner, and they're placed as a block container's are.

use std::sync::Arc;

use crate::flow::{Line, MaybeMath, MaybeResolve, ResolveOrZero, SizingMode};
use crate::fx::effect::Value;
use crate::layout::custom::{Defined, Extent, Items, Layouts, Probe, Room, Space};
use crate::style::computed::{ComputedStyle, Display};

use super::view::{Measure, View};
use super::*;

/// A custom layout's box: its layout, and its inputs.
pub(crate) struct Container {
    pub(crate) defined: Defined,
    pub(crate) values: Arc<[Value]>,
}

/// What an element's box is to custom layouts, by its element (see [`Boxes::set_custom`]): the layout it lays
/// its items out with, and its inputs as an item of one.
#[derive(Clone, Default)]
pub(crate) struct CustomBox {
    container: Option<Arc<Container>>,
    item: Option<Arc<[Value]>>,
}

impl CustomBox {
    /// Element `style`'s, with the layouts defined, its lengths resolved with `ctx`. A layout that isn't defined
    /// leaves the box a flow root.
    pub(crate) fn of(layouts: &Layouts, style: &ComputedStyle, ctx: &LengthCtx) -> CustomBox {
        if style.custom_layout.is_none() || layouts.is_empty() {
            return CustomBox::default();
        }
        let container = style
            .layout_name()
            .filter(|_| style.display == Display::Layout)
            .and_then(|name| layouts.get(name))
            .map(|d| {
                Arc::new(Container {
                    values: d.values(style, ctx),
                    defined: d.clone(),
                })
            });
        let item = style
            .layout_item_of()
            .and_then(|name| layouts.get(name))
            .map(|d| d.item_values(style, ctx));
        CustomBox { container, item }
    }

    fn is_empty(&self) -> bool {
        self.container.is_none() && self.item.is_none()
    }
}

impl Boxes {
    /// Sets what element `dom`'s box is to custom layouts.
    pub(crate) fn set_custom(&mut self, dom: usize, c: CustomBox) {
        if c.is_empty() && self.customs.len() <= dom {
            return;
        }
        if self.customs.len() <= dom {
            self.customs.resize(dom + 1, CustomBox::default());
        }
        self.customs[dom] = c;
    }

    fn custom_of(&self, n: NodeId) -> Option<&CustomBox> {
        match self.kind(n) {
            Kind::Element(dom) | Kind::TextBox(dom, _) => self.customs.get(dom.index()),
            _ => None,
        }
    }

    /// The custom layout box `n` lays its items out with, if it's one whose layout is defined.
    pub(crate) fn custom(&self, n: NodeId) -> Option<Arc<Container>> {
        match self.kind(n) {
            Kind::Element(_) => self.custom_of(n)?.container.clone(),
            _ => None,
        }
    }

    /// Box `k`'s inputs as an item of a custom layout, if it has a style of its own.
    fn custom_item(&self, k: NodeId) -> Option<Arc<[Value]>> {
        self.custom_of(k)?.item.clone()
    }
}

/// One of a custom layout's items as it's laid out: its box, its margins, and where the layout placed its margin
/// box and at what width (`None` for its content's).
struct Item {
    k: NodeId,
    /// Its place among the box's children.
    order: u32,
    margin: crate::flow::Rect<f32>,
    values: Arc<[Value]>,
    placed: Option<(f32, f32, Option<f32>)>,
}

/// A custom layout's items, as [`Items`] asks for them: measured, and placed, by `view`.
struct Run<'v, 'b, M: Measure> {
    view: &'v mut View<'b, M>,
    items: Vec<Item>,
    /// The content box's size, as far as it's known: what items' percentages are of.
    within: Size<Option<f32>>,
}

impl<M: Measure> Run<'_, '_, M> {
    /// Item `i` laid out at margin-box width `width` (its content's for `None`), as `run_mode` lays it out.
    fn lay_out(&mut self, i: usize, width: Option<f32>, run_mode: RunMode) -> LayoutOutput {
        let item = &self.items[i];
        let width = width.map(|w| (w - item.margin.left - item.margin.right).max(0.0));
        let input = LayoutInput {
            run_mode,
            sizing_mode: SizingMode::InherentSize,
            axis: crate::flow::RequestedAxis::Both,
            known_dimensions: Size { width, height: None },
            known_dimensions_are_definite: Size {
                width: width.is_some(),
                height: false,
            },
            parent_size: self.within,
            available_space: Size {
                width: width.map_or(AvailableSpace::MaxContent, AvailableSpace::Definite),
                height: AvailableSpace::MaxContent,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        self.view.compute_child_layout(item.k, input)
    }
}

impl<M: Measure> Probe for Run<'_, '_, M> {
    fn len(&self) -> usize {
        self.items.len()
    }

    fn values(&self, i: usize) -> &[Value] {
        &self.items[i].values
    }

    fn measure(&mut self, i: usize, width: Option<f32>) -> Extent {
        let size = self.lay_out(i, width, RunMode::ComputeSize).size;
        let m = self.items[i].margin;
        Extent {
            width: width.unwrap_or(size.width + m.left + m.right),
            height: size.height + m.top + m.bottom,
        }
    }

    fn place(&mut self, i: usize, x: f32, y: f32, width: Option<f32>) {
        self.items[i].placed = Some((x, y, width));
    }
}

impl<M: Measure> View<'_, M> {
    /// Lays out box `n`, whose items `container`'s layout places (see the module's notes).
    pub(crate) fn custom_layout(&mut self, n: NodeId, inputs: LayoutInput, container: Arc<Container>) -> LayoutOutput {
        let parent = inputs.parent_size;
        let (padding, border, min, max, styled) = {
            let style = self.boxes.style_at(n);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let padding = style.padding.resolve_or_zero(parent.width, calc);
            let border = style.border.resolve_or_zero(parent.width, calc);
            let pb = (padding + border).sum_axes();
            let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                pb
            } else {
                Size::ZERO
            };
            match inputs.sizing_mode {
                SizingMode::InherentSize => {
                    let min = style.min_size.maybe_resolve(parent, calc).maybe_add(adjust);
                    let max = style.max_size.maybe_resolve(parent, calc).maybe_add(adjust);
                    let styled = style
                        .size
                        .maybe_resolve(parent, calc)
                        .maybe_add(adjust)
                        .maybe_clamp(min, max);
                    (padding, border, min, max, styled)
                }
                SizingMode::ContentSize => (padding, border, Size::NONE, Size::NONE, Size::NONE),
            }
        };
        let pb = (padding + border).sum_axes();
        let (left, top) = (padding.left + border.left, padding.top + border.top);
        let known = inputs.known_dimensions.or(styled);
        let outer = |content: Size<f32>| {
            known
                .unwrap_or(content + pb)
                .maybe_clamp(min, max)
                .maybe_max(pb.map(Some))
        };
        let perform = inputs.run_mode == RunMode::PerformLayout;
        if let (false, Some(width), Some(height)) = (perform, known.width, known.height) {
            return LayoutOutput::from_outer_size(outer(Size { width, height }));
        }
        let kids: Vec<(u32, NodeId)> = self
            .boxes
            .kids_of(n)
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, k)| {
                !self.boxes.out_of_flow(k) && self.boxes.style_at(k).display != crate::flow::Display::None
            })
            .map(|(i, k)| (i as u32, k))
            .collect();
        let content_of = |size: Option<f32>, pb: f32| size.map(|s| (s - pb).max(0.0));
        let mut within = Size {
            width: content_of(known.width, pb.width),
            height: content_of(known.height, pb.height),
        };
        let space = |a: AvailableSpace, pb: f32| match a {
            AvailableSpace::Definite(v) => Space::Definite((v - pb).max(0.0)),
            AvailableSpace::MinContent => Space::MinContent,
            AvailableSpace::MaxContent => Space::MaxContent,
        };
        let (available_width, available_height) = (
            space(inputs.available_space.width, pb.width),
            space(inputs.available_space.height, pb.height),
        );
        let mut size = None;
        // Laid out for real at a size it doesn't know yet: it's sized first, then laid out at that size.
        let passes = if perform && (within.width.is_none() || within.height.is_none()) {
            2
        } else {
            1
        };
        let mut items = Vec::new();
        for pass in 0..passes {
            let room = Room {
                width: within.width,
                height: within.height,
                available_width,
                available_height,
            };
            items = self.custom_items(&kids, within, &container);
            let mut run = Run {
                view: &mut *self,
                items,
                within,
            };
            let content = {
                let mut list = Items {
                    probe: &mut run,
                    params: container.defined.params(),
                    values: &container.values,
                    item_params: container.defined.item_params(),
                };
                container.defined.layout.layout(&mut list, room)
            };
            let finite = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
            let content = Size {
                width: within.width.unwrap_or(finite(content.width)),
                height: within.height.unwrap_or(finite(content.height)),
            };
            let s = outer(content);
            size = Some(s);
            items = run.items;
            if pass + 1 < passes {
                within = Size {
                    width: Some((s.width - pb.width).max(0.0)),
                    height: Some((s.height - pb.height).max(0.0)),
                };
            }
        }
        let size = size.unwrap_or(Size::ZERO);
        let mut candidates = crate::flow::OofCandidates::new();
        if perform {
            let mut run = Run {
                view: &mut *self,
                items,
                within,
            };
            for i in 0..run.items.len() {
                let (x, y, width) = run.items[i].placed.unwrap_or((0.0, 0.0, None));
                let out = run.lay_out(i, width, RunMode::PerformLayout);
                let item = &run.items[i];
                let ks = run.view.boxes.style_at(item.k);
                let calc = |v, basis| run.view.boxes.resolve_calc(v, basis);
                let layout = Layout {
                    order: item.order,
                    location: Point {
                        x: left + x + item.margin.left,
                        y: top + y + item.margin.top,
                    },
                    size: out.size,
                    scrollbar_size: Size::ZERO,
                    border: ks.border.resolve_or_zero(within, calc),
                    padding: ks.padding.resolve_or_zero(within, calc),
                    margin: item.margin,
                };
                let k = item.k;
                run.view.set_unrounded_layout(k, &layout);
                // What's positioned inside an item, and held by a box further up, goes up through this one.
                let mut inner = out.oof_candidates;
                if !inner.is_empty() {
                    inner.translate(layout.location);
                    candidates.append(&mut inner);
                }
            }
            self.positioned_kids(n, (left, top), &mut candidates);
            // Children that aren't drawn are laid out as nothing, where they are.
            for (order, k) in self.boxes.kids_of(n).to_vec().into_iter().enumerate() {
                if self.boxes.style_at(k).display == crate::flow::Display::None {
                    self.set_unrounded_layout(k, &Layout::with_order(order as u32));
                    self.compute_child_layout(k, LayoutInput::HIDDEN);
                }
            }
        }
        let mut output =
            LayoutOutput::from_sizes_and_baselines(size, crate::flow::ScrollableOverflow::ZERO, Baselines::NONE);
        if perform {
            output.oof_candidates = candidates;
            output.oof_positioning_area = Some(crate::flow::OofPositioningArea {
                size: Size {
                    width: size.width - border.horizontal_axis_sum(),
                    height: size.height - border.vertical_axis_sum(),
                },
                offset: Point {
                    x: border.left,
                    y: border.top,
                },
            });
        }
        output
    }

    /// Box `n`'s children positioned out of flow, as candidates for the box that holds them: each statically
    /// at the content box's top left corner, `content` from the border box's.
    pub(super) fn positioned_kids(&self, n: NodeId, content: (f32, f32), candidates: &mut crate::flow::OofCandidates) {
        use crate::flow::{AxisStaticEdge, AxisStaticPosition, OofCandidate};
        for (order, &k) in self.boxes.kids_of(n).iter().enumerate() {
            if !self.boxes.out_of_flow(k) || self.boxes.style_at(k).display == crate::flow::Display::None {
                continue;
            }
            candidates.push(OofCandidate {
                node: k,
                order: order as u32,
                position: self.boxes.style_at(k).position,
                top_layer: self.boxes.top_layer(k),
                static_position: Point {
                    x: AxisStaticPosition::from_edge(content.0, AxisStaticEdge::Start),
                    y: AxisStaticPosition::from_edge(content.1, AxisStaticEdge::Start),
                },
            });
        }
    }

    /// Box `n`'s in-flow children `kids` (each with its place among them all) as `container`'s items, their margins resolved in `within`.
    fn custom_items(&self, kids: &[(u32, NodeId)], within: Size<Option<f32>>, container: &Container) -> Vec<Item> {
        let mut defaults = None;
        kids.iter()
            .map(|&(order, k)| {
                let margin = self
                    .boxes
                    .style_at(k)
                    .margin
                    .resolve_or_zero(within, |v, b| self.boxes.resolve_calc(v, b));
                let values = self.boxes.custom_item(k).unwrap_or_else(|| {
                    defaults
                        .get_or_insert_with(|| container.defined.item_defaults())
                        .clone()
                });
                Item {
                    k,
                    order,
                    margin,
                    values,
                    placed: None,
                }
            })
            .collect()
    }
}
