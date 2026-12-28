//! What drawing the prepared list asks of the GPU, counted: render passes, draws, instances, and the fragments
//! each kind of instance shades, its quad as the vertex stage places it, inside its pass.

use super::*;
use crate::paint::edges::TileGrid;

/// The names of the instance kinds [`FrameStats::kinds`] counts, by index.
pub const KIND_NAMES: [&str; 15] = [
    "fill", "linear", "radial", "border", "shadow", "inset", "glyph", "layer", "host", "masked", "conic", "image",
    "blur", "field", "path",
];

/// The instances of one kind (see [`KIND_NAMES`]) a frame draws, and the fragments they shade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KindStats {
    pub instances: u64,
    pub fragments: u64,
}

/// One pass of a frame, counted (see [`Pass`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PassStats {
    /// Its index in [`RenderCore::passes`], and the texture it draws into ([`Pass::target`]).
    pub pass: usize,
    pub target: usize,
    /// Its rectangle's pixels, its draw calls, their instances, and the fragments they shade.
    pub pixels: u64,
    pub draws: u32,
    pub instances: u64,
    pub fragments: u64,
}

/// What drawing the prepared list asks of the GPU, counted rather than timed (see [`RenderCore::frame_stats`]).
/// Fragments are pixels inside an instance's quad as the vertex stage places it: its rectangle (a shadow's grown
/// by its blur's reach) through its transform, within its clips' bounds and its pass. Values transitions change
/// on the GPU (a color, a shadow's offset) count as built; opacities count as they are at the time last set, so a
/// faded-out instance, whose quad the vertex stage empties, shades nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameStats {
    /// Render passes a backend begins: one for the frame and each layer texture drawn, and one more for each break
    /// (a backdrop's copy, its filter passes, a canvas the host draws in).
    pub render_passes: u32,
    /// Draw calls, and how many switch to the effects' pipeline and back.
    pub draws: u32,
    pub pipeline_switches: u32,
    /// Instances drawn, and those of them whose quad is empty (clipped out, or faded out).
    pub instances: u64,
    pub empty: u64,
    /// Instances left out: hidden under an opaque one drawn after them in their pass (see
    /// [`RenderCore::draw_items`]). They aren't counted in the others.
    pub hidden: u64,
    /// Fragments shaded, in all passes.
    pub fragments: u64,
    /// The frame's pixels, and the layer textures' (the passes' rectangles in them).
    pub pixels: u64,
    pub layer_pixels: u64,
    /// The fragment shader's loops, summed over the fragments that run them: clip records each tests
    /// (`clip_coverage`), gradient stops each may read (at most), and blur taps each reads.
    pub clip_tests: u64,
    pub stop_reads: u64,
    pub blur_taps: u64,
    /// Edges paths' fragments read: each fragment of a path, the edges its tile lists (paths.wgsl
    /// `path_coverage`), where the path's tiles are rectangles on the page (counted for its fragments by area).
    pub path_edges: u64,
    /// By kind, as [`KIND_NAMES`] names them.
    pub kinds: [KindStats; KIND_NAMES.len()],
    /// Each pass drawn, in the order a backend draws them.
    pub passes: Vec<PassStats>,
    /// 3D views drawn this frame, each into a texture of its own before the frame's passes (see
    /// [`frame3d_job`]): how many, their targets' samples (each cleared, with a depth sample of its own), and the
    /// triangles they draw.
    pub views3d: u32,
    pub views3d_samples: u64,
    pub views3d_triangles: u64,
}

impl FrameStats {
    /// Fragments shaded per pixel of the frame: 1 is each pixel shaded once.
    pub fn overdraw(&self) -> f64 {
        self.fragments as f64 / self.pixels.max(1) as f64
    }
}

impl std::fmt::Display for FrameStats {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "{} render passes, {} draws, {} pipeline switches; {} instances ({} empty), {} hidden under opaque ones",
            self.render_passes, self.draws, self.pipeline_switches, self.instances, self.empty, self.hidden
        )?;
        writeln!(
            f,
            "{} fragments over {} pixels: overdraw {:.2}; layer textures {} pixels",
            self.fragments,
            self.pixels,
            self.overdraw(),
            self.layer_pixels
        )?;
        writeln!(
            f,
            "per fragment: {:.2} clip tests, {:.2} stop reads, {:.2} blur taps; {} path edges read ({:.1} a path fragment)",
            self.clip_tests as f64 / self.fragments.max(1) as f64,
            self.stop_reads as f64 / self.fragments.max(1) as f64,
            self.blur_taps as f64 / self.fragments.max(1) as f64,
            self.path_edges,
            self.path_edges as f64 / self.kinds[PATH as usize].fragments.max(1) as f64
        )?;
        let mut kinds: Vec<_> = KIND_NAMES
            .iter()
            .zip(&self.kinds)
            .filter(|(_, k)| k.instances > 0)
            .collect();
        kinds.sort_by_key(|(_, k)| std::cmp::Reverse(k.fragments));
        for (name, k) in kinds {
            writeln!(
                f,
                "  {name:<7} {:>7} instances {:>11} fragments ({:.2} a pixel)",
                k.instances,
                k.fragments,
                k.fragments as f64 / self.pixels.max(1) as f64
            )?;
        }
        for p in &self.passes {
            writeln!(
                f,
                "  pass {:>3} (target {}): {} pixels, {} draws, {} instances, {} fragments",
                p.pass, p.target, p.pixels, p.draws, p.instances, p.fragments
            )?;
        }
        if self.views3d > 0 {
            writeln!(
                f,
                "3D views: {} of {} samples, {} triangles drawn in them",
                self.views3d, self.views3d_samples, self.views3d_triangles
            )?;
        }
        Ok(())
    }
}

/// How many fragments each pixel of the frame shades, in all passes (a layer's at the page pixels it's composited
/// to): see [`RenderCore::overdraw`]. A big blur shrinks what it blurs, and a fragment of its shrunk passes covers
/// several page pixels: each counts its part of one, and a pixel's parts are rounded to whole fragments together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overdraw {
    /// The frame's size, and each pixel's count, row by row.
    pub size: (u32, u32),
    pub counts: Vec<u32>,
}

/// Adds up an [`Overdraw`]: each quad adds its part of a fragment at its top-left corner and takes it away past its
/// others, and sums across and down then count them.
pub(crate) struct OverdrawCount {
    frame: [f32; 4],
    size: (u32, u32),
    diff: Vec<i32>,
}

impl OverdrawCount {
    /// What one fragment for each pixel adds: every part of one that a shrunk pass's pixels are (an 8 by 8 square's
    /// at least) is whole in it.
    const ONE: i32 = 64;

    /// None yet, of a frame of `size` pixels whose first is at page pixel `origin`.
    pub(crate) fn new(origin: (f32, f32), size: (u32, u32)) -> OverdrawCount {
        let (x, y) = origin;
        OverdrawCount {
            frame: [x, y, x + size.0 as f32, y + size.1 as f32],
            size,
            diff: vec![0; (size.0 as usize + 1) * (size.1 as usize + 1)],
        }
    }

    /// Adds `part` of a fragment for each page pixel of `quad` in the frame.
    pub(crate) fn add(&mut self, quad: [f32; 4], part: f32) {
        let Some(q) = overlap(quad, self.frame) else { return };
        let (cols, [ox, oy, ..]) = (self.size.0 as usize + 1, self.frame);
        let [x0, y0, x1, y1] = [q[0] - ox, q[1] - oy, q[2] - ox, q[3] - oy].map(|v| v.round() as usize);
        let n = (part * Self::ONE as f32).round() as i32;
        self.diff[y0 * cols + x0] += n;
        self.diff[y0 * cols + x1] -= n;
        self.diff[y1 * cols + x0] -= n;
        self.diff[y1 * cols + x1] += n;
    }

