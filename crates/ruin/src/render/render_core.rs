//! The render core: preparing a display list, its view, budgets and the globals it draws with.

use super::*;
use crate::Change;
use ruin_css::sort::Sort as _;

/// The draw data of a display list, kept from frame to frame and updated in place ([`ruin::render`] says what
/// a backend does with it).
pub struct RenderCore {
    /// The bytes each buffer must have room for.
    pub(crate) capacity: [u64; 9],
    /// The writes waiting for a backend.
    pub(crate) writes: Vec<Write>,
    /// Whether a display list was prepared.
    pub(crate) prepared: bool,
    pub(crate) atlas: Atlas,
    /// Its colors past white, when it keeps them ([`RenderCore::set_keeps_light`]).
    pub(crate) lights: Lights,
    pub(crate) passes: Vec<Pass>,
    /// The sizes of the layer passes' textures (see [`RenderCore::targets`]), and the depths and order
    /// [`place_passes`] works in.
    pub(crate) targets: Vec<(u32, u32)>,
    pub(crate) depths: Vec<u32>,
    pub(crate) order: Vec<usize>,
    /// The texels a build's layers may have before the next one fades what it draws instead (see
    /// [`RenderCore::set_layer_budget`]).
    pub(crate) layer_budget: u64,
    /// The fragments a run of plain instances shades at least to draw plain (see [`RenderCore::set_plain_run`]).
    pub(crate) plain_run: u64,
    /// Whether the page shader's three parts draw in its place (see [`RenderCore::set_page_parts`]).
    pub(crate) page_parts: bool,
    pub(crate) hosts: Vec<HostSlot>,
    /// The effects' shapes, every effect slot's in turn, and the time they were made for.
    pub(crate) fx: crate::fx::Fx,
    pub(crate) effects_time: f64,
    /// Each slot's effect uniforms, [`GLOBALS_STRIDE`] bytes apart.
    pub(crate) effect_globals: Vec<u8>,
    pub(crate) canvas: Color,
    /// The last build's backdrops (see [`PassItem::Backdrop`]).
    pub(crate) backdrops: Vec<BackdropPasses>,
    /// The page size of the display list uploaded last.
    pub(crate) page: (f32, f32),
    /// What was uploaded last, kept to patch.
    pub(crate) cpu_hot: Vec<Hot>,
    pub(crate) cpu_colors: Vec<u32>,
    pub(crate) cpu_colds: Vec<Cold>,
    pub(crate) cpu_clips: Vec<ClipRecord>,
    pub(crate) cpu_stops: Vec<StopRecord>,
    pub(crate) cpu_xforms: Vec<XformRecord>,
    pub(crate) xf_info: Vec<XfInfo>,
    /// The transform records that aren't [`XfInfo::relative`], in order: those a patch composes again (a list of
    /// rows has one, its scroll container's, where it has a transform for each row).
    pub(crate) xf_deep: Vec<u32>,
    /// The clips opened inside a transform (see [`Build::clips_through`]).
    pub(crate) clips_through: Vec<(u32, bool)>,
    /// The masks opened inside a transform (see [`MaskPlace`]).
    pub(crate) masks_through: Vec<MaskPlace>,
    /// The backdrops drawn inside a transform that's flat (see [`BackdropPlace`]).
    pub(crate) backdrops_through: Vec<BackdropPlace>,
    /// How the last full build drew the list's projections ([`ruin::paint::projection_layers`]): a patch or splice
    /// that would draw them otherwise builds again.
    pub(crate) projection_plan: Vec<bool>,
    pub(crate) records: Vec<CmdRecord>,
    /// The atlas epoch `cpu_hot`'s glyphs were found in, if every one was.
    pub(crate) hot_epoch: Option<u32>,
    /// The instances and records before those, kept for their room.
    pub(crate) back_hot: Vec<Hot>,
    pub(crate) back_records: Vec<CmdRecord>,
    /// A build's working lists, kept for the next.
    pub(crate) build_scratch: Scratch,
    /// The per-pass uniforms.
    pub(crate) cpu_globals: Vec<u8>,
    /// By command, whether it's been patched since the display list last changed length: text that changed
    /// once (a counter, a clock) likely changes again, so the next full build gives its glyph runs more room.
    pub(crate) changing: Vec<bool>,
    /// By transform, whether a patch has changed it since the list last had another number of transforms: one
    /// that changed (a map zoomed by setting its transform) likely changes again, so builds make it loose (see
    /// `XfInfo::loose`), when its command is new too (a zone opened, its map's list painted again).
    pub(crate) xf_moved: Vec<u8>,
    /// By transform, how the last patch changed those it couldn't change in place, when it gave up for that: one
    /// changed by the patch after too goes in [`RenderCore::xf_moved`].
    pub(crate) xf_seen: Vec<u8>,
    /// By transform, the scale its paths' programs were cut for ([`XfInfo::cut`]), or are to be the next build: a
    /// patch that zoomed one past its cut picks the next for where the zoom is going (`edges::cut_toward`).
    pub(crate) xf_cut: Vec<f32>,
    /// The first command whose paths the last full build covered from their edges at any scale (see
    /// [`Build::path_texels`]): its patches and splices draw them so too.
    pub(crate) edges_from: usize,
    /// How far the last full build went to fit the atlas (see [`SQUEEZES`]): the next of the same page starts there.
    pub(crate) squeeze: u8,
    /// Whether the last full build left something out for want of room (see [`RenderCore::left_out`]).
    pub(crate) left_out: bool,
    /// How many gradient stops the last full upload had: patches append, so they're bounded by it.
    pub(crate) prepared_stops: usize,
    /// Bytes written to buffers by the last prepare or patch.
    pub(crate) uploaded: u64,
    /// How the last change was taken in, why it was built whole if it fell back, the bytes it wrote with the
    /// clock's after it, and whether the clock's write is still to come (see [`RenderCore::last_update`]).
    pub(crate) path: RenderPath,
    pub(crate) fallback: Option<RenderFallback>,
    /// The command whose change it couldn't take in, when the fallback was one command's.
    pub(crate) fallback_cmd: Option<u32>,
    pub(crate) update_bytes: u64,
    pub(crate) update_fresh: bool,
    /// The instance ranges a patch writes, whole or (`patch_colors`) only their colors, and the cold records it
    /// rewrites, kept for the next.
    pub(crate) patch_writes: Vec<Range<u32>>,
    pub(crate) patch_colors: Vec<Range<u32>>,
    pub(crate) patch_colds: Vec<Range<u32>>,
    pub(crate) patch_xforms: Vec<Range<u32>>,
    /// The instances a patch wrote new stops for in place, with their records unchanged.
    pub(crate) patch_restopped: Vec<u32>,
    /// The instances drawn with a texture of their own ([`Textures`]), in order.
    pub(crate) textured: Vec<u32>,
    /// Those a patch or splice under way drew, in no order.
    pub(crate) patch_textured: Vec<u32>,
    /// A patch's commands to build again (its ranges, widened to whole mask clips) and the clip records it
    /// rewrites, kept for the next.
    pub(crate) patch_visit: Vec<Range<usize>>,
    pub(crate) patch_clips: Vec<usize>,
    /// The transforms a patch changed, likewise: each one's command, its record and how ([`moved_how`]).
    pub(crate) patch_moves: Vec<(usize, usize, u8)>,
    /// Those looked at before a patch or a splice, for one that outgrew what was made for it, likewise.
    pub(crate) changed_moves: Vec<ChangedMove>,
    /// Whether the last patch changed more than colors and gradients' stops: moved, resized or reshaped what it draws,
    /// or what's around it.
    pub(crate) patch_reshaped: bool,
    /// Whether it recolored an instance that was opaque so that it isn't now, or the other way.
    pub(crate) patch_opacity: bool,
    /// How many times what's hidden was worked out, for the tests.
    #[cfg(test)]
    pub(crate) occlusions: u32,
    /// The transforms transitions move ([`XfInfo::moving`]), in order, and their transitions; and those
    /// [`RenderCore::set_time`] last moved.
    pub(crate) motions: Vec<(u32, u32)>,
    /// The clips whose corners transitions change ([`RADIUS_CLIP`]), worked out here each frame
    /// ([`RenderCore::animate_clips`]).
    pub(crate) clip_motions: Vec<ClipMotion>,
    pub(crate) clip_bindings: Vec<(u32, u32)>,
    pub(crate) animated_filters: Vec<AnimatedFilter>,
    /// The filters the last full build made passes for, by their `PushFilter` ([`FilterLog`]).
    pub(crate) filter_logs: Vec<FilterLog>,
    pub(crate) moved: Vec<u32>,
    /// The root target's size and the page pixel at its top-left corner, when set with
    /// [`RenderCore::set_view`]; otherwise the target is the page's size, at the origin.
    pub(crate) view: Option<((u32, u32), (f32, f32))>,
    /// Whether the clips were marked [`PLAIN`] for a view whose origin is whole (see [`whole_origin`]).
    pub(crate) plain_view: bool,
    /// The instances that may hide those drawn before them (see `occlusion.rs`), and what they hide, by pass: whole
    /// instances, and the rest of those they hide in part, a scissor rectangle each.
    pub(crate) occluder_candidates: Vec<u32>,
    pub(crate) hidden: Vec<Vec<Range<u32>>>,
    pub(crate) trims: Vec<Vec<(u32, [u32; 4])>>,
    pub(crate) occlusion: Box<occlusion::Scratch>,
    /// What changed since a backend last looked at which passes did (see `reuse.rs`).
    pub(crate) reuse: Reuse,
    /// The transitions uploaded, their records (in the cold records' buffer, after them, from record
    /// `track_at`), the time they're drawn at, and the time their records count from (an f32 from there keeps its
    /// precision however long the page has been open).
    pub(crate) cpu_tracks: Vec<Track>,
    pub(crate) track_bindings: Vec<(u32, u32)>,
    pub(crate) track_at: u32,
    pub(crate) track_records: Vec<TrackRecord>,
    /// Scratch for an animation's stop records, kept for its allocation.
    pub(crate) track_stops: Vec<TrackRecord>,
    pub(crate) track_time: f64,
    pub(crate) track_base: f64,
    /// The time last set, as the shader reads it: f32 bits, seconds from `track_base`.
    pub(crate) time: u32,
    /// The instances splices left behind, drawn by nothing, since the last full build; and how many items the root
    /// pass had after it: past a bound on either, a splice builds whole instead, which compacts them.
    pub(crate) dead: usize,
    pub(crate) items_built: usize,
    /// How many clip and transform records the last full build made: splices append theirs, bounded by these.
    pub(crate) records_built: (usize, usize),
    /// A splice's working lists, kept for the next.
    pub(crate) splice_work: SpliceWork,
}

