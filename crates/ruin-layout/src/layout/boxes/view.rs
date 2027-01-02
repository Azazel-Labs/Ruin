//! Marking boxes dirty, computing a layout, and the view `ruin::flow` lays boxes out through.

use super::*;

impl Boxes {
    pub(crate) fn layout(&self, n: NodeId) -> &Layout {
        &self.layouts[index(n)]
    }

    /// Whether reading a layout out takes only where each box is, at any size of the page: no box can have lines in its
    /// gaps, columns, a table's or formula's marks, floats or anchors, and none is turned.
    pub(crate) fn only_placed(&self) -> bool {
        #[cfg(feature = "math")]
        if !self.maths.is_empty() {
            return false;
        }
        self.tables.is_empty()
            && !self.vertical
            && !self.has_floats()
            && !self.has_anchors()
            && !self.frags.iter().any(|f| f.rules || f.columns.is_some())
    }

    /// Drops what was measured of `n` and the boxes holding it, up to the first that has a fixed size (see
    /// [`fixed_size`]), which [`Boxes::compute`] lays out again on its own.
    pub(crate) fn mark_dirty(&mut self, n: NodeId) {
        // Boxes gone through since the last layout have had their ancestors gone through too, up to the first of a
        // fixed size, which is to be laid out again. That a box keeps nothing doesn't say so: a layout may leave one
        // empty in boxes that aren't.
        if self.dirty_call == 0 {
            self.dirty_call = self.next_call();
        }
        let call = self.dirty_call;
        let mut next = Some(n);
        let mut first = true;
        while let Some(n) = next {
            self.forget_asked(index(n));
            self.unstretch(index(n));
            self.forget_math(n);
            self.nodes[index(n)].widths = Widths::None;
            self.clear_cache(index(n));
            if std::mem::replace(&mut self.nodes[index(n)].kept, call) == call && !first {
                break;
            }
            let node = &self.nodes[index(n)];
            // `n` itself changed, maybe in how it's placed: only a box it's in can be laid out on its own.
            // One with a box in it that a box holding it places isn't on its own: that may be its own to place now.
            let alone = self.inputs.get(node.input as usize).is_some_and(|&(_, held)| !held);
            if !first && alone && fixed_size(&self.styles[self.style_of[index(n)] as usize]) {
                self.relayout.push(n);
                break;
            }
            first = false;
            next = node.parent;
        }
    }

    /// Drops what was measured of every box holding `n`.
    pub(crate) fn mark_holders_dirty(&mut self, n: NodeId) {
        let mut next = self.nodes[index(n)].parent;
        while let Some(n) = next {
            self.forget_asked(index(n));
            self.unstretch(index(n));
            self.forget_math(n);
            let node = &mut self.nodes[index(n)];
            node.widths = Widths::None;
            let parent = node.parent;
            self.clear_cache(index(n));
            next = parent;
        }
    }

    /// Drops the layouts that box `n` and the boxes holding it keep, but not what was measured of them, as what's in it
    /// was laid out unlike it is in those: measuring a text lays its inline boxes out too, a block its floats, a table
    /// its cells and a multi-column box its content, and what a box keeps from its last layout would then leave them as
    /// they were measured. They're laid out again when they next are.
    pub(crate) fn forget_layouts(&mut self, n: NodeId) {
        let mut next = Some(n);
        while let Some(n) = next {
            self.unstretch(index(n));
            let node = &self.nodes[index(n)];
            next = node.parent;
            if let Some(c) = self.caches.get_mut(node.cache as usize) {
                c.forget_layout();
            }
        }
    }

    /// Lets go of the oldest of what inline boxes came out as measured (see [`Boxes::measured`]) past what's kept.
    fn trim_measured(&mut self) {
        while let Some(i) = self.grown.pop() {
            if let Some(kept) = self.measured.get_mut(&i) {
                let more = kept.len().saturating_sub(inline::MEASURED);
                kept.drain(..more);
            }
        }
    }

    /// Starts or stops keeping the boxes [`Boxes::compute`] lays out differently (see [`Boxes::changed`]); starting
    /// forgets those kept before.
    pub(crate) fn track_changes(&mut self, on: bool) {
        self.track = on;
        if on {
            self.changed.clear();
            self.margin_moved = false;
        }
    }

    /// Whether a box laid out differently while changes were tracked has another bottom margin.
    pub(crate) fn margin_moved(&self) -> bool {
        self.margin_moved
    }

    /// The boxes laid out somewhere else or at another size while changes were tracked, in no order, maybe more
    /// than once.
    pub(crate) fn changed(&self) -> &[NodeId] {
        &self.changed
    }

    /// Adds box `n` to those laid out differently, while they're kept.
    pub(crate) fn note_change(&mut self, n: NodeId) {
        if self.track {
            self.changed.push(n);
        }
    }

    /// Size a detached formatting root without consuming the principal tree's relayout queue.
    pub(crate) fn compute_detached<M: Measure>(&mut self, root: NodeId, width: AvailableSpace, measure: M) {
        self.dirty_call = 0;
        let mut view = View { boxes: self, measure };
        crate::flow::compute_root_layout(
            &mut view,
            root,
            Size {
                width,
                height: AvailableSpace::MaxContent,
            },
        );
    }

    /// Lays out the tree under `root` in `avail`, measuring leaves with `measure`.
    pub(crate) fn compute<M>(&mut self, root: NodeId, avail: Size<AvailableSpace>, measure: M)
    where
        M: Measure,
    {
        // The document's box is in the root element's frame.
        let avail = if self.vertical {
            self.frame(root).size(avail)
        } else {
            avail
        };
        self.look_at_images_again();
        self.dirty_call = 0;
        self.trim_measured();
        let mut view = View { boxes: self, measure };
        crate::flow::compute_root_layout(&mut view, root, avail);
        // Lay the boxes of a fixed size that changed inside out again on their own, as they were last laid out,
        // unless that was just done. One that comes out a different size after all (its style changed too) has
        // the boxes holding it laid out again.
        let mut relayout = std::mem::take(&mut view.boxes.relayout);
        let mut again = false;
        for &n in &relayout {
            let input = match view.node(n).input {
                NONE => continue,
                i => view.boxes.inputs[i as usize].0,
            };
            if let Some(out) = view.boxes.cached(index(n), &input) {
                // The page's box places those it holds each time, but notes which only when it's laid out itself.
                if !out.oof_candidates.is_empty() {
                    view.boxes.mark_holders_dirty(n);
                    again = true;
                }
                continue;
            }
            let size = view.boxes.layouts[index(n)].size;
            let out = view.child_layout(n, input, None);
            // A box placed against an anchor in it may be placed somewhere else (see docs/anchor.md), and so may
            // one outside it.
            if out.size != size || !out.oof_candidates.is_empty() || view.boxes.holds_anchor(n) {
                view.boxes.mark_holders_dirty(n);
                again = true;
            } else {
                #[cfg(test)]
                {
                    view.boxes.alone += 1;
                }
            }
        }
        relayout.clear();
        view.boxes.relayout = relayout;
        if again {
            crate::flow::compute_root_layout(&mut view, root, avail);
        }
    }
}

