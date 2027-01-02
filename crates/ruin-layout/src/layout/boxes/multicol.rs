//! Multi-column layout (`column-count`, `column-width`): a block whose content is laid out in columns side by
//! side, each as wide as the others, the content flowing from the bottom of one into the top of the next.
//!
//! The content is laid out once, as one column as wide as the columns are (the flow), and broken into pieces that
//! don't break: each line of text, and each box that isn't broken (replaced, scroll containers, floats, nested
//! multi-column boxes and rubies). Blocks and stacks of grid or flex items can break between pieces. A box taller than
//! the column with only splittable empty boxes inside can also break through its own height. Where it may break
//! between two pieces is as `break-before`, `break-after`, `break-inside`, `orphans` and `widows` have it. Columns
//! are then filled from those pieces: one after another, each as tall as the box (`column-fill: auto` in a box of
//! a set height), or balanced, the shortest height the content fits in as many columns found by bisection. A
//! `column-span: all` child of the box is laid out across all of them, between the sets of columns before and
//! after it.
//!
//! What this lays out is where each column's piece of the flow goes (a [`Plan`]): the boxes and lines are moved
//! there as the layout is read out (see `crate::layout::columns`).

use crate::flow::{CoreStyle as _, Line, MaybeMath, MaybeResolve, ResolveOrZero, SizingMode};
use crate::style::computed::{Break, BreakInside, ColumnFill, ComputedStyle, Display};
use crate::style::values::LengthCtx;
use ruin_css::sort::Sort as _;

use super::view::{Measure, View};
use super::*;

/// Most columns a box has, as browsers have it: `column-count` past this is taken as this.
pub(crate) const MOST_COLUMNS: u32 = 1000;

/// How close two edges are to be taken as one.
const EPSILON: f32 = 0.01;

/// What CSS Multi-column Layout and Fragmentation have of an element's box (see [`Boxes::set_frag`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Frag {
    /// How it lays its content out in columns, if it does.
    pub(crate) columns: Option<Spec>,
    /// `column-span: all`.
    pub(crate) span: bool,
    pub(crate) before: Class,
    pub(crate) after: Class,
    /// `break-inside: avoid` (or `avoid-column`).
    pub(crate) avoid_inside: bool,
    pub(crate) orphans: u32,
    pub(crate) widows: u32,
    /// Whether it has lines in its gaps, so where they are is asked for as it's read out (see [`Boxes::gaps`]).
    pub(crate) rules: bool,
}

impl Default for Frag {
    fn default() -> Frag {
        Frag {
            columns: None,
            span: false,
            before: Class::Allow,
            after: Class::Allow,
            avoid_inside: false,
            orphans: 2,
            widows: 2,
            rules: false,
        }
    }
}

impl Frag {
    /// What `style` says, its lengths resolved through `ctx`. Its box lays its content out in columns when it's a
    /// block container in a horizontal writing mode with a column count or width.
    pub(crate) fn of(style: &ComputedStyle, ctx: &LengthCtx) -> Frag {
        let columns = style.is_multicol()
            && matches!(style.display.inner(), Display::Block | Display::FlowRoot)
            && !style.writing_mode.is_vertical();
        let c = style.columns();
        let class = |b: Break| match b {
            Break::Auto | Break::Page => Class::Allow,
            Break::Avoid => Class::Avoid,
            Break::Column => Class::Force,
        };
        Frag {
            columns: columns.then(|| Spec {
                count: c.count.map(|n| n.min(MOST_COLUMNS)),
                width: c.width.map(|w| w.resolve(0.0, ctx).max(0.0)),
                fill_auto: c.fill == ColumnFill::Auto,
            }),
            span: c.span,
            before: class(c.break_before),
            after: class(c.break_after),
            avoid_inside: c.break_inside == BreakInside::Avoid,
            orphans: c.orphans,
            widows: c.widows,
            rules: style.has_gap_rules(),
        }
    }
}

/// How a box lays its content out in columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Spec {
    /// `column-count`: `None` for `auto`.
    pub(crate) count: Option<u32>,
    /// `column-width` in pixels: `None` for `auto`.
    pub(crate) width: Option<f32>,
    /// `column-fill: auto`.
    pub(crate) fill_auto: bool,
}

/// Whether content may break between columns at a place between two pieces: the strongest of what the boxes
/// there ask for wins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Class {
    #[default]
    Allow,
    /// Only where there's no other place to break.
    Avoid,
    /// Always.
    Force,
}

/// A piece of the flow that isn't broken: from `top` to `bottom`, from the multi-column box's content box top,
/// and whether the flow may break before it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Piece {
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) class: Class,
}

/// What a column holds of a run of pieces: those from `from` to `to`, which start in the flow at `top` and reach
/// `extent` below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Run {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) top: f32,
    pub(crate) extent: f32,
}

/// One column: the flow from `start` to `end` (from the content box's top, as it was laid out in one column),
/// moved by `dx` and `dy` to where the column is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Col {
    pub(crate) start: f32,
    pub(crate) end: f32,
    /// Actual column height, including any space left by an early break.
    pub(crate) height: f32,
    pub(crate) dx: f32,
    pub(crate) dy: f32,
}