/// [`RenderCore::splice`]'s working lists: the records of the commands it adds, the items each run of them
/// draws (by run), what replaces an item it splits, each run's anchor (the record of the command beside it, and
/// whether it's before), and the pass and open list it builds them in.
#[derive(Default)]
pub(crate) struct SpliceWork {
    pub(crate) records: Vec<CmdRecord>,
    pub(crate) items: Vec<(usize, PassItem)>,
    pub(crate) seq: Vec<PassItem>,
    pub(crate) anchors: Vec<(CmdRecord, bool)>,
    /// The clip and transform open where each run added goes.
    pub(crate) opened: Vec<(u32, u32)>,
    pub(crate) passes: Vec<Pass>,
    pub(crate) open: Vec<(usize, f32, Bounds, usize)>,
}

/// How many instances splices may leave behind however few are drawn: past both this and as many as are drawn,
/// a splice builds whole instead.
pub(crate) const SPLICE_ROOM: usize = 4096;

/// How far a splice looks either side of a run it adds for a command that drew, to draw the run beside.
pub(crate) const SPLICE_WALK: usize = 64;

/// How many clip or transform records splices may append however few a build made: past both this and twice as
/// many as it made, a splice builds whole instead.
pub(crate) const SPLICE_RECORDS: usize = 1024;