/// A text leaf as block layout sees it: block-level text in its container's formatting context, so the floats
/// there narrow its lines (its own style, the default, is a flex container's).
static BLOCK_TEXT: std::sync::LazyLock<Style> = std::sync::LazyLock::new(|| Style {
    display: crate::flow::Display::Block,
    ..Style::DEFAULT
});

/// What lays out the leaves' text, for [`View`].
pub(crate) trait Measure {
    /// Leaf `kind`'s layout from `inputs`, and the narrowest width it lays out alike at but for its width (see
    /// `sizing::stretch_from`).
    /// Beside floats, `bands` are where they narrow its lines (see [`View::float_bands`]).
    fn leaf(
        &mut self,
        inputs: LayoutInput,
        kind: Kind,
        style: &Style,
        bands: &[crate::text::Band],
    ) -> (LayoutOutput, f32);

    /// The size of leaf `kind`'s text, given its content box's `known` size and the room it has (`avail`), with
    /// its inline boxes `boxes` in it (in the text's order). Only its width when `width_only`.
    fn text(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        known: Size<Option<f32>>,
        avail: Size<AvailableSpace>,
        width_only: bool,
        bands: &[crate::text::Band],
    ) -> Size<f32>;

    /// Where leaf `kind`'s text laid out `width` wide with inline boxes `boxes` puts them: each one's left edge and
    /// the baseline it sits on, from its content box's top left, in the text's order, into `out`.
    fn places(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        out: &mut Vec<Point<f32>>,
    );

    /// How tall leaf `kind`'s lines are, but for what's taller in them: the first of its text's.
    fn line_height(&mut self, kind: Kind) -> f32;

    /// Space above and below the font in a simple ruby base that an annotation can use.
    fn ruby_leading(&mut self, kind: Kind, height: f32, baseline: f32) -> (f32, f32);

    /// The byte offsets in leaf `kind`'s text of the floats and positioned boxes in it, which are its last children,
    /// in order, each with [`BLOCK_LEVEL`](crate::layout::BLOCK_LEVEL) set for a positioned box that was a block.
    fn floats(&mut self, kind: Kind) -> Option<std::sync::Arc<[u32]>>;

    /// The line of leaf `kind`'s text that a float or positioned box at byte `at` is met in: see [`Leaf::line_at`].
    ///
    /// [`Leaf::line_at`]: crate::layout::leaf::Leaf::line_at
    fn line_at(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        at: usize,
    ) -> Option<crate::layout::leaf::LineAt>;

    /// The containing block of the positioned box that is leaf `kind`'s `i`th of [`Measure::floats`], or of those in
    /// the float that is, if an inline element in its text is that: see [`Leaf::held_area`]. Its inline boxes come
    /// after those.
    ///
    /// [`Leaf::held_area`]: crate::layout::leaf::Leaf::held_area
    fn held_by(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        i: usize,
    ) -> Option<crate::flow::Rect<f32>>;

    /// How far the inline elements that leaf `kind`'s `i`th of [`Measure::floats`] is in move it, by `position: relative`.
    fn moved_by(&mut self, kind: Kind, width: f32, i: usize) -> Point<f32>;

    /// Whether a clamp cut what holds leaf `kind`'s `i`th of [`Measure::floats`], a `float` or a positioned box: see
    /// [`Leaf::cuts`].
    ///
    /// [`Leaf::cuts`]: crate::layout::leaf::Leaf::cuts
    fn cuts(
        &mut self,
        kind: Kind,
        boxes: &[crate::text::InlineBox],
        width: f32,
        bands: &[crate::text::Band],
        i: usize,
        float: bool,
    ) -> bool;

    /// Clears exclusions retained for painting before reusing a layout without surrounding floats.
    fn clear_bands(&mut self, kind: Kind);

    /// Whether floats narrow the lines of what was laid out since this was last asked elsewhere than they did.
    fn rebanded(&mut self) -> bool;

    /// Keeps `lines` of leaf `kind`'s lines, all of them for `None`, and has the last end in its `block-ellipsis` if what
    /// comes after it is `cut`.
    fn clamp(&mut self, kind: Kind, lines: Option<u16>, cut: bool);

    /// The bottom of each of leaf `kind`'s lines laid out `width` wide beside `bands`, from its content box's top, into
    /// `out`.
    fn bottoms(&mut self, kind: Kind, width: f32, bands: &[crate::text::Band], out: &mut Vec<f32>);

    /// The first and last baselines of leaf `kind`'s text laid out `width` wide, from its content box's top; `None`
    /// for a leaf with no lines.
    fn baselines(&mut self, kind: Kind, width: f32, bands: Option<&[crate::text::Band]>) -> Option<(f32, f32)>;

    /// How far down leaf `kind`'s text is moved in a content box `room` big: a button's label is centered in it.
    fn lowered(&mut self, kind: Kind, room: Size<f32>) -> f32;

    /// How wide the edges beside leaf `kind`'s inline box are, when that box is all its text and nothing but its size
    /// decides the leaf's; `None` for any other leaf.
    fn box_alone(&mut self, kind: Kind) -> Option<f32>;

    /// How wide leaf `kind`'s text is with its lines unbroken, when that's surely no less than its min-content width.
    fn unbroken(&mut self, kind: Kind) -> Option<f32>;

    /// The narrowest leaf `kind`, which has inline boxes in its text and was just laid out from `inputs`, may be
    /// given and lay out alike, its boxes where they are: as [`Measure::leaf`]'s, while its lines start at the
    /// left. Infinity when that's not known.
    fn inline_stretch_from(&mut self, kind: Kind, inputs: &LayoutInput, style: &Style) -> f32;

    /// The top and bottom of each of leaf `kind`'s lines laid out `width` wide, from its content box's top, into
    /// `out`.
    fn lines(&mut self, kind: Kind, width: f32, out: &mut Vec<(f32, f32)>);