/// Where a multi-column box's content goes (see the module's notes).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Plan {
    /// The box's element.
    pub(crate) dom: crate::dom::NodeId,
    /// Its columns, in the flow's order.
    pub(crate) columns: Vec<Col>,
    /// Its `column-span: all` children's elements, which are where they're laid out.
    pub(crate) spanners: Vec<crate::dom::NodeId>,
    /// Height and signed column pitch for independent absolutely positioned flows.
    pub(crate) parallel: Option<(f32, f32)>,
    /// The gaps between its columns, if it has lines in them.
    pub(crate) gaps: crate::layout::ColumnGaps,
}

impl Plan {
    fn new(dom: crate::dom::NodeId, parallel: Option<(f32, f32)>) -> Self {
        Self {
            dom,
            parallel,
            columns: Vec::new(),
            spanners: Vec::new(),
            gaps: Default::default(),
        }
    }

    /// The column flow position `y` is in.
    pub(crate) fn column_at(&self, y: f32) -> Option<&Col> {
        let i = self.columns.partition_point(|c| c.start <= y);
        self.columns.get(i.saturating_sub(1))
    }
}

impl Boxes {
    /// If a break falls between two grid tracks, which row starts the next column?
    /// Search the tracks once for each break, independent of how many items they contain.
    fn after_row_gap(&self, k: NodeId, at: f32) -> Option<f32> {
        let DetailedLayoutInfo::Grid(grid) = self.detailed(k) else {
            return None;
        };
        if grid.stacks.is_some() {
            return None;
        }
        let rows = &grid.rows.positions;
        let i = rows.partition_point(|row| row.start <= at);
        let end = rows.get(i.checked_sub(1)?)?.end;
        let start = rows.get(i)?.start;
        (end <= at + EPSILON && start > at + EPSILON).then_some(start)
    }

    /// A fixed-height column can break through a tall box where there are no lines,
    /// replaced elements or independent scroll areas to cut. Grid and flex items
    /// sharing the column then all break at the same position in the flow.
    pub(crate) fn can_slice(&self, k: NodeId, height: f32) -> bool {
        self.sliceable(k, inline::DEPTH, height)
    }

    fn sliceable(&self, k: NodeId, depth: u8, height: f32) -> bool {
        let style = self.style_at(k);
        depth > 0
            && matches!(self.kind(k), Kind::Element(_))
            && style.item == crate::flow::ItemKind::Plain
            && matches!(
                style.display,
                crate::flow::Display::Block
                    | crate::flow::Display::FlowRoot
                    | crate::flow::Display::Grid
                    | crate::flow::Display::GridLanes
                    | crate::flow::Display::Flex
            )
            && !style.contain.contains(crate::flow::Contain::BLOCK_SIZE)
            && style.overflow.x == crate::flow::Overflow::Visible
            && style.overflow.y == crate::flow::Overflow::Visible
            && !self.turned(k)
            && !self.is_table(k)
            && self.ruby(k).is_none()
            && self.multicol(k).is_none()
            && self.kids_of(k).iter().all(|&child| {
                self.style_at(child).display == crate::flow::Display::None
                    // A plain absolutely positioned descendant can use the same
                    // column edges, or its own independent flow on readout.
                    || ((!self.out_of_flow(child) || self.style_at(child).position == crate::flow::Position::Absolute)
                        // The trailing margin of an item truncates at a column
                        // break. Don't make a column for the margin alone.
                        && self.layout(child).margin.bottom < height
                        && self.sliceable(child, depth - 1, height))
            })
    }

    /// Sets what element `dom`'s style has of multi-column layout and breaks.
    pub(crate) fn set_frag(&mut self, dom: usize, frag: Frag) {
        if frag == Frag::default() && self.frags.len() <= dom {
            return;
        }
        if self.frags.len() <= dom {
            self.frags.resize(dom + 1, Frag::default());
        }
        self.frags[dom] = frag;
    }

    /// What element `dom`'s box has of multi-column layout and breaks.
    pub(crate) fn frag_of(&self, dom: crate::dom::NodeId) -> Frag {
        self.frags.get(dom.index()).copied().unwrap_or_default()
    }

    /// What box `n` has of multi-column layout and breaks: its element's, or nothing for anonymous text.
    pub(crate) fn frag(&self, n: NodeId) -> Frag {
        match self.kind(n) {
            Kind::Element(dom) | Kind::TextBox(dom, _) => self.frag_of(dom),
            _ => Frag::default(),
        }
    }

    /// How box `n` lays its content out in columns, if it does: an element with children whose style says so,
    /// with the element.
    pub(crate) fn multicol(&self, n: NodeId) -> Option<(crate::dom::NodeId, Spec)> {
        match self.kind(n) {
            Kind::Element(dom) if !self.kids_of(n).is_empty() => Some((dom, self.frag_of(dom).columns?)),
            _ => None,
        }
    }

    /// The plans of every multi-column box laid out.
    pub(crate) fn plans(&self) -> &[Plan] {
        &self.plans
    }

    fn keep_plan(&mut self, plan: Plan) {
        match self.plans.iter_mut().find(|p| p.dom == plan.dom) {
            Some(p) => *p = plan,
            None => self.plans.push(plan),
        }
    }
}

