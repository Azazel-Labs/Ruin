//! Leaves with inline boxes in their text (`inline-block`, `inline-flex`, `inline-grid`): the boxes are the leaf's
//! children, sized first, then laid out in its lines as glyphs are, and placed where the text puts them.

use crate::flow::compute::common::sizing_keyword::{SizingKeywordResolution, resolve_sizing_keyword};
use crate::flow::{BlockContext, LengthPercentageAuto, MaybeResolve};
use crate::flow::{
    Dimension, Line, LineBaseline, OofCandidates, OofPositioningArea, RequestedAxis, ResolveOrZero, SizingMode,
};
use crate::text::InlineBox;

use super::view::{Measure, View};
use super::*;
use crate::layout::sizing;

/// A text leaf's style.
static PLAIN: Style = Style::DEFAULT;

/// What [`View::inline_layout`] works out of a leaf's inline boxes, kept from one leaf to the next.
#[derive(Default)]
pub(crate) struct Objects {
    /// Each box as its text takes it: its margin box's width, and how far it reaches above and below its baseline.
    boxes: Vec<InlineBox>,
    /// Each box's size and margins, to place it with.
    laid: Vec<(Size<f32>, crate::flow::Rect<f32>)>,
    /// Where the text puts each box: its left edge and baseline.
    places: Vec<Point<f32>>,
    /// The out-of-flow boxes in some of the boxes, by which box, that are placed in one further out.
    positioned: Vec<(usize, OofCandidates)>,
}

/// An inline box, or a cell, as it was laid out to measure the text or the table it's in (see [`Boxes::measured`]).
#[derive(Clone, Debug)]
pub(crate) struct Measured {
    /// What it was laid out from.
    input: LayoutInput,
    size: Size<f32>,
    /// Its baseline, from its top.
    baseline: Option<f32>,
    /// The out-of-flow boxes in it that are placed in one further out.
    positioned: OofCandidates,
    /// Of a cell: how far its content reached, or how much of its height was its scrollers' (see `View::lay_out_cell`).
    reach: f32,
    /// Of a cell: the baselines of its first and last lines, from the top of its content box when that's lines, and
    /// else from its own top, with its content where it was laid out.
    lines: [Option<f32>; 2],
}

/// A cell laid out.
pub(super) struct LaidCell {
    pub(super) out: LayoutOutput,
    /// How far down its content reaches in the height it was given or, with none, how much of the height it came out at
    /// is its scrollers' content's.
    pub(super) reach: f32,
    /// Its lines (see [`Measured`]), when that's what it was known to come out as, and what's in it was left as it was.
    pub(super) known: Option<[Option<f32>; 2]>,
}

impl Measured {
    /// Cell `out`, laid out from `input`.
    pub(super) fn cell(input: LayoutInput, out: &LayoutOutput, reach: f32, lines: [Option<f32>; 2]) -> Measured {
        Measured {
            input,
            size: out.size,
            baseline: out.baselines.first,
            positioned: out.oof_candidates.clone(),
            reach,
            lines,
        }
    }

    /// What a cell's table goes by of its layout.
    pub(super) fn of_cell(&self) -> LaidCell {
        let mut out = LayoutOutput::from_outer_size(self.size);
        out.baselines = Baselines::from_first(self.baseline);
        out.oof_candidates = self.positioned.clone();
        LaidCell {
            out,
            reach: self.reach,
            known: Some(self.lines),
        }
    }
}

/// The most ways a box is laid out to measure its text that are kept from one layout to the next: the narrowest and
/// widest it may be and two widths between, with a height to share and without. While boxes are laid out, all are: one
/// deep in others is asked by each height they come out at.
pub(super) const MEASURED: usize = 8;