    /// The shares of its ascent and of its descent leaf `kind`'s inline box `i` (in the text's order) is raised by
    /// for its height: see [`crate::layout::RunAlign::ascent`].
    fn box_align(&mut self, kind: Kind, i: usize) -> (f32, f32);

    /// Leaf `kind`'s text as a formula has it, its one character drawn at another size when `to` says one: `None`
    /// when it isn't text. It's drawn as it was last asked.
    #[cfg(feature = "math")]
    fn math_token(&mut self, kind: Kind, to: Option<Stretched>) -> Option<Token>;

    /// The first characters of leaf `kind`'s text, one more than an operator has.
    #[cfg(feature = "math")]
    fn math_text(&mut self, kind: Kind) -> [Option<char>; 3];

    /// A root's sign in `font` at `size`, at least `target` tall.
    #[cfg(feature = "math")]
    fn math_radical(&mut self, font: crate::text::FontId, size: f32, target: f32) -> crate::text::MathShape;
}

/// The tree with the measure function, as `ruin::flow` sees it.
pub(crate) struct View<'a, M> {
    pub(crate) boxes: &'a mut Boxes,
    pub(crate) measure: M,
}

impl<M> View<'_, M>
where
    M: Measure,
{
    pub(crate) fn node(&self, n: NodeId) -> &Node {
        &self.boxes.nodes[index(n)]
    }

    /// Lays out box `n` from `inputs`, in the frame it lays its content out in (see [`View::child_layout`]),
    /// keeping its inputs when `keep`.
    pub(crate) fn flat_layout(
        &mut self,
        n: NodeId,
        mut inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
        keep: bool,
    ) -> LayoutOutput {
        if inputs.run_mode == RunMode::PerformHiddenLayout {
            return crate::flow::compute_hidden_layout(self, n);
        }
        if inputs.run_mode == RunMode::PerformLayout {
            self.boxes.lay_out_scroller(n);
        }
        // A size-contained box is sized as if empty in the axes it holds, and its content laid out in that size.
        let style = self.boxes.style_at(n);
        let sized = crate::flow::Contain::INLINE_SIZE.union(crate::flow::Contain::BLOCK_SIZE);
        if style.contain.intersects(sized) {
            let by_style = style.contain.contains(sized) && style.display != crate::flow::Display::None;
            inputs.known_dimensions =
                crate::flow::size_contained(&inputs, style, |val, basis| self.boxes.resolve_calc(val, basis));
            // One with nothing in it that its style alone gives a size, as a long page has many of when what's in its
            // sections is left out: laid out again as it was, it's as it was.
            if by_style
                && self.node(n).len == 0
                && inputs.run_mode == RunMode::PerformLayout
                && self.boxes.floaters == 0
                && !block_ctx.as_ref().is_some_and(|ctx| ctx.clamps())
            {
                if keep {
                    self.boxes.keep_input(n, inputs, false);
                }
                return self.cached_layout(n, inputs, |tree, n, inputs| tree.uncached_layout(n, inputs, block_ctx));
            }
        }
        // Block layout never reads the height it has room for (its children get the room they would under any):
        // questions to a block that differ only there are one question to `ruin::flow`'s cache. A grid asks its items
        // under a min-content height and a max-content one.
        if matches!(
            self.boxes.style_at(n).display,
            crate::flow::Display::Block | crate::flow::Display::FlowRoot
        ) && self.node(n).len > 0
        {
            inputs.available_space.height = AvailableSpace::MaxContent;
        }
        if keep && inputs.run_mode == RunMode::PerformLayout {
            let clamped = self.boxes.clampers > 0 && block_ctx.as_ref().is_some_and(|ctx| ctx.clamps());
            self.boxes.keep_input(n, inputs, clamped);
        }
        // Which of a leaf's lines are kept may be a matter of the others around it, or of its height.
        if self.boxes.clampers > 0
            && matches!(self.boxes.kind(n), Kind::Text(_) | Kind::TextBox(..))
            && (block_ctx.as_ref().is_some_and(|ctx| ctx.clamps())
                || self.boxes.style_at(n).clamp.is_some_and(|c| c.height()))
            && !(inputs.run_mode == RunMode::ComputeSize && inputs.axis == crate::flow::RequestedAxis::Horizontal)
            && self.boxes.style_at(n).display != crate::flow::Display::None
        {
            return self.clamped_leaf(n, inputs, block_ctx);
        }
        // A leaf with inline boxes is laid out with them, which are its children.
        if self.node(n).len > 0 && matches!(self.boxes.nodes[index(n)].kind, Kind::Text(_) | Kind::TextBox(..)) {
            if let Some(ctx) = block_ctx
                && self.boxes.floaters > 0
            {
                let mut bands = std::mem::take(&mut self.boxes.bands);
                bands.clear();
                self.float_bands(n, &inputs, ctx, None, &mut bands);
                let output = self.inline_layout(n, inputs, &mut bands, Some(ctx));
                self.boxes.bands = bands;
                return output;
            }
            // Floats in its own text narrow its lines wherever it is.
            let kind = self.boxes.nodes[index(n)].kind;
            if inputs.run_mode == RunMode::PerformLayout && self.measure.floats(kind).is_none() {
                self.measure.clear_bands(kind);
                self.note_bands(n);
            }
            // Nor does a line of one box take a cache: it's quickly lined up again, and the box keeps its own.
            if matches!(kind, Kind::Text(_)) && self.node(n).len == 1 && self.measure.box_alone(kind).is_some() {
                return self.inline_layout(n, inputs, &mut Vec::new(), None);
            }
            return self.cached_layout(n, inputs, |tree, n, inputs| {
                tree.inline_layout(n, inputs, &mut Vec::new(), None)
            });
        }
        // A leaf asked its width alone answers only that (see `Leaf::measure`), which `ruin::flow`'s cache would give
        // for its size: it's answered afresh, as its records have it.
        if inputs.run_mode == RunMode::ComputeSize
            && inputs.axis == crate::flow::RequestedAxis::Horizontal
            && self.node(n).len == 0
            && self.boxes.style_at(n).display != crate::flow::Display::None
            && !self.boxes.is_table(n)
            && !self.boxes.empty_tracks(n)
        {
            self.boxes.nodes[index(n)].widths.see(inputs.known_dimensions.width);
            let kind = self.boxes.nodes[index(n)].kind;
            let (output, _) = self.measure.leaf(inputs, kind, self.boxes.style_at(n), &[]);
            self.boxes.record(index(n), inputs, &output);
            return output;
        }
        // A block in another's formatting context is laid out by the floats placed before it, and places its own
        // floats there: neither is in what its cache keeps, so while there are floats it's laid out afresh. So it is where
        // its lines count towards a clamp.
        if block_ctx
            .as_ref()
            .is_some_and(|ctx| self.boxes.floaters > 0 || self.boxes.clampers > 0 && ctx.clamps())
            && self.boxes.style_at(n).display == crate::flow::Display::Block
            && self.node(n).len > 0
        {
            return self.uncached_layout(n, inputs, block_ctx);
        }
        // A leaf is answered afresh too, past `ruin::flow`'s cache: what it measures is kept by its text (see
        // `Leaf::measure`), and the answer is quickly made from that, so the leaves, most boxes on most pages, take
        // no cache (see `Node::cache`).
        if self.node(n).len == 0 && self.boxes.style_at(n).display != crate::flow::Display::None {
            return self.uncached_layout(n, inputs, block_ctx);
        }
        // A multi-column box lays its children out at other widths as it's measured: laid out, it lays them out
        // again where they go. So does a table that lays its cells out to find their baselines.
        if inputs.run_mode == RunMode::PerformLayout
            && (self.boxes.multicol(n).is_some() || self.boxes.lays_out_measured(n))
        {
            return self.uncached_layout(n, inputs, block_ctx);
        }
        self.cached_layout(n, inputs, |tree, n, inputs| tree.uncached_layout(n, inputs, block_ctx))
    }

    /// Lays `n` out from `inputs` through `ruin::flow`'s cache, which keeps no layout of a box that not all in it was
    /// laid out for (see `Boxes::skipped`).
    fn cached_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        lay_out: impl FnOnce(&mut Self, NodeId, LayoutInput) -> LayoutOutput,
    ) -> LayoutOutput {
        let skipped = self.boxes.skipped;
        let output = crate::flow::compute_cached_layout(self, n, inputs, lay_out);
        if self.boxes.skipped != skipped && inputs.run_mode == RunMode::PerformLayout {
            self.boxes.unstretch(index(n));
            let cache = self.node(n).cache;
            if let Some(c) = self.boxes.caches.get_mut(cache as usize) {
                c.forget_layout();
            }
        }
        output
    }

    /// Lays `n` out from `inputs`, past `ruin::flow`'s cache.
    pub(crate) fn uncached_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        #[cfg(test)]
        {
            self.boxes.runs += 1;
        }
        let before = self.boxes.laid_out;
        let output = self.layout_of_its_kind(n, inputs, block_ctx);
        if inputs.run_mode == RunMode::PerformLayout {
            self.boxes.laid_out = self.boxes.laid_out.wrapping_add(1);
        } else if self.boxes.laid_out != before {
            self.boxes.forget_layouts(n);
        }
        output
    }

    /// Lays `n` out as its display has it (see [`View::uncached_layout`]).
    fn layout_of_its_kind(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        // A block in a formatting context of its own may be laid out at another width from its elastic record.
        let own_context = block_ctx.is_none();
        self.boxes.nodes[index(n)].widths.see(inputs.known_dimensions.width);
        #[cfg(feature = "math")]
        if self.boxes.lays_out_math(n) && self.boxes.style_at(n).display != crate::flow::Display::None {
            let mut output = self.math_layout(n, inputs);
            if inputs.run_mode == RunMode::PerformLayout {
                crate::flow::compute_oof_layout(self, n, &mut output);
            }
            return output;
        }
        if self.boxes.is_table(n) && self.boxes.style_at(n).display != crate::flow::Display::None {
            let mut output = self.table_layout(n, inputs);
            if inputs.run_mode == RunMode::PerformLayout {
                crate::flow::compute_oof_layout(self, n, &mut output);
            }
            return output;
        }
        // A cell laid out again has its content at its top until its table moves it.
        if inputs.run_mode == RunMode::PerformLayout {
            self.boxes.forget_shift(n);
        }
        // What was a subgrid in it is a grid of its own once it's no grid itself.
        if !self.boxes.inherited_tracks.is_empty() && !is_grid(self.boxes.style_at(n)) {
            for i in 0..self.node(n).len as usize {
                let kid = self.boxes.kids_of(n)[i];
                self.take_inherited_tracks(kid);
            }
        }
        let ruby = self.boxes.ruby(n);
        let custom = self.boxes.custom(n);
        let mut output = match (self.boxes.style_at(n).display, self.node(n).len > 0, ruby, custom) {
            (crate::flow::Display::None, ..) => crate::flow::compute_hidden_layout(self, n),
            // A custom layout's box, even with no items: its size is its layout's.
            (_, _, _, Some(custom)) => self.custom_layout(n, inputs, custom),
            (_, true, Some(ruby), _) => self.ruby_layout(n, inputs, ruby),
            (crate::flow::Display::Block, true, ..) => {
                match own_context.then(|| self.boxes.stretched(n, &inputs)).flatten() {
                    Some(output) => output,
                    None => {
                        let output = crate::flow::compute_block_layout(self, n, inputs, block_ctx);
                        if inputs.run_mode == RunMode::PerformLayout {
                            self.boxes.elastic(n, &inputs, &output);
                        }
                        output
                    }
                }
            }
            (crate::flow::Display::FlowRoot, true, ..) => match self.boxes.multicol(n) {
                Some(spec) => self.multicol_layout(n, inputs, spec),
                None => crate::flow::compute_block_layout(self, n, inputs, None),
            },
            (crate::flow::Display::Flex, true, ..) => crate::flow::compute_flexbox_layout(self, n, inputs),
            (crate::flow::Display::Grid, true, ..) => match self.uniform_grid(n, inputs) {
                Some(output) => output,
                None => crate::flow::compute_grid_layout(self, n, inputs),
            },
            (crate::flow::Display::GridLanes, true, ..) => crate::flow::compute_grid_lanes_layout(self, n, inputs),
            (display, ..) if self.boxes.empty_tracks(n) => match display {
                crate::flow::Display::GridLanes => crate::flow::compute_grid_lanes_layout(self, n, inputs),
                _ => crate::flow::compute_grid_layout(self, n, inputs),
            },
            (_, false, ..) => {
                let kind = self.boxes.nodes[index(n)].kind;
                let mut bands = std::mem::take(&mut self.boxes.bands);
                bands.clear();
                if let Some(ctx) = block_ctx
                    && self.boxes.floaters > 0
                {
                    self.float_bands(n, &inputs, ctx, None, &mut bands);
                }
                let (output, from) = self.measure.leaf(inputs, kind, self.boxes.style_at(n), &bands);
                self.boxes.bands = bands;
                self.boxes.record(index(n), inputs, &output);
                if inputs.run_mode == RunMode::PerformLayout {
                    self.boxes.nodes[index(n)].stretch_from = from;
                    self.note_bands(n);
                }
                output
            }
        };
        if let Some(above) = self.boxes.strut_baseline(n) {
            let style = self.boxes.style_at(n);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let padding = crate::flow::ResolveOrZero::resolve_or_zero(style.padding, inputs.parent_size, calc);
            let border = crate::flow::ResolveOrZero::resolve_or_zero(style.border, inputs.parent_size, calc);
            output.baselines = Baselines::one(Some(padding.top + border.top + above));
        }
        if inputs.run_mode == RunMode::PerformLayout {
            crate::flow::compute_oof_layout(self, n, &mut output);
        }
        output
    }
}