/// How many columns there are and how wide each is, in a content box `room` wide with `gap` between them (CSS
/// Multi-column Layout's pseudo-algorithm).
pub(crate) fn used_columns(spec: Spec, room: f32, gap: f32) -> (u32, f32) {
    let room = room.max(0.0);
    let fitting = |w: f32| (((room + gap) / (w.max(1.0) + gap)).floor() as u32).clamp(1, MOST_COLUMNS);
    let count = match (spec.count, spec.width) {
        (Some(n), None) => n.max(1),
        (None, Some(w)) => fitting(w),
        (Some(n), Some(w)) => n.max(1).min(fitting(w)),
        (None, None) => 1,
    };
    let width = ((room + gap) / count as f32 - gap).max(0.0);
    (count, width)
}

/// Fills columns `h` tall from `pieces` (sorted by top), the first column's content starting at `start`, into
/// `out`: each column ends at the last place it may break before its content passes `h` (a place to avoid only
/// when there's none other), or at a forced break. A piece taller than a column has one of its own. Returns
/// whether it broke where it was to avoid.
pub(crate) fn fill(pieces: &[Piece], start: f32, h: f32, out: &mut Vec<Run>) -> bool {
    out.clear();
    let (mut from, mut top, mut avoided) = (0, start, false);
    if pieces.is_empty() {
        out.push(Run {
            from: 0,
            to: 0,
            top,
            extent: 0.0,
        });
        return false;
    }
    loop {
        let (mut i, mut bottom) = (from, top);
        let (mut allow, mut avoid) = (None, None);
        let end = loop {
            bottom = bottom.max(pieces[i].bottom);
            i += 1;
            let over = bottom - top > h + EPSILON;
            if i == pieces.len() {
                break if over { allow.or(avoid) } else { None };
            }
            // A piece before still reaches past this one's top: no break here.
            if pieces[i].top + EPSILON < bottom {
                continue;
            }
            if over {
                break Some(allow.or(avoid).unwrap_or(i));
            }
            match pieces[i].class {
                Class::Force => break Some(i),
                Class::Allow => allow = Some(i),
                Class::Avoid => avoid = Some(i),
            }
        };
        avoided |= end.is_some() && end == avoid && allow.is_none();
        let to = end.unwrap_or(pieces.len());
        let reach = pieces[from..to].iter().fold(top, |b, p| b.max(p.bottom));
        out.push(Run {
            from,
            to,
            top,
            extent: reach - top,
        });
        if to == pieces.len() {
            return avoided;
        }
        (from, top) = (to, pieces[to].top);
    }
}