#[cfg(test)]
std::thread_local! {
    /// Has nothing in [`Boxes::measured`] be used, to compare with.
    pub(crate) static KEEP_NOTHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Boxes {
    /// What box `k` came out as the last time it was measured from `input`, if that's kept.
    pub(super) fn known(&self, k: NodeId, input: &LayoutInput) -> Option<&Measured> {
        #[cfg(test)]
        if KEEP_NOTHING.get() {
            return None;
        }
        self.measured.get(&index(k))?.iter().find(|m| m.input == *input)
    }

    pub(super) fn keep_measured(&mut self, k: NodeId, m: Measured) {
        let kept = self.measured.entry(index(k)).or_default();
        if kept.len() == MEASURED {
            self.grown.push(index(k));
        }
        kept.push(m);
    }
}

/// The widths that are by a box's content.
const BY_CONTENT: [Dimension; 4] = [
    Dimension::auto(),
    Dimension::fit_content(),
    Dimension::min_content(),
    Dimension::max_content(),
];

impl<M: Measure> View<'_, M> {
    /// Lays out leaf `n`, which has inline boxes in its text: they're its children, in the text's order. Each is
    /// sized as CSS sizes an inline box, as wide as its content but no wider than the room the text has (shrink to
    /// fit, unless it has a width); the text is laid out with each box in its line as a glyph that wide, reaching
    /// as far above and below the baseline as its margin box does around its own baseline; and when laid out,
    /// each box goes where the text put it.
    pub(crate) fn inline_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        bands: &mut Vec<crate::text::Band>,
        ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        #[cfg(test)]
        {
            self.boxes.runs += 1;
        }
        let before = self.boxes.laid_out;
        let kind = self.boxes.nodes[index(n)].kind;
        // A text leaf's style is the default (see `sizing::measure_box`), which costs less than a copy of its own.
        let plain = matches!(kind, Kind::Text(_));
        let own = (!plain).then(|| self.boxes.style_at(n).clone());
        let style = own.as_ref().unwrap_or(&PLAIN);
        // Its padding and border: none, for one of the default style.
        let own_edges = || match &own {
            Some(style) => (
                style.padding.resolve_or_zero(inputs.parent_size, |_, _| 0.0),
                style.border.resolve_or_zero(inputs.parent_size, |_, _| 0.0),
            ),
            None => (crate::flow::Rect::ZERO, crate::flow::Rect::ZERO),
        };
        let width_only = inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal;
        // Taken while the boxes are laid out: one may hold inline boxes of its own.
        let mut objects = std::mem::take(&mut self.boxes.objects);
        let mut sized = false;
        let floats = self.measure.floats(kind);
        let count = floats.as_ref().map_or(0, |f| f.len());
        let mut floated = Vec::new();
        if let Some(floats) = &floats
            && let (Some(width), _) | (None, AvailableSpace::Definite(width)) =
                (inputs.known_dimensions.width, inputs.available_space.width)
            && !width_only
        {
            floated = match ctx {
                Some(ctx) => self.place_floats(n, inputs, width, floats, &mut objects, bands, ctx),
                None => {
                    let mut own = crate::flow::BlockFormattingContext::new();
                    let mut ctx = own.root_block_context();
                    ctx.set_width(width);
                    self.place_floats(n, inputs, width, floats, &mut objects, bands, &mut ctx)
                }
            };
        }
        let bands = &*bands;
        let tall = self.lines_block_height(kind, &inputs, style);
        let alone = if width_only && count == 0 {
            self.measure.box_alone(kind)
        } else {
            None
        };
        // As a leaf is (see `sizing::measure_box`): the text measured in the content box.
        let measure = |known: Size<Option<f32>>, avail: Size<AvailableSpace>| {
            let room = known.width.map_or(avail.width, AvailableSpace::Definite);
            if let Some(edges) = alone {
                // As wide as the box, which needn't be laid out to tell.
                let width = known.width.unwrap_or_else(|| {
                    let k = self.boxes.kids_of(n)[0];
                    (edges + self.object_width(k, room, tall)).max(0.0)
                });
                return Size {
                    width,
                    height: known.height.unwrap_or(0.0),
                };
            }
            self.size_objects(n, count, room, tall, inputs.run_mode, width_only, &mut objects);
            sized = true;
            self.measure.text(kind, &objects.boxes, known, avail, width_only, bands)
        };
        let mut output = if plain {
            sizing::plain_leaf_layout(inputs, false, measure)
        } else {
            crate::flow::compute_leaf_layout(inputs, style, |_, _| 0.0, measure)
        };
        // A line keeps the margins above and below it apart, however low it is.
        output.margins_can_collapse_through = false;
        if count > 0 && inputs.known_dimensions.width.is_none() {
            output.size.width = self.width_with_floats(n, count, &inputs, output.size.width);
        }
        if inputs.run_mode == RunMode::ComputeSize {
            if sized {
                self.forget_unlike(n, &objects.laid);
            }
            let unlike =
                |(k, l, _): &(NodeId, Layout, _)| l.size != self.boxes.layout(*k).size || self.boxes.shares_height(*k);
            if floated.iter().any(unlike) {
                self.boxes.forget_layouts(n);
            }
            // That's all there is to forget for what was laid out here.
            self.boxes.laid_out = before;
        } else {
            self.boxes.laid_out = before.wrapping_add(1);
        }
        if inputs.run_mode == RunMode::PerformLayout {
            // In a cell, its table moves them after.
            self.boxes.forget_shift(n);
            let (padding, border) = own_edges();
            let width = (output.size.width - padding.left - padding.right - border.left - border.right).max(0.0);
            if !sized {
                // Its size was known without measuring its text: the boxes are sized in its content box.
                self.size_objects(
                    n,
                    count,
                    AvailableSpace::Definite(width),
                    tall,
                    inputs.run_mode,
                    false,
                    &mut objects,
                );
            }
            self.forget_unlike(n, &objects.laid);
            // Its boxes stay as they are at other widths while they and its text still fit, if nothing about them
            // is a share of its width (see `Boxes::stretches_from`).
            let widest = objects.boxes.iter().fold(0.0f32, |w, b| w.max(b.width));
            // One as wide as the room there is may have been held to it, and widen with it.
            let held = widest + SAME >= width;
            let holds = count == 0 && !held && objects.positioned.is_empty() && self.boxes.boxes_hold(n);
            let Objects {
                boxes,
                laid,
                places,
                positioned,
            } = &mut objects;
            let mut positioned = positioned.drain(..).peekable();
            // Those in its inline boxes, by which.
            let mut inner = Vec::new();
            self.measure.places(kind, boxes, width, bands, places);
            // Its text may sit elsewhere beside boxes that are where they were, on another baseline of theirs.
            if self.measure.rebanded() || !boxes.is_empty() {
                self.boxes.note_change(n);
            }
            let (left, top) = (padding.left + border.left, padding.top + border.top);
            for (i, (b, &(size, margin))) in boxes.iter().zip(laid.iter()).enumerate() {
                let Some(&k) = self.boxes.kids_of(n).get(i) else {
                    break;
                };
                // A box on a line a clamp cut isn't there.
                let below = Point {
                    x: 0.0,
                    y: output.size.height - top + b.ascent,
                };
                let at = places.get(i).unwrap_or(&below);
                self.boxes.suppress(k, i >= places.len());
                let ks = self.boxes.style_at(k);
                let calc = |v, basis| self.boxes.resolve_calc(v, basis);
                let within = Size {
                    width: Some(width),
                    height: tall,
                };
                // Where the text put it, moved from there by `position: relative`.
                let moved = self.relative_shift(k, within);
                let layout = Layout {
                    order: i as u32,
                    location: Point {
                        x: left + at.x + margin.left + moved.x,
                        y: top + at.y - b.ascent + margin.top + moved.y,
                    },
                    size,
                    scrollbar_size: Size::ZERO,
                    border: ks.border.resolve_or_zero(within, calc),
                    padding: ks.padding.resolve_or_zero(within, calc),
                    margin,
                };
                self.set_unrounded_layout(k, &layout);
                if let Some((_, mut found)) = positioned.next_if(|p| p.0 == i) {
                    found.translate(layout.location);
                    inner.push((count + i, found));
                }
            }
            drop(positioned);
            let first = self.node(n).len - count as u32;
            let mut held = Vec::new();
            for (i, found) in inner {
                self.held_in_text(kind, boxes, width, bands, i, (left, top), found, &mut held, &mut output);
            }
            for (k, mut layout, mut found) in floated {
                // Moved by the inline elements it's in, which the text beside it doesn't go by.
                let by = self.measure.moved_by(kind, width, (layout.order - first) as usize);
                layout.location.x += by.x;
                layout.location.y += by.y;
                let i = (layout.order - first) as usize;
                let cut = self.measure.cuts(kind, boxes, width, bands, i, true);
                self.boxes.suppress(k, cut);
                self.set_unrounded_layout(k, &layout);
                found.translate(layout.location);
                self.held_in_text(kind, boxes, width, bands, i, (left, top), found, &mut held, &mut output);
            }
            if let Some(at) = &floats {
                self.positioned_in_text(n, at, boxes, width, bands, (left, top), &mut held, &mut output);
            }
            // Those this box holds are placed in it, and the rest go on up.
            output.oof_positioning_area = Some(OofPositioningArea {
                size: Size {
                    width: output.size.width - border.left - border.right,
                    height: output.size.height - border.top - border.bottom,
                },
                offset: Point {
                    x: border.left,
                    y: border.top,
                },
            });
            crate::flow::compute_oof_layout(self, n, &mut output);
            // Those an inline element in its text holds are placed in that element's box, kept as this one's.
            for (area, candidate) in held {
                let claims = crate::flow::ContainingBlockClaims {
                    absolute: true,
                    fixed: false,
                    top_layer: false,
                };
                let placed =
                    crate::flow::compute_oof_layout_for_area(self, n, &[candidate], area, style.direction, claims);
                self.add_hoisted_children(n, &placed.hoisted);
            }
            self.boxes.nodes[index(n)].stretch_from = if holds {
                let across = output.size.width - width;
                self.measure
                    .inline_stretch_from(kind, &inputs, style)
                    .max(widest + across + SAME)
            } else {
                f32::INFINITY
            };
        }
        // Its first baseline is its text's, which a flex or grid container may line it up by.
        if output.baselines.first.is_none() && !width_only {
            let (padding, border) = own_edges();
            let width = output.size.width - padding.left - padding.right - border.left - border.right;
            if let Some((first, last)) = self.measure.baselines(kind, width.max(0.0), Some(bands)) {
                let top = padding.top + border.top;
                output.baselines = Baselines {
                    first: Some(top + first),
                    last: Some(top + last),
                };
            }
        }
        self.boxes.objects = objects;
        output
    }

    /// Keeps leaf `n` among the boxes laid out differently if the floats beside its lines are elsewhere than they were:
    /// its box may be where it was, and as big.
    pub(super) fn note_bands(&mut self, n: NodeId) {
        if self.measure.rebanded() {
            self.boxes.note_change(n);
        }
    }

    /// Has leaf `n` and the boxes holding it laid out again when they next are, rather than answered from the layouts
    /// they keep, if its inline boxes, `laid` out just now, aren't as big as in those: it was laid out for a box to be
    /// measured, maybe, where it has other room. So may what's in one whose height is a share of its block's be.
    fn forget_unlike(&mut self, n: NodeId, laid: &[(Size<f32>, crate::flow::Rect<f32>)]) {
        let kids = self.boxes.kids_of(n);
        let unlike = |(&k, &(size, _)): (&NodeId, &(Size<f32>, _))| {
            size != self.boxes.layout(k).size || self.boxes.shares_height(k)
        };
        if kids.iter().zip(laid).any(unlike) {
            self.boxes.forget_layouts(n);
        }
    }

    /// The absolutely positioned boxes in leaf `n`'s text (those of `at`, its floats' and theirs, that are), laid out
    /// `width` wide beside `bands` in its content box (at `left` and `top` in it): each where it is in the text, which
    /// is where it goes unless its insets place it (CSS 2.2 10.3.7). One that was inline goes just after the text
    /// before it, and one that was a block goes at the start of the line under that text. Those an inline element in
    /// the text holds go to `held` with that element's box, to be placed in it, and the rest go on in `output`.
    #[allow(clippy::too_many_arguments)]
    fn positioned_in_text(
        &mut self,
        n: NodeId,
        at: &[u32],
        boxes: &[InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        (left, top): (f32, f32),
        held: &mut Vec<(OofPositioningArea, crate::flow::OofCandidate)>,
        output: &mut LayoutOutput,
    ) {
        use crate::flow::{AxisStaticEdge, AxisStaticPosition};
        use crate::layout::{BLOCK_LEVEL, EDGED};
        let kind = self.boxes.nodes[index(n)].kind;
        let first = self.node(n).len as usize - at.len();
        for (i, &at) in at.iter().enumerate() {
            let k = self.boxes.kids_of(n)[first + i];
            let position = self.boxes.style_at(k).position;
            if !position.is_out_of_flow() {
                continue;
            }
            let (block, edged) = (at & BLOCK_LEVEL != 0, at & EDGED != 0);
            let cut = self.measure.cuts(kind, boxes, width, bands, i, false);
            self.boxes.suppress(k, cut);
            if cut {
                continue;
            }
            let line = self
                .measure
                .line_at(kind, boxes, width, bands, (at & !(BLOCK_LEVEL | EDGED)) as usize);
            let (x, y, rtl) = match line {
                Some(line) if block => {
                    let x = if line.rtl { width } else { 0.0 };
                    (x, if line.fresh && !edged { line.top } else { line.bottom }, line.rtl)
                }
                Some(line) => (line.x, line.top, line.rtl),
                None => (0.0, 0.0, false),
            };
            let by = self.measure.moved_by(kind, width, i);
            let (x, y) = (x + by.x, y + by.y);
            let edge = if rtl {
                AxisStaticEdge::End
            } else {
                AxisStaticEdge::Start
            };
            let candidate = crate::flow::OofCandidate {
                node: k,
                order: (first + i) as u32,
                position,
                top_layer: self.boxes.top_layer(k),
                static_position: Point {
                    x: AxisStaticPosition::from_edge(left + x, edge),
                    y: AxisStaticPosition::from_edge(top + y, AxisStaticEdge::Start),
                },
            };
            let mut found = OofCandidates::new();
            found.push(candidate);
            self.held_in_text(kind, boxes, width, bands, i, (left, top), found, held, output);
        }
    }

    /// Puts the positioned boxes `found` in box `i` in leaf `kind`'s text (as [`Measure::held_by`] counts them), or that
    /// box itself, in `held` with the box of the inline element in the text that is their containing block, if one is,
    /// and else in `output`. A fixed box's is the viewport, or a transformed box, never an inline element, and nothing in
    /// the text holds one in the top layer.
    #[allow(clippy::too_many_arguments)]
    fn held_in_text(
        &mut self,
        kind: Kind,
        boxes: &[InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        i: usize,
        (left, top): (f32, f32),
        mut found: OofCandidates,
        held: &mut Vec<(OofPositioningArea, crate::flow::OofCandidate)>,
        output: &mut LayoutOutput,
    ) {
        let holds = |c: &crate::flow::OofCandidate| c.position == crate::flow::Position::Absolute && !c.top_layer;
        let by = found.as_slice().iter().any(holds);
        let by = by.then(|| self.measure.held_by(kind, boxes, width, bands, i)).flatten();
        let Some(r) = by else {
            output.oof_candidates.append(&mut found);
            return;
        };
        let area = OofPositioningArea {
            size: Size {
                width: r.right - r.left,
                height: r.bottom - r.top,
            },
            offset: Point {
                x: left + r.left,
                y: top + r.top,
            },
        };
        for &c in found.as_slice() {
            if holds(&c) {
                held.push((area, c));
            } else {
                output.oof_candidates.push(c);
            }
        }
    }

    /// Places the floats in leaf `n`'s text, laid out `width` wide in formatting context `ctx`, one after the other: each
    /// at the top of the line it's met in, which its text goes on beside, or under that line when it doesn't fit
    /// beside what's on it before the float (CSS 2.2 9.5.1). `at` has their places in the text, and `bands` is
    /// where floats narrow the lines, those here in it too when it's done. Returns each one's box, its layout and
    /// the boxes out of flow in it.
    #[allow(clippy::too_many_arguments)]
    fn place_floats(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        width: f32,
        at: &[u32],
        objects: &mut Objects,
        bands: &mut Vec<crate::text::Band>,
        ctx: &mut BlockContext<'_>,
    ) -> Vec<(NodeId, Layout, OofCandidates)> {
        let kind = self.boxes.nodes[index(n)].kind;
        let tall = self.lines_block_height(kind, &inputs, self.boxes.style_at(n));
        self.size_objects(
            n,
            at.len(),
            AvailableSpace::Definite(width),
            tall,
            inputs.run_mode,
            false,
            objects,
        );
        let first = self.node(n).len as usize - at.len();
        let mut placed = Vec::with_capacity(at.len());
        let mut kept = crate::flow::KeptBands::default();
        for (i, &at) in at.iter().enumerate() {
            let k = self.boxes.kids_of(n)[first + i];
            let ks = self.boxes.style_at(k);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let Some(direction) = ks.float.float_direction() else {
                continue;
            };
            let clear = ks.clear;
            let within = Size {
                width: Some(width),
                height: tall,
            };
            let margin = ks.margin.resolve_or_zero(within, calc);
            let (border, padding) = (
                ks.border.resolve_or_zero(within, calc),
                ks.padding.resolve_or_zero(within, calc),
            );
            // `position: relative` moves it from there alone.
            let moved = self.relative_shift(k, within);
            let room = (width - margin.left - margin.right).max(0.0);
            let (known, room) = match resolve_sizing_keyword(
                ks.size.width,
                Some(room),
                Some(width),
                margin.horizontal_axis_sum(),
                calc,
            ) {
                Some(SizingKeywordResolution::Measure(room)) => (None, room),
                Some(SizingKeywordResolution::Exact(width)) => (Some(width), AvailableSpace::Definite(width)),
                None => (None, AvailableSpace::Definite(room)),
            };
            let input = LayoutInput {
                run_mode: RunMode::PerformLayout,
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Both,
                known_dimensions: Size {
                    width: known,
                    height: None,
                },
                known_dimensions_are_definite: Size {
                    width: known.is_some(),
                    height: false,
                },
                parent_size: within,
                available_space: Size {
                    width: room,
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let mut out = self.compute_child_layout(k, input);
            let size = out.size;
            let outer = Size {
                width: size.width + margin.left + margin.right,
                height: size.height + margin.top + margin.bottom,
            };
            let y = match self.measure.line_at(kind, &objects.boxes, width, bands, at as usize) {
                Some(line) if line.used > 0.0 && line.used + outer.width > line.room + SAME => line.bottom,
                Some(line) => line.top,
                None => 0.0,
            };
            let area = self.boxes.float_area(k, outer, margin, border, padding, width);
            let corner = ctx.place_floated_box(k.into(), outer, y, direction, clear, false, area);
            bands.clear();
            self.float_bands(n, &inputs, ctx, Some(&mut kept), bands);
            let layout = Layout {
                order: (first + i) as u32,
                location: Point {
                    x: corner.x + margin.left + moved.x,
                    y: corner.y + margin.top + moved.y,
                },
                size,
                scrollbar_size: Size::ZERO,
                border,
                padding,
                margin,
            };
            placed.push((k, layout, out.oof_candidates.take()));
        }
        placed
    }

    /// The width of leaf `n`, whose text is `text` wide, with the `count` floats in it, as wide as what it's asked
    /// for (`inputs`): side by side with the text, or each on a line of its own at its narrowest.
    fn width_with_floats(&mut self, n: NodeId, count: usize, inputs: &LayoutInput, text: f32) -> f32 {
        let room = inputs.available_space.width;
        let mut floats = crate::flow::FloatIntrinsicWidthCalculator::new(room);
        let first = self.node(n).len as usize - count;
        for i in first..first + count {
            let k = self.boxes.kids_of(n)[i];
            let ks = self.boxes.style_at(k);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let Some(direction) = ks.float.float_direction() else {
                continue;
            };
            let clear = ks.clear;
            let margin = ks.margin.resolve_or_zero(Size::ZERO.map(Some), calc);
            let width = match resolve_sizing_keyword(ks.size.width, None, None, margin.horizontal_axis_sum(), calc) {
                Some(SizingKeywordResolution::Measure(room)) => room,
                Some(SizingKeywordResolution::Exact(width)) => AvailableSpace::Definite(width),
                None => room,
            };
            let input = LayoutInput {
                run_mode: RunMode::ComputeSize,
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Horizontal,
                known_dimensions: Size::NONE,
                known_dimensions_are_definite: Size {
                    width: false,
                    height: false,
                },
                parent_size: Size::NONE,
                available_space: Size {
                    width,
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let width = self.compute_child_layout(k, input).size.width;
            floats.add_float(width + margin.left + margin.right, direction, clear);
        }
        match room {
            AvailableSpace::MinContent => text.max(floats.result()),
            AvailableSpace::MaxContent => text + floats.result(),
            // Never narrower than its text at that width, which may overflow it: with no float beside it, the text's.
            AvailableSpace::Definite(room) => (text + floats.result()).min(room.max(floats.result()).max(text)),
        }
    }

    /// How wide inline box `k`'s margin box is in text that has `room` across, as [`View::size_objects`] sizes it,
    /// without laying it out.
    fn object_width(&mut self, k: NodeId, room: AvailableSpace, tall: Option<f32>) -> f32 {
        self.boxes.objects_sized += 1;
        let deep = |n| self.boxes.deep_in_lines(n);
        let unknown = tall.is_some() && self.boxes.shares_height(k) && self.boxes.parent(k).is_some_and(deep);
        let parent_size = Size {
            width: room.into_option(),
            height: tall.filter(|_| !unknown),
        };
        let ks = self.boxes.style_at(k);
        let margin = ks
            .margin
            .resolve_or_zero(parent_size, |v, b| self.boxes.resolve_calc(v, b));
        let across = margin.left + margin.right;
        let own = ks.size.width;
        let width = self.width_by_content(k, own, room, across, parent_size);
        let room = room.map_definite_value(|r| r - across);
        across + width.unwrap_or_else(|| self.asked_width(k, room, parent_size))
    }

    /// How wide inline box `k` is, whose `width` is `own`, when that's by its content: in `room` less its margins
    /// (`across`) if it's `auto` or `fit-content`, a button's own width.
    fn width_by_content(
        &mut self,
        k: NodeId,
        own: Dimension,
        room: AvailableSpace,
        across: f32,
        parent_size: Size<Option<f32>>,
    ) -> Option<f32> {
        if own == Dimension::auto() || own == Dimension::fit_content() {
            Some(self.shrunk_width(k, room, across, parent_size))
        } else if own == Dimension::min_content() {
            Some(self.asked_width(k, AvailableSpace::MinContent, parent_size))
        } else if own == Dimension::max_content() {
            Some(self.asked_width(k, AvailableSpace::MaxContent, parent_size))
        } else {
            None
        }
    }

    /// How wide inline box `k` is as wide as its content but no wider than `room` less its margins (`across`), unless
    /// its narrowest is (shrink to fit).
    fn shrunk_width(&mut self, k: NodeId, room: AvailableSpace, across: f32, parent_size: Size<Option<f32>>) -> f32 {
        match room {
            AvailableSpace::Definite(r) => {
                let max = self.asked_width(k, AvailableSpace::MaxContent, parent_size);
                if max <= r - across {
                    max
                } else {
                    self.asked_width(k, AvailableSpace::MinContent, parent_size)
                        .max(r - across)
                }
            }
            space => self.asked_width(k, space, parent_size),
        }
    }

    /// How wide box `k` is in `space`, by its style and content.
    fn asked_width(&mut self, k: NodeId, space: AvailableSpace, parent_size: Size<Option<f32>>) -> f32 {
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::InherentSize,
            axis: RequestedAxis::Horizontal,
            known_dimensions: Size::NONE,
            known_dimensions_are_definite: Size {
                width: false,
                height: false,
            },
            parent_size,
            available_space: Size {
                width: space,
                height: AvailableSpace::MaxContent,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        let may = self.node(k).len > 0;
        self.measured_object(k, input, parent_size, may).0.size.width
    }

    /// Sizes the inline boxes of leaf `n` (its children but the last `floats`) for text that has `room` across, into
    /// `objects`: each one's width (as
    /// wide as its content up to the room, if its own width is `auto`), its height laid out at that width, and how
    /// far it reaches above and below its baseline. With `width_only` in a box that's only measured, nothing is laid
    /// out for how tall those with boxes in them are: each would be at a width that's only asked about, and so would each
    /// in it, at twice as many a level.
    #[allow(clippy::too_many_arguments)]
    fn size_objects(
        &mut self,
        n: NodeId,
        floats: usize,
        room: AvailableSpace,
        tall: Option<f32>,
        run_mode: RunMode,
        width_only: bool,
        objects: &mut Objects,
    ) {
        self.boxes.objects_sized += 1;
        let width_only = width_only && self.boxes.measuring;
        if width_only {
            // The text then has boxes of no height in it, till it's laid out.
            self.boxes.forget_layouts(n);
        }
        objects.boxes.clear();
        objects.laid.clear();
        objects.positioned.clear();
        let basis = room.into_option();
        let parent_size = Size {
            width: basis,
            height: tall,
        };
        let within = parent_size;
        let mut deep = None;
        for i in 0..self.node(n).len as usize - floats {
            let k = self.boxes.kids_of(n)[i];
            let mut parent_size = within;
            if tall.is_some() && self.boxes.shares_height(k) && *deep.get_or_insert_with(|| self.boxes.deep_in_lines(n))
            {
                parent_size.height = None;
            }
            let ks = self.boxes.style_at(k);
            let margin = ks
                .margin
                .resolve_or_zero(parent_size, |v, b| self.boxes.resolve_calc(v, b));
            let across = margin.left + margin.right;
            let own = ks.size.width;
            let leaf = self.node(k).len == 0;
            // Whether it's as wide laid out as when asked its width: one with a ratio may be as wide as its height makes
            // it, and so may one with lines the other way, or one as wide as what's in it says.
            let sure = (ks.aspect_ratio.is_none() || self.boxes.is_table(k))
                && !self.boxes.turned(k)
                && (BY_CONTENT.contains(&own)
                    || ks
                        .size
                        .width
                        .maybe_resolve(basis, |v, b| self.boxes.resolve_calc(v, b))
                        .is_some());
            let width = self.width_by_content(k, own, room, across, parent_size);
            let input = LayoutInput {
                run_mode: RunMode::PerformLayout,
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Both,
                known_dimensions: Size { width, height: None },
                known_dimensions_are_definite: Size {
                    width: width.is_some(),
                    height: false,
                },
                parent_size,
                available_space: Size {
                    width: room.map_definite_value(|r| r - across),
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            if width_only && !leaf && sure {
                let input = LayoutInput {
                    run_mode: RunMode::ComputeSize,
                    axis: RequestedAxis::Horizontal,
                    ..input
                };
                let width = width.unwrap_or_else(|| self.measured_object(k, input, parent_size, true).0.size.width);
                objects.boxes.push(InlineBox {
                    width: width + across,
                    ascent: 0.0,
                    descent: 0.0,
                });
                continue;
            }
            // Only its size and baseline count while the text is measured, or a box it's in is: they're known from the
            // last time.
            let outer = self.boxes.measuring;
            let measuring = outer || run_mode == RunMode::ComputeSize;
            let skipped = self.boxes.skipped;
            self.boxes.measuring = measuring;
            let (
                Measured {
                    size,
                    baseline,
                    positioned,
                    ..
                },
                known,
            ) = self.measured_object(k, input, parent_size, measuring && !leaf);
            self.boxes.measuring = outer;
            if known && run_mode == RunMode::PerformLayout {
                self.boxes.skipped += 1;
            }
            if self.boxes.skipped != skipped {
                // Not all in it was laid out: it is before it's drawn, and so are the boxes holding it.
                self.boxes.forget_layouts(n);
            }
            if !positioned.is_empty() {
                objects.positioned.push((i, positioned));
            }
            let tall = margin.top + size.height + margin.bottom;
            let ascent = baseline.map_or(tall, |b| margin.top + b);
            // Raised for its height too (`vertical-align: middle`, `text-top`, `text-bottom`): it reaches that
            // much further above its baseline, and that much less below.
            let (up, down) = self.measure.box_align(self.boxes.nodes[index(n)].kind, i);
            let raise = up * ascent + down * (tall - ascent);
            objects.boxes.push(InlineBox {
                width: size.width + across,
                ascent: ascent + raise,
                descent: tall - ascent - raise,
            });
            objects.laid.push((size, margin));
        }
    }

    /// Inline box `k` laid out or measured from `input` in a block `parent_size` big: as it came out the last time, when
    /// it `may` be answered so and others are in its lines. With whether it was.
    fn measured_object(
        &mut self,
        k: NodeId,
        input: LayoutInput,
        parent_size: Size<Option<f32>>,
        may: bool,
    ) -> (Measured, bool) {
        if may && let Some(m) = self.boxes.known(k, &input) {
            return (m.clone(), true);
        }
        let before = (self.boxes.objects_sized, self.boxes.tables_sized);
        let mut out = self.compute_child_layout(k, input);
        let positioned = out.oof_candidates.take();
        let baseline = match input.run_mode {
            RunMode::PerformLayout => self.object_baseline(k, parent_size, &out),
            _ => None,
        };
        let m = Measured {
            input,
            size: out.size,
            baseline,
            positioned,
            reach: 0.0,
            lines: [None; 2],
        };
        // One with no inline boxes or tables in it is soon laid out again.
        if may && (self.boxes.objects_sized, self.boxes.tables_sized) != before {
            self.boxes.keep_measured(k, m.clone());
        }
        (m, false)
    }

    /// Where the baseline is that inline box `k`, just laid out in a block `parent_size` big as `out`, sits on its line
    /// with, from its top; `None` for its bottom margin edge.
    ///
    /// An inline-block sits on its last line's, or, when it hides or scrolls its overflow, on its bottom margin edge;
    /// an inline-flex or inline-grid on its first line's, and an inline-table on its first row's. (With `baseline-source`,
    /// any on its first or its last.)
    fn object_baseline(&mut self, k: NodeId, parent_size: Size<Option<f32>>, out: &LayoutOutput) -> Option<f32> {
        let ks = self.boxes.style_at(k);
        let line = ks.line_baseline;
        let blocky = ks.display == crate::flow::Display::FlowRoot;
        let last = line == LineBaseline::Last || (blocky && line != LineBaseline::First);
        let scrolls =
            !self.boxes.is_table(k) && (ks.overflow.x.is_scroll_container() || ks.overflow.y.is_scroll_container());
        let own_lines = matches!(self.boxes.nodes[index(k)].kind, Kind::TextBox(..));
        let size = out.size;
        let found = if line == LineBaseline::BorderBottom {
            Some(size.height)
        } else if let LineBaseline::BelowMiddle(below) = line {
            let (padding, border) = self.edges(k, parent_size);
            let (top, bottom) = (padding.top + border.top, padding.bottom + border.bottom);
            Some((top + size.height - bottom) / 2.0 + below)
        } else if (scrolls && blocky && line == LineBaseline::Content)
            || line == LineBaseline::MarginBottom
            || self.boxes.turned(k)
        {
            // A box whose lines run across this line has no baseline along it.
            None
        } else if self.boxes.ruby(k).is_some()
            || self.boxes.math_baseline(k).is_some()
            || self.boxes.is_table(k)
            || ks.display == crate::flow::Display::GridLanes
        {
            // A ruby sits on its bases' baseline, a table on its first row's, a formula on its own and grid lanes on
            // the highest of their first items', which their layouts give.
            if line == LineBaseline::Last {
                out.baselines.last
            } else {
                out.baselines.first
            }
        } else if own_lines {
            // Text in the box: its lines' baselines, past the box's padding and border.
            let (padding, border) = self.edges(k, parent_size);
            let inner = size.width - padding.left - padding.right - border.left - border.right;
            let kind = self.boxes.nodes[index(k)].kind;
            let room = Size {
                width: inner.max(0.0),
                height: size.height - padding.top - padding.bottom - border.top - border.bottom,
            };
            let top = padding.top + border.top + self.measure.lowered(kind, room);
            self.measure
                .baselines(kind, room.width, None)
                .map(|(first, l)| top + if last { l } else { first })
        } else if blocky {
            self.text_baseline(k, last, false, DEPTH)
        } else if last {
            out.baselines.last
        } else {
            out.baselines.first
        };
        // A box that scrolls has its content's no further than its edges.
        if scrolls && !matches!(line, LineBaseline::BelowMiddle(_)) {
            found.map(|b| b.clamp(0.0, size.height.max(0.0)))
        } else {
            found
        }
    }

    /// How tall the block that leaf `n` (of `kind`, styled `style`, laid out with `inputs`) puts its lines in is, if
    /// that's definite: what a percent height of a box in them is a share of, as are those of its floats and the
    /// vertical insets of its relative boxes. A text box is that block itself, and an anonymous leaf is in its
    /// parent's content box. `None` where the height depends on the content, where a percent height is `auto`.
    fn lines_block_height(&self, kind: Kind, inputs: &LayoutInput, style: &Style) -> Option<f32> {
        if !matches!(kind, Kind::TextBox(..)) {
            return inputs.parent_size.height;
        }
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding = style.padding.resolve_or_zero(inputs.parent_size.width, calc);
        let border = style.border.resolve_or_zero(inputs.parent_size.width, calc);
        let edges = padding.top + padding.bottom + border.top + border.bottom;
        let known = inputs
            .known_dimensions
            .height
            .filter(|_| inputs.known_dimensions_are_definite.height);
        // Of its border box, as what's known of its size is.
        let own = known.or_else(|| {
            let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                edges
            } else {
                0.0
            };
            let basis = inputs.parent_size.height;
            let h = style.size.height.maybe_resolve(basis, calc)? + adjust;
            let max = style.max_size.height.maybe_resolve(basis, calc).map(|m| m + adjust);
            let min = style.min_size.height.maybe_resolve(basis, calc).map(|m| m + adjust);
            Some(h.min(max.unwrap_or(f32::INFINITY)).max(min.unwrap_or(0.0)))
        })?;
        Some((own - edges).max(0.0))
    }

    /// How far `position: relative` moves box `k` from where it's laid out, in a containing block `within` big:
    /// by its `left` or else its `right`, and its `top` or else its `bottom`. A percentage of a size that isn't
    /// known moves it none. Nothing for a box not relatively positioned.
    fn relative_shift(&self, k: NodeId, within: Size<Option<f32>>) -> Point<f32> {
        let ks = self.boxes.style_at(k);
        if ks.position != crate::flow::Position::Relative {
            return Point::ZERO;
        }
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let shift = |start: LengthPercentageAuto, end: LengthPercentageAuto, basis: Option<f32>| {
            let start = start.maybe_resolve(basis, calc);
            start
                .or_else(|| end.maybe_resolve(basis, calc).map(|v| -v))
                .unwrap_or(0.0)
        };
        Point {
            x: shift(ks.inset.left, ks.inset.right, within.width),
            y: shift(ks.inset.top, ks.inset.bottom, within.height),
        }
    }

    /// Box `k`'s padding and border, by its style: it may be measured alone so far, with nothing in its layout.
    fn edges(&self, k: NodeId, parent_size: Size<Option<f32>>) -> (crate::flow::Rect<f32>, crate::flow::Rect<f32>) {
        let style = self.boxes.style_at(k);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        (
            style.padding.resolve_or_zero(parent_size, calc),
            style.border.resolve_or_zero(parent_size, calc),
        )
    }

    /// Where the first and last lines are of cell `k`, just laid out as `out` (see [`Measured::lines`]).
    pub(super) fn cell_lines(
        &mut self,
        k: NodeId,
        parent_size: Size<Option<f32>>,
        out: &LayoutOutput,
    ) -> [Option<f32>; 2] {
        let kind = self.boxes.nodes[index(k)].kind;
        if matches!(kind, Kind::Text(_) | Kind::TextBox(..)) {
            let (padding, border) = self.edges(k, parent_size);
            let inner = out.size.width - (padding + border).horizontal_axis_sum();
            let lines = self.measure.baselines(kind, inner.max(0.0), None);
            return [lines.map(|l| l.0), lines.map(|l| l.1)];
        }
        let shifted = self.boxes.shifted_down(k);
        [false, true].map(|last| self.text_baseline(k, last, false, DEPTH).map(|b| b - shifted))
    }

    /// The baseline of the first (or `last`) line of text in box `k`, laid out, from the top of its border box:
    /// its first (or last) child in flow that has text, looked for `depth` boxes deep. With `item`, only its first
    /// child in flow is looked in, as a flex or grid container's first item is: one with no text has its bottom
    /// edge for a baseline. The last baseline of a block that hides or scrolls its overflow is its bottom margin edge.
    ///
    /// In a cell it's looked for as deep again, as where a cell's lines are may be known from before (see
    /// [`Boxes::known_lines`]) and is the same however deep the cell is.
    fn text_baseline(&mut self, k: NodeId, last: bool, item: bool, depth: u8) -> Option<f32> {
        if let Some((dom, _)) = self.boxes.multicol(k)
            && let Some(plan) = self.boxes.plans().iter().find(|plan| plan.dom == dom)
        {
            let columns = plan.columns.clone();
            let l = self.boxes.layout(k);
            let top = l.padding.top + l.border.top;
            return self.columns_baseline(k, top, &columns, last, depth);
        }
        let n = self.boxes.kids_of(k).len();
        (0..n).find_map(|i| {
            let kid = self.boxes.kids_of(k)[if last { n - 1 - i } else { i }];
            self.kid_baseline(kid, last, item, depth)
        })
    }

    /// [`View::text_baseline`] of the box holding `kid`, if that's in `kid`.
    pub(super) fn kid_baseline(&mut self, kid: NodeId, last: bool, item: bool, depth: u8) -> Option<f32> {
        if self.boxes.out_of_flow(kid) || self.boxes.style_at(kid).display == crate::flow::Display::None {
            return None;
        }
        let l = *self.boxes.layout(kid);
        if self.boxes.turned(kid) {
            // Its lines run across, so none of them is a baseline here.
            return item.then_some(l.location.y + l.size.height);
        }
        let style = self.boxes.style_at(kid);
        if last
            && matches!(
                style.display,
                crate::flow::Display::Block | crate::flow::Display::FlowRoot
            )
            && (style.overflow.x.is_scroll_container() || style.overflow.y.is_scroll_container())
            && self.boxes.strut_baseline(kid).is_none()
            && !self.boxes.is_table(kid)
        {
            return Some(l.location.y + l.size.height + l.margin.bottom);
        }
        let kind = self.boxes.nodes[index(kid)].kind;
        let cell = self.boxes.part(kid) == Some(Part::Cell);
        let known = if cell {
            self.boxes.known_lines.get(&index(kid)).map(|l| l[usize::from(last)])
        } else {
            None
        };
        let found = if matches!(kind, Kind::Text(_) | Kind::TextBox(..)) {
            let inner = l.size.width - l.padding.left - l.padding.right - l.border.left - l.border.right;
            let room = Size {
                width: inner.max(0.0),
                height: l.size.height - l.padding.top - l.padding.bottom - l.border.top - l.border.bottom,
            };
            let top = l.padding.top + l.border.top + self.measure.lowered(kind, room);
            match known {
                Some(line) => line.map(|b| top + b),
                None => self
                    .measure
                    .baselines(kind, room.width, None)
                    .map(|(first, end)| top + if last { end } else { first }),
            }
        } else if let Some(line) = known {
            line.map(|b| b + self.boxes.shifted_down(kid))
        } else if let Some(b) = self.boxes.strut_baseline(kid) {
            Some(l.padding.top + l.border.top + b)
        } else if let Some(b) = self.boxes.math_baseline(kid) {
            Some(b)
        } else if cell {
            self.text_baseline(kid, last, false, DEPTH)
        } else if depth > 0 {
            // A flex or grid container has its first item's even where that has no text.
            let of_item = !last
                && matches!(
                    style.display,
                    crate::flow::Display::Flex | crate::flow::Display::Grid | crate::flow::Display::GridLanes
                );
            self.text_baseline(kid, last, of_item, depth - 1)
        } else {
            None
        };
        found
            .or_else(|| item.then_some(l.size.height))
            .map(|b| l.location.y + b)
    }
}

/// How deep in an inline box its line of text is looked for.
pub(super) const DEPTH: u8 = 8;