    /// Each pixel's fragments, whole.
    pub(crate) fn finish(self) -> Overdraw {
        let OverdrawCount { size, mut diff, .. } = self;
        let (cols, rows) = (size.0 as usize + 1, size.1 as usize + 1);
        for y in 0..rows {
            for x in 1..cols {
                diff[y * cols + x] += diff[y * cols + x - 1];
            }
        }
        for y in 1..rows {
            for x in 0..cols {
                diff[y * cols + x] += diff[(y - 1) * cols + x];
            }
        }
        let mut counts = Vec::with_capacity(size.0 as usize * size.1 as usize);
        for y in 0..size.1 as usize {
            let row = &diff[y * cols..y * cols + size.0 as usize];
            counts.extend(row.iter().map(|&n| ((n.max(0) + Self::ONE / 2) / Self::ONE) as u32));
        }
        Overdraw { size, counts }
    }
}

/// Rectangle `r` (x0, y0, x1, y1) of a pass, each of whose pixels covers `unit` page pixels along each side
/// ([`RenderCore::pass_unit`]), in page pixels.
pub(crate) fn on_page(r: [f32; 4], unit: [i32; 2]) -> [f32; 4] {
    let [x, y] = unit.map(|u| u as f32);
    [r[0] * x, r[1] * y, r[2] * x, r[3] * y]
}

impl Overdraw {
    /// The most fragments any pixel shades.
    pub fn max(&self) -> u32 {
        self.counts.iter().copied().max().unwrap_or(0)
    }

    /// A heat map of the counts, RGBA8 row by row, on a fixed scale so maps of different frames compare: black
    /// for none, then blending through dark blue (1), blue (2), cyan (4), green (6), yellow (8), orange (12),
    /// red (16) and magenta (24) to white at 32 or more.
    pub fn heat_map(&self) -> Vec<u8> {
        const RAMP: [(u32, [u8; 3]); 10] = [
            (0, [0, 0, 0]),
            (1, [20, 24, 110]),
            (2, [30, 70, 220]),
            (4, [0, 190, 220]),
            (6, [40, 190, 70]),
            (8, [235, 225, 40]),
            (12, [245, 140, 20]),
            (16, [215, 25, 30]),
            (24, [200, 40, 200]),
            (32, [255, 255, 255]),
        ];
        let color = |n: u32| {
            let k = RAMP.iter().rposition(|s| s.0 <= n).unwrap_or(0);
            let Some(&(to, b)) = RAMP.get(k + 1) else {
                return RAMP[k].1;
            };
            let (from, a) = RAMP[k];
            let t = (n - from) as f32 / (to - from) as f32;
            std::array::from_fn(|c| (f32::from(a[c]) + (f32::from(b[c]) - f32::from(a[c])) * t).round() as u8)
        };
        self.counts
            .iter()
            .flat_map(|&n| {
                let [r, g, b] = color(n);
                [r, g, b, 255]
            })
            .collect()
    }
}

/// The fragments a run of plain instances shades at least for [`RenderCore::runs`] to draw it with the plain
/// pipeline: a pipeline switch costs about what the whole shader takes on this many plain fragments (measured on an
/// integrated GPU, where a switch drains it).
pub const PLAIN_RUN: u64 = 32 * 1024;

/// The fragment shader a run of instances draws with ([`RenderCore::runs`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shading {
    /// `ruin_plain_fragment`: plain items alone ([`RenderCore::plain`]). In a 3D scene, `ruin_world_plain_fragment`
    /// ([`RenderCore::plain_in_world`]).
    Plain,
    /// `ruin_plain_fragment` with the ring's vertices: plain radial gradients cut to the octagon around their
    /// ellipse or around their clear middle ([`RenderCore::shaped`]).
    Shaped,
    /// `ruin_page_fragment`: anything but a filter's passes ([`RenderCore::filter_shaded`]), paths, and what's in
    /// clip paths covered from their edges.
    Page,
    /// `ruin_path_fragment`: paths alone.
    Path,
    /// `ruin_filter_fragment`: a filter's passes alone ([`RenderCore::filter_shaded`]).
    Filter,
    /// `ruin_clipped_fragment`: what `ruin_page_fragment` draws, in clip paths covered from their edges too.
    Clipped,
    /// `ruin_clipped_filter_fragment`: a filter's passes, in clip paths covered from their edges too.
    ClippedFilter,
    /// `ruin_boxes_fragment`: what `ruin_page_fragment` draws but gradients and pictures. This and the next two
    /// come in place of [`Shading::Page`] only when asked for ([`RenderCore::set_page_parts`]), or in a 3D scene.
    Boxes,
    /// `ruin_gradients_fragment`: gradients.
    Gradients,
    /// `ruin_pictures_fragment`: images, layers and what a mask masks.
    Pictures,
    /// `ruin_world_plain_gradients_fragment`: in a 3D scene alone, gradients that aren't tiled or repeated, in no clip
    /// that cuts them ([`RenderCore::plain_in_world`]).
    PlainGradients,
}

/// The part of the page shader that draws items of `kind`.
pub(crate) fn part_of(kind: u32) -> Shading {
    match kind {
        LINEAR | RADIAL | CONIC => Shading::Gradients,
        IMAGE | LAYER | MASKED => Shading::Pictures,
        _ => Shading::Boxes,
    }
}

/// Appends `run` to `out`, joined to the last run when that draws the same way and ends where it starts.
pub(crate) fn push_run(out: &mut Vec<(Range<u32>, Shading)>, run: Range<u32>, shading: Shading) {
    if let Some((last, s)) = out.last_mut()
        && *s == shading
        && last.end == run.start
    {
        last.end = run.end;
        return;
    }
    out.push((run, shading));
}

/// The rectangle `a` and `b` (x0, y0, x1, y1) share, or `None`.
pub(crate) fn overlap(a: [f32; 4], b: [f32; 4]) -> Option<[f32; 4]> {
    let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (r[2] > r[0] && r[3] > r[1]).then_some(r)
}

pub(crate) fn area(r: [f32; 4]) -> u64 {
    ((r[2] - r[0]) as f64 * (r[3] - r[1]) as f64).round() as u64
}

impl RenderCore {
    /// Counts what drawing the prepared list asks of the GPU (see [`FrameStats`]): nothing before a prepare.
    pub fn frame_stats(&self) -> FrameStats {
        let mut s = FrameStats::default();
        if !self.prepared {
            return s;
        }
        let (_, (w, h)) = self.pass_frame(0);
        s.pixels = u64::from(w) * u64::from(h);
        let mut targets = vec![false; self.targets.len() + 1];
        // Each path program's tiles, read once however many pieces draw it.
        let mut grids: FastMap<u32, Option<TileGrid>> = FastMap::default();
        self.each_pass(|i, late| {
            let pass = &self.passes[i];
            let rect = self.pass_rect(i);
            let mut p = PassStats {
                pass: i,
                target: pass.target,
                pixels: area(rect),
                ..PassStats::default()
            };
            if i > 0 {
                s.layer_pixels += p.pixels;
            }
            if late {
                s.render_passes += 1;
            } else if !targets[pass.target] {
                targets[pass.target] = true;
                s.render_passes += 1;
            }
            s.hidden += self
                .hidden_in(i)
                .iter()
                .map(|r| u64::from(r.end - r.start))
                .sum::<u64>();
            let mut trimmed = None;
            for item in self.draw_items(i) {
                // Where it draws: the pass, or a trimmed instance's rectangle there; a trimmed instance's rectangles
                // after the first are more draws of it, not more instances.
                let (mut within, mut again) = (rect, false);
                let range = match &item {
                    PassItem::Instances(r) | PassItem::Textured(_, r) => r.clone(),
                    PassItem::Layer(_, k) | PassItem::Masked(_, _, k) => *k..*k + 1,
                    PassItem::Trimmed(k, t) => {
                        within = overlap(self.trim_page(i, *t), rect).unwrap_or_default();
                        again = trimmed.replace(*k) == Some(*k);
                        *k..*k + 1
                    }
                    PassItem::Effect(e) => {
                        if self.effect_place(i, *e).is_some() {
                            p.draws += 1;
                            s.pipeline_switches += 2;
                        }
                        continue;
                    }
                    PassItem::Host(_) | PassItem::Backdrop(_) => {
                        // The pass ends, and begins again after.
                        s.render_passes += 1;
                        continue;
                    }
                };
                p.draws += 1;
                for k in range {
                    let Some(hot) = self.cpu_hot.get(k as usize) else {
                        continue;
                    };
                    let kind = match hot.kind & KIND {
                        BARE_GLYPH => GLYPH,
                        k => k,
                    } as usize;
                    let n = self.fragments_in(k as usize, within);
                    if !again {
                        p.instances += 1;
                        s.empty += u64::from(n == 0);
                    }
                    p.fragments += n;
                    if let Some(c) = s.kinds.get_mut(kind) {
                        c.instances += u64::from(!again);
                        c.fragments += n;
                    }
                    if !self.held(k as usize) {
                        s.clip_tests += n * u64::from(self.clip_depth(hot.clip));
                    }
                    let cold = self.cold_of(hot);
                    match kind as u32 {
                        LINEAR | RADIAL | CONIC => s.stop_reads += n * u64::from(cold.flags),
                        BLUR => s.blur_taps += n * blur_taps(&cold),
                        PATH if n > 0 => {
                            let at = cold.aux0[0] as u32;
                            let grid = grids.entry(at).or_insert_with(|| self.path_tiles(at));
                            s.path_edges += grid.as_ref().map_or(0, |g| path_edges_in(g, hot, n));
                        }
                        _ => {}
                    }
                }
            }
            s.draws += p.draws;
            s.instances += p.instances;
            s.fragments += p.fragments;
            s.passes.push(p);
        });
        // Each new image of a 3D view is drawn once, however many times the frame draws it.
        for image in self.textures().filter_map(|t| t.image) {
            let Some((r, job)) = render3d_of(image).and_then(|r| Some((r, frame3d_job(r)?))) else {
                continue;
            };
            s.views3d += 1;
            s.views3d_samples += u64::from(job.size.0) * u64::from(job.size.1) * u64::from(job.samples);
            s.views3d_triangles += triangles(r, &job);
        }
        s
    }