impl RenderCore {
    /// An empty core for a backend whose textures may be `max_texture` texels on a side.
    pub fn new(max_texture: u32) -> RenderCore {
        RenderCore {
            capacity: Buffer::START,
            writes: Vec::new(),
            prepared: false,
            atlas: Atlas::new(max_texture, ATLAS_BUDGET),
            lights: Lights::default(),
            passes: Vec::new(),
            targets: Vec::new(),
            depths: Vec::new(),
            order: Vec::new(),
            layer_budget: LAYER_BUDGET,
            plain_run: PLAIN_RUN,
            page_parts: false,
            hosts: Vec::new(),
            fx: crate::fx::Fx::new(),
            effects_time: f64::NAN,
            effect_globals: Vec::new(),
            canvas: Color::WHITE,
            backdrops: Vec::new(),
            page: (0.0, 0.0),
            cpu_hot: Vec::new(),
            cpu_colors: Vec::new(),
            cpu_colds: Vec::new(),
            cpu_clips: Vec::new(),
            cpu_stops: Vec::new(),
            cpu_xforms: Vec::new(),
            xf_info: Vec::new(),
            xf_deep: Vec::new(),
            clips_through: Vec::new(),
            masks_through: Vec::new(),
            backdrops_through: Vec::new(),
            projection_plan: Vec::new(),
            records: Vec::new(),
            hot_epoch: None,
            back_hot: Vec::new(),
            back_records: Vec::new(),
            build_scratch: Scratch::default(),
            cpu_globals: Vec::new(),
            changing: Vec::new(),
            xf_moved: Vec::new(),
            xf_seen: Vec::new(),
            xf_cut: Vec::new(),
            edges_from: usize::MAX,
            squeeze: 0,
            left_out: false,
            prepared_stops: 0,
            uploaded: 0,
            path: RenderPath::None,
            fallback: None,
            fallback_cmd: None,
            update_bytes: 0,
            update_fresh: false,
            patch_writes: Vec::new(),
            patch_colors: Vec::new(),
            patch_colds: Vec::new(),
            patch_xforms: Vec::new(),
            patch_restopped: Vec::new(),
            patch_visit: Vec::new(),
            textured: Vec::new(),
            patch_textured: Vec::new(),
            motions: Vec::new(),
            clip_motions: Vec::new(),
            clip_bindings: Vec::new(),
            animated_filters: Vec::new(),
            filter_logs: Vec::new(),
            moved: Vec::new(),
            patch_clips: Vec::new(),
            patch_moves: Vec::new(),
            changed_moves: Vec::new(),
            patch_reshaped: true,
            patch_opacity: true,
            #[cfg(test)]
            occlusions: 0,
            view: None,
            plain_view: true,
            occluder_candidates: Vec::new(),
            hidden: Vec::new(),
            trims: Vec::new(),
            occlusion: Box::default(),
            reuse: Reuse::default(),
            cpu_tracks: Vec::new(),
            track_bindings: Vec::new(),
            track_at: 0,
            track_records: Vec::new(),
            track_stops: Vec::new(),
            track_time: 0.0,
            track_base: 0.0,
            time: 0,
            dead: 0,
            items_built: 0,
            records_built: (0, 0),
            splice_work: SpliceWork::default(),
        }
    }

    /// The bytes `buffer` must have room for.
    pub fn capacity(&self, buffer: Buffer) -> u64 {
        self.capacity[buffer as usize]
    }

    /// Makes room for `len` bytes in `buffer`: at least twice what it had, so growing a little at a time costs
    /// few new buffers, and an eighth more than `len`, not the next power of two, so a first build far past
    /// the starting size doesn't make (and the backend clear) up to twice the memory it fills.
    pub(crate) fn fit(&mut self, buffer: Buffer, len: usize) {
        let needed = (len as u64).max(16);
        let capacity = &mut self.capacity[buffer as usize];
        if needed > *capacity {
            *capacity = (needed + needed / 8).next_multiple_of(256).max(*capacity * 2);
        }
    }

    /// Queues a write of `range` of `src`. An empty one writes nothing.
    pub(crate) fn write(&mut self, src: Src, range: Range<usize>) {
        if range.is_empty() {
            return;
        }
        self.reuse.note(src, &range);
        self.queue(src, range);
    }

    /// Writes `runs` of `src`, which changed, and returns how many records that is. The records kept here are what the
    /// GPU has: writing up to `gap` unchanged ones between two runs costs less than another copy (a resize moves a
    /// little of everything). What's drawn again is only what changed, not those between, while the runs are few.
    /// Transforms in many copies are one instead.
    pub(crate) fn write_runs(&mut self, src: Src, runs: &mut Vec<Range<u32>>, gap: u32) -> usize {
        let span = |r: &Range<u32>| r.start as usize..r.end as usize;
        let few = runs.len() <= FEW_RUNS;
        if few {
            for r in runs.iter().filter(|r| !r.is_empty()) {
                self.reuse.note(src, &span(r));
            }
        }
        merge_ranges(runs, gap);
        if src == Src::Xforms && runs.len() > FEW_RUNS {
            let all = runs[0].start..runs[runs.len() - 1].end;
            runs.clear();
            runs.push(all);
        }
        for r in runs.iter().filter(|r| !r.is_empty()) {
            match few {
                true => self.queue(src, span(r)),
                false => self.write(src, span(r)),
            }
        }
        runs.iter().map(|r| r.len()).sum()
    }

    /// Queues a write of `range` of `src`, whose changes are noted already.
    fn queue(&mut self, src: Src, range: Range<usize>) {
        // One that starts where the last of the same records ends, or inside it, makes it longer instead: a page
        // of thousands of turning boxes writes each box's transform after the one before, and a backend copies
        // each write on its own. Writes copy the records as they are when flushed, so it copies the same bytes.
        if let Some(last) = self.writes.last_mut()
            && last.src == src
            && (last.range.start..=last.range.end).contains(&range.start)
        {
            last.range.end = last.range.end.max(range.end);
            return;
        }
        self.writes.push(Write { src, range });
    }