/// The columns `pieces` fill, starting at `start`, and how tall they are: balanced into `count` columns (or as
/// many as forced breaks make), breaking where it's to avoid only when they can't be balanced otherwise, or
/// filled `most` tall one after another when `fill_auto`; never taller than `most`, the columns past `count`
/// then overflowing.
pub(crate) fn balance(pieces: &[Piece], start: f32, count: u32, most: Option<f32>, fill_auto: bool) -> (Vec<Run>, f32) {
    let mut runs = Vec::new();
    if let (true, Some(most)) = (fill_auto, most) {
        fill(pieces, start, most, &mut runs);
        return (runs, most.max(0.0));
    }
    let tallest = |runs: &[Run]| runs.iter().fold(0.0f32, |h, r| h.max(r.extent));
    fill(pieces, start, f32::INFINITY, &mut runs);
    let count = (count as usize).max(runs.len());
    if count > 1 && runs.len() < count {
        // The shortest height that leaves the content in `count` columns: no taller than all of it in one.
        let (mut lo, mut hi) = (0.0f32, tallest(&runs));
        let mut tried = Vec::new();
        for _ in 0..24 {
            if hi - lo < 1.0 / 64.0 {
                break;
            }
            let mid = 0.5 * (lo + hi);
            let avoided = fill(pieces, start, mid, &mut tried);
            if tried.len() <= count && !avoided {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        fill(pieces, start, hi, &mut runs);
    }
    let mut height = tallest(&runs);
    if let Some(most) = most
        && height > most + EPSILON
    {
        fill(pieces, start, most, &mut runs);
        height = most;
    }
    (runs, height.max(0.0))
}

/// Gathers the pieces of a multi-column box's flow (see [`View::pieces`]).
#[derive(Default)]
struct Pieces {
    pieces: Vec<Piece>,
    /// The tallest a column in this set can be, if constrained.
    limit: Option<f32>,
    /// Extra pieces from slicing tall boxes. Even an enormous height has bounded cost.
    cuts: u32,
    /// The unused remainder of a row gap when the column ends inside one.
    /// Each pair is the beginning of the next column in the flow and the end of this one.
    suppressed: Vec<(f32, f32)>,
    /// Absolutely positioned descendants get their own columns at readout.
    parallel: bool,
    /// Whether the flow may break before the next piece.
    pending: Class,
    lines: Vec<(f32, f32)>,
}

impl Pieces {
    fn clear_set(&mut self) {
        self.pieces.clear();
        self.suppressed.clear();
        self.pending = Class::Allow;
    }

    fn ordered(&mut self) -> &[Piece] {
        self.pieces.order_by(|a, b| a.top.total_cmp(&b.top));
        self.suppressed.order_by(|a, b| a.0.total_cmp(&b.0));
        &self.pieces
    }

    /// A row gap interrupted by the break fills the space left in the old column,
    /// but takes no room in the next one. Its remainder belongs to neither box.
    fn end_before(&self, next: f32) -> f32 {
        self.suppressed
            .binary_search_by(|&(start, _)| start.total_cmp(&next))
            .map_or(next, |i| self.suppressed[i].1)
    }

    /// Adds a piece from `top` to `bottom`; inside a box that avoids breaks from piece `avoid_from` on, the flow
    /// breaks before it only if it must.
    fn push(&mut self, top: f32, bottom: f32, avoid_from: usize) {
        let mut class = std::mem::take(&mut self.pending);
        if self.pieces.len() > avoid_from {
            class = class.max(Class::Avoid);
        }
        self.pieces.push(Piece { top, bottom, class });
    }
}

impl<M: Measure> View<'_, M> {
    /// Lays out multi-column box `n` (see the module's notes).
    pub(crate) fn multicol_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        (dom, spec): (crate::dom::NodeId, Spec),
    ) -> LayoutOutput {
        let style = self.boxes.style_at(n).clone();
        let inputs = match style.aspect_ratio {
            Some(_) => crate::flow::compute::in_proportion(self, n, inputs),
            None => inputs,
        };
        let parent = inputs.parent_size;
        let (padding, border, min, max, styled, gap) = {
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let padding = style.padding.resolve_or_zero(parent.width, calc);
            let border = style.border.resolve_or_zero(parent.width, calc);
            let pb = (padding + border).sum_axes();
            let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                pb
            } else {
                Size::ZERO
            };
            let inherent = inputs.sizing_mode == SizingMode::InherentSize;
            let min = style.min_size.maybe_resolve(parent, calc).maybe_add(adjust);
            let max = style.max_size.maybe_resolve(parent, calc).maybe_add(adjust);
            let styled = style
                .size
                .maybe_resolve(parent, calc)
                .maybe_add(adjust)
                .maybe_clamp(min, max);
            let (min, max, styled) = match inherent {
                true => (min, max, styled),
                false => (Size::NONE, Size::NONE, Size::NONE),
            };
            (padding, border, min, max, styled, style.gap.width)
        };
        // Its columns are clear of its scrollbars, as what's in a block is.
        let border = border + style.scrollbar_gutter();
        let inset = padding + border;
        let pb = inset.sum_axes();
        let known = inputs.known_dimensions.or(styled);
        let resolve_gap =
            |view: &Self, room: Option<f32>| gap.resolve_or_zero(room, |v, b| view.boxes.resolve_calc(v, b)).max(0.0);
        let room = match known.width {
            Some(w) => (w - pb.width).max(0.0),
            None => {
                let gap = resolve_gap(self, None);
                let (lo, hi) = self.multicol_intrinsic(n, inputs, spec, pb.width, gap);
                let w = match inputs.available_space.width {
                    AvailableSpace::MinContent => lo,
                    AvailableSpace::MaxContent => hi,
                    AvailableSpace::Definite(a) => hi.min(lo.max(a - pb.width)),
                };
                w.maybe_clamp(min.width.map(|m| m - pb.width), max.width.map(|m| m - pb.width))
                    .max(0.0)
            }
        };
        let width = room + pb.width;
        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == crate::flow::RequestedAxis::Horizontal {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
        if let (RunMode::ComputeSize, Some(height)) = (inputs.run_mode, known.height) {
            return LayoutOutput::from_outer_size(Size { width, height });
        }
        let gap = resolve_gap(self, Some(room));
        let (count, column) = used_columns(spec, room, gap);
        // The flow: everything in one column.
        let flow = crate::flow::compute_block_layout(
            self,
            n,
            LayoutInput {
                run_mode: RunMode::PerformLayout,
                sizing_mode: SizingMode::ContentSize,
                axis: crate::flow::RequestedAxis::Both,
                known_dimensions: Size {
                    width: Some(column + pb.width),
                    height: None,
                },
                known_dimensions_are_definite: Size {
                    width: true,
                    height: false,
                },
                parent_size: parent,
                available_space: Size {
                    width: AvailableSpace::Definite(column + pb.width),
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            },
            None,
        );
        let most = known.height.or(max.height).map(|h| (h - pb.height).max(0.0));
        let rtl = style.direction == crate::flow::Direction::Rtl;
        let pitch = column + gap;
        let x_of = |j: usize| match rtl {
            false => j as f32 * pitch,
            true => room - column - j as f32 * pitch,
        };
        let perform = inputs.run_mode == RunMode::PerformLayout;
        let kids: Vec<NodeId> = self
            .boxes
            .kids_of(n)
            .iter()
            .copied()
            .filter(|&k| !self.boxes.out_of_flow(k) && self.boxes.style_at(k).display != crate::flow::Display::None)
            .collect();
        let parallel = most
            .filter(|&h| h >= 1.0 && spec.fill_auto && !kids.iter().any(|&k| self.spans(k)))
            .map(|h| (h, if rtl { -pitch } else { pitch }));
        let mut plan = Plan::new(dom, parallel);
        let ruled = self.boxes.frag(n).rules;
        if ruled {
            let first = x_of(0) + if rtl { -0.5 * gap } else { column + 0.5 * gap };
            plan.gaps.first = inset.left + first;
            plan.gaps.step = if rtl { -pitch } else { pitch };
            plan.gaps.size = gap;
        }
        // The content's height so far, set by set.
        let mut y = 0.0f32;
        let mut gathered = Pieces {
            parallel: parallel.is_some(),
            ..Pieces::default()
        };
        let mut segment_start = 0.0f32;
        let mut kids = kids.into_iter();
        loop {
            gathered.limit = most.map(|m| (m - y).max(0.0));
            let spanner = loop {
                match kids.next() {
                    None => break None,
                    Some(k) if self.spans(k) => break Some(k),
                    Some(k) => {
                        let top = self.boxes.layout(k).location.y - inset.top;
                        self.pieces(k, top, usize::MAX, &mut gathered);
                    }
                }
            };
            // Where this set's part of the flow ends: at the spanner's margin edge.
            let (segment_end, next_start, margins) = match spanner {
                Some(k) => {
                    let l = *self.boxes.layout(k);
                    let top = l.location.y - inset.top;
                    (
                        (top - l.margin.top).max(segment_start),
                        top + l.size.height + l.margin.bottom,
                        (l.margin.top, l.margin.bottom, l.margin.left, l.margin.right),
                    )
                }
                None => (f32::INFINITY, f32::INFINITY, (0.0, 0.0, 0.0, 0.0)),
            };
            let limit = gathered.limit;
            let pieces = gathered.ordered();
            let fill_auto = spec.fill_auto && spanner.is_none();
            let (runs, height) = balance(pieces, segment_start, count, limit, fill_auto);
            for (j, r) in runs.iter().enumerate() {
                let start = if j == 0 { segment_start } else { r.top };
                let end = runs
                    .get(j + 1)
                    .map_or(segment_end, |next| gathered.end_before(next.top));
                plan.columns.push(Col {
                    start,
                    end,
                    height,
                    dx: x_of(j),
                    dy: y - start,
                });
            }
            // Between every two columns, those past what the content fills too.
            let between = (count as usize).max(runs.len()) - 1;
            if ruled && height > 0.0 {
                let top = inset.top + y;
                plan.gaps.sets.push(crate::layout::ColumnSet {
                    top,
                    bottom: top + height,
                    gaps: between,
                    filled: runs.len(),
                });
            }
            y += height;
            gathered.clear_set();
            let Some(k) = spanner else { break };
            // The spanner, across all the columns.
            let (top, bottom, left, right) = margins;
            let across = (room - left - right).max(0.0);
            let auto = self.boxes.style_at(k).size.width.is_auto();
            let input = LayoutInput {
                run_mode: if perform {
                    RunMode::PerformLayout
                } else {
                    RunMode::ComputeSize
                },
                sizing_mode: SizingMode::InherentSize,
                axis: crate::flow::RequestedAxis::Both,
                known_dimensions: Size {
                    width: auto.then_some(across),
                    height: None,
                },
                known_dimensions_are_definite: Size {
                    width: auto,
                    height: false,
                },
                parent_size: Size {
                    width: Some(room),
                    height: None,
                },
                available_space: Size {
                    width: AvailableSpace::Definite(across),
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let out = self.compute_child_layout(k, input);
            y += top;
            if perform {
                let mut l = *self.boxes.layout(k);
                l.size = out.size;
                l.location = Point {
                    x: if rtl {
                        inset.left + room - right - out.size.width
                    } else {
                        inset.left + left
                    },
                    y: inset.top + y,
                };
                self.set_unrounded_layout(k, &l);
                if let Kind::Element(dom) | Kind::TextBox(dom, _) = self.boxes.kind(k) {
                    plan.spanners.push(dom);
                }
            }
            y += out.size.height + bottom;
            segment_start = next_start;
        }
        let height = known
            .height
            .unwrap_or_else(|| (y + pb.height).maybe_clamp(min.height, max.height))
            .max(pb.height);
        let size = Size { width, height };
        let mut baselines = flow.baselines;
        if perform {
            if plan.columns.len() > 1 {
                let mut of = |last| self.columns_baseline(n, inset.top, &plan.columns, last, inline::DEPTH);
                baselines.first = of(false).or(baselines.first);
                baselines.last = of(true).or(baselines.last);
            }
            self.boxes.keep_plan(plan);
        }
        let mut output = LayoutOutput::from_sizes_and_baselines(size, baselines);
        output.oof_candidates = flow.oof_candidates;
        output.oof_positioning_area = flow.oof_positioning_area.map(|mut area| {
            area.size = size - border.sum_axes();
            area
        });
        output
    }

    /// The baseline of multi-column box `n`, its content from `top` on in `columns`, from the top of its border box: the highest of its
    /// columns' first lines', or the lowest of their `last` ones', and of those of what spans them (CSS Box Alignment
    /// 9.1). A column that starts inside a box, with the rest of it, isn't looked in.
    pub(super) fn columns_baseline(
        &mut self,
        n: NodeId,
        top: f32,
        columns: &[Col],
        last: bool,
        depth: u8,
    ) -> Option<f32> {
        let count = self.boxes.kids_of(n).len();
        let mut found: Option<f32> = None;
        let mut seen = vec![false; columns.len()];
        for i in 0..count {
            let kid = self.boxes.kids_of(n)[if last { count - 1 - i } else { i }];
            let y = self.boxes.layout(kid).location.y - top;
            let inside = |c: &Col| c.start - EPSILON <= y && y < c.end;
            // What spans the columns is where it's laid out already.
            let at = match columns.iter().position(inside) {
                _ if self.spans(kid) => None,
                Some(at) if !seen[at] => Some(at),
                _ => continue,
            };
            let Some(mut b) = self.kid_baseline(kid, last, false, depth) else {
                continue;
            };
            if let Some(at) = at {
                seen[at] = true;
                b += columns[at].dy;
            }
            found = Some(found.map_or(b, |f| if last { f.max(b) } else { f.min(b) }));
        }
        found
    }

    /// Whether in-flow child `k` of a multi-column box spans its columns: `column-span: all` on a block.
    fn spans(&self, k: NodeId) -> bool {
        self.boxes.frag(k).span && self.boxes.style_at(k).float == crate::flow::Float::None
    }

    /// The min-content and max-content widths of multi-column box `n`'s content box, `across` its padding and
    /// border, with `gap` between columns: its content's, at least `column-width` wide at most (the columns may
    /// be narrower), as many times as `column-count` has columns.
    fn multicol_intrinsic(&mut self, n: NodeId, inputs: LayoutInput, spec: Spec, across: f32, gap: f32) -> (f32, f32) {
        let ask = |view: &mut Self, avail: AvailableSpace| {
            let input = LayoutInput {
                run_mode: RunMode::ComputeSize,
                sizing_mode: SizingMode::ContentSize,
                axis: crate::flow::RequestedAxis::Horizontal,
                known_dimensions: Size::NONE,
                known_dimensions_are_definite: Size {
                    width: false,
                    height: false,
                },
                parent_size: inputs.parent_size,
                available_space: Size {
                    width: avail,
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            (crate::flow::compute_block_layout(view, n, input, None).size.width - across).max(0.0)
        };
        let lo = ask(self, AvailableSpace::MinContent);
        let hi = ask(self, AvailableSpace::MaxContent);
        let (lo, hi) = match spec.width {
            Some(w) => (lo.min(w), hi.max(w)),
            None => (lo, hi),
        };
        let count = spec.count.unwrap_or(1) as f32;
        let times = |w: f32| count * w + (count - 1.0) * gap;
        (times(lo), times(hi).max(times(lo)))
    }

    /// Keep the last partial column available to the next sibling. No extra
    /// break opportunities are needed when the entire box fits in a column.
    fn whole_piece(&self, k: NodeId, top: f32, bottom: f32, avoid_from: usize, out: &mut Pieces) {
        let mut at = top;
        if let Some(h) = out.limit
            && h >= 1.0
            && bottom - top > h + EPSILON
            && self.boxes.can_slice(k, h)
        {
            let cuts = (((bottom - top) / h).ceil() as u32).saturating_sub(1);
            if cuts <= MOST_COLUMNS - out.cuts {
                let mut skipped = 0.0;
                for i in 1..=cuts {
                    let next = top + i as f32 * h + skipped;
                    if next + EPSILON >= bottom {
                        break;
                    }
                    out.push(at, next, avoid_from);
                    out.cuts += 1;
                    at = next;
                    if let Some(start) = self.boxes.after_row_gap(k, next - top)
                        && top + start < bottom
                    {
                        at = top + start;
                        skipped += at - next;
                        out.suppressed.push((at, next));
                    }
                }
            }
        }
        out.push(at, bottom, avoid_from);
    }

    /// Flex lines and grid rows with one item each can break like consecutive
    /// blocks. Walk them in flow order only when that also follows the item
    /// edges from top to bottom, so breaks never cut a parallel item.
    fn stacked_items(&self, k: NodeId, start: f32, end: f32) -> bool {
        if self.boxes.frag(k).rules {
            return false;
        }
        let mut edge = start;
        for &item in self.boxes.kids_of(k) {
            if self.boxes.out_of_flow(item) || self.boxes.style_at(item).display == crate::flow::Display::None {
                continue;
            }
            let l = self.boxes.layout(item);
            if (l.location.y - edge).abs() > EPSILON {
                return false;
            }
            edge = l.location.y + l.size.height;
        }
        (edge - end).abs() <= EPSILON
    }

    /// Consecutive plain items with no break request fill the remaining
    /// space as a run. Starting a fresh full-height piece at each item would
    /// move a tall second item to the next column and leave the first short.
    fn stack_pieces(&mut self, k: NodeId, top: f32, avoid_from: usize, out: &mut Pieces) {
        // If the entire stack fits, keep every boundary available for balancing.
        let slice = out.limit.filter(|&h| self.boxes.layout(k).size.height > h + EPSILON);
        let mut run = None;
        for i in 0..self.boxes.kids_of(k).len() {
            let item = self.boxes.kids_of(k)[i];
            if self.boxes.out_of_flow(item) || self.boxes.style_at(item).display == crate::flow::Display::None {
                continue;
            }
            let l = self.boxes.layout(item);
            let at = top + l.location.y;
            let bottom = at + l.size.height;
            let frag = self.boxes.frag(item);
            let join = slice.is_some_and(|h| {
                !frag.avoid_inside && self.boxes.kids_of(item).is_empty() && self.boxes.can_slice(item, h)
            });
            if (!join || frag.before != Class::Allow)
                && let Some((first, start, end)) = run.take()
            {
                self.whole_piece(first, start, end, avoid_from, out);
            }
            if join {
                out.pending = out.pending.max(frag.before);
                run.get_or_insert((item, at, bottom)).2 = bottom;
                if frag.after != Class::Allow {
                    let (first, start, end) = run.take().unwrap();
                    self.whole_piece(first, start, end, avoid_from, out);
                    out.pending = frag.after;
                }
            } else {
                self.pieces(item, at, avoid_from, out);
            }
        }
        if let Some((first, start, end)) = run {
            self.whole_piece(first, start, end, avoid_from, out);
        }
    }

    /// Breaks on the first and last in-flow children propagate to a row item.
    fn edge_break(&self, item: NodeId, before: bool, depth: u8) -> Class {
        let frag = self.boxes.frag(item);
        let edge = if before { frag.before } else { frag.after };
        let style = self.boxes.style_at(item);
        if depth == 0
            || edge == Class::Force
            || !matches!(
                style.display,
                crate::flow::Display::Block | crate::flow::Display::FlowRoot
            )
            || style.overflow.y != crate::flow::Overflow::Visible
            || self.boxes.multicol(item).is_some()
        {
            return edge;
        }
        let mut children =
            self.boxes.kids_of(item).iter().copied().filter(|&c| {
                !self.boxes.out_of_flow(c) && self.boxes.style_at(c).display != crate::flow::Display::None
            });
        let child = if before { children.next() } else { children.next_back() };
        child.map_or(edge, |child| edge.max(self.edge_break(child, before, depth - 1)))
    }

    /// Parallel items share a row break. Only use rows that follow each
    /// other down the column, with no spanning or overlapping rows.
    fn row_pieces(&self, k: NodeId, top: f32, avoid_from: usize, out: &mut Pieces) -> bool {
        use crate::flow::{AbsoluteAxis, Display, GridContainerStyle as _};
        let style = self.boxes.style_at(k);
        let reverse = match style.display {
            Display::Flex if style.flex_direction.is_row() => style.flex_wrap.is_reverse(),
            Display::Grid => false,
            Display::GridLanes if style.lanes_axis() == AbsoluteAxis::Vertical => false,
            _ => return false,
        };
        let kids = self.boxes.kids_of(k);
        if self.boxes.frag(k).rules
            || !kids.iter().any(|&item| {
                let frag = self.boxes.frag(item);
                frag.before != Class::Allow
                    || frag.after != Class::Allow
                    || frag.avoid_inside
                    || !self.boxes.kids_of(item).is_empty()
            })
        {
            return false;
        }
        let container = self.boxes.layout(k);
        let mut start = container.border.top + container.padding.top;
        let mut end = start;
        let mut rows = smallvec::SmallVec::<[Piece; 4]>::new();
        let mut requested = false;
        let mut after = Class::Allow;
        for i in 0..kids.len() {
            let item = kids[if reverse { kids.len() - 1 - i } else { i }];
            if self.boxes.out_of_flow(item) || self.boxes.style_at(item).display == Display::None {
                continue;
            }
            let b = self.boxes.layout(item);
            let y = b.location.y;
            let bottom = y + b.size.height;
            if (y - start).abs() > EPSILON {
                if (y - end).abs() > EPSILON {
                    return false;
                }
                start = y;
            }
            let before = self.edge_break(item, true, inline::DEPTH);
            if rows.last().is_none_or(|last| y > last.top + EPSILON) {
                rows.push(Piece {
                    top: y,
                    bottom,
                    class: after,
                });
                after = Class::Allow;
            }
            let row = rows.last_mut().unwrap();
            row.class = row.class.max(before);
            end = end.max(bottom);
            row.bottom = end;
            if out.limit.is_some_and(|h| end - start > h + EPSILON) {
                return false;
            }
            after = after.max(self.edge_break(item, false, inline::DEPTH));
            requested |= before != Class::Allow || after != Class::Allow || self.boxes.frag(item).avoid_inside;
        }
        let height = container.size.height;
        if !requested
            || rows.is_empty()
            || (height - container.border.bottom - container.padding.bottom - end).abs() > EPSILON
        {
            return false;
        }
        rows[0].top = 0.0;
        rows.last_mut().unwrap().bottom = height;
        for row in rows {
            out.pending = out.pending.max(row.class);
            out.push(top + row.top, top + row.bottom, avoid_from);
        }
        out.pending = out.pending.max(after);
        true
    }

    /// Gathers box `k`'s pieces into `out`, its border box's top at `top` in the flow (see [`Pieces`]). Inside a
    /// box that avoids breaks, from piece `avoid_from` on.
    fn pieces(&mut self, k: NodeId, top: f32, avoid_from: usize, out: &mut Pieces) {
        let l = *self.boxes.layout(k);
        let frag = self.boxes.frag(k);
        out.pending = out.pending.max(frag.before);
        let avoid_from = if frag.avoid_inside {
            avoid_from.min(out.pieces.len())
        } else {
            avoid_from
        };
        let bottom = top + l.size.height;
        let inner_top = l.border.top + l.padding.top;
        let inner_bottom = l.border.bottom + l.padding.bottom;
        let kind = self.boxes.kind(k);
        let style = self.boxes.style_at(k);
        let text = matches!(kind, Kind::Text(_) | Kind::TextBox(..));
        let leaf = self.boxes.kids_of(k).is_empty();
        let stack = matches!(style.display, crate::flow::Display::Flex | crate::flow::Display::Grid);
        // In a definite box that fits, overflowing descendants must not
        // push the following sibling past its column.
        let fixed = !style.size.height.is_auto() && out.limit.is_some_and(|h| l.size.height <= h + EPSILON);
        let block = matches!(
            style.display,
            crate::flow::Display::Block | crate::flow::Display::FlowRoot
        );
        let stacked = stack && !fixed && self.stacked_items(k, inner_top, l.size.height - inner_bottom);
        let monolithic = style.overflow.x != crate::flow::Overflow::Visible
            || style.overflow.y != crate::flow::Overflow::Visible
            // A fixed column must not cut a size-contained box. When balancing
            // without a height limit the content still supplies the extent.
            || (out.limit.is_some() && style.contain.contains(crate::flow::Contain::BLOCK_SIZE))
            || self.boxes.ruby(k).is_some()
            // Lines that run down the page would be cut across.
            || self.boxes.turned(k)
            // A table's cells are side by side, and its borders and its rows' backgrounds are drawn as one.
            || self.boxes.is_table(k)
            || self.boxes.multicol(k).is_some();
        if monolithic || (leaf && !text) {
            self.whole_piece(k, top, bottom, avoid_from, out);
        } else if !(text || block || stacked) {
            if !self.row_pieces(k, top, avoid_from, out) {
                self.whole_piece(k, top, bottom, avoid_from, out);
            }
        } else if text {
            // Its lines, with the orphans and widows of the element whose text it is.
            let owner = match kind {
                Kind::Text(_) => self.boxes.parent(k).map_or_else(Frag::default, |p| self.boxes.frag(p)),
                _ => frag,
            };
            let room = Size {
                width: (l.size.width - l.border.left - l.border.right - l.padding.left - l.padding.right).max(0.0),
                height: (l.size.height - inner_top - inner_bottom).max(0.0),
            };
            let mut lines = std::mem::take(&mut out.lines);
            self.measure.lines(kind, room.width, &mut lines);
            let inner_top = inner_top + self.measure.lowered(kind, room);
            let count = lines.len();
            if count == 0 {
                out.push(top, bottom, avoid_from);
            }
            for (i, &(a, b)) in lines.iter().enumerate() {
                if i > 0 && (i < owner.orphans as usize || count - i < owner.widows as usize) {
                    out.pending = out.pending.max(Class::Avoid);
                }
                let a = if i == 0 { top } else { top + inner_top + a };
                let b = top + inner_top + b;
                let last = i + 1 == count;
                // What's left of a box taller than its lines comes after them.
                let left = last && b + inner_bottom + EPSILON < bottom;
                out.push(a, if last && !left { bottom.max(b) } else { b }, avoid_from);
                if left {
                    out.push(b, bottom, avoid_from);
                }
            }
            out.lines = lines;
        } else {
            if inner_top > 0.0 {
                out.push(top, top + inner_top, avoid_from);
                out.pending = out.pending.max(Class::Avoid);
            }
            if stacked {
                self.stack_pieces(k, top, avoid_from, out);
            } else {
                let kids: Vec<NodeId> = self
                    .boxes
                    .kids_of(k)
                    .iter()
                    .copied()
                    .filter(|&c| self.boxes.style_at(c).display != crate::flow::Display::None)
                    .collect();
                let alone = kids.len() == 1;
                for c in kids {
                    let at = top + self.boxes.layout(c).location.y;
                    if !self.boxes.out_of_flow(c) {
                        self.pieces(c, at, avoid_from, out);
                    } else if alone
                        && self.boxes.style_at(c).position == crate::flow::Position::Absolute
                        && let Some(h) = out.limit
                        && (!out.parallel || l.size.height > h)
                        && self.boxes.layout(c).size.height > h
                        && self.boxes.can_slice(c, h)
                    {
                        // When balancing, or when the parent itself needs to split, its only
                        // child's height still supplies the breaks for the enclosing box.
                        self.whole_piece(c, at, at + self.boxes.layout(c).size.height, avoid_from, out);
                    }
                }
            }
            if inner_bottom > 0.0 {
                out.pending = out.pending.max(Class::Avoid);
                out.push(bottom - inner_bottom, bottom, avoid_from);
            }
        }
        out.pending = out.pending.max(frag.after);
    }
}

#[cfg(test)]
mod tests;