    /// The tiles of the path program at stop `at`: `None` for one whose tiles aren't rectangles in its command's
    /// coordinates.
    fn path_tiles(&self, at: u32) -> Option<TileGrid> {
        let head = self.cpu_stops.get(at as usize..)?;
        // Its program alone, as long as its header says: the stops after it are other programs'.
        let len = head.first().map_or(0, |s| f32::from_bits(s.color) as usize);
        crate::paint::edges::PathProgram {
            stops: head[..len.min(head.len())]
                .iter()
                .map(|s| [s.offset, f32::from_bits(s.color)])
                .collect(),
            bounds: [0.0; 4],
        }
        .tiles()
    }

    /// How many fragments each pixel of the frame shades (see [`Overdraw`]): nothing before a prepare.
    pub fn overdraw(&self) -> Overdraw {
        if !self.prepared {
            return Overdraw::default();
        }
        let (origin, size) = self.pass_frame(0);
        let mut map = OverdrawCount::new(origin, size);
        self.each_pass(|i, _| {
            let rect = self.pass_rect(i);
            let unit = self.pass_unit(i);
            for item in self.draw_items(i) {
                let mut within = rect;
                let range = match &item {
                    PassItem::Instances(r) | PassItem::Textured(_, r) => r.clone(),
                    PassItem::Layer(_, k) | PassItem::Masked(_, _, k) => *k..*k + 1,
                    PassItem::Trimmed(k, t) => {
                        within = overlap(self.trim_page(i, *t), rect).unwrap_or_default();
                        *k..*k + 1
                    }
                    PassItem::Host(_) | PassItem::Effect(_) | PassItem::Backdrop(_) => continue,
                };
                for k in range {
                    let Some(q) = self.quad(k as usize).and_then(|q| overlap(q, within)) else {
                        continue;
                    };
                    let part = 1.0 / (unit[0] * unit[1]) as f32;
                    map.add(on_page(q, unit), part);
                    // A ring leaves its hollow out.
                    if let Some(h) = self.hollow(k as usize).and_then(|h| overlap(h, q)) {
                        map.add(on_page(h, unit), -part);
                    }
                }
            }
        });
        map.finish()
    }

    /// How many page pixels each of pass `i`'s pixels covers along each side: one, but for the passes that a big blur
    /// shrinks what it blurs into ([`BLUR_SHRINK`]), whose bounds and quads are in their own pixels. One that shrinks
    /// covers its factor, across and then down too; one that grows back, one; another blur's, as its source's.
    pub(crate) fn pass_unit(&self, i: usize) -> [i32; 2] {
        let mut at = i;
        while let Some(pass) = self.passes.get(at).filter(|p| p.kind == PassKind::Blur) {
            let blur = pass.items.iter().find_map(|item| {
                let PassItem::Layer(source, k) = *item else { return None };
                let hot = self.cpu_hot.get(k as usize)?;
                (hot.kind & KIND == BLUR).then(|| (source, self.cold_of(hot)))
            });
            let Some((source, cold)) = blur else { break };
            if cold.flags & BLUR_SHRINK != 0 {
                let f = shrinks_by(&cold).max(1);
                return [f, if cold.flags & BLUR_DOWN != 0 { f } else { 1 }];
            }
            if cold.flags & BLUR_GROW != 0 {
                break;
            }
            at = source;
        }
        [1; 2]
    }

    /// Calls `f` with each pass a backend draws, in its order (deeper textures first, then the frame), and
    /// whether it's a late one, drawn at its backdrop.
    pub(crate) fn each_pass(&self, mut f: impl FnMut(usize, bool)) {
        for t in (0..=self.targets.len()).rev() {
            for i in (0..self.passes.len()).rev() {
                let pass = &self.passes[i];
                let drawn = if i == 0 {
                    t == 0
                } else {
                    t > 0 && pass.composited && !pass.late && pass.target == t
                };
                if !drawn {
                    continue;
                }
                f(i, false);
                for item in &pass.items {
                    if let PassItem::Backdrop(b) = item {
                        for late in self.backdrop_passes(*b) {
                            f(late, true);
                        }
                    }
                }
            }
        }
    }

    /// The page pixels pass `i` may draw, or its own for a shrunk one ([`RenderCore::pass_unit`]): the frame's for the
    /// root pass, else its bounds.
    pub(crate) fn pass_rect(&self, i: usize) -> [f32; 4] {
        if i == 0 {
            let ((x, y), (w, h)) = self.pass_frame(0);
            return [x, y, x + w as f32, y + h as f32];
        }
        self.passes[i].bounds.map(|v| v as f32)
    }

    pub(crate) fn cold_of(&self, hot: &Hot) -> Cold {
        if hot.kind & KIND == BARE_GLYPH {
            return Cold::default();
        }
        self.cpu_colds.get(hot.more as usize).copied().unwrap_or_default()
    }