impl<M> View<'_, M>
where
    M: Measure,
{
    /// Where the floats in leaf `n`'s block formatting context (`ctx`, its own block's) narrow its lines, from
    /// its content box's top left, into `out`. `kept` has those it had before the last float was placed.
    pub(crate) fn float_bands(
        &mut self,
        n: NodeId,
        inputs: &LayoutInput,
        ctx: &BlockContext<'_>,
        kept: Option<&mut crate::flow::KeptBands>,
        out: &mut Vec<crate::text::Band>,
    ) {
        let style = self.boxes.style_at(n);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding = crate::flow::ResolveOrZero::resolve_or_zero(style.padding, inputs.parent_size, calc);
        let border = crate::flow::ResolveOrZero::resolve_or_zero(style.border, inputs.parent_size, calc);
        let content = crate::flow::FloatInsets::new(padding.left + border.left, padding.right + border.right);
        let mut floats = Vec::new();
        let line = self.measure.line_height(self.boxes.nodes[index(n)].kind);
        ctx.float_bands(padding.top + border.top, content, line, kept, &mut floats);
        out.extend(floats.iter().map(|f| crate::text::Band {
            top: f.top,
            bottom: f.bottom,
            left: f.left,
            right: f.right,
        }));
    }

    /// Lays out a grid of the shape most are, as `ruin::flow` would, without `ruin::flow`'s bookkeeping for every shape a grid
    /// can take: columns all the same (see [`uniform_columns`]), at the width it's given, and rows made as items
    /// fill them, each as tall as its tallest item, of items that take their place and size from the grid (see
    /// [`uniform_container`] and [`uniform_item`]). `None` for any other grid, or when `ruin::flow` would size a track
    /// some other way than this does: an item too wide for its fr share, or one of another height under a
    /// min-content than a max-content height. The numbers come out as `ruin::flow`'s do, worked out in the same order.
    pub(crate) fn uniform_grid(&mut self, n: NodeId, inputs: LayoutInput) -> Option<LayoutOutput> {
        if self.boxes.plain_grid
            // Where its tracks are is asked for.
            || self.boxes.frag(n).rules
            || (inputs.known_dimensions.height.is_some() && inputs.run_mode == RunMode::ComputeSize)
            || (inputs.run_mode == RunMode::ComputeSize && inputs.axis == crate::flow::RequestedAxis::Horizontal)
        {
            return None;
        }
        let mut tracks = std::mem::take(&mut self.boxes.tracks);
        let mut edges = std::mem::take(&mut self.boxes.edges);
        let mut once = std::mem::take(&mut self.boxes.once);
        let output = self.uniform_grid_in(n, inputs, &mut tracks, &mut edges, &mut once);
        self.boxes.tracks = tracks;
        self.boxes.edges = edges;
        self.boxes.once = once;
        output
    }

    /// Whether grid item `k` lays out alike at its column's width with its height left to its content and with
    /// that height given: a block (whose layout never reads the height it has room for) with nothing in it whose
    /// size or place is a percentage of its height, and no floats about. Laid out the first way as its row is
    /// sized, it needn't be again when that's the row's height.
    pub(crate) fn alike_unstretched(&self, k: NodeId) -> bool {
        let s = self.boxes.style_at(k);
        if self.boxes.floaters > 0
            || s.clamp.is_some_and(|c| c.height())
            || !matches!(s.display, crate::flow::Display::Block | crate::flow::Display::FlowRoot)
            || self.node(k).len == 0
        {
            return false;
        }
        let fixed = |c: NodeId| {
            let cs = self.boxes.style_at(c);
            let fixed = |raw: CompactLength| matches!(tag(raw), LENGTH | AUTO);
            fixed(cs.size.height.into_raw())
                && fixed(cs.min_size.height.into_raw())
                && fixed(cs.max_size.height.into_raw())
                && fixed(cs.inset.top.into_raw())
                && fixed(cs.inset.bottom.into_raw())
        };
        self.boxes.kids_of(k).iter().all(|&c| {
            let cs = self.boxes.style_at(c);
            let leaf = self.node(c).len == 0;
            // An anonymous leaf of text holding inline boxes (a button between blocks, say): its lines don't
            // read the height it has room for, but its boxes' percentages are of `k`'s height.
            let lines = matches!(self.node(c).kind, Kind::Text(_)) && self.boxes.kids_of(c).iter().all(|&b| fixed(b));
            cs.display == crate::flow::Display::None
                || ((leaf || lines || cs.display == crate::flow::Display::Block) && fixed(c))
        })
    }

    /// Puts `n`, the item `order` of a uniform grid, at `at`.
    fn put_item(
        &mut self,
        n: NodeId,
        at: [f32; 2],
        size: Size<f32>,
        padding: crate::flow::Rect<f32>,
        border: crate::flow::Rect<f32>,
        order: usize,
    ) {
        let mut layout = Layout::with_order(order as u32);
        layout.location = Point { x: at[0], y: at[1] };
        layout.size = size;
        layout.padding = padding;
        layout.border = border;
        self.set_unrounded_layout(n, &layout);
    }

    pub(crate) fn uniform_grid_in(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        tracks: &mut Vec<f32>,
        edges: &mut Vec<[f32; 2]>,
        once: &mut Vec<Option<Once>>,
    ) -> Option<LayoutOutput> {
        use crate::flow::{Line, Point, Rect, RequestedAxis, ResolveOrZero, SizingMode};
        let width = inputs.known_dimensions.width?;
        let style = self.boxes.style_at(n);
        let (columns, count) = uniform_columns(style)?;
        if !uniform_container(style) {
            return None;
        }
        let calc = |v, basis| self.boxes.resolve_calc(v, basis);
        let padding: Rect<f32> = style.padding.resolve_or_zero(inputs.parent_size.width, calc);
        let border: Rect<f32> = style.border.resolve_or_zero(inputs.parent_size.width, calc);
        let (column_gap, row_gap) = (pixels(style.gap.width)?, pixels(style.gap.height)?);
        let baseline_hidden = style.contain.suppresses_baseline();
        let len = self.node(n).len as usize;
        if len == 0
            || !self
                .boxes
                .kids_of(n)
                .iter()
                .all(|&k| uniform_item(self.boxes.style_at(k)))
        {
            return None;
        }
        let inset = padding + border;
        let pb = inset.sum_axes();
        let outer_width = width.max(pb.width);
        let inner = outer_width - inset.horizontal_axis_sum();
        let kid = |view: &Self, i: usize| view.boxes.kids_of(n)[i];
        let definite = Size {
            width: true,
            height: true,
        };

        // The columns: a fr share each, as long as every item's minimum contribution (its min-content width, for
        // these items) fits in it, and leaves room over.
        let column = match columns {
            Columns::Px(w) => w,
            Columns::Fr(factor) => {
                let (mut gutters, mut factors) = (0.0f32, 0.0f32);
                for c in 0..count {
                    if c > 0 {
                        gutters += column_gap;
                    }
                    factors += factor;
                }
                let share = factor * ((inner - gutters) / factors.max(1.0));
                tracks.clear();
                tracks.resize(count, 0.0);
                // Nothing is measured where the items fit at a share no wider, or surely fit at this one.
                let measured = if share >= self.fits_from(n) { 0 } else { len };
                for i in 0..measured {
                    let k = kid(self, i);
                    if let Some(most) = self.surely_within(k, share) {
                        let t = &mut tracks[i % count];
                        *t = t.max(most);
                        continue;
                    }
                    let input = LayoutInput {
                        run_mode: RunMode::ComputeSize,
                        sizing_mode: SizingMode::InherentSize,
                        axis: RequestedAxis::Horizontal,
                        known_dimensions: Size::NONE,
                        known_dimensions_are_definite: definite,
                        parent_size: Size::NONE,
                        available_space: Size {
                            width: AvailableSpace::MinContent,
                            height: AvailableSpace::MinContent,
                        },
                        vertical_margins_are_collapsible: Line::FALSE,
                    };
                    let least = self.compute_child_layout(k, input).size.width;
                    let t = &mut tracks[i % count];
                    *t = t.max(least);
                }
                // The tracks in order, with the gutters (none at the edges).
                let mut used = 0.0f32;
                for (c, &base) in tracks.iter().enumerate() {
                    if c > 0 {
                        used += column_gap;
                    }
                    used += base;
                }
                if inner - used <= 0.0 {
                    return None;
                }
                if tracks.iter().any(|&base| share < base) {
                    return None;
                }
                if measured > 0 {
                    self.keep_fits_from(n, tracks.iter().fold(0.0, |w, &base| w.max(base)));
                }
                share
            }
        };

        // Where the tracks go, from the start of the content box.
        edges.clear();
        let mut x = padding.left + border.left;
        for c in 0..count {
            if c > 0 {
                x += column_gap;
            }
            let left = x;
            x += column;
            edges.push([left, x]);
        }

        // The rows: each as tall as its tallest item at the column width, the same under a min-content height as
        // a max-content one. Laying the grid out, an item that lays out alike with its height given (see
        // [`View::alike_unstretched`]) is laid out here, at the width it's placed at (the column's, but for
        // rounding), rather than measured.
        let rows = len.div_ceil(count);
        tracks.clear();
        once.clear();
        once.resize(len, None);
        let perform = inputs.run_mode == RunMode::PerformLayout;
        let all_alike = self.boxes.floaters == 0 && self.node(n).all_alike;
        for r in 0..rows {
            let (mut least, mut most) = (0.0f32, 0.0f32);
            for i in r * count..len.min((r + 1) * count) {
                let k = kid(self, i);
                let item = self.boxes.style_at(k);
                let calc = |v, basis| self.boxes.resolve_calc(v, basis);
                let item_pb = (item.padding.resolve_or_zero(Some(column), calc)
                    + item.border.resolve_or_zero(Some(column), calc))
                .sum_axes();
                let mut input = LayoutInput {
                    run_mode: RunMode::ComputeSize,
                    sizing_mode: SizingMode::InherentSize,
                    axis: RequestedAxis::Vertical,
                    known_dimensions: Size {
                        width: Some(column.max(0.0).max(item_pb.width)),
                        height: None,
                    },
                    known_dimensions_are_definite: definite,
                    parent_size: Size {
                        width: Some(column),
                        height: None,
                    },
                    available_space: Size {
                        width: AvailableSpace::Definite(column.max(0.0)),
                        height: AvailableSpace::MinContent,
                    },
                    vertical_margins_are_collapsible: Line::FALSE,
                };
                if perform && (all_alike || self.alike_unstretched(k)) {
                    let [left, right] = edges[i % count];
                    let width = right - left;
                    input.run_mode = RunMode::PerformLayout;
                    input.axis = RequestedAxis::Both;
                    input.known_dimensions.width = Some(width.max(0.0).max(item_pb.width));
                    input.parent_size.width = Some(width);
                    input.available_space.width = AvailableSpace::Definite(width.max(0.0));
                    let output = self.compute_child_layout(k, input);
                    let height = output.size.height;
                    once[i] = Some(Once {
                        height,
                        baselines: output.baselines,
                        in_flow: output.oof_candidates.is_empty(),
                    });
                    (least, most) = (least.max(height), most.max(height));
                    continue;
                }
                least = least.max(self.compute_child_layout(k, input).size.height);
                input.available_space.height = AvailableSpace::MaxContent;
                most = most.max(self.compute_child_layout(k, input).size.height);
            }
            if least != most.max(least) {
                return None;
            }
            tracks.push(least);
        }
        if perform {
            self.boxes.nodes[index(n)].all_alike = once.iter().all(|o| o.is_some());
        }
        let mut sum = 0.0f32;
        for (r, &h) in tracks.iter().enumerate() {
            if r > 0 {
                sum += row_gap;
            }
            sum += h;
        }
        let size = Size {
            width: outer_width,
            height: (sum + inset.vertical_axis_sum()).max(pb.height),
        };
        if inputs.run_mode == RunMode::ComputeSize {
            return Some(LayoutOutput::from_outer_size(size));
        }
        // A height it's given (as a flex item's final size is) leaves the rows as they are only when it's the one
        // they make; with room over, `ruin::flow` stretches them.
        if inputs.known_dimensions.height.is_some_and(|h| h != size.height) {
            return None;
        }

        let mut y = padding.top + border.top;
        let mut baselines = Baselines::NONE;
        for (r, &h) in tracks.iter().enumerate() {
            if r > 0 {
                y += row_gap;
            }
            let top = y;
            y += h;
            for i in r * count..len.min((r + 1) * count) {
                let k = kid(self, i);
                let [left, right] = edges[i % count];
                let area = Size {
                    width: right - left,
                    height: y - top,
                };
                let item = self.boxes.style_at(k);
                let calc = |v, basis| self.boxes.resolve_calc(v, basis);
                let item_padding: Rect<f32> = item.padding.resolve_or_zero(Some(area.width), calc);
                let item_border: Rect<f32> = item.border.resolve_or_zero(Some(area.width), calc);
                let item_pb = (item_padding + item_border).sum_axes();
                let item_size = Size {
                    width: area.width.max(0.0).max(item_pb.width),
                    height: area.height.max(0.0).max(item_pb.height),
                };
                // Laid out already as its row was sized, at the height it's given.
                if let Some(o) = once[i].filter(|o| o.height == item_size.height) {
                    if !o.in_flow {
                        return None;
                    }
                    self.put_item(k, [left, top], item_size, item_padding, item_border, i);
                    if !baseline_hidden && (i == 0 || i + 1 == once.len()) {
                        include_grid_item(&mut baselines, o.baselines, top, item_size.height);
                    }
                    continue;
                }
                let input = LayoutInput {
                    run_mode: RunMode::PerformLayout,
                    sizing_mode: SizingMode::InherentSize,
                    axis: RequestedAxis::Both,
                    known_dimensions: item_size.map(Some),
                    known_dimensions_are_definite: definite,
                    parent_size: area.map(Some),
                    available_space: Size {
                        width: AvailableSpace::Definite(area.width.max(0.0)),
                        height: AvailableSpace::Definite(area.height.max(0.0)),
                    },
                    vertical_margins_are_collapsible: Line::FALSE,
                };
                let output = self.compute_child_layout(k, input);
                // What's positioned inside goes up through the grid, which `ruin::flow`'s own layout passes on.
                if !output.oof_candidates.is_empty() {
                    return None;
                }
                self.put_item(k, [left, top], item_size, item_padding, item_border, i);
                if !baseline_hidden && (i == 0 || i + 1 == once.len()) {
                    include_grid_item(&mut baselines, output.baselines, top, item_size.height);
                }
            }
        }
        self.boxes.nodes[index(n)].uniform = match columns {
            Columns::Fr(_) => Uniform::Shares(column),
            Columns::Px(_) => Uniform::Fixed,
        };
        #[cfg(test)]
        {
            self.boxes.uniform_grids += 1;
        }
        self.boxes.note_content_end(
            n,
            Size {
                width: edges.last().map(|e| e[1]),
                height: Some(y),
            },
        );
        let mut output = LayoutOutput::from_outer_size(size);
        output.baselines = baselines;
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
        Some(output)
    }
}

