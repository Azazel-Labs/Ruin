//! Leaves whose lines a clamp counts or cuts: one that's in a block clamped with others (see
//! [`crate::flow::compute::clamp`]), or is one itself, clamped to a height.

use super::view::{Measure, View};
use super::*;
use crate::flow::{BlockContext, Rect, ResolveOrZero};

impl<M: Measure> View<'_, M> {
    /// Lays out leaf `n` from `inputs` with those of its lines that are kept: which they are may be a matter of `ctx`, the
    /// formatting context it's in.
    #[cold]
    #[inline(never)]
    pub(super) fn clamped_leaf(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        let kind = self.boxes.kind(n);
        let output = match ctx.filter(|ctx| ctx.clamps()) {
            Some(ctx) => {
                let found = ctx.clamped_leaf(n);
                let (lines, cut) = found.unwrap_or_default();
                self.measure.clamp(kind, lines, cut);
                let output = self.leaf_past_cache(n, inputs, Some(ctx));
                if found.is_none() {
                    let mut bottoms = std::mem::take(&mut self.boxes.bottoms);
                    let edges = self.leaf_edges(n, &inputs);
                    self.bottoms(n, &inputs, &output, edges, Some(ctx), &mut bottoms);
                    bottoms.iter_mut().for_each(|b| *b += edges.top);
                    ctx.clamp_lines(n, &bottoms);
                    self.boxes.bottoms = bottoms;
                }
                output
            }
            None => self.leaf_in_height(n, inputs),
        };
        self.boxes.keep_none(n);
        output
    }

    /// Lays out leaf `n`, a clamp of its own, from `inputs` with the lines that fit in the height it may have.
    fn leaf_in_height(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        let kind = self.boxes.kind(n);
        let style = self.boxes.style_at(n);
        let most = style.clamp.and_then(|c| c.lines());
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let edges = self.leaf_edges(n, &inputs);
        let around = edges.top + edges.bottom;
        let own = |d: crate::flow::Dimension| {
            let px = crate::flow::MaybeResolve::maybe_resolve(d, inputs.parent_size.height, calc)?;
            Some(match style.box_sizing {
                crate::flow::BoxSizing::BorderBox => px,
                crate::flow::BoxSizing::ContentBox => px + around,
            })
        };
        let (least, limit) = (own(style.min_size.height.into()), own(style.max_size.height.into()));
        let sized = own(style.size.height).map(|h| h.min(limit.unwrap_or(h)).max(least.unwrap_or(0.0)));
        let room = inputs
            .known_dimensions
            .height
            .or(sized)
            .or(limit.map(|h| h.max(least.unwrap_or(0.0))));
        self.measure.clamp(kind, most, false);
        let output = self.leaf_past_cache(n, inputs, None);
        let Some(room) = room else { return output };
        let mut bottoms = std::mem::take(&mut self.boxes.bottoms);
        self.bottoms(n, &inputs, &output, edges, None, &mut bottoms);
        let fit = bottoms.iter().take_while(|&&b| b + around <= room + 0.01).count();
        let all = fit == bottoms.len();
        self.boxes.bottoms = bottoms;
        if all {
            return output;
        }
        self.measure.clamp(kind, Some(fit as u16), false);
        self.leaf_past_cache(n, inputs, None)
    }

    /// Lays out leaf `n` from `inputs`, past `ruin::flow`'s cache.
    fn leaf_past_cache(&mut self, n: NodeId, inputs: LayoutInput, ctx: Option<&mut BlockContext<'_>>) -> LayoutOutput {
        if self.node(n).len == 0 {
            return self.uncached_layout(n, inputs, ctx);
        }
        let mut bands = std::mem::take(&mut self.boxes.bands);
        bands.clear();
        if let Some(ctx) = &ctx
            && self.boxes.floaters > 0
        {
            self.float_bands(n, &inputs, ctx, None, &mut bands);
        }
        let output = self.inline_layout(n, inputs, &mut bands, ctx);
        self.boxes.bands = bands;
        output
    }

    /// Leaf `n`'s padding and border together.
    fn leaf_edges(&self, n: NodeId, inputs: &LayoutInput) -> Rect<f32> {
        if matches!(self.boxes.kind(n), Kind::Text(_)) {
            return Rect::ZERO;
        }
        let style = self.boxes.style_at(n);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding: Rect<f32> = style.padding.resolve_or_zero(inputs.parent_size.width, calc);
        let border: Rect<f32> = style.border.resolve_or_zero(inputs.parent_size.width, calc);
        padding + border
    }

    /// The bottom of each of leaf `n`'s lines, as it was just laid out from `inputs` as `output`, from its content box's
    /// top.
    fn bottoms(
        &mut self,
        n: NodeId,
        inputs: &LayoutInput,
        output: &LayoutOutput,
        edges: Rect<f32>,
        ctx: Option<&BlockContext<'_>>,
        out: &mut Vec<f32>,
    ) {
        let mut bands = Vec::new();
        if let Some(ctx) = ctx
            && self.boxes.floaters > 0
        {
            self.float_bands(n, inputs, ctx, None, &mut bands);
        }
        let width = (output.size.width - edges.left - edges.right).max(0.0);
        self.measure.bottoms(self.boxes.kind(n), width, &bands, out);
    }
}