    /// Instance `k`'s quad in page pixels (its pass's own, in a shrunk one: [`RenderCore::pass_unit`]), as
    /// `ruin_vertex` in paint.wgsl places it, or `None` when it's empty.
    pub(crate) fn quad(&self, k: usize) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        if hot.kind & KIND == BLUR {
            gated_blur(&self.cold_of(hot))?;
        }
        let b = self.raw_quad(k)?;
        let cb = self.cpu_clips.get(hot.clip as usize)?.bounds;
        let b = [
            b[0].max(cb[0]).floor(),
            b[1].max(cb[1]).floor(),
            b[2].min(cb[2]).ceil(),
            b[3].min(cb[3]).ceil(),
        ];
        (b[2] > b[0] && b[3] > b[1] && self.fade_now(hot.clip) > 0.0).then_some(b)
    }

    /// The pixels inside instance `k`'s quad that its ring draw leaves out (paint.wgsl `hollow`, drawn by
    /// `ruin_vertex` from vertex 4): a border's inside, the box an outer shadow is cut out around, or the middle of
    /// an inset shadow's hole, untransformed or through any transform but a perspective one (the largest level box
    /// inside it when it's turned or slanted). `None` when there are none. From its records as prepared: a transition of
    /// its corners isn't followed.
    pub(crate) fn hollow(&self, k: usize) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        let cold = self.cold_of(hot);
        let (inner, r) = match hot.kind & KIND {
            BORDER => {
                let (b, w) = (hot.rect, cold.aux0);
                let inner = [
                    b[0] + w[3],
                    b[1] + w[0],
                    (b[2] - w[1] - w[3]).max(0.0),
                    (b[3] - w[2] - w[0]).max(0.0),
                ];
                let r = cold.radii;
                let inset = [
                    corner::grow(r[0], [-w[3], -w[0]]),
                    corner::grow(r[1], [-w[1], -w[0]]),
                    corner::grow(r[2], [-w[1], -w[2]]),
                    corner::grow(r[3], [-w[3], -w[2]]),
                ];
                (inner, inset)
            }
            SHADOW => (cold.aux0, cold.aux1.map(f32::from_bits)),
            RADIAL => return self.device_hollow(k, radial_hole(&cold, &self.cpu_stops)?),
            INSET => {
                // The hole five blurs in, clear of its largest corner: less than `INSET_CLEAR` is left there.
                let (h, reach) = (cold.aux0, 5.0 * cold.param);
                let r = cold.aux1.map(|r| corner::longest(f32::from_bits(r)));
                let r = r.into_iter().fold(0.0f32, f32::max);
                let inner = [
                    h[0] + reach,
                    h[1] + reach,
                    (h[2] - 2.0 * reach).max(0.0),
                    (h[3] - 2.0 * reach).max(0.0),
                ];
                (inner, [r; 4])
            }
            _ => return None,
        };
        let r = r.map(corner::radii);
        let (rx, ry) = (r.map(|r| r[0]), r.map(|r| r[1]));
        let across = [
            inner[0] + rx[0].max(rx[3]),
            inner[1],
            inner[0] + inner[2] - rx[1].max(rx[2]),
            inner[1] + inner[3],
        ];
        let down = [
            inner[0],
            inner[1] + ry[0].max(ry[1]),
            inner[0] + inner[2],
            inner[1] + inner[3] - ry[2].max(ry[3]),
        ];
        // Or in from every side to where each corner's curve is at 45 degrees (paint.wgsl `hollow_round`).
        let [cx, cy] = [rx, ry].map(|r| r.map(|v| v * (1.0 - std::f32::consts::FRAC_1_SQRT_2)));
        let round = [
            inner[0] + cx[0].max(cx[3]),
            inner[1] + cy[0].max(cy[1]),
            inner[0] + inner[2] - cx[1].max(cx[2]),
            inner[1] + inner[3] - cy[2].max(cy[3]),
        ];
        let size = |h: [f32; 4]| (h[2] - h[0]).max(0.0) * (h[3] - h[1]).max(0.0);
        let mut h = if size(across) >= size(down) { across } else { down };
        if size(round) > size(h) {
            h = round;
        }
        self.device_hollow(k, h)
    }

    /// Local hollow `h` of instance `k` in device pixels, a pixel in and inside its quad, as `ruin_vertex` places
    /// it, or `None` when its ring isn't drawn.
    fn device_hollow(&self, k: usize, mut h: [f32; 4]) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        if hot.transform != 0 {
            let x = self.xform_record(hot.transform);
            let m = x.m;
            if x.t[3] == 0.0 {
                h = [h[0] + x.t[0], h[1] + x.t[1], h[2] + x.t[0], h[3] + x.t[1]];
            } else if x.t[3] == 1.0 && level(m) {
                // Scaled, flipped or turned by quarter turns: its corners land on the device box's.
                if h[2] > h[0] && h[3] > h[1] {
                    let at = |p: [f32; 2]| [m[0] * p[0] + m[2] * p[1] + x.t[0], m[1] * p[0] + m[3] * p[1] + x.t[1]];
                    let (a, c) = (at([h[0], h[1]]), at([h[2], h[3]]));
                    h = [a[0].min(c[0]), a[1].min(c[1]), a[0].max(c[0]), a[1].max(c[1])];
                }
            } else if x.t[3] == 1.0 {
                // Turned or slanted: the largest level box inside it, when that's big enough to be worth the ring
                // (paint.wgsl `INSCRIBED_AREA`).
                if h[2] > h[0] && h[3] > h[1] {
                    h = inscribed(&x, h);
                    if (h[2] - h[0]) * (h[3] - h[1]) < INSCRIBED_AREA {
                        return None;
                    }
                }
            } else {
                return None;
            }
        }
        let q = self.quad(k)?;
        let h = [
            (h[0].ceil() + 1.0).max(q[0]),
            (h[1].ceil() + 1.0).max(q[1]),
            (h[2].floor() - 1.0).min(q[2]),
            (h[3].floor() - 1.0).min(q[3]),
        ];
        // A radial gradient's clear middle is left out only when there's enough of it (paint.wgsl `CUT_AREA`).
        let worth = hot.kind & KIND != RADIAL || (h[2] - h[0]).max(0.0) * (h[3] - h[1]).max(0.0) >= CUT_AREA;
        (h[2] > h[0] && h[3] > h[1] && worth).then_some(h)
    }

    /// The device ellipse instance `k`, a radial fill gradient fading out by its last stops, colors: its center and
    /// half-size, grown a pixel (paint.wgsl `radial_box`).
    fn radial_box(&self, k: usize) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        let cold = self.cold_of(hot);
        if hot.kind & KIND != RADIAL || !radial_cuts(&cold) {
            return None;
        }
        let clear = self.cpu_stops.get((cold.stops + cold.flags) as usize)?;
        let hi = f32::from_bits(clear.color);
        if !(hi > 0.0 && hi < REACH_FAR) || clear.offset >= RADIAL_HOLE {
            return None;
        }
        let a0 = cold.aux0;
        let (mut c, mut e) = ([a0[0], a0[1]], [a0[2] * hi, a0[3] * hi]);
        if hot.transform != 0 {
            let x = self.xform_record(hot.transform);
            let m = x.m;
            if x.t[3] == 0.0 {
                c = [c[0] + x.t[0], c[1] + x.t[1]];
            } else if x.t[3] == 1.0 && level(m) {
                let at = |p: [f32; 2]| [m[0] * p[0] + m[2] * p[1] + x.t[0], m[1] * p[0] + m[3] * p[1] + x.t[1]];
                let (d, f) = (at(c), at([c[0] + e[0], c[1] + e[1]]));
                e = [(f[0] - d[0]).abs(), (f[1] - d[1]).abs()];
                c = d;
            } else {
                return None;
            }
        }
        Some([c[0], c[1], e[0] + 1.0, e[1] + 1.0])
    }

    /// The device circle instance `k` colors, a fill or a gradient whose box is a square rounded to a circle: its
    /// center and half-size, grown a pixel, an ellipse when its transform scales it unevenly (paint.wgsl
    /// `round_box`).
    fn round_box(&self, k: usize) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        if !matches!(hot.kind & KIND, FILL | LINEAR | RADIAL | CONIC) {
            return None;
        }
        let cold = self.cold_of(hot);
        let h = [hot.rect[2] * 0.5, hot.rect[3] * 0.5];
        let r = cold.radii.into_iter().fold(f32::INFINITY, f32::min);
        if h[0] != h[1] || h[0] <= 0.0 || r < h[0] || (cold.aux1[0] / FILL_JOIN_TOP) & 15 != 0 {
            return None;
        }
        let (mut c, mut e) = ([hot.rect[0] + h[0], hot.rect[1] + h[1]], h);
        if hot.transform != 0 {
            let x = self.xform_record(hot.transform);
            let m = x.m;
            let at = |p: [f32; 2]| [m[0] * p[0] + m[2] * p[1] + x.t[0], m[1] * p[0] + m[3] * p[1] + x.t[1]];
            if x.t[3] == 0.0 {
                c = [c[0] + x.t[0], c[1] + x.t[1]];
            } else if x.t[3] == 1.0 && level(m) {
                let (d, f) = (at(c), at([c[0] + e[0], c[1] + e[1]]));
                e = [(f[0] - d[0]).abs(), (f[1] - d[1]).abs()];
                c = d;
            } else if x.t[3] == 1.0 && even(m) {
                c = at(c);
                let s = m[0].hypot(m[1]);
                e = [h[0] * s, h[1] * s];
            } else {
                return None;
            }
        }
        Some([c[0], c[1], e[0] + 1.0, e[1] + 1.0])
    }

    /// The octagon instance `k`'s ring vertices draw instead of its quad, the clear corners of a radial gradient's
    /// box or a round one's cut off, and its quad no bigger than their ellipse's box (paint.wgsl `cut_point`), when
    /// that leaves out enough ([`CUT_AREA`]).
    pub(crate) fn cut(&self, k: usize) -> Option<[[f32; 2]; 8]> {
        let mut e = self.radial_box(k);
        if let Some(o) = self.round_box(k)
            && e.is_none_or(|e| o[2] * o[3] < e[2] * e[3])
        {
            e = Some(o);
        }
        let e = e?;
        let b = self.quad(k)?;
        let t = [
            b[0].max((e[0] - e[2]).floor()),
            b[1].max((e[1] - e[3]).floor()),
            b[2].min((e[0] + e[2]).ceil()),
            b[3].min((e[1] + e[3]).ceil()),
        ];
        let size = |r: [f32; 4]| (r[2] - r[0]).max(0.0) * (r[3] - r[1]).max(0.0);
        (t[2] > t[0] && t[3] > t[1] && size(b) - size(t) + cut_area(t, e) >= CUT_AREA)
            .then(|| std::array::from_fn(|j| cut_point(t, e, j)))
    }

    /// Whether instance `k` draws with the ring's vertices when plain ([`Shading::Shaped`]): a radial gradient cut
    /// to the octagon around its ellipse, or around its clear middle, or a round fill or gradient cut to the one
    /// around its circle.
    pub fn shaped(&self, k: usize) -> bool {
        self.cpu_hot
            .get(k)
            .is_some_and(|h| matches!(h.kind & KIND, FILL | LINEAR | RADIAL | CONIC))
            && (self.cut(k).is_some() || self.hollow(k).is_some())
    }

    /// Whether instance `k` is plain: a fill, a glyph of one color, or a gradient sampled once a pixel (no gaps
    /// between its tiles, and not a repeating linear one, which is filtered), untransformed or only moved
    /// (`RenderCore::plain_through`) and in no clip the shader tests, which `ruin_plain_fragment` in paint.wgsl
    /// draws as `ruin_fragment` does, with far less code.
    pub fn plain(&self, k: usize) -> bool {
        let Some(hot) = self.cpu_hot.get(k) else {
            return false;
        };
        let kind = hot.kind & KIND;
        let plain_kind = match kind {
            FILL | BARE_GLYPH => true,
            GLYPH => self.cold_of(hot).flags == 0,
            LINEAR | RADIAL | CONIC => {
                let f = self.cold_of(hot).aux1[0];
                f & TILE_GAPS == 0 && !(kind == LINEAR && f & REPEATING != 0)
            }
            _ => false,
        };
        plain_kind && self.plain_through(hot) && self.clip_depth(hot.clip) == 0
    }

    /// Whether what `hot` draws reaches the page through its transform as `ruin_plain_fragment` draws it: through
    /// none, or one that only moves it as it is now (a group's or a row's: most of a page is drawn inside the
    /// body's), whose move the shader takes off the pixel. Text that's moved is filtered by the whole shader, which
    /// reads its mask a whole texel at a time only when it's moved by whole pixels from a whole corner, so only
    /// then is it plain.
    pub(crate) fn plain_through(&self, hot: &Hot) -> bool {
        if hot.transform == 0 {
            return true;
        }
        let Some([dx, dy]) = moved_by(&self.cpu_xforms, hot.transform) else {
            return false;
        };
        let text = matches!(hot.kind & KIND, GLYPH | BARE_GLYPH);
        !text || [dx, dy, hot.rect[0], hot.rect[1]].iter().all(|v| v.fract() == 0.0)
    }

    /// Whether instance `k` is a filter's, which `ruin_filter_fragment` in paint.wgsl draws: a BLUR pass, or a
    /// LAYER composite growing a shrunk blur back.
    pub fn filter_shaded(&self, k: usize) -> bool {
        let Some(hot) = self.cpu_hot.get(k) else {
            return false;
        };
        match hot.kind & KIND {
            BLUR => true,
            LAYER => self.cold_of(hot).flags & LAYER_GROW != 0,
            _ => false,
        }
    }

    /// The shading instance `k` draws with when alone: a path's own shader for a path, a filter's for a filter's
    /// passes and the page's for anything else, or those two's clipped ones in a clip path with a part covered
    /// from its edges (`PATH_CLIP`) (never the plain one, which a run must earn: [`RenderCore::runs`]).
    pub fn shading(&self, k: usize) -> Shading {
        let Some(hot) = self.cpu_hot.get(k) else {
            return self.page_shading(k);
        };
        if hot.kind & KIND == PATH {
            return Shading::Path;
        }
        let filter = self.filter_shaded(k);
        let mut i = hot.clip;
        while i != 0 {
            let Some(c) = self.cpu_clips.get(i as usize) else { break };
            if c.flags & PATH_CLIP != 0 {
                return if filter {
                    Shading::ClippedFilter
                } else {
                    Shading::Clipped
                };
            }
            i = c.parent;
        }
        match filter {
            true => Shading::Filter,
            false => self.page_shading(k),
        }
    }

    /// The shading that draws instance `k` where the page shader can: that, or the one of its parts that has the
    /// instance's kind ([`RenderCore::set_page_parts`]).
    fn page_shading(&self, k: usize) -> Shading {
        match self.cpu_hot.get(k) {
            Some(hot) if self.page_parts => part_of(hot.kind & KIND),
            _ => Shading::Page,
        }
    }

    /// Appends `run`, which the page shader can draw, to `out`: whole, or cut where its parts change.
    fn push_page_run(&self, out: &mut Vec<(Range<u32>, Shading)>, run: Range<u32>) {
        if self.page_parts {
            run.for_each(|k| push_run(out, k..k + 1, self.page_shading(k as usize)));
        } else {
            push_run(out, run, Shading::Page);
        }
    }

    /// Instance range `range` cut into runs, in order, each with the fragment shader to draw it with
    /// ([`RenderCore::shading`]), into `out` (emptied first). Of what the page shader can draw, runs of plain
    /// items that shade at least [`PLAIN_RUN`] fragments ([`RenderCore::set_plain_run`]) draw plain: switching
    /// pipelines costs more than a small run saves.
    pub fn runs(&self, range: Range<u32>, out: &mut Vec<(Range<u32>, Shading)>) {
        out.clear();
        self.runs_onto(range, out);
    }

    /// [`RenderCore::runs`], appended to `out`.
    pub(crate) fn runs_onto(&self, range: Range<u32>, out: &mut Vec<(Range<u32>, Shading)>) {
        // Plain runs are found in all that the page shader can draw, whichever of its parts would.
        let shading_of = |k: u32| match self.shading(k as usize) {
            Shading::Boxes | Shading::Gradients | Shading::Pictures => Shading::Page,
            other => other,
        };
        let mut k = range.start;
        while k < range.end {
            let shading = shading_of(k);
            let mut end = k + 1;
            while end < range.end && shading_of(end) == shading {
                end += 1;
            }
            match shading {
                Shading::Page => self.plain_runs(k..end, out),
                _ => push_run(out, k..end, shading),
            }
            k = end;
        }
    }

    /// Page range `range` cut into plain runs and page ones, appended to `out`.
    fn plain_runs(&self, range: Range<u32>, out: &mut Vec<(Range<u32>, Shading)>) {
        let mut start = range.start;
        let mut k = range.start;
        while k < range.end {
            if !self.plain(k as usize) {
                k += 1;
                continue;
            }
            let mut end = k;
            let mut worth = 0;
            while end < range.end && self.plain(end as usize) {
                if worth < self.plain_run {
                    worth += self.quad(end as usize).map_or(0, area);
                }
                end += 1;
            }
            if worth >= self.plain_run {
                if start < k {
                    self.push_page_run(out, start..k);
                }
                for i in k..end {
                    let shading = match self.shaped(i as usize) {
                        true => Shading::Shaped,
                        false => Shading::Plain,
                    };
                    push_run(out, i..i + 1, shading);
                }
                start = end;
            }
            k = end;
        }
        if start < range.end {
            self.push_page_run(out, start..range.end);
        }
    }

    /// The fragments instance `k` shades inside `rect` (page pixels): its quad's pixels but its hollow's.
    pub(crate) fn fragments_in(&self, k: usize, rect: [f32; 4]) -> u64 {
        let Some(q) = self.quad(k).and_then(|q| overlap(q, rect)) else {
            return 0;
        };
        if let Some(points) = self.cut(k) {
            return clipped_area(&points, q).round() as u64;
        }
        area(q) - self.hollow(k).and_then(|h| overlap(h, q)).map_or(0, area)
    }

    /// Instance `k`'s quad in page pixels before its clips' bounds trim it: its rectangle (a shadow's grown by
    /// its blur) through its transform.
    pub(crate) fn raw_quad(&self, k: usize) -> Option<[f32; 4]> {
        let hot = self.cpu_hot.get(k)?;
        let r = hot.rect;
        let mut b = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
        match hot.kind & KIND {
            SHADOW => {
                let pad = 3.0 * self.cold_of(hot).param + 1.0;
                b = [b[0] - pad, b[1] - pad, b[2] + pad, b[3] + pad];
            }
            kind @ (LINEAR | RADIAL) => b = gradient_reach(kind, &self.cold_of(hot), &self.cpu_stops, b),
            _ => {}
        }
        if hot.transform != 0 {
            let x = self.xform_record(hot.transform);
            if matches!(hot.kind & KIND, GLYPH | BARE_GLYPH) && x.t[3] != 0.0 {
                // Filtered, half a texel past its mask (paint.wgsl `ruin_vertex`).
                b = [b[0] - 0.5, b[1] - 0.5, b[2] + 0.5, b[3] + 0.5];
            }
            if x.t[3] == PROJECTIVE {
                // Its record is its inverse, whole ([`XformRecord::of`]). It's grown by how far its antialiasing reaches
                // and drawn as what that looks like in perspective, whose bounds these are.
                let inv = [
                    x.m[0], x.m[1], x.m[2], x.m[3], x.t[0], x.t[1], x.im[0], x.im[1], x.im[2],
                ];
                let fwd = vector::invert_projective(&inv).filter(|_| x.t[2] > 0.0)?;
                let reach = vector::projective_reach(&fwd, &inv, b);
                b = vector::projective_bounds(&fwd, [b[0] - reach, b[1] - reach, b[2] + reach, b[3] + reach])?;
            } else if x.t[3] == 0.0 {
                b = [b[0] + x.t[0], b[1] + x.t[1], b[2] + x.t[0], b[3] + x.t[1]];
            } else {
                let to = |px: f32, py: f32| (x.m[0] * px + x.m[2] * py + x.t[0], x.m[1] * px + x.m[3] * py + x.t[1]);
                let ps = [to(b[0], b[1]), to(b[2], b[1]), to(b[0], b[3]), to(b[2], b[3])];
                let lo = ps
                    .iter()
                    .fold((f32::INFINITY, f32::INFINITY), |a, p| (a.0.min(p.0), a.1.min(p.1)));
                let hi = ps.iter().fold((f32::NEG_INFINITY, f32::NEG_INFINITY), |a, p| {
                    (a.0.max(p.0), a.1.max(p.1))
                });
                b = [lo.0 - 1.0, lo.1 - 1.0, hi.0 + 1.0, hi.1 + 1.0];
            }
        }
        Some(b)
    }

    /// Transform record `x`, composed with its parent's when it only moves from it (paint.wgsl `xform`).
    pub(crate) fn xform_record(&self, x: u32) -> XformRecord {
        xform_record_in(&self.cpu_xforms, x)
    }

    /// The alpha the fades around clip record `clip` multiply by now, their transitions at the time last set
    /// (paint.wgsl `ruin_vertex`).
    pub(crate) fn fade_now(&self, clip: u32) -> f32 {
        let clips = &self.cpu_clips;
        let mut a = 1.0;
        let mut k = clips.get(clip as usize).map_or(0, |c| c.alpha);
        while k != 0 && a > 0.0 {
            let Some(r) = clips.get(k as usize) else { break };
            let mut o = r.rect[0];
            let t = r.flags >> 16;
            if t != 0
                && let Some(AnimatedValue::Opacity(v)) = self.track_value(t)
            {
                o = v.clamp(0.0, 1.0);
            }
            a *= o;
            k = clips.get(r.parent as usize).map_or(0, |c| c.alpha);
        }
        a
    }

    /// Track record `k`'s value at the time last set: a track's, or the track a binding names.
    fn track_value(&self, k: u32) -> Option<AnimatedValue> {
        let n = self.cpu_tracks.len() as u32;
        let track = if k <= n {
            k.checked_sub(1)?
        } else {
            self.track_records.get(k as usize)?.head[1].checked_sub(1)?
        };
        Some(self.cpu_tracks.get(track as usize)?.at(self.track_time))
    }

    /// How many clip records the fragment shader tests for an instance in clip record `clip` (fades aren't).
    pub(crate) fn clip_depth(&self, clip: u32) -> u32 {
        let mut n = 0;
        let mut i = clip;
        while i != 0 {
            let Some(c) = self.cpu_clips.get(i as usize) else { break };
            if c.flags & FADES == 0 {
                n += 1;
            }
            i = c.parent;
        }
        n
    }

    /// Whether every clip record from `clip` out that isn't a fade passes every pixel of `quad` (whole device
    /// pixels, as [`RenderCore::quad`] gives it) whole, so the shader tests none for what's drawn there: paint.wgsl
    /// `clips_hold`, which the vertex stage works out for every instance but a canvas.
    pub(crate) fn clips_hold(&self, clip: u32, quad: [f32; 4]) -> bool {
        let mut i = clip;
        while i != 0 {
            let Some(c) = self.cpu_clips.get(i as usize) else { break };
            if c.flags & FADES == 0 && !self.clip_holds(c, quad) {
                return false;
            }
            i = c.parent;
        }
        true
    }

    /// Whether instance `k` is drawn without testing its clips, as each passes all of its quad (paint.wgsl
    /// `clips_hold`): never a canvas's, nor one seen in perspective, which `ruin_vertex` doesn't ask about.
    pub(crate) fn held(&self, k: usize) -> bool {
        self.cpu_hot.get(k).is_some_and(|hot| {
            let flat = hot.transform == 0 || self.xform_record(hot.transform).t[3] != PROJECTIVE;
            hot.kind & KIND != HOST && flat && self.quad(k).is_some_and(|q| self.clips_hold(hot.clip, q))
        })
    }

    /// paint.wgsl `clip_holds`: whether clip `c` passes every pixel of `b` whole.
    pub(crate) fn clip_holds(&self, c: &ClipRecord, b: [f32; 4]) -> bool {
        clip_holds(c, &self.cpu_xforms, &self.cpu_stops, b)
    }
}