/// The first and last items of a uniform grid supply its baselines, using their
/// bottom edges for missing lines.
fn include_grid_item(grid: &mut Baselines, item: Baselines, top: f32, height: f32) {
    grid.include([top + item.first.unwrap_or(height), top + item.last.unwrap_or(height)]);
}

impl<M> TraversePartialTree for View<'_, M>
where
    M: Measure,
{
    type ChildIter<'a>
        = std::iter::Copied<std::slice::Iter<'a, NodeId>>
    where
        Self: 'a;

    fn child_ids(&self, parent: NodeId) -> Self::ChildIter<'_> {
        self.boxes.kids_of(parent).iter().copied()
    }

    fn child_count(&self, parent: NodeId) -> usize {
        self.node(parent).len as usize
    }

    fn get_child_id(&self, parent: NodeId, i: usize) -> NodeId {
        self.boxes.kids_of(parent)[i]
    }
}

impl<M> TraverseTree for View<'_, M> where M: Measure {}

impl<M> LayoutPartialTree for View<'_, M>
where
    M: Measure,
{
    type CoreContainerStyle<'a>
        = &'a Style
    where
        Self: 'a;
    type CustomIdent = String;

    fn get_core_container_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn resolve_calc_value(&self, val: crate::flow::CalcHandle, basis: f32) -> f32 {
        self.boxes.resolve_calc(val, basis)
    }

    fn set_unrounded_layout(&mut self, n: NodeId, layout: &Layout) {
        let old = &mut self.boxes.layouts[index(n)];
        if self.boxes.track && *old != *layout {
            self.boxes.changed.push(n);
            self.boxes.margin_moved |= old.margin.bottom != layout.margin.bottom;
        }
        *old = *layout;
    }

    fn note_relative_offset(&mut self, n: NodeId, by: Point<f32>) {
        self.boxes.note_relative_offset(n, by);
    }

    fn note_content_end(&mut self, n: NodeId, end: Size<Option<f32>>) {
        self.boxes.note_content_end(n, end);
    }

    fn compute_child_layout(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        self.child_layout(n, inputs, None)
    }
}