    /// The buffer writes waiting, in order: a later one may write over an earlier.
    pub fn writes(&self) -> impl Iterator<Item = BufferWrite<'_>> {
        self.writes.iter().map(|w| {
            let r = w.range.clone();
            let (buffer, offset, data): (Buffer, usize, &[u8]) = match w.src {
                Src::Hot => (
                    Buffer::Instances,
                    r.start * size_of::<Hot>(),
                    bytemuck::cast_slice(&self.cpu_hot[r]),
                ),
                Src::Colors => (Buffer::Colors, r.start * 4, bytemuck::cast_slice(&self.cpu_colors[r])),
                Src::Colds => (
                    Buffer::Colds,
                    r.start * size_of::<Cold>(),
                    bytemuck::cast_slice(&self.cpu_colds[r]),
                ),
                Src::Clips => (
                    Buffer::Clips,
                    r.start * size_of::<ClipRecord>(),
                    bytemuck::cast_slice(&self.cpu_clips[r]),
                ),
                Src::Stops => (
                    Buffer::Stops,
                    r.start * size_of::<StopRecord>(),
                    bytemuck::cast_slice(&self.cpu_stops[r]),
                ),
                Src::Xforms => (
                    Buffer::Xforms,
                    r.start * size_of::<XformRecord>(),
                    bytemuck::cast_slice(&self.cpu_xforms[r]),
                ),
                Src::Globals => (Buffer::Globals, r.start, &self.cpu_globals[r]),
                Src::Tracks => (
                    Buffer::Colds,
                    self.track_at as usize * size_of::<Cold>() + r.start * size_of::<TrackRecord>(),
                    bytemuck::cast_slice(&self.track_records[r]),
                ),
                // `head[2]` of the first transition record.
                Src::Time => (
                    Buffer::Colds,
                    self.track_at as usize * size_of::<Cold>() + 8,
                    bytemuck::bytes_of(&self.time),
                ),
                Src::Effects => (
                    Buffer::Effects,
                    r.start * size_of::<crate::fx::Instance>(),
                    bytemuck::cast_slice(&self.fx.instances()[r]),
                ),
                Src::EffectGlobals => (Buffer::EffectGlobals, r.start, &self.effect_globals[r]),
            };
            BufferWrite {
                buffer,
                offset: offset as u64,
                data,
            }
        })
    }

    /// The masks waiting to be copied into the atlas texture, in order.
    pub fn atlas_writes(&self) -> impl Iterator<Item = AtlasWrite<'_>> {
        self.atlas.pending.iter().map(|p| AtlasWrite {
            x: p.x,
            y: p.y % ATLAS_LAYER_ROWS,
            layer: p.y / ATLAS_LAYER_ROWS,
            width: p.w,
            height: p.h,
            pixels: &self.atlas.pixels[p.at..p.at + (p.w * p.h) as usize],
        })
    }

    /// The icons waiting to be copied into the image atlas texture, in order.
    pub fn image_writes(&self) -> impl Iterator<Item = ImageWrite<'_>> {
        self.atlas.images.pending.iter().map(|p| {
            let (width, height) = p.image.level_size(p.level);
            ImageWrite {
                x: p.x,
                y: p.y,
                width,
                height,
                pixels: p.pixels(),
            }
        })
    }

    /// Forgets the writes waiting, once a backend copied them. Their memory is kept for the next.
    pub fn clear_writes(&mut self) {
        self.note_atlas_writes();
        self.writes.clear();
        self.lights.clear_writes();
        self.atlas.pending.clear();
        self.atlas.pixels.clear();
        self.atlas.images.pending.clear();
        self.atlas.textures.writes.clear();
        self.atlas.textures.drops.clear();
    }

    /// The side of the atlas texture, in texels.
    pub fn atlas_size(&self) -> u32 {
        self.atlas.size()
    }

    /// The layers of the atlas's texture array. When there are more and [`RenderCore::atlas_size`] is what it was, the
    /// bigger texture starts with the old one's layers.
    pub fn atlas_layers(&self) -> u32 {
        self.atlas.layers()
    }

    /// The side of the image atlas texture, in texels.
    pub fn image_atlas_size(&self) -> u32 {
        self.atlas.images.size()
    }

    /// Whether a display list was prepared, so there's something to draw.
    pub fn is_prepared(&self) -> bool {
        self.prepared
    }

    /// The passes to draw, from the last to the first. Pass 0 draws into the root target.
    pub fn passes(&self) -> &[Pass] {
        &self.passes
    }

    /// The sizes of the textures the layer passes draw into: [`Pass::target`] `t` is `targets()[t - 1]`. The
    /// layers at one depth (how many layers enclose them) share one, each in its own rectangle, so a backend
    /// draws all of them in one render pass; one a host draws in has its own. A deeper layer's texture comes
    /// later, so drawing the textures from last to first, then the frame, finishes every layer before what
    /// composites it.
    pub fn targets(&self) -> &[(u32, u32)] {
        &self.targets
    }

    /// Sets how many fragments a run of plain instances shades at least for [`RenderCore::runs`] to draw it with
    /// the small plain shader rather than the page one, [`PLAIN_RUN`] to begin with: where a pipeline switch
    /// drains the GPU, a short run isn't worth one. A software rasterizer pays for every branch of a shader on
    /// every fragment and nothing much for a switch, so 0 there draws every plain run plain.
    pub fn set_plain_run(&mut self, fragments: u64) -> Change {
        Change::set(&mut self.plain_run, fragments)
    }

    /// Sets whether three smaller shaders draw what the page shader does ([`Shading::Boxes`],
    /// [`Shading::Gradients`] and [`Shading::Pictures`] for [`Shading::Page`]), which it doesn't to begin with: for a
    /// renderer whose page shader is still compiling, as they compile in about half its time. A page that goes back
    /// and forth between them draws slower than with the one.
    pub fn set_page_parts(&mut self, parts: bool) -> Change {
        Change::set(&mut self.page_parts, parts)
    }

    /// Splits drawing many letters for the first time (a page's first frame) across `jobs`' threads: rayon's global
    /// pool by default (feature `threads`), or your engine's own job system, or [`Pool::serial`](crate::jobs::Pool::serial)
    /// to keep everything on the calling thread. What's drawn is the same.
    pub fn set_jobs(&mut self, jobs: crate::jobs::Pool) -> Change {
        self.atlas.letters.jobs = jobs;
        Change::Changed
    }

    /// Caps the texels a frame's layers may have, [`LAYER_BUDGET`] to begin with. Once the `isolation: isolate`
    /// layers composited so far and the textures masks draw in have this many, a layer opened after that fades
    /// each thing it draws on its own, as an opacity without `isolation` does, where what overlaps shows through.
    /// A layer still open when the cap is reached may go past it by as much as the frame. It takes effect from
    /// the next [`prepare`](RenderCore::prepare).
    pub fn set_layer_budget(&mut self, texels: u64) -> Change {
        Change::set(&mut self.layer_budget, texels)
    }

    /// The page's canvas color (straight alpha): its root's background, or its body's, or else transparent. When
    /// it isn't transparent, it's the root pass's first instance, so a backend draws it with the rest, over what
    /// the root target held: it needn't clear to it.
    pub fn canvas(&self) -> Color {
        self.canvas
    }

    /// Whether what's prepared is for drawing straight into a 3D scene (`Document::set_in_world`), with the world shaders.
    pub fn in_world(&self) -> bool {
        self.xf_info.first().is_some_and(|page| page.xf.persp.is_some())
    }

    /// The root target's size and the page pixel at its top-left corner, if [`RenderCore::set_view`] set them.
    pub fn view(&self) -> Option<((u32, u32), (f32, f32))> {
        self.view
    }

    /// Where the host draws for [`PassItem::Host`] `host`, in pass `pass`: `None` when none of it shows.
    pub fn host_place(&self, pass: usize, host: usize) -> Option<HostPlace> {
        let slot = &self.hosts[host];
        let (origin, size) = self.pass_frame(pass);
        let to = |x: i32, o: f32, max: u32| ((x as f32 - o).max(0.0) as u32).min(max);
        let [x0, y0, x1, y1] = slot.bounds;
        let (sx0, sy0) = (to(x0, origin.0, size.0), to(y0, origin.1, size.1));
        let (sx1, sy1) = (to(x1, origin.0, size.0), to(y1, origin.1, size.1));
        if sx1 <= sx0 || sy1 <= sy0 {
            return None;
        }
        let r = slot.shape.rect;
        Some(HostPlace {
            node: slot.node,
            target_size: size,
            origin,
            rect: [r.x - origin.0, r.y - origin.1, r.w, r.h],
            radii: self.host_radii(slot).map(corner::round),
            scissor: [sx0, sy0, sx1 - sx0, sy1 - sy0],
        })
    }

    /// Makes the draw data of a display list (in device pixels: see [`DisplayList::scaled`]): every buffer is
    /// written whole, and the passes are new. Glyphs not drawn before are rasterized into the atlas from the
    /// outlines `engine` gives: the document's [`TextEngine`](ruin::text::TextEngine), or a
    /// [`Glyphs`](ruin::text::Glyphs) of the renderer's own when it draws on another thread.
    pub fn prepare(&mut self, list: &DisplayList, engine: &mut dyn GlyphSource) {
        self.build(list, engine, true);
        self.make_effects(list.time, true);
        self.took(RenderPath::Prepare, None);
    }

    /// Notes how a change was taken in, for [`RenderCore::last_update`].
    pub(crate) fn took(&mut self, path: RenderPath, fallback: Option<RenderFallback>) {
        (self.path, self.fallback) = (path, fallback);
        if fallback.is_none() {
            self.fallback_cmd = None;
        }
        (self.update_bytes, self.update_fresh) = (self.uploaded, true);
    }

    /// [`RenderCore::prepare`] as if no view was set, keeping the view for later: to draw the whole page once.
    pub fn prepare_page(&mut self, list: &DisplayList, engine: &mut dyn GlyphSource) {
        let saved = self.view.take();
        self.build(list, engine, true);
        self.make_effects(list.time, true);
        self.view = saved;
    }

    /// `stable`: whether the paths' masks it makes for the first time are likely to stay (a page's), rather than be
    /// let go of soon (an animation's next frame, for a patch that couldn't be made).
    pub(crate) fn build(&mut self, list: &DisplayList, engine: &mut dyn GlyphSource, stable: bool) {
        profiling::scope!("ruin build draws");
        self.atlas.field_frame = self.atlas.field_frame.wrapping_add(1);
        self.atlas.stable_paths = stable;
        // Every buffer is written whole: what was waiting is superseded.
        self.writes.clear();
        // Another page starts with all the atlas again.
        if self.squeeze > 0 && self.records.len() != list.cmds.len() {
            self.squeeze_to(0);
        }
        // Which commands were patched before is kept for a list of the same commands, or one spliced from them.
        if self.records.len() != list.cmds.len() && self.changing.len() != list.cmds.len() {
            self.changing.clear();
        }
        self.atlas.images.crowded &= self.records.len() == list.cmds.len();
        self.atlas.finer_fields();
        // The records before the last list's are replaced: their room is this one's. The last list's are what
        // glyph runs that only moved are moved from.
        // A list of another length, or with another number of transforms, has those of the last where the same
        // commands open them, before and after where it changed (a map's, when its markers faded in or out). (A core
        // that drew nothing yet was told its marks, for this list, by `follow`.)
        let shift = self.records.len() as isize - list.cmds.len() as isize;
        let by_cmd = |marks: &[u8]| {
            (!self.records.is_empty()).then(|| MarksByCmd::new(&self.xf_info, marks, &self.xf_cut, shift))
        };
        let (moved_by, seen_by) = (by_cmd(&self.xf_moved), by_cmd(&self.xf_seen));
        // Where they were, and where the zooms were going, for the patches after.
        let were = Was::all(&self.xf_info);
        let xforms_were = self.xf_info.len();
        let spare = Spare {
            prev: Prev {
                hot: std::mem::take(&mut self.cpu_hot),
                records: std::mem::take(&mut self.records),
                epoch: self.hot_epoch.take(),
                moved: std::mem::take(&mut self.xf_moved),
                moved_by,
                cuts: std::mem::take(&mut self.xf_cut),
                were,
                shift,
            },
            hot: std::mem::take(&mut self.back_hot),
            colors: std::mem::take(&mut self.cpu_colors),
            colds: std::mem::take(&mut self.cpu_colds),
            clips: std::mem::take(&mut self.cpu_clips),
            stops: std::mem::take(&mut self.cpu_stops),
            xforms: std::mem::take(&mut self.cpu_xforms),
            xf_info: std::mem::take(&mut self.xf_info),
            passes: std::mem::take(&mut self.passes),
            hosts: std::mem::take(&mut self.hosts),
            records: std::mem::take(&mut self.back_records),
            clips_through: std::mem::take(&mut self.clips_through),
            scratch: std::mem::take(&mut self.build_scratch),
            lights: std::mem::take(&mut self.lights),
            layer_budget: self.layer_budget,
            squeeze: self.squeeze,
        };
        // A full build knows every mask it draws, so it may let the atlas's other pages go when there's no room
        // (see [`Build::evict`]).
        self.atlas.begin();
        self.atlas.may_evict = true;
        self.atlas.may_grow = true;
        self.atlas.images.begin();
        self.atlas.images.may_evict = true;
        self.atlas.textures.begin();
        let mut built = Build::run(list, &mut self.atlas, engine, &self.changing, spare);
        // A mask bigger than a layer starts the atlas again with bigger ones.
        while built.full && self.atlas.grow() {
            self.atlas.start_build();
            built = Build::run(list, &mut self.atlas, engine, &self.changing, built.spare());
        }
        // Still full, with all the layers it may have: start it again with only this list's masks (what's left of it
        // may be in pieces too small, or this list may draw what eviction let go of).
        if built.full {
            self.atlas.clear();
            self.atlas.start_build();
            built = Build::run(list, &mut self.atlas, engine, &self.changing, built.spare());
        }
        // Full of only this list's masks: with fewer of them, or smaller ones, until its text fits too, which is drawn
        // from nothing else. What doesn't fit even then is left out.
        while built.full && self.squeeze < SQUEEZES {
            self.squeeze_to(self.squeeze + 1);
            self.atlas.start_build();
            let spare = Spare {
                squeeze: self.squeeze,
                ..built.spare()
            };
            built = Build::run(list, &mut self.atlas, engine, &self.changing, spare);
        }
        self.atlas.leave_room();
        if self.atlas.outgrown(built.masks_drawn()) {
            self.atlas.reset();
            self.atlas.start_build();
            built = Build::run(list, &mut self.atlas, engine, &self.changing, built.spare());
        }
        // Icons that found no room grow the image atlas; at its limit, it starts again with only this list's fields, and
        // icons have textures of their own. Fields that don't all fit even so are made half as fine. Pictures past their
        // budget are drawn from smaller levels, and later, fewer may fit whole again: each changes the other's room, so
        // not for ever.
        let (mut images_cleared, mut fits) = (false, 0);
        loop {
            if built.images_full {
                if !self.atlas.images.grow() {
                    if images_cleared && !self.atlas.coarser_fields() {
                        break;
                    }
                    self.atlas.images.clear();
                    (self.atlas.images.crowded, images_cleared) = (true, true);
                }
            } else if fits < 4 && self.fit_pictures() {
                fits += 1;
            } else if fits > 0 || !self.atlas.images.outgrown() {
                break;
            }
            self.atlas.images.begin();
            self.atlas.textures.begin();
            self.atlas.start_build();
            self.atlas.images.may_evict = true;
            built = Build::run(list, &mut self.atlas, engine, &self.changing, built.spare());
        }
        self.atlas.letters.done();
        self.atlas.may_evict = false;
        self.atlas.may_grow = false;
        self.atlas.images.may_evict = false;
        self.left_out = built.full || built.images_full;
        let Build {
            mut hot,
            colors,
            colds,
            clips,
            stops,
            xforms,
            xf_info,
            passes,
            records,
            hosts,
            prev,
            full,
            colds_written,
            open,
            masks,
            item_pool,
            faded,
            programs,
            backdrops,
            animated_filters,
            filter_logs,
            clips_through,
            masks_through,
            backdrops_through,
            projection_plan,
            edges_from,
            textured,
            lights,
            ..
        } = built;
        self.lights = lights;
        self.edges_from = edges_from;
        self.clips_through = clips_through;
        self.masks_through = masks_through;
        self.backdrops_through = backdrops_through;
        self.projection_plan = projection_plan;
        self.backdrops = backdrops;
        self.animated_filters = animated_filters;
        self.filter_logs = filter_logs;
        // Those this list changed count as ones a patch couldn't: a map drawn afresh as its zoom starts (a place opened
        // lays its card out) is known to zoom at the next step.
        let changed: Vec<u8> = xf_info.iter().map(|x| prev.changed(x)).collect();
        (self.back_hot, self.back_records) = (prev.hot, prev.records);
        // A list with as many transforms likely has the same ones: those that changed are built loose again, as
        // are those of another list opened by the same commands.
        let renumbered = |by: &MarksByCmd| by.shift != 0 || xforms_were != xf_info.len();
        self.xf_moved = match &prev.moved_by {
            Some(by) if renumbered(by) => xf_info.iter().map(|x| by.get(x.cmd)).collect(),
            _ => prev.moved,
        };
        if self.xf_moved.len() != xf_info.len() {
            self.xf_moved.clear();
        }
        self.xf_cut = prev.cuts;
        self.xf_cut.clear();
        self.xf_cut.extend(xf_info.iter().map(|x| x.cut));
        match seen_by {
            Some(by) if renumbered(&by) => self.xf_seen = xf_info.iter().map(|x| by.get(x.cmd)).collect(),
            _ if self.xf_seen.len() > xf_info.len() => self.xf_seen.clear(),
            _ => {}
        }
        if changed.iter().any(|&how| how != 0) {
            self.xf_seen.resize(xf_info.len(), 0);
            for (seen, how) in self.xf_seen.iter_mut().zip(changed) {
                *seen |= how;
            }
        }
        self.build_scratch = Scratch {
            colds_written,
            open,
            masks,
            items: item_pool,
            faded,
            programs,
        };
        self.hot_epoch = (!full).then_some(self.atlas.epoch);

        // The transitions' records follow the cold records.
        self.track_at = colds.len() as u32;
        self.make_track_records(list);
        self.find_light_tracks();
        bind_shape_radii(list, &records, &xf_info, &mut self.track_records);
        self.filter_track_records(list, &mut hot);
        let track_bytes = size_of_val(self.track_records.as_slice());
        // The layers' textures, and where each layer is in its own: its composite reads it there.
        let mut passes = passes;
        let mut colds = colds;
        place_passes(
            &mut passes,
            self.atlas.max,
            &mut self.depths,
            &mut self.order,
            &mut self.targets,
        );
        say_where_layers_are(&passes, &hot, &mut colds);
        // Per-pass uniforms: the pass's size and origin, and where the transitions are.
        let mut globals = std::mem::take(&mut self.cpu_globals);
        globals.clear();
        globals.resize(passes.len() * GLOBALS_STRIDE as usize, 0);
        for (i, pass) in passes.iter().enumerate() {
            let g = if i == 0 {
                self.root_globals(list)
            } else {
                let ((x, y), (w, h)) = frame_of(pass, &self.targets);
                Globals {
                    size: [w as f32, h as f32],
                    origin: [x, y],
                    tracks: self.track_at,
                    pad: [0; 3],
                }
            };
            let at = i * GLOBALS_STRIDE as usize;
            globals[at..at + size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(&g));
        }
        let sizes = [
            size_of_val(hot.as_slice()),
            size_of_val(colors.as_slice()),
            size_of_val(colds.as_slice()) + track_bytes,
            size_of_val(clips.as_slice()),
            size_of_val(stops.as_slice()),
            size_of_val(xforms.as_slice()),
            globals.len(),
        ];
        for (buffer, len) in Buffer::ALL.into_iter().zip(sizes) {
            self.fit(buffer, len);
        }
        let lens = [
            (Src::Hot, hot.len()),
            (Src::Colors, colors.len()),
            (Src::Colds, colds.len()),
            (Src::Clips, clips.len()),
            (Src::Stops, stops.len()),
            (Src::Xforms, xforms.len()),
            (Src::Globals, globals.len()),
            (Src::Tracks, self.track_records.len()),
        ];
        for (src, len) in lens {
            self.write(src, 0..len);
        }
        self.prepared = true;
        self.uploaded = track_bytes as u64
            + (size_of_val(hot.as_slice())
                + size_of_val(colors.as_slice())
                + size_of_val(colds.as_slice())
                + size_of_val(clips.as_slice())
                + size_of_val(stops.as_slice())
                + size_of_val(xforms.as_slice())
                + globals.len()) as u64;
        self.passes = passes;
        self.hosts = hosts;
        self.canvas = list.canvas;
        self.page = list.size;
        self.prepared_stops = stops.len();
        (self.cpu_hot, self.cpu_colors, self.cpu_colds) = (hot, colors, colds);
        fit(&mut self.cpu_hot);
        fit(&mut self.cpu_colors);
        fit(&mut self.cpu_colds);
        self.textured.clear();
        self.patch_textured.clear();
        self.sweep_textures(textured);
        self.atlas.textures.building = false;
        self.cpu_clips = clips;
        self.cpu_stops = stops;
        self.cpu_xforms = xforms;
        self.xf_deep.clear();
        self.xf_deep
            .extend((0..xf_info.len() as u32).filter(|&k| !xf_info[k as usize].relative && !xf_info[k as usize].sheet));
        self.xf_info = xf_info;
        self.plain_view = whole_origin(self.view);
        self.mark_plain_clips(1);
        self.occluder_candidates.clear();
        self.find_occluders(std::iter::once(0..self.cpu_hot.len() as u32));
        self.occlude();
        self.reuse.everything();
        self.records = records;
        self.cpu_globals = globals;
        self.dead = 0;
        self.items_built = self.passes[0].items.len();
        self.records_built = (self.cpu_clips.len(), self.cpu_xforms.len());
        self.find_motions(list);
    }

    /// Finds the transforms `list`'s transitions move, built moving ([`XfInfo::moving`]).
    pub(crate) fn find_motions(&mut self, list: &DisplayList) {
        self.motions.clear();
        for &(cmd, _) in &list.animated {
            let Some(track) = motion_of(list, cmd as usize) else {
                continue;
            };
            let k = self.records[cmd as usize].first;
            if self.xf_info.get(k as usize).is_some_and(|x| x.moving) {
                self.motions.push((k, track as u32));
            }
        }
        self.motions.order();
        self.find_clip_motions(list);
    }

    /// Moves the transforms transitions move to where they are at `seconds`, rewriting the records of those that
    /// moved and the transforms inside them that aren't relative.
    pub(crate) fn move_transforms(&mut self, seconds: f64) {
        self.moved.clear();
        for &(k, track) in &self.motions {
            let Some(m) = self
                .cpu_tracks
                .get(track as usize)
                .and_then(|t| t.transform_at(seconds))
            else {
                continue;
            };
            let info = &mut self.xf_info[k as usize];
            if info.local != m {
                info.local = m;
                self.moved.push(k);
            }
        }
        // Transforms are numbered in order, so those inside one follow it, with parents from it on.
        let mut done = 0;
        for i in 0..self.moved.len() {
            let k = self.moved[i] as usize;
            if k < done {
                continue;
            }
            let (mut from, mut to) = (usize::MAX, 0);
            let mut j = k;
            while j < self.xf_info.len() && (j == k || self.xf_info[j].parent as usize >= k) {
                let info = self.xf_info[j];
                if !info.relative {
                    let xf = compose_info(&self.xf_info[info.parent as usize].xf, &info);
                    self.xf_info[j].xf = xf;
                    let record = XformRecord::of(&xf);
                    if record != self.cpu_xforms[j] {
                        self.cpu_xforms[j] = record;
                        (from, to) = (from.min(j), to.max(j + 1));
                    }
                }
                j += 1;
            }
            done = j;
            if from < to {
                self.write(Src::Xforms, from..to);
                self.uploaded += ((to - from) * size_of::<XformRecord>()) as u64;
            }
        }
    }
}