/// The edges path instance `hot`'s `n` fragments read from its program's tiles `g`: their entries, averaged
/// over its rectangle by area (in its own coordinates, so through any transform that keeps rectangles).
fn path_edges_in(g: &TileGrid, hot: &Hot, n: u64) -> u64 {
    let [x, y, w, h] = hot.rect;
    let r = [x, y, x + w, y + h];
    // The tiles it overlaps: the grid's lines run left to right and top to bottom.
    let span = |lines: &[f32], lo: f32, hi: f32| {
        let from = lines.partition_point(|&l| l <= lo).saturating_sub(1);
        let to = lines.partition_point(|&l| l < hi).min(lines.len() - 1);
        from..to.max(from)
    };
    let (mut sum, mut all) = (0.0, 0.0);
    for row in span(&g.ys, r[1], r[3]) {
        for col in span(&g.xs, r[0], r[2]) {
            let t = [g.xs[col], g.ys[row], g.xs[col + 1], g.ys[row + 1]];
            if let Some(o) = overlap(t, r) {
                let a = f64::from(o[2] - o[0]) * f64::from(o[3] - o[1]);
                sum += a * f64::from(g.entries[row * g.cols + col]);
                all += a;
            }
        }
    }
    if all > 0.0 {
        (sum / all * n as f64).round() as u64
    } else {
        0
    }
}

