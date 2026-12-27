//! Passes: where each draws, the layers and masks that open them, and their order.

use super::*;

/// One drawing pass: the root target (pass 0), or a texture of its own for an opacity layer, a mask, what a mask
/// masks, or a rounded canvas. A pass's texture is the size of its bounds and starts transparent; the root target
/// is cleared to [`RenderCore::canvas`].
#[derive(Clone, Debug)]
pub struct Pass {
    /// The page pixels this pass covers, whole: x0, y0, x1, y1.
    pub bounds: [i32; 4],
    /// What it draws, in order.
    pub items: Vec<PassItem>,
    /// Whether anything draws this pass: false for a layer that turned out empty, which needs no texture.
    pub composited: bool,
    /// The texture it draws into: 0 for the frame's (the root pass's), else a layer texture, of
    /// [`RenderCore::targets`]`[target - 1]` in size.
    pub target: usize,
    /// Where its top-left corner is in its target, in pixels: the layers that share a texture each draw in a
    /// rectangle of their own, of [`Pass::size`].
    pub offset: [u32; 2],
    /// Whether it's drawn at a [`PassItem::Backdrop`], in a texture of its own, rather than before the passes
    /// that read it: a backdrop's copy, and the filter passes after it.
    pub late: bool,
    /// What it's for, to name it where it's drawn: a frame debugger's groups, GPU timings.
    pub kind: PassKind,
}

/// What a [`Pass`] is for: see [`PassKind::name`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PassKind {
    /// The frame's own target, pass 0.
    #[default]
    Root,
    /// An opacity or blended layer (`opacity`, `mix-blend-mode`).
    Layer,
    /// A mask's own drawing.
    Mask,
    /// What a mask masks.
    Masked,
    /// What a filter filters, before its steps.
    Filter,
    /// A filter step drawn into a pass of its own (a drop shadow's, a tritone's).
    FilterStep,
    /// One direction of a blur, or a shrunk blur grown back.
    Blur,
    /// A rounded canvas, which the host draws into.
    Canvas,
    /// A group drawn flat, then projected (a 3D transform).
    Projection,
    /// A copy of what's under a backdrop filter or a blended layer, which its passes read.
    BackdropCopy,
}

impl PassKind {
    /// A short name in words: "layer", "blur".
    pub fn name(self) -> &'static str {
        match self {
            PassKind::Root => "frame",
            PassKind::Layer => "layer",
            PassKind::Mask => "mask",
            PassKind::Masked => "masked content",
            PassKind::Filter => "filter",
            PassKind::FilterStep => "filter step",
            PassKind::Blur => "blur",
            PassKind::Canvas => "canvas",
            PassKind::Projection => "3D projection",
            PassKind::BackdropCopy => "backdrop copy",
        }
    }
}

impl Pass {
    /// The size of its texture: its bounds, at least a pixel each way.
    pub fn size(&self) -> (u32, u32) {
        let [x0, y0, x1, y1] = self.bounds;
        ((x1 - x0).max(1) as u32, (y1 - y0).max(1) as u32)
    }
}

/// What a [`Pass`] draws, in order. Every draw is a strip of four vertices per instance, with the paint pipeline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PassItem {
    /// These instances, with an empty texture at group 1.
    Instances(Range<u32>),
    /// These instances with the texture of this id ([`RenderCore::texture_writes`]) bound beside the image atlas: a
    /// picture with a texture of its own, or a host's, and what's drawn around it that needs no other. Only
    /// [`RenderCore::draw_items`] and [`RenderCore::whole_draw_items`] give these: in [`Pass::items`] they're
    /// [`PassItem::Instances`] like any others.
    Textured(u32, Range<u32>),
    /// The composite of a child layer or masked canvas: its pass index, and its compositing instance.
    Layer(usize, u32),
    /// The composite of what a mask masks: its pass, the mask's pass (none when the mask drew nothing), and the
    /// compositing instance.
    Masked(usize, Option<usize>, u32),
    /// Where the host draws: an index into the hosts.
    Host(usize),
    /// An effect's shapes, drawn with the [`ruin::fx::SHADER`] pipeline: an index for
    /// [`RenderCore::effect_place`].
    Effect(usize),
    /// A backdrop (`backdrop-filter`): an index for [`RenderCore::backdrop_copy`]. End the render pass, copy
    /// what the pass's target holds there into the backdrop's pass, draw the late passes after it in order, and
    /// go on drawing this pass over what it holds.
    Backdrop(usize),
    /// One instance drawn only inside a scissor rectangle of its pass's target, in texels: x, y, width, height.
    /// Only [`RenderCore::draw_items`] gives these, for an instance big opaque ones drawn after it hide in part:
    /// it's drawn once for each rectangle of what they leave showing, and not at all under them. A picture's draws with
    /// its texture bound ([`RenderCore::texture_of`]).
    Trimmed(u32, [u32; 4]),
}