impl<M> LayoutContainingBlock for View<'_, M>
where
    M: Measure,
{
    type OofItemStyle<'a>
        = &'a Style
    where
        Self: 'a;

    fn get_oof_item_style(&self, n: NodeId) -> &Style {
        self.boxes.placed_style(n)
    }

    fn clear_hoisted_children(&mut self, n: NodeId) {
        self.boxes.clear_hoisted(n);
    }

    fn add_hoisted_children(&mut self, n: NodeId, hoisted: &[NodeId]) {
        self.boxes.add_hoisted(n, hoisted);
    }

    fn get_detailed_layout_info(&self, n: NodeId) -> &DetailedLayoutInfo {
        self.boxes.detailed(n)
    }

    fn placing_oof_box(
        &self,
        owner: NodeId,
        n: NodeId,
        area_offset: Point<f32>,
        area_size: Size<f32>,
        rtl: bool,
    ) -> Option<crate::flow::AnchoredArea> {
        self.boxes.placing(owner, n, area_offset, area_size, rtl)
    }

    fn oof_fallbacks(&self, n: NodeId) -> (usize, Option<bool>) {
        self.boxes.tries_of(n).map_or((0, None), |t| (t.options.len(), t.order))
    }

    fn use_oof_fallback(&self, n: NodeId, i: usize) {
        self.boxes.use_try(n, i);
    }

    fn oof_wants_fit(&self, n: NodeId) -> bool {
        self.boxes.wants_fit(n)
    }

    fn oof_fit(&self, n: NodeId, fits: bool) {
        self.boxes.fit(n, fits);
    }
}