/// Transform record `x` of `xforms`, composed with its parent's when it only moves from it (paint.wgsl `xform`).
pub(crate) fn xform_record_in(xforms: &[XformRecord], x: u32) -> XformRecord {
    let f = xforms[x as usize];
    if f.it[3] == 0.0 {
        return f;
    }
    let p = xforms[f.it[2].to_bits() as usize];
    let d = [f.t[0], f.t[1]];
    let t = [
        p.m[0] * d[0] + p.m[2] * d[1] + p.t[0],
        p.m[1] * d[0] + p.m[3] * d[1] + p.t[1],
    ];
    XformRecord {
        m: p.m,
        t: [t[0], t[1], p.t[2], p.t[3]],
        im: p.im,
        it: [p.it[0] - d[0], p.it[1] - d[1], 0.0, 0.0],
    }
}

/// The translation transform record `x` of `xforms` is, `None` when it does more than move (paint.wgsl `t.w`).
pub(crate) fn moved_by(xforms: &[XformRecord], x: u32) -> Option<[f32; 2]> {
    if x == 0 {
        return Some([0.0; 2]);
    }
    let r = xform_record_in(xforms, x);
    (r.t[3] == 0.0).then_some([r.t[0], r.t[1]])
}

/// paint.wgsl `clip_holds`: whether clip `c`, its transform among `xforms` and its program among `stops`, passes
/// every pixel of `b` (whole device pixels) whole.
pub(crate) fn clip_holds(c: &ClipRecord, xforms: &[XformRecord], stops: &[StopRecord], b: [f32; 4]) -> bool {
    let (mut lo, mut hi) = ([b[0], b[1]], [b[2], b[3]]);
    let mut r = [c.rect[0], c.rect[1], c.rect[0] + c.rect[2], c.rect[1] + c.rect[3]];
    let mut radii = c.radii.map(corner::radii);
    if c.is_path() {
        // A polygon holds what's inside the box inside it.
        let Some(inside) = polygon_box(c, stops) else {
            return false;
        };
        (r, radii) = (inside, [[0.0; 2]; 4]);
    }
    if c.xform != 0 {
        let f = xform_record_in(xforms, c.xform);
        if f.t[3] == 0.0 {
            // In the clip's coordinates, as `coverage_x` takes the pixel there.
            lo = [lo[0] - f.t[0], lo[1] - f.t[1]];
            hi = [hi[0] - f.t[0], hi[1] - f.t[1]];
        } else if f.t[3] == 1.0 && f.m[1] == 0.0 && f.m[2] == 0.0 {
            // Scaled along the axes: its rect in device pixels, and each corner's square as big as the largest
            // radius through the larger scale.
            let a = [
                f.m[0] * r[0] + f.t[0],
                f.m[3] * r[1] + f.t[1],
                f.m[0] * r[2] + f.t[0],
                f.m[3] * r[3] + f.t[1],
            ];
            r = [a[0].min(a[2]), a[1].min(a[3]), a[0].max(a[2]), a[1].max(a[3])];
            let most = radii.into_iter().flatten().fold(0.0f32, f32::max);
            radii = [[most * f.m[0].abs().max(f.m[3].abs()); 2]; 4];
        } else {
            return false;
        }
    }
    if lo[0] < r[0] || lo[1] < r[1] || hi[0] > r[2] || hi[1] > r[3] {
        return false;
    }
    // Clear of each corner's square: top left, top right, bottom right, bottom left.
    let [tl, tr, br, bl] = radii;
    (tl[0] <= 0.0 || lo[0] >= r[0] + tl[0] || lo[1] >= r[1] + tl[1])
        && (tr[0] <= 0.0 || hi[0] <= r[2] - tr[0] || lo[1] >= r[1] + tr[1])
        && (br[0] <= 0.0 || hi[0] <= r[2] - br[0] || hi[1] <= r[3] - br[1])
        && (bl[0] <= 0.0 || lo[0] >= r[0] + bl[0] || hi[1] <= r[3] - bl[1])
}