/// Tells each layer's composite, in `colds`, where the layer and its mask are in their textures.
fn say_where_layers_are(passes: &[Pass], hot: &[Hot], colds: &mut [Cold]) {
    for pass in passes {
        for item in &pass.items {
            let (instance, content, mask) = match *item {
                PassItem::Layer(c, i) => (i, c, None),
                PassItem::Masked(c, m, i) => (i, c, m),
                PassItem::Host(_)
                | PassItem::Effect(_)
                | PassItem::Instances(_)
                | PassItem::Textured(..)
                | PassItem::Backdrop(_)
                | PassItem::Trimmed(..) => {
                    continue;
                }
            };
            // A canvas's composite keeps its corners' radii there: its texture is its own, at no offset.
            if hot[instance as usize].kind & KIND == HOST {
                continue;
            }
            let at = |k: usize| passes[k].offset.map(|v| v as f32);
            let ([cx, cy], [mx, my]) = (at(content), mask.map_or([0.0; 2], at));
            colds[hot[instance as usize].more as usize].radii = [cx, cy, mx, my];
        }
    }
}

impl RenderCore {
    /// Empties the atlas for a build that goes `squeeze` steps to fit it (see [`SQUEEZES`]).
    fn squeeze_to(&mut self, squeeze: u8) {
        self.squeeze = squeeze;
        self.atlas.clip_shrink = 1 << squeeze.saturating_sub(2);
        self.atlas.clear();
    }