/// What a [`PassItem::Backdrop`] does, from [`RenderCore::backdrop_copy`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BackdropCopy {
    /// The rectangle of the target to copy, in its texels: x, y, width, height.
    pub src: [u32; 4],
    /// The pass to copy it into.
    pub pass: usize,
    /// Where in that pass's texture the copy's top-left corner goes, in its texels.
    pub dst: [u32; 2],
    /// The late passes to draw then, in order, each into its own texture.
    pub passes: Range<usize>,
}

/// A backdrop's passes: its copy, and the filter passes after it, up to `end`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BackdropPasses {
    pub(crate) copy: usize,
    pub(crate) end: usize,
    /// The transform its composite is drawn through into a 3D scene ([`sheet::Sheet`]), 0 for one that's in a page.
    pub(crate) through: u32,
}

/// A `canvas` element's slot, where the host draws, or an effect's.
#[derive(Clone, Debug)]
pub(crate) struct HostSlot {
    pub(crate) node: NodeId,
    /// Its border box in page pixels (an effect draws around it, as far as its reach).
    pub(crate) shape: RRect,
    /// The whole page pixels it may draw: x0, y0, x1, y1.
    pub(crate) bounds: [i32; 4],
    /// The pass it draws in: its own when masked, else the one it's in.
    pub(crate) pass: usize,
    /// Its display-list command.
    pub(crate) cmd: usize,
    /// Whether it draws into a texture of its own, composited with its rounded shape and clips.
    pub(crate) masked: bool,
    /// The effect it draws, for an effect's slot.
    pub(crate) effect: Option<EffectPart>,
}

/// What an effect's slot draws: the effect, its pixels per unit, and its shapes' instances in
/// [`Buffer::Effects`], made again each frame.
#[derive(Clone, Debug)]
pub(crate) struct EffectPart {
    pub(crate) call: Arc<crate::fx::effect::Call>,
    pub(crate) scale: f32,
    pub(crate) instances: Range<u32>,
}

/// Where an effect draws, for [`PassItem::Effect`].
#[derive(Clone, Debug, PartialEq)]
pub struct EffectPlace {
    /// Its instances in [`Buffer::Effects`]: draw six vertices for each.
    pub instances: Range<u32>,
    /// Where its uniforms are in [`Buffer::EffectGlobals`], in bytes: bind them at this dynamic offset.
    pub globals: u64,
    /// The target pixels it may change: x, y, width, height. Set it as the scissor.
    pub scissor: [u32; 4],
}

/// A mask waiting to be copied into the atlas texture: its top-left texel and size, and where its pixels start.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pending {
    pub(crate) x: u32,
    pub(crate) y: u32,
    pub(crate) w: u32,
    pub(crate) h: u32,
    pub(crate) at: usize,
}

impl Build {
    /// The current clip's bounds in whole pixels inside the current pass, or `None` when they're empty.
    pub(crate) fn clip_pass_bounds(&self) -> Option<[i32; 4]> {
        let c = self.clip_bounds();
        let parent = self.pass_bounds();
        let b = [
            (c[0].floor().max(i32::MIN as f32) as i32).max(parent[0]),
            (c[1].floor().max(i32::MIN as f32) as i32).max(parent[1]),
            (c[2].ceil().min(i32::MAX as f32) as i32).min(parent[2]),
            (c[3].ceil().min(i32::MAX as f32) as i32).min(parent[3]),
        ];
        (b[2] > b[0] && b[3] > b[1]).then_some(b)
    }