/// The box inside clip path `c`'s lone polygon, in its transform's coordinates, from the end of its program among
/// `stops` ([`INSCRIBED`]; paint.wgsl `polygon_box`).
pub(crate) fn polygon_box(c: &ClipRecord, stops: &[StopRecord]) -> Option<[f32; 4]> {
    if c.radii[3] != EXACT_CLIP || c.flags & INSCRIBED == 0 {
        return None;
    }
    let end = (c.radii[0] + c.radii[2]) as usize;
    let [a, b] = stops.get(end.checked_sub(2)?..end)? else {
        return None;
    };
    Some([a.offset, f32::from_bits(a.color), b.offset, f32::from_bits(b.color)])
}

/// A gradient's clear end this far out or more is taken as none: it's infinite (paint.wgsl `REACH_FAR`).
const REACH_FAR: f32 = 1e30;

/// The part of bounds `b` (x0, y0, x1, y1) a linear or radial fill gradient with a ramp can color, as
/// paint.wgsl's `gradient_reach` cuts its quad to: where its t is between the ramp's clear ends ([`strip::clear`]),
/// a unit's margin round it. One without a ramp, repeating, or tiled across or down, colors all of `b`.
pub(crate) fn gradient_reach(kind: u32, cold: &Cold, stops: &[StopRecord], b: [f32; 4]) -> [f32; 4] {
    let flags = cold.aux1[0];
    if flags & GRADIENT_RAMP == 0 || flags & (REPEATING | TILE_X | TILE_Y | TILE_GAPS) != 0 {
        return b;
    }
    let Some(clear) = stops.get((cold.stops + cold.flags) as usize) else {
        return b;
    };
    let (lo, hi) = (clear.offset, f32::from_bits(clear.color));
    let a0 = cold.aux0;
    let mut r = [b[2], b[3], b[0], b[1]];
    let mut take = |q: [f32; 2]| r = [r[0].min(q[0]), r[1].min(q[1]), r[2].max(q[0]), r[3].max(q[1])];
    if kind == RADIAL {
        if !(hi < REACH_FAR && a0[2] > 0.0 && a0[3] > 0.0) {
            return b;
        }
        let e = [a0[2] * hi.max(0.0), a0[3] * hi.max(0.0)];
        take([a0[0] - e[0], a0[1] - e[1]]);
        take([a0[0] + e[0], a0[1] + e[1]]);
    } else {
        let d = [a0[2] - a0[0], a0[3] - a0[1]];
        let len2 = d[0] * d[0] + d[1] * d[1];
        if !(len2 > 0.0 && (hi < REACH_FAR || lo > -REACH_FAR)) {
            return b;
        }
        let t = |p: [f32; 2]| ((p[0] - a0[0]) * d[0] + (p[1] - a0[1]) * d[1]) / len2;
        let corners = [[b[0], b[1]], [b[2], b[1]], [b[2], b[3]], [b[0], b[3]]];
        for i in 0..4 {
            let (a, c) = (corners[i], corners[(i + 1) % 4]);
            let (ta, tc) = (t(a), t(c));
            if ta >= lo && ta <= hi {
                take(a);
            }
            for l in [lo, hi] {
                if l.abs() < REACH_FAR && (ta - l) * (tc - l) < 0.0 {
                    let f = (l - ta) / (tc - ta);
                    take([a[0] + (c[0] - a[0]) * f, a[1] + (c[1] - a[1]) * f]);
                }
            }
        }
    }
    let r = [
        (r[0] - 1.0).max(b[0]),
        (r[1] - 1.0).max(b[1]),
        (r[2] + 1.0).min(b[2]),
        (r[3] + 1.0).min(b[3]),
    ];
    [r[0], r[1], r[2].max(r[0]), r[3].max(r[1])]
}