    /// Whether the last [`RenderCore::prepare`] left something out (text, or an image) because an atlas has no room for
    /// it even at its budget: raise [`RenderCore::set_atlas_budget`] or [`RenderCore::set_image_budget`].
    pub fn left_out(&self) -> bool {
        self.left_out
    }

    /// Forgets the glyphs and paths the atlas holds, for a display list whose fonts aren't the last one's: a new
    /// document's text engine numbers its fonts afresh, in the order its page loads them, so a font number may
    /// name another font now. Until
    /// the next [`RenderCore::prepare`] there's nothing to draw, and a patch prepares instead.
    ///
    /// What the last page grew goes back to where it started, as a new page is coming: the atlases' textures,
    /// the images in them, and the buffers' sizes, so a host that showed one big page doesn't keep its memory for
    /// every page after it.
    pub fn forget_glyphs(&mut self) {
        (self.squeeze, self.atlas.clip_shrink) = (0, 1);
        if self.atlas.size() > self.atlas.start || self.atlas.layers() > 1 {
            self.atlas.reset();
        } else {
            self.atlas.clear();
        }
        self.atlas.fields.clear();
        self.atlas.coarser = 0;
        self.atlas.emojis = Emojis::default();
        let images = &mut self.atlas.images;
        images.crowded = false;
        let start = IMAGE_ATLAS_SIZE.min(images.limit);
        if images.size() > start {
            images.resize(start);
        } else {
            images.clear();
        }
        self.atlas.textures.clear();
        self.capacity = Buffer::START;
        self.prepared = false;
    }