    /// Opens a pass of `kind` (a mask, what it masks, a filter step), bounded by `bounds` (or an empty
    /// rectangle), and returns it.
    pub(crate) fn open_pass(&mut self, bounds: Option<[i32; 4]>, kind: PassKind) -> usize {
        let index = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: bounds.unwrap_or([0; 4]),
            items,
            composited: false,
            target: 0,
            offset: [0; 2],
            late: false,
            kind,
        });
        self.open.push((index, 1.0, [0.0; 4], self.records.len()));
        index
    }

    /// Leaves the record a mask's drawing is in that ends the fades around it, if it's in one.
    pub(crate) fn end_mask_fade(&mut self) {
        let c = &self.clips[self.clip as usize];
        if c.fades() && c.alpha == 0 {
            self.clip = c.parent;
        }
    }

    /// Ends the innermost mask's drawing, and opens a pass for what it masks, over the same rectangle.
    pub(crate) fn mask_content(&mut self) {
        if self.patch.is_some() || self.open.len() < 2 {
            return;
        }
        let Some(m) = self.masks.last_mut().filter(|m| !m.content) else {
            return;
        };
        m.content = true;
        let (bounds, place) = (m.drawn, m.place);
        self.open.pop();
        let pass = self.open_pass(bounds, PassKind::Masked);
        self.passes[pass].composited = bounds.is_some();
        if let Some(k) = place {
            self.masks_through[k].content = pass as u32;
        }
    }

    /// Closes what the innermost mask masks, and composites it through the mask.
    pub(crate) fn pop_mask(&mut self) {
        if self.patch.is_some() || self.open.len() < 2 {
            return;
        }
        let Some(m) = self.masks.pop() else { return };
        let (index, ..) = self.open.pop().expect("a pass is open");
        let Some(b) = m.drawn.filter(|_| m.content) else {
            return;
        };
        // The mask's texture and what it masks'.
        self.layer_texels += 2 * texels(b);
        let mask = [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32];
        // The composite isn't clipped: what it composites was, as it was drawn (as in cpu.rs).
        let saved = self.clip;
        self.clip = 0;
        let instance = self.hot.len() as u32;
        let rect = [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32];
        self.push(
            Instance {
                kind: MASKED,
                rect,
                aux0: mask,
                param: 1.0,
                flags: u32::from(m.luminance) | u32::from(m.inverted) << 1,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.clip = saved;
        if self.composite(PassItem::Masked(index, Some(m.pass), instance), instance)
            && let Some(k) = m.place
        {
            self.masks_through[k].instance = instance;
        }
    }

    /// Draws instance `instance`, which `push` just appended to the current pass's instance run, on its own,
    /// as `item`, with the textures it names bound. Returns whether it was drawn at all.
    pub(crate) fn composite(&mut self, item: PassItem, instance: u32) -> bool {
        let parent = self.open.last().expect("the root pass is open").0;
        let items = &mut self.passes[parent].items;
        match items.last_mut() {
            Some(PassItem::Instances(r)) if r.end == instance + 1 => {
                r.end -= 1;
                if r.start == r.end {
                    items.pop();
                }
            }
            _ => return false,
        }
        items.push(item);
        true
    }

    /// Closes the innermost layer and composites it into its parent.
    pub(crate) fn pop_layer(&mut self) {
        let (index, opacity, drawn, cmd) = self.open.pop().expect("a layer is open");
        let blend = self.blends.pop().unwrap_or_default();
        if is_empty(drawn) {
            return;
        }
        let parent_bounds = self.pass_bounds();
        // Inside a transform that moves, what it draws can be anywhere in its clips.
        let b = if self.in_motion() {
            match self.clip_pass_bounds() {
                Some(b) => b,
                None => return,
            }
        } else {
            [
                (drawn[0].floor() as i32).max(parent_bounds[0]),
                (drawn[1].floor() as i32).max(parent_bounds[1]),
                (drawn[2].ceil() as i32).min(parent_bounds[2]),
                (drawn[3].ceil() as i32).min(parent_bounds[3]),
            ]
        };
        if b[2] <= b[0] || b[3] <= b[1] {
            return;
        }
        self.passes[index].bounds = b;
        self.passes[index].composited = true;
        self.layer_texels += texels(b);
        if blend != BlendMode::Normal {
            self.blended_composite(index, opacity, blend, b, cmd);
            return;
        }
        // The composite isn't clipped: the layer's contents were, as they were drawn (as in cpu.rs).
        let saved = self.clip;
        self.clip = 0;
        let instance = self.hot.len() as u32;
        let rect = [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32];
        self.push(
            Instance {
                kind: LAYER,
                rect,
                param: opacity,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.clip = saved;
        if !self.composite(PassItem::Layer(index, instance), instance) {
            return;
        }
        if let Some(r) = self.records.get_mut(cmd) {
            r.first = instance;
            r.count = 1;
        }
    }
}

impl Build {
    /// Composites layer pass `index`, over page pixels `b`, mixed by `blend` with what's under it: what the
    /// parent's target holds there is copied into a pass of its own when it's drawn (a [`PassItem::Backdrop`]
    /// with no filter passes after it), and the composite reads the layer and the copy (a [`MASKED`] with
    /// [`MASKED_BLEND`]), mixing them as `mix::mixed` in cpu.rs does.
    fn blended_composite(&mut self, index: usize, opacity: f32, blend: BlendMode, b: [i32; 4], cmd: usize) {
        let parent = self.open.last().expect("the root pass is open").0;
        let copy = self.passes.len();
        let items = self.item_pool.pop().unwrap_or_default();
        self.passes.push(Pass {
            bounds: b,
            items,
            composited: true,
            target: 0,
            offset: [0; 2],
            late: true,
            kind: PassKind::BackdropCopy,
        });
        self.layer_texels += texels(b);
        let backdrop = self.backdrops.len();
        self.passes[parent].items.push(PassItem::Backdrop(backdrop));
        let through = self.sheet_here().map_or(0, |s| s.composite);
        self.backdrops.push(BackdropPasses {
            copy,
            end: copy + 1,
            through,
        });
        let saved = self.clip;
        self.clip = 0;
        let instance = self.hot.len() as u32;
        let rect = [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32];
        self.push(
            Instance {
                kind: MASKED,
                rect,
                aux0: rect,
                param: opacity,
                flags: MASKED_BLEND | (blend as u32) << MASKED_BLEND_SHIFT,
                ..Instance::default()
            },
            [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]],
        );
        self.clip = saved;
        if !self.composite(PassItem::Masked(index, Some(copy), instance), instance) {
            return;
        }
        if let Some(r) = self.records.get_mut(cmd) {
            r.first = instance;
            r.count = 1;
        }
    }
}

/// A layer pass's page pixel at its target's top-left corner, and its target's size.
pub(crate) fn frame_of(pass: &Pass, targets: &[(u32, u32)]) -> ((f32, f32), (u32, u32)) {
    let [x0, y0, ..] = pass.bounds;
    let origin = (x0 as f32 - pass.offset[0] as f32, y0 as f32 - pass.offset[1] as f32);
    match pass.target.checked_sub(1).and_then(|t| targets.get(t)) {
        Some(&size) => (origin, size),
        None => (origin, pass.size()),
    }
}

/// Gives every composited pass but the root a texture and a place in it (see [`RenderCore::targets`]): those at
/// one depth share textures, packed a shelf at a time, tallest first, into no more than `max` pixels each way.
/// One with a canvas in it gets a texture of its own, as the host drawing in it may assume, and so does a late one
/// (drawn in the middle of another's drawing, it can't share a texture that's cleared when it's first drawn).
pub(crate) fn place_passes(
    passes: &mut [Pass],
    max: u32,
    depths: &mut Vec<u32>,
    order: &mut Vec<usize>,
    targets: &mut Vec<(u32, u32)>,
) {
    targets.clear();
    depths.clear();
    depths.resize(passes.len(), 0);
    // Each pass is deeper than every pass that reads it (a filter's can be read by two), so it's drawn first.
    order.clear();
    order.push(0);
    while let Some(p) = order.pop() {
        let d = depths[p] + 1;
        for item in &passes[p].items {
            let (c, m) = match *item {
                PassItem::Layer(c, _) => (c, None),
                PassItem::Masked(c, m, _) => (c, m),
                PassItem::Host(_)
                | PassItem::Effect(_)
                | PassItem::Instances(_)
                | PassItem::Textured(..)
                | PassItem::Backdrop(_)
                | PassItem::Trimmed(..) => continue,
            };
            for c in std::iter::once(c).chain(m) {
                if depths[c] < d {
                    depths[c] = d;
                    order.push(c);
                }
            }
        }
    }
    for pass in passes.iter_mut() {
        (pass.target, pass.offset) = (0, [0; 2]);
    }
    order.clear();
    order.extend((1..passes.len()).filter(|&i| passes[i].composited));
    order.sort_unstable_by_key(|&i| (depths[i], std::cmp::Reverse(passes[i].size().1), i));
    let own = |p: &Pass| p.late || p.items.iter().any(|item| matches!(item, PassItem::Host(_)));
    let mut at = 0;
    while at < order.len() {
        let depth = depths[order[at]];
        let end = order[at..]
            .iter()
            .position(|&i| depths[i] != depth)
            .map_or(order.len(), |n| at + n);
        // About square: as wide as the widest, or as the root of their area.
        let (mut widest, mut area) = (0, 0u64);
        for &i in &order[at..end] {
            if !own(&passes[i]) {
                let (w, h) = passes[i].size();
                widest = widest.max(w);
                area += u64::from(w) * u64::from(h);
            }
        }
        let width = ((area as f64).sqrt().ceil() as u32).max(widest).min(max);
        let (mut shared, mut x, mut y, mut shelf) = (0, 0, 0, 0);
        for &i in &order[at..end] {
            let (w, h) = passes[i].size();
            if own(&passes[i]) {
                targets.push((w, h));
                passes[i].target = targets.len();
                continue;
            }
            if x > 0 && x + w > width {
                (x, y, shelf) = (0, y + shelf, 0);
            }
            if shared == 0 || (y > 0 && y + h > max) {
                targets.push((0, 0));
                (shared, x, y, shelf) = (targets.len(), 0, 0, 0);
            }
            (passes[i].target, passes[i].offset) = (shared, [x, y]);
            (x, shelf) = (x + w, shelf.max(h));
            let size = &mut targets[shared - 1];
            *size = (size.0.max(x), size.1.max(y + shelf));
        }
        at = end;
    }
}

/// The whole page pixels a canvas of `shape` may draw, inside `clip` and the pass's `page`, or `None` when
/// that's nothing.
pub(crate) fn host_bounds(shape: &RRect, clip: Bounds, page: [i32; 4]) -> Option<[i32; 4]> {
    let r = shape.rect;
    let v = intersect([r.x, r.y, r.right(), r.bottom()], clip);
    let b = intersect_px(
        [
            v[0].floor() as i32,
            v[1].floor() as i32,
            v[2].ceil() as i32,
            v[3].ceil() as i32,
        ],
        page,
    );
    (b[2] > b[0] && b[3] > b[1]).then_some(b)
}

/// The alpha the fades around clip record `clip` multiply by, as their opacities are (not as their transitions
/// run).
pub(crate) fn static_fade(clips: &[ClipRecord], clip: u32) -> f32 {
    let mut a = 1.0;
    let mut k = clips.get(clip as usize).map_or(0, |c| c.alpha);
    while k != 0 && a > 0.0 {
        let Some(r) = clips.get(k as usize) else {
            break;
        };
        a *= r.rect[0].clamp(0.0, 1.0);
        k = clips.get(r.parent as usize).map_or(0, |c| c.alpha);
    }
    a
}

/// A mask inside a transform, whose two passes cover its clip there ([`mask_bounds`]): a patch that moves the
/// transform moves them with it ([`RenderCore::move_masks`]) while they keep their size, rather than building the
/// frame again (a map's marker with a fading cone, moved each frame).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MaskPlace {
    /// Its `PushMask`.
    pub(crate) cmd: usize,
    /// The clip its passes cover, and the pass they're composited into.
    pub(crate) clip: u32,
    pub(crate) parent: u32,
    /// The mask's pass, what it masks', and the composite that draws them ([`NO_PLACE`] until they're known).
    pub(crate) mask: u32,
    pub(crate) content: u32,
    pub(crate) instance: u32,
}

/// In a [`MaskPlace`]: a pass or composite not made (yet).
pub(crate) const NO_PLACE: u32 = u32::MAX;

/// How much less than a whole pixel a mask's clip may be wide or high and be taken as that many pixels: its size
/// worked out through a transform that only moved differs by rounding.
pub(crate) const MASK_SNAP: f32 = 1.0 / 256.0;

/// The whole pixels the passes of a mask inside a transform cover ([`MaskPlace`]): its clip's rect `c` on the page
/// from the pixel it starts in, as many pixels across as it is and one more, so the passes keep their size as the
/// transform moves them by parts of a pixel, and as it moves them over the edge of `parent`, the pass they're
/// composited into, when they fit in it (a marker's, at the edge of a map: the composite draws only what's
/// inside); inside `parent` for one that doesn't. `None` when `shown`, the clip inside those around it, is
/// nothing, or the passes would be out of `parent`: a mask out of view.
pub(crate) fn mask_bounds(c: Bounds, shown: Bounds, parent: [i32; 4]) -> Option<[i32; 4]> {
    if shown[2] <= shown[0] || shown[3] <= shown[1] || c[2] <= c[0] || c[3] <= c[1] {
        return None;
    }
    let px = |v: f32| v.clamp(i32::MIN as f32, i32::MAX as f32) as i32;
    let span = |lo: f32, hi: f32| {
        let from = lo.floor();
        let to = if (hi - lo).is_finite() {
            from + (hi - lo - MASK_SNAP).ceil().max(0.0) + 1.0
        } else {
            hi.ceil()
        };
        (px(from), px(to))
    };
    let ((x0, x1), (y0, y1)) = (span(c[0], c[2]), span(c[1], c[3]));
    let fits = |lo: i32, hi: i32, from: i32, to: i32| i64::from(hi) - i64::from(lo) <= i64::from(to) - i64::from(from);
    let b = intersect_px([x0, y0, x1, y1], parent);
    if b[2] <= b[0] || b[3] <= b[1] {
        return None;
    }
    let whole = fits(x0, x1, parent[0], parent[2]) && fits(y0, y1, parent[1], parent[3]);
    Some(if whole { [x0, y0, x1, y1] } else { b })
}

/// Where the rect of clip `k` lies on the page, through its transform, and where it's shown (its bounds): what
/// [`mask_bounds`] places a mask's passes by.
pub(crate) fn mask_clip_box(clips: &[ClipRecord], xf_info: &[XfInfo], k: u32) -> (Bounds, Bounds) {
    let c = &clips[k as usize];
    let [x, y, w, h] = c.rect;
    (
        xf_at(xf_info, c.xform as usize).device_bounds([x, y, x + w, y + h]),
        c.bounds,
    )
}

impl RenderCore {
    /// After a patch moved transforms and the clips inside them ([`RenderCore::move_clips`]): moves the masks
    /// inside them ([`MaskPlace`]) to cover their clips where they are now, as a build would place them, writing
    /// their composites in `writes` and `colds` and their passes' uniforms. Returns the bytes of uniforms written,
    /// or the `PushMask` of one that would change size (passes share textures by size) or come into or out of
    /// view, which a build places again.
    pub(crate) fn move_masks(
        &mut self,
        writes: &mut Vec<Range<u32>>,
        colds: &mut Vec<Range<u32>>,
    ) -> Result<u64, usize> {
        let mut bytes = 0;
        for k in 0..self.masks_through.len() {
            let m = self.masks_through[k];
            let mask = &self.passes[m.mask as usize];
            let was = mask.composited.then_some(mask.bounds);
            let (c, shown) = mask_clip_box(&self.cpu_clips, &self.xf_info, m.clip);
            let now = mask_bounds(c, shown, self.passes[m.parent as usize].bounds);
            if now == was {
                continue;
            }
            let size = |b: [i32; 4]| [b[2] - b[0], b[3] - b[1]];
            let (Some(b), Some(was)) = (now, was) else {
                return Err(m.cmd);
            };
            if size(b) != size(was) || m.content == NO_PLACE || m.instance == NO_PLACE {
                return Err(m.cmd);
            }
            for pass in [m.mask, m.content] {
                let pass = pass as usize;
                self.passes[pass].bounds = b;
                let ((x, y), _) = frame_of(&self.passes[pass], &self.targets);
                let at = pass * GLOBALS_STRIDE as usize;
                let range = at..at + size_of::<Globals>();
                let mut g: Globals = bytemuck::pod_read_unaligned(&self.cpu_globals[range.clone()]);
                g.origin = [x, y];
                self.cpu_globals[range.clone()].copy_from_slice(bytemuck::bytes_of(&g));
                self.write(Src::Globals, range);
                bytes += size_of::<Globals>() as u64;
            }
            // The composite draws both where the mask is now.
            let rect = [b[0] as f32, b[1] as f32, (b[2] - b[0]) as f32, (b[3] - b[1]) as f32];
            let i = m.instance;
            let hot = &mut self.cpu_hot[i as usize];
            hot.rect = rect;
            let more = hot.more;
            self.cpu_colds[more as usize].aux0 = rect;
            writes.push(i..i + 1);
            colds.push(more..more + 1);
        }
        Ok(bytes)
    }
}

/// A backdrop inside a transform that's flat, whose passes cover its clip there ([`backdrop_view`]): a patch that
/// moves the transform moves them with it ([`RenderCore::move_backdrops`]) while they keep their size, rather than
/// building the frame again (a hover card with a frosted glass background, following the pointer). Its box resized
/// (the card filled for another place), its clip takes the new shape, and its passes stay while they hold it.
#[derive(Clone, Debug)]
pub(crate) struct BackdropPlace {
    /// Its `Backdrop`, the clip it draws in, the pass it's in, and its passes ([`BackdropPasses`]).
    pub(crate) cmd: usize,
    pub(crate) clip: u32,
    pub(crate) parent: u32,
    pub(crate) backdrop: u32,
    /// What its passes move by a multiple of ([`backdrop_unit`]), how far its steps reach, and what of the page
    /// they were made for: its passes cover that, grown by the reach. It may be more than its clip needs: made with
    /// room ([`backdrop_room`]), or for a box that shrank since.
    pub(crate) unit: i32,
    pub(crate) reach: i32,
    pub(crate) view: [i32; 4],
    /// The instances its passes drew, and its result's composite.
    pub(crate) instances: Range<u32>,
    /// The steps its passes run: another filter builds them again.
    pub(crate) steps: Arc<[crate::paint::FilterStep]>,
    /// Whether the patch being made gave its clip another shape ([`RenderCore::reshape_backdrop`]).
    pub(crate) reshaped: bool,
}

/// How much more than its clip needs a backdrop that changed size before has its passes made for, across and down
/// ([`backdrop_room`]): a card filled again and again with more or less keeps them while it grows by a quarter.
pub(crate) const BACKDROP_ROOM: f32 = 1.25;

/// View `v` of a backdrop ([`backdrop_view`]) with room to grow right and down ([`BACKDROP_ROOM`]), by multiples
/// of `unit`.
pub(crate) fn backdrop_room(v: [i32; 4], unit: i32) -> [i32; 4] {
    let u = unit.max(1);
    let more = |span: i32| ((span as f32 * (BACKDROP_ROOM - 1.0)) / u as f32).ceil() as i32 * u;
    [v[0], v[1], v[2] + more(v[2] - v[0]), v[3] + more(v[3] - v[1])]
}

/// The whole pixels the passes of a backdrop inside a transform are made for ([`BackdropPlace`]): its clip's rect
/// `c` on the page, from a multiple of `unit` at or before where it starts, as many pixels across as it is and
/// `unit` more, so they keep their size as the transform moves them by parts of a pixel, and move by a multiple of
/// `unit`, so those shrunk by as much move by whole pixels. `None` when `shown`, the clip inside those around it, or
/// the clip is nothing.
pub(crate) fn backdrop_view(c: Bounds, shown: Bounds, unit: i32) -> Option<[i32; 4]> {
    if shown[2] <= shown[0] || shown[3] <= shown[1] || c[2] <= c[0] || c[3] <= c[1] {
        return None;
    }
    let u = unit.max(1) as f32;
    let span = |lo: f32, hi: f32| {
        let from = (lo / u).floor() * u;
        let to = from + (hi - lo - MASK_SNAP).ceil().max(0.0) + u;
        let fits = |v: f32| v.abs() < (1 << 24) as f32;
        (fits(from) && fits(to)).then_some((from as i32, to as i32))
    };
    let ((x0, x1), (y0, y1)) = (span(c[0], c[2])?, span(c[1], c[3])?);
    Some([x0, y0, x1, y1])
}

/// Whether whole bounds `a` are inside `b`.
pub(crate) fn inside_px(a: [i32; 4], b: [i32; 4]) -> bool {
    a[0] >= b[0] && a[1] >= b[1] && a[2] <= b[2] && a[3] <= b[3]
}

impl RenderCore {
    /// Works out again where the clips opened inside transforms are on the page, after a patch moved transforms,
    /// as a build does: the shader bounds what's drawn in a clip by these. Writes those that moved, and returns
    /// the bytes written. A clip inside one is opened after it, so the clips around one are moved first.
    pub(crate) fn move_clips(&mut self) -> u64 {
        let mut written = 0;
        for j in 0..self.clips_through.len() {
            let (k, through) = self.clips_through[j];
            written += self.bound_clip(k as usize, through);
        }
        written
    }

    /// Bounds clip `k` inside a transform: by its rect through the transform `through` it, or else by those around
    /// it. Writes it when that or what it cuts changed, and returns the bytes written.
    fn bound_clip(&mut self, k: usize, through: bool) -> u64 {
        let c = self.cpu_clips[k];
        let around = self.cpu_clips[c.parent as usize].bounds;
        let bounds = if through {
            let [x, y, w, h] = c.rect;
            intersect(
                around,
                xf_at(&self.xf_info, c.xform as usize).device_bounds([x, y, x + w, y + h]),
            )
        } else {
            around
        };
        self.cpu_clips[k].bounds = bounds;
        // Moved, it may cut what's drawn in it now, or stop cutting it.
        let marked = mark_plain(&mut self.cpu_clips, k, &self.xf_info, self.plain_view);
        if bounds != c.bounds || marked {
            self.write(Src::Clips, k..k + 1);
            return size_of::<ClipRecord>() as u64;
        }
        0
    }

    /// Whether command `i` of `list`, patched, is the clip, the `Backdrop` or the clip's end of a backdrop placed in
    /// a transform ([`BackdropPlace`]) that runs the same steps: its box was resized (a hover card filled for
    /// another place), or only drew something else. Its clip takes its new shape in `clips` (the patch's), written
    /// in `written`, and [`RenderCore::move_backdrops`] keeps its passes while they hold it. It's likely to change
    /// size again: a build gives it room ([`backdrop_room`]).
    pub(crate) fn reshape_backdrop(
        &mut self,
        list: &DisplayList,
        i: usize,
        clips: &mut [ClipRecord],
        written: &mut Vec<usize>,
    ) -> bool {
        if self.backdrops_through.is_empty() {
            return false;
        }
        let at = match list.cmds[i] {
            Cmd::PushClip(_) => i + 1,
            Cmd::Backdrop { .. } => i,
            Cmd::PopClip if i > 0 => i - 1,
            _ => return false,
        };
        let Ok(p) = self.backdrops_through.binary_search_by_key(&at, |p| p.cmd) else {
            return false;
        };
        let (Some(Cmd::PushClip(c)), Some(Cmd::Backdrop { steps, .. }), Some(Cmd::PopClip)) = (
            at.checked_sub(1).and_then(|j| list.cmds.get(j)),
            list.cmds.get(at),
            list.cmds.get(at + 1),
        ) else {
            return false;
        };
        let place = &mut self.backdrops_through[p];
        if **steps != *place.steps {
            return false;
        }
        if matches!(list.cmds[i], Cmd::PushClip(_)) {
            let k = place.clip as usize;
            let Some(clip) = clips.get_mut(k) else { return false };
            (clip.rect, clip.radii) = (rect4(c), c.radii);
            written.push(k);
            place.reshaped = true;
        }
        if self.changing.len() < list.cmds.len() {
            self.changing.resize(list.cmds.len(), false);
        }
        self.changing[at] = true;
        true
    }

    /// After a patch moved transforms and the clips inside them ([`RenderCore::move_clips`]), or reshaped the clips
    /// of backdrops ([`RenderCore::reshape_backdrop`]): moves the passes of the backdrops inside them
    /// ([`BackdropPlace`]) to cover their clips where they are now, as a build would place them, writing the
    /// instances they draw in `writes` and `colds` and their uniforms. A pass shrunk by `f` along a side moves by
    /// `1 / f` as many pixels there, as what its instances read does. Returns the bytes of uniforms and clips
    /// written, or the `Backdrop` of one whose clip would grow past its passes (passes share textures by size, so
    /// they keep theirs), come into or out of view, or reach past its pass, which a build places again.
    pub(crate) fn move_backdrops(
        &mut self,
        writes: &mut Vec<Range<u32>>,
        colds: &mut Vec<Range<u32>>,
    ) -> Result<u64, usize> {
        let mut bytes = 0;
        let mut units = Vec::new();
        for k in 0..self.backdrops_through.len() {
            let BackdropPlace {
                cmd,
                clip,
                parent,
                backdrop,
                unit,
                reach,
                view: was,
                reshaped,
                ..
            } = self.backdrops_through[k];
            // One reshaped where no transform moved is bounded here (again, where one did).
            if reshaped {
                self.backdrops_through[k].reshaped = false;
                let Some(&(_, through)) = self.clips_through.iter().find(|c| c.0 == clip) else {
                    return Err(cmd);
                };
                bytes += self.bound_clip(clip as usize, through);
            }
            let (c, shown) = mask_clip_box(&self.cpu_clips, &self.xf_info, clip);
            let Some(need) = backdrop_view(c, shown, unit) else {
                return Err(cmd);
            };
            // Its passes keep their size from where its clip starts while they hold it: a box that shrank has them
            // made for more than it needs.
            let [w, h] = [was[2] - was[0], was[3] - was[1]];
            if need[2] - need[0] > w || need[3] - need[1] > h {
                return Err(cmd);
            }
            let view = [need[0], need[1], need[0] + w, need[1] + h];
            if view == was {
                continue;
            }
            let parent = parent as usize;
            if !inside_px(grow(view, reach), self.passes[parent].bounds) {
                return Err(cmd);
            }
            let d = [view[0] - was[0], view[1] - was[1]];
            let BackdropPasses { copy, end, .. } = self.backdrops[backdrop as usize];
            // How many page pixels each of its passes' pixels covers along each side: a blur that shrinks
            // ([`BLUR_SHRINK`]) by its param, across and then down too; one that grows back, one; another, as its
            // source does.
            units.clear();
            units.resize(end - copy, [1; 2]);
            for pass in copy + 1..end {
                for item in &self.passes[pass].items {
                    let PassItem::Layer(src, i) = *item else { continue };
                    let hot = &self.cpu_hot[i as usize];
                    if hot.kind & KIND != BLUR {
                        continue;
                    }
                    let cold = &self.cpu_colds[hot.more as usize];
                    let f = cold.param as i32;
                    units[pass - copy] = if cold.flags & BLUR_SHRINK != 0 {
                        [f, if cold.flags & BLUR_DOWN != 0 { f } else { 1 }]
                    } else if cold.flags & BLUR_GROW != 0 {
                        [1; 2]
                    } else {
                        src.checked_sub(copy)
                            .and_then(|s| units.get(s))
                            .copied()
                            .unwrap_or([1; 2])
                    };
                }
            }
            let by = |u: [i32; 2]| [d[0] / u[0].max(1), d[1] / u[1].max(1)];
            let unit_of = |p: usize| {
                p.checked_sub(copy)
                    .and_then(|p| units.get(p))
                    .copied()
                    .unwrap_or([1; 2])
            };
            for pass in copy..end {
                let [dx, dy] = by(units[pass - copy]);
                let b = &mut self.passes[pass].bounds;
                *b = [b[0] + dx, b[1] + dy, b[2] + dx, b[3] + dy];
                let ((x, y), _) = frame_of(&self.passes[pass], &self.targets);
                let at = pass * GLOBALS_STRIDE as usize;
                let range = at..at + size_of::<Globals>();
                let mut g: Globals = bytemuck::pod_read_unaligned(&self.cpu_globals[range.clone()]);
                g.origin = [x, y];
                self.cpu_globals[range.clone()].copy_from_slice(bytemuck::bytes_of(&g));
                self.write(Src::Globals, range);
                bytes += size_of::<Globals>() as u64;
            }
            // What each draws: its rect, in its pass's pixels, and what it reads of its source, in the source's.
            let instances = self.backdrops_through[k].instances.clone();
            for pass in (copy + 1..end).chain([parent]) {
                let [dx, dy] = by(unit_of(pass));
                for item in &self.passes[pass].items {
                    let PassItem::Layer(src, i) = *item else { continue };
                    if !instances.contains(&i) {
                        continue;
                    }
                    let hot = &mut self.cpu_hot[i as usize];
                    hot.rect[0] += dx as f32;
                    hot.rect[1] += dy as f32;
                    let (kind, more) = (hot.kind & KIND, hot.more);
                    let cold = &mut self.cpu_colds[more as usize];
                    if kind == BLUR {
                        let [sx, sy] = by(unit_of(src));
                        cold.aux0[0] += sx as f32;
                        cold.aux0[1] += sy as f32;
                    } else if cold.flags & LAYER_GROW != 0 {
                        // Grown back from pixels shrunk by its first word, whose corner is the next two.
                        let f = cold.aux1[0] as i32;
                        let [sx, sy] = by([f; 2]);
                        cold.aux0[0] += sx as f32;
                        cold.aux0[1] += sy as f32;
                        cold.aux1[1] = (f32::from_bits(cold.aux1[1]) + d[0] as f32).to_bits();
                        cold.aux1[2] = (f32::from_bits(cold.aux1[2]) + d[1] as f32).to_bits();
                    }
                    writes.push(i..i + 1);
                    colds.push(more..more + 1);
                }
            }
            self.backdrops_through[k].view = view;
        }
        Ok(bytes)
    }
}

/// How many pixels whole bounds cover.
pub(crate) fn texels(b: [i32; 4]) -> u64 {
    u64::from((b[2] - b[0]).max(0) as u32) * u64::from((b[3] - b[1]).max(0) as u32)
}

pub(crate) fn intersect_px(a: [i32; 4], b: [i32; 4]) -> [i32; 4] {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}