impl<M> CacheTree for View<'_, M>
where
    M: Measure,
{
    fn cache_get(&self, n: NodeId, input: &LayoutInput) -> Option<LayoutOutput> {
        self.boxes.cached(index(n), input)
    }

    fn cache_store(&mut self, n: NodeId, input: &LayoutInput, output: LayoutOutput) {
        self.boxes.store_cache(index(n), input, output);
    }

    fn cache_clear(&mut self, n: NodeId) {
        self.boxes.clear_cache(index(n));
        self.boxes.unstretch(index(n));
        self.boxes.nodes[index(n)].widths = Widths::None;
    }
}

impl<M> LayoutBlockContainer for View<'_, M>
where
    M: Measure,
{
    type BlockContainerStyle<'a>
        = &'a Style
    where
        Self: 'a;
    type BlockItemStyle<'a>
        = &'a Style
    where
        Self: 'a;

    fn get_block_container_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn get_block_child_style(&self, n: NodeId) -> &Style {
        match self.boxes.nodes[index(n)].kind {
            Kind::Text(_) => &BLOCK_TEXT,
            _ => self.boxes.style_at(n),
        }
    }

    fn same_block_child_style(&self, a: NodeId, b: NodeId) -> bool {
        let text = |n: NodeId| matches!(self.boxes.nodes[index(n)].kind, Kind::Text(_));
        self.boxes.style_of[index(a)] == self.boxes.style_of[index(b)] && text(a) == text(b)
    }

    fn compute_block_child_layout(
        &mut self,
        n: NodeId,
        inputs: LayoutInput,
        block_ctx: Option<&mut BlockContext<'_>>,
    ) -> LayoutOutput {
        self.child_layout(n, inputs, block_ctx)
    }

    fn float_area(
        &mut self,
        n: NodeId,
        margin_box: Size<f32>,
        margin: crate::flow::Rect<f32>,
        border: crate::flow::Rect<f32>,
        padding: crate::flow::Rect<f32>,
        container_width: f32,
    ) -> Option<std::sync::Arc<crate::flow::FloatArea>> {
        self.boxes
            .float_area(n, margin_box, margin, border, padding, container_width)
    }

    fn may_have_floats(&self) -> bool {
        self.boxes.floaters > 0
    }

    fn passes_height(&self, n: NodeId) -> bool {
        use crate::flow::{Contain, Display};
        // In a flex box or a grid, an inline element is an item, a box of its own.
        self.boxes.style_at(n).contain.contains(Contain::SHARES_THROUGH)
            && (self.boxes.parent(n))
                .is_some_and(|p| matches!(self.boxes.style_at(p).display, Display::Block | Display::FlowRoot))
    }

    fn suppress(&mut self, n: NodeId, suppressed: bool) {
        self.boxes.suppress(n, suppressed);
    }
}