    /// Caps the bytes the atlas of glyph and path masks may take, one a texel; [`ATLAS_BUDGET`] to begin with. Its
    /// texture is an array of square layers of whole [`ATLAS_PAGE`] pages, and grows a layer at a time as a page needs,
    /// moving nothing (a mask bigger than a layer starts it again with bigger ones). At 16 MiB, or its budget if that's
    /// less, a build that runs out of room first lets go of the pages that nothing it draws uses, least recently used
    /// first: only the masks those held are rasterized again, when something draws them later. It grows past that only
    /// for a frame whose own masks need more, and goes back after a while of frames that don't. Where one frame's masks
    /// fill the whole budget, its paths are covered from their edges and its clips' masks kept at a lower resolution, so
    /// its text still has room ([`RenderCore::left_out`] says if anything didn't).
    ///
    /// An atlas bigger than the new cap starts again, empty: until the next [`RenderCore::prepare`] there's nothing to
    /// draw, and a patch prepares instead.
    pub fn set_atlas_budget(&mut self, bytes: u64) -> Change {
        let change = Change::set(&mut self.atlas.budget, bytes);
        self.atlas.limit = mask_side(bytes, self.atlas.max);
        if self.squeeze > 0 {
            self.squeeze_to(0);
            self.prepared = false;
        }
        if self.atlas.size() > self.atlas.limit || self.atlas.layers() > self.atlas.max_layers() {
            self.atlas.reset();
            self.prepared = false;
        }
        change
    }