/// The fewest device pixels the corners cut off a radial gradient's quad, or the clear middle left out of it, take
/// for it to be drawn around them (paint.wgsl `CUT_AREA`).
const CUT_AREA: f32 = 4096.0;
/// The part of its radius a radial gradient's clear middle reaches for its box to be left out, rather than its
/// corners (paint.wgsl `RADIAL_HOLE`).
const RADIAL_HOLE: f32 = 0.25;

/// Whether a radial fill gradient's clear ends can cut its quad (paint.wgsl `radial_cuts`).
fn radial_cuts(cold: &Cold) -> bool {
    let flags = cold.aux1[0];
    flags & GRADIENT_RAMP != 0
        && flags & (REPEATING | TILE_X | TILE_Y | TILE_GAPS) == 0
        && cold.aux0[2] > 0.0
        && cold.aux0[3] > 0.0
}

/// The local box inside a radial fill gradient's clear middle, when its first stops are transparent out to
/// [`RADIAL_HOLE`] of its radius or more (paint.wgsl `radial_hole`).
fn radial_hole(cold: &Cold, stops: &[StopRecord]) -> Option<[f32; 4]> {
    if !radial_cuts(cold) {
        return None;
    }
    let lo = stops.get((cold.stops + cold.flags) as usize)?.offset;
    if !(RADIAL_HOLE..REACH_FAR).contains(&lo) {
        return None;
    }
    let a0 = cold.aux0;
    let k = [
        a0[2] * lo * std::f32::consts::FRAC_1_SQRT_2,
        a0[3] * lo * std::f32::consts::FRAC_1_SQRT_2,
    ];
    Some([a0[0] - k[0], a0[1] - k[1], a0[0] + k[0], a0[1] + k[1]])
}

/// Point `j` (0 to 7, clockwise from the top side's left end) of box `b` (x0 y0 x1 y1) cut to the octagon around
/// ellipse `e` (center, half-size), where its slanted side by each corner crosses `b`'s sides, clamped to them
/// (paint.wgsl `cut_point`).
fn cut_point(b: [f32; 4], e: [f32; 4], j: usize) -> [f32; 2] {
    let corner = ((j + 1) >> 1) & 3;
    let (right, down) = (corner == 1 || corner == 2, corner >= 2);
    let c = [if right { b[2] } else { b[0] }, if down { b[3] } else { b[1] }];
    let s = [if right { 1.0 } else { -1.0 }, if down { 1.0 } else { -1.0 }];
    let uv = [(c[0] - e[0]) / e[2], (c[1] - e[1]) / e[3]];
    if matches!(j, 0 | 1 | 4 | 5) {
        let u = s[0] * (std::f32::consts::SQRT_2 - s[1] * uv[1]);
        return [(e[0] + e[2] * u).clamp(b[0], b[2]), c[1]];
    }
    let w = s[1] * (std::f32::consts::SQRT_2 - s[0] * uv[0]);
    [c[0], (e[1] + e[3] * w).clamp(b[1], b[3])]
}

/// The device pixels [`cut_point`]'s octagon leaves out of box `b` (paint.wgsl `cut_area`).
fn cut_area(b: [f32; 4], e: [f32; 4]) -> f32 {
    [
        (0, 7, b[0], b[1]),
        (1, 2, b[2], b[1]),
        (4, 3, b[2], b[3]),
        (5, 6, b[0], b[3]),
    ]
    .iter()
    .map(|&(across, down, x, y)| 0.5 * (cut_point(b, e, across)[0] - x).abs() * (cut_point(b, e, down)[1] - y).abs())
    .sum()
}

/// The area convex polygon `points` covers inside rectangle `r` (x0 y0 x1 y1).
fn clipped_area(points: &[[f32; 2]], r: [f32; 4]) -> f64 {
    let mut poly: Vec<[f64; 2]> = points.iter().map(|p| [f64::from(p[0]), f64::from(p[1])]).collect();
    // Each side of r: which coordinate, its value, and whether what's inside is above it.
    for (axis, at, above) in [(0, r[0], true), (0, r[2], false), (1, r[1], true), (1, r[3], false)] {
        let at = f64::from(at);
        let inside = |p: &[f64; 2]| if above { p[axis] >= at } else { p[axis] <= at };
        let mut out = Vec::with_capacity(poly.len() + 1);
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if inside(&a) {
                out.push(a);
            }
            if inside(&a) != inside(&b) {
                let f = (at - a[axis]) / (b[axis] - a[axis]);
                out.push([a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f]);
            }
        }
        poly = out;
        if poly.is_empty() {
            return 0.0;
        }
    }
    let twice: f64 = (0..poly.len())
        .map(|i| {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    twice.abs() / 2.0
}

/// Whether matrix `m` keeps sides level: it scales or flips, or turns by quarter turns, give or take a part in 10^5
/// (the cosine of a quarter turn in f32 isn't 0), which moves no corner of a box under 10^5 pixels a pixel
/// (paint.wgsl `level`).
fn level(m: [f32; 4]) -> bool {
    let along = m[0].abs() + m[3].abs();
    let across = m[1].abs() + m[2].abs();
    across <= 1e-5 * along || along <= 1e-5 * across
}

/// Whether matrix `m` scales the same both ways, turning or flipping or not: its columns as long as each other and
/// square to each other, give or take a part in 10^5 (paint.wgsl `even`).
fn even(m: [f32; 4]) -> bool {
    let (a, b) = (m[0] * m[0] + m[1] * m[1], m[2] * m[2] + m[3] * m[3]);
    (a - b).abs() <= 1e-5 * (a + b) && (m[0] * m[2] + m[1] * m[3]).abs() <= 1e-5 * (a + b)
}

/// The fewest device pixels the level box inside a turned or slanted hollow covers for its ring to be drawn: a
/// smaller one saves too little to pay for the ring (paint.wgsl `INSCRIBED_AREA`).
const INSCRIBED_AREA: f32 = 8192.0;

/// The largest device box, level and centered where local box `h`'s (x0 y0 x1 y1) center lands through `x`, whose
/// corners taken back through `x` stay inside `h` (paint.wgsl `inscribed`).
pub(crate) fn inscribed(x: &XformRecord, h: [f32; 4]) -> [f32; 4] {
    let half = [(h[2] - h[0]) * 0.5, (h[3] - h[1]) * 0.5];
    let (cx, cy) = ((h[0] + h[2]) * 0.5, (h[1] + h[3]) * 0.5);
    let m = x.m;
    let c = [m[0] * cx + m[2] * cy + x.t[0], m[1] * cx + m[3] * cy + x.t[1]];
    let p = [x.im[0].abs(), x.im[1].abs()];
    let q = [x.im[2].abs(), x.im[3].abs()];
    let mut best = [0.0f32, 0.0];
    let a = [half[0] / (2.0 * p[0]), half[0] / (2.0 * q[0])];
    if p[1] * a[0] + q[1] * a[1] <= half[1] {
        best = a;
    }
    let b = [half[1] / (2.0 * p[1]), half[1] / (2.0 * q[1])];
    if p[0] * b[0] + q[0] * b[1] <= half[0] && b[0] * b[1] > best[0] * best[1] {
        best = b;
    }
    let det = p[0] * q[1] - q[0] * p[1];
    if det != 0.0 {
        let cross = [
            (half[0] * q[1] - q[0] * half[1]) / det,
            (p[0] * half[1] - half[0] * p[1]) / det,
        ];
        if cross[0] >= 0.0 && cross[1] >= 0.0 && cross[0] * cross[1] > best[0] * best[1] {
            best = cross;
        }
    }
    [c[0] - best[0], c[1] - best[1], c[0] + best[0], c[1] + best[1]]
}