impl<M> LayoutFlexboxContainer for View<'_, M>
where
    M: Measure,
{
    type FlexboxContainerStyle<'a>
        = &'a Style
    where
        Self: 'a;
    type FlexboxItemStyle<'a>
        = &'a Style
    where
        Self: 'a;

    fn get_flexbox_container_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn get_flexbox_child_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn notes_flex_lines(&self, n: NodeId) -> bool {
        self.boxes.frag(n).rules
    }

    fn set_flex_lines(&mut self, n: NodeId, lines: FlexLines) {
        // The gaps may have moved in a box that's where it was.
        if self.boxes.track && self.boxes.flex_lines(n) != Some(&lines) {
            self.boxes.changed.push(n);
        }
        self.boxes.flex_lines.insert(n, lines);
    }
}

impl<M> LayoutGridContainer for View<'_, M>
where
    M: Measure,
{
    type GridContainerStyle<'a>
        = &'a Style
    where
        Self: 'a;
    type GridItemStyle<'a>
        = &'a Style
    where
        Self: 'a;

    fn get_grid_container_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn get_grid_child_style(&self, n: NodeId) -> &Style {
        self.boxes.style_at(n)
    }

    fn subgrid_turn(&self, n: NodeId) -> Option<SubgridTurn> {
        (is_grid(self.boxes.style(n)) && matches!(self.boxes.kind(n), Kind::Element(_)) && !self.boxes.is_table(n))
            .then(|| self.boxes.turn_of(n))
    }

    fn enter_subgrid(&mut self, n: NodeId) {
        if self.boxes.nodes[index(n)].inner != NONE {
            self.boxes.inside.push(n);
        }
    }

    fn leave_subgrid(&mut self, n: NodeId) {
        if self.boxes.nodes[index(n)].inner != NONE {
            self.boxes.inside.pop();
        }
    }

    fn set_inherited_tracks(&mut self, n: NodeId, tracks: InheritedTracks) {
        self.boxes.give_tracks(n, tracks);
    }

    fn take_inherited_tracks(&mut self, n: NodeId) {
        if self.boxes.take_tracks(n) {
            self.cache_clear(n);
        }
    }

    fn inherited_tracks(&self, n: NodeId) -> Option<std::sync::Arc<InheritedTracks>> {
        let holder = self.boxes.parent(n)?;
        let given = self.boxes.given_tracks(n)?;
        let shares = is_grid(self.boxes.style_at(holder))
            && self.boxes.style_at(n).is_subgrid()
            && self.subgrid_turn(n).is_some();
        shares.then(|| given.clone())
    }

    fn set_detailed_grid_info(&mut self, n: NodeId, info: DetailedGridInfo) {
        self.boxes.nodes[index(n)].uniform = Uniform::No;
        // The gaps may have moved in a box that's where it was.
        if self.boxes.track
            && self.boxes.frag(n).rules
            && !matches!(&self.boxes.nodes[index(n)].detailed, DetailedLayoutInfo::Grid(b) if **b == info)
        {
            self.boxes.changed.push(n);
        }
        // Into the box it had, when it had one.
        match &mut self.boxes.nodes[index(n)].detailed {
            DetailedLayoutInfo::Grid(b) => **b = info,
            d => *d = DetailedLayoutInfo::Grid(Box::new(info)),
        }
    }
}

/// Whether a box is a grid, or one of lanes.
fn is_grid(style: &Style) -> bool {
    use crate::flow::Display::{Grid, GridLanes};
    matches!(style.display, Grid | GridLanes)
}