    /// How full the atlas is, and what it has let go of.
    pub fn atlas_stats(&self) -> AtlasStats {
        self.atlas.stats()
    }

    /// How full the image atlas is, which icons share, and what it has let go of ([`AtlasStats::masks`] counts them).
    pub fn image_atlas_stats(&self) -> AtlasStats {
        self.atlas.images.stats()
    }

    /// Bytes the last [`RenderCore::prepare`], [`RenderCore::patch`] or [`RenderCore::set_time`] wrote to buffers
    /// (not counting glyphs added to the atlas).
    pub fn uploaded(&self) -> u64 {
        self.uploaded
    }

    /// Sets the size of the root target and the page pixel at its top-left corner. It's one small write:
    /// scrolling and resizing the target don't need a new [`RenderCore::prepare`]. A host may set it every frame:
    /// the view as it was writes nothing.
    pub fn set_view(&mut self, size: (u32, u32), origin: (f32, f32)) -> Change {
        let was = self.view.replace((size, origin));
        if self.prepared {
            // What shows, and so what's hidden, is what the view holds.
            if self.view_moved() || (was != self.view && !self.occluder_candidates.is_empty()) {
                self.occlude();
            }
            let g = Globals {
                size: [size.0.max(1) as f32, size.1.max(1) as f32],
                origin: [origin.0, origin.1],
                tracks: self.track_at,
                pad: [0; 3],
            };
            // What the view moves is written; a build or patch writes what it moves itself.
            if was != self.view || self.cpu_globals[..size_of::<Globals>()] != *bytemuck::bytes_of(&g) {
                self.write_root_globals(&g);
                self.write_effect_globals();
            }
        }
        Change::when(was != self.view)
    }

    /// Writes the root pass's uniforms.
    pub(crate) fn write_root_globals(&mut self, g: &Globals) {
        self.cpu_globals[..size_of::<Globals>()].copy_from_slice(bytemuck::bytes_of(g));
        self.write(Src::Globals, 0..size_of::<Globals>());
    }

    pub(crate) fn root_globals(&self, list: &DisplayList) -> Globals {
        match self.view {
            Some((size, origin)) => Globals {
                size: [size.0.max(1) as f32, size.1.max(1) as f32],
                origin: [origin.0, origin.1],
                tracks: self.track_at,
                pad: [0; 3],
            },
            None => Globals {
                size: [list.size.0.ceil().max(1.0), list.size.1.ceil().max(1.0)],
                origin: [0.0, 0.0],
                tracks: self.track_at,
                pad: [0; 3],
            },
        }
    }

    /// What [`PassItem::Backdrop`] `backdrop` of pass `pass` copies, and the passes it draws then: `None` when
    /// it copies nothing (they still draw, over nothing).
    pub fn backdrop_copy(&self, pass: usize, backdrop: usize) -> Option<BackdropCopy> {
        let b = *self.backdrops.get(backdrop)?;
        let (origin, size) = self.pass_frame(pass);
        let to = |x: i32, o: f32, max: u32| ((x as f32 - o).max(0.0) as u32).min(max);
        let [x0, y0, x1, y1] = self.passes[b.copy].bounds;
        let (sx0, sy0) = (to(x0, origin.0, size.0), to(y0, origin.1, size.1));
        let (sx1, sy1) = (to(x1, origin.0, size.0), to(y1, origin.1, size.1));
        if sx1 <= sx0 || sy1 <= sy0 {
            return None;
        }
        // Where that lands in the copy's texture: it may start past the copy's top-left corner, when the target
        // doesn't reach there.
        let (corigin, _) = self.pass_frame(b.copy);
        let dst = |s: u32, o: f32, c: f32| (s as f32 + o - c).max(0.0) as u32;
        Some(BackdropCopy {
            src: [sx0, sy0, sx1 - sx0, sy1 - sy0],
            pass: b.copy,
            dst: [dst(sx0, origin.0, corigin.0), dst(sy0, origin.1, corigin.1)],
            passes: b.copy + 1..b.end,
        })
    }

    /// The late passes [`PassItem::Backdrop`] `backdrop` draws after its copy, in order.
    pub fn backdrop_passes(&self, backdrop: usize) -> Range<usize> {
        self.backdrops.get(backdrop).map_or(0..0, |b| b.copy + 1..b.end)
    }

    /// For [`PassItem::Backdrop`] `backdrop` of the root pass of a page drawn straight into a 3D scene, whose target isn't
    /// the page's pixels: the pass to draw what's under it into, instead of a copy, and the transform to find each of its
    /// pixels in the scene's frame through (`ruin_world_backdrop_pixel` in [`WORLD_CORE`]). `None` for any other, which
    /// copies ([`RenderCore::backdrop_copy`]).
    pub fn backdrop_in_world(&self, backdrop: usize) -> Option<(usize, u32)> {
        let b = self.backdrops.get(backdrop)?;
        (b.through != 0).then_some((b.copy, b.through))
    }

    /// The page pixel at the top-left corner of pass `i`'s target, and the target's size: the view for the root
    /// pass, if one was set.
    pub fn pass_frame(&self, i: usize) -> ((f32, f32), (u32, u32)) {
        let [_, _, x1, y1] = self.passes[i].bounds;
        if i > 0 {
            return frame_of(&self.passes[i], &self.targets);
        }
        match self.view {
            Some((size, origin)) => (origin, (size.0.max(1), size.1.max(1))),
            None => ((0.0, 0.0), (x1.max(1) as u32, y1.max(1) as u32)),
        }
    }
}
