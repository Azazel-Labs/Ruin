//! The CPU's 3D rasterizer: a view's pieces ([`super::piece`]) through its camera as triangles, drawn with a
//! depth buffer at a few samples a pixel and averaged down, as a GPU draws them with MSAA.
//!
//! The vertex math is the GPU's (`view3d.wgsl` in the render module) ported to Rust; what differs is speed-minded:
//! spheres and capsules are tessellated as finely as their size on screen needs, and lit at their vertices. It
//! matches the GPU within a tolerance, not exactly.
//!
//! Triangles are projected once, then drawn band by band of rows, so the buffers stay small however big the view:
//! the solids first, writing depth, then flat shapes ([`flats`]) over them in recorded order, the lines solids
//! hide first, faded.

mod flats;

use std::collections::HashMap;

use super::Vec3;
use super::flat::Chunk;
use super::model::{MeshPiece, Placement, Sighted, is_closed, is_matte, sighted, unpack_dir};
use super::piece::{CUBE, CUBE_FACES, Piece, add, capsule_mesh, cross, dot, scale, sub, unit};
use super::render3d::{Frame3d, Render3d, SHINE, lit, shone};

/// Corners of flat shapes worth as much work as a sample: they're placed on threads as bands are drawn.
const CORNER_WORK: usize = 128;
/// Sample rows a band has: few enough that a band's samples stay in a core's cache as triangle after triangle is
/// drawn over them.
const BAND: usize = 16;
/// The most threads a view's bands are drawn on: each holds a band's samples.
const MAX_WORKERS: usize = 8;
/// Samples of triangles' boxes worth a thread of their own: a view with less is drawn on fewer threads, a small
/// one on the calling thread alone, as starting a thread can cost more than drawing it.
pub(super) const WORK_A_THREAD: usize = 1 << 17;

/// A triangle on the image, its corners in sample coordinates (`x, y`, then their nearness, [`Frame3d::nearness`]), and
/// its corners' colors, premultiplied, each by its corner's nearness so they're interpolated with perspective, but in an
/// orthographic view (`even`), which has none.
struct Tri {
    p: [[f32; 3]; 3],
    c: [[f32; 4]; 3],
    /// Its rows of samples, first and past the last.
    rows: [usize; 2],
    over: Over,
    even: bool,
}

/// What a triangle does where it's nearer than what's there.
#[derive(Clone, Copy, PartialEq)]
enum Over {
    /// It's drawn in place of it.
    Replaces,
    /// A faded model's: it's drawn over it.
    Blends,
    /// It leaves its depth alone, for a faded model's triangles after it.
    Hides,
}

/// What's drawn into a view's image.
struct Target {
    frame: Frame3d,
    /// Samples a pixel across and down.
    ss: (usize, usize),
    /// The image's size in samples.
    size: (usize, usize),
    tris: Vec<Tri>,
    /// Where solids end: closed ones' far sides, and all of what isn't closed. A line that a solid hides is inside it
    /// where it's nearer than these, and behind it where it isn't. Kept only where a view has lines solids may hide.
    backs: Vec<Tri>,
    keeps_backs: bool,
    /// Flat shapes' triangles, in the order drawn.
    flats: Vec<flats::FlatTri>,
    /// Capsule meshes made, by points round.
    meshes: HashMap<u32, (Vec<[f32; 4]>, Vec<u32>)>,
}

/// `r`'s pixels: premultiplied sRGB, four bytes a pixel, rows top down. With the `threads` feature its bands are
/// drawn on threads of their own, started for the view: it's drawn the first time its image's pixels are asked
/// for, which may be in a task of the renderer's pool, and a task that waited there for others could be handed
/// the very task waiting on these pixels. A view with little in it is drawn on the calling thread
/// ([`WORK_A_THREAD`]).
pub(super) fn draw(r: &Render3d) -> Vec<u8> {
    #[cfg(feature = "threads")]
    {
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        draw_on(r, &crate::jobs::Scoped(threads.min(MAX_WORKERS)), WORK_A_THREAD)
    }
    #[cfg(not(feature = "threads"))]
    {
        draw_on(r, &crate::jobs::Serial, WORK_A_THREAD)
    }
}

/// [`draw`] with its bands shared out on `jobs`, a thread for each `least` samples of work (see
/// [`threads_for`]): each band is drawn apart from the others into its own rows, so the pixels are the same however
/// many threads there are.
pub(super) fn draw_on(r: &Render3d, jobs: &dyn crate::jobs::Jobs, least: usize) -> Vec<u8> {
    let (w, h) = r.size();
    let mut out = vec![0; w as usize * h as usize * 4];
    let Some(frame) = r.frame().filter(|_| !out.is_empty()) else {
        return out;
    };
    let ss = match r.samples {
        0 | 1 => (1, 1),
        2 => (2, 1),
        _ => (2, 2),
    };
    let mut t = Target {
        frame,
        ss,
        size: (w as usize * ss.0, h as usize * ss.1),
        tris: Vec::new(),
        backs: Vec::new(),
        keeps_backs: hides(r),
        flats: Vec::new(),
        meshes: HashMap::new(),
    };
    for s in &r.pieces.list {
        match &s.piece {
            Piece::Round(i) => t.round(i),
            Piece::Block(i) => t.block(i),
            Piece::Mesh(m) => t.triangles(m),
            Piece::Model(_) | Piece::None => {}
        }
    }
    let models = sighted(&r.pieces, &frame);
    let (faded, whole): (Vec<_>, Vec<_>) = models.iter().partition(|m| m.place.opacity < 1.0);
    whole.into_iter().for_each(|m| t.model(m, &frame));
    // The faded ones over all the others, each as its near side alone, whatever order its shapes come in: its depth
    // first, then its colors where nothing of it is nearer. Kept in step with `Passes3d::draw`.
    for one in faded.chunk_by(|a, b| a.nth == b.nth) {
        let from = t.tris.len();
        one.iter().for_each(|m| t.model(m, &frame));
        let colors = t.tris.split_off(from);
        t.tris.extend(colors.iter().map(|t| t.hiding(&frame)));
        t.tris.extend(colors);
    }
    t.frame = frame;
    t.flats = t.flat_triangles(r, &models, jobs, least);
    t.draw(&mut out, (w as usize, h as usize), jobs, least);
    out
}

/// Whether `r` has lines that solids may hide.
fn hides(r: &Render3d) -> bool {
    (r.pieces.list.iter()).any(|s| s.hides || matches!(&s.piece, Piece::Model(m) if m.model.hides))
}

/// Whether point `at` (in `frame`'s image pixels) is on what `chunk` draws through `frame`, or within `slop` pixels
/// of a line of it; with `boxed`, in the box round its points on their plane (text's). Depth isn't tested.
pub(super) fn hits_chunk(frame: &Frame3d, chunk: &Chunk, at: [f32; 2], slop: f32, boxed: bool) -> bool {
    if boxed {
        flats::hits_box(frame, &chunk.verts, at)
    } else {
        flats::hits(frame, &chunk.verts, &chunk.index, at, slop)
    }
}

fn v3(i: &[f32], at: usize) -> Vec3 {
    [i[at], i[at + 1], i[at + 2]]
}

impl Tri {
    /// This one's depth alone, a hair farther than it is, so that it doesn't hide itself.
    fn hiding(&self, frame: &Frame3d) -> Tri {
        Tri {
            p: self.p.map(|[x, y, z]| [x, y, frame.nudged(z, -1.0)]),
            over: Over::Hides,
            ..*self
        }
    }
}

impl Target {
    /// Adds the solids of model `m`, seen through `frame`.
    fn model(&mut self, m: &Sighted, frame: &Frame3d) {
        self.frame = frame.placed(m.place);
        m.model.blocks.iter().for_each(|i| self.block(i));
        m.model.rounds.iter().for_each(|i| self.round(i));
        self.triangles(&m.model.mesh);
    }

    /// Scene point `p` in sample coordinates and its nearness ([`Frame3d::nearness`]), or `None` behind the near plane.
    fn project(&self, p: Vec3) -> Option<[f32; 3]> {
        let q = self.frame.view(p);
        if q[2] < self.frame.near {
            return None;
        }
        Some(self.shown(q))
    }

    /// Point `q` of the camera's coordinates in sample coordinates, and its nearness.
    fn shown(&self, q: Vec3) -> [f32; 3] {
        let s = self.frame.screen(q);
        let near = self.frame.nearness(q[2]);
        [s[0] * self.ss.0 as f32, s[1] * self.ss.1 as f32, near]
    }

    /// Adds the triangle between projected corners `p`, colored `c` (sRGB, straight alpha).
    fn tri(&mut self, p: [[f32; 3]; 3], c: [[f32; 4]; 3]) {
        if let Some(t) = self.made(p, c) {
            self.tris.push(t);
        }
    }

    /// Adds the triangle between projected corners `p` to what says where solids end.
    fn back(&mut self, p: [[f32; 3]; 3]) {
        if !self.keeps_backs {
            return;
        }
        if let Some(t) = self.made(p, [[0.0; 4]; 3]) {
            self.backs.push(Tri { over: Over::Hides, ..t });
        }
    }

    fn made(&self, p: [[f32; 3]; 3], c: [[f32; 4]; 3]) -> Option<Tri> {
        let y0 = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
        let y1 = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
        let bottom = self.size.1 as f32;
        if !(y1 >= 0.0 && y0 <= bottom) {
            return None;
        }
        let rows = [
            (y0 - 0.5).max(0.0).ceil() as usize,
            ((y1 - 0.5).floor() + 1.0).clamp(0.0, bottom) as usize,
        ];
        if rows[0] >= rows[1] {
            return None;
        }
        let even = self.frame.even();
        let c = std::array::from_fn(|k| {
            let [r, g, b, a] = c[k];
            let w = if even { 1.0 } else { p[k][2] };
            [r * a * w, g * a * w, b * a * w, a * w]
        });
        let over = if self.frame.place.opacity < 1.0 {
            Over::Blends
        } else {
            Over::Replaces
        };
        Some(Tri { p, c, rows, over, even })
    }

    /// An opaque sphere or capsule ([`super::piece::ROUND_FLOATS`]), tessellated as finely as its size needs,
    /// lit at its vertices. Not drawn when any of it is behind the near plane.
    fn round(&mut self, i: &[f32]) {
        let f = self.frame;
        let (a, b) = (f.place.put(v3(i, 0)), f.place.put(v3(i, 4)));
        // One whose radius is in scene units is stretched with its model.
        let world = i[7] == 0.0;
        let grown = if world { f.place.grown() } else { 1.0 };
        let (za, zb) = (f.view(a)[2], f.view(b)[2]);
        let r = f.units(i[3], i[7], (za + zb) / 2.0);
        if !(r > 0.0 && r.is_finite()) || za.min(zb) - r * grown < f.near {
            return;
        }
        let along = if world { sub(v3(i, 4), v3(i, 0)) } else { sub(b, a) };
        let color = [i[8], i[9], i[10], i[11] * f.place.opacity];
        let light = v3(i, 12);
        // Its axes: the second end's way, or for a sphere toward the eye, so its outline is an even polygon.
        let eye = || {
            let d = f.toward_eye(a);
            unit(if world { f.place.unspin(d) } else { d })
        };
        let z = unit(along).or_else(eye).unwrap_or([0.0, 0.0, 1.0]);
        let x = unit(cross(z, [0.0, 1.0, 0.0]))
            .or_else(|| unit(cross(z, [1.0, 0.0, 0.0])))
            .unwrap_or([1.0, 0.0, 0.0]);
        let y = cross(z, x);
        // Fine enough that a side's middle is within a quarter sample of the round.
        let px = r * grown * f.px_per_unit(za.min(zb)) * self.ss.0.max(self.ss.1) as f32;
        let around = ((std::f32::consts::PI * (2.0 * px).sqrt()).ceil() as u32).clamp(8, 128);
        let around = around.next_multiple_of(4);
        let (verts, index) = self
            .meshes
            .entry(around)
            .or_insert_with(|| capsule_mesh(around, around / 4))
            .clone();
        let corners: Vec<Option<([f32; 3], [f32; 4])>> = verts
            .iter()
            .map(|v| {
                let n = add(add(scale(x, v[0]), scale(y, v[1])), scale(z, v[2]));
                let out = scale(n, r);
                let (n, out) = if world {
                    (f.place.spin(n), f.place.way(out))
                } else {
                    (n, out)
                };
                let p = add(if v[3] == 0.0 { a } else { b }, out);
                let eye = unit(f.toward_eye(p)).unwrap_or(f.forward);
                Some((self.project(p)?, lit(color, n, light, eye)))
            })
            .collect();
        self.mesh(&corners, &index);
    }

    /// The triangles `index` names of `corners`, those facing the eye.
    fn mesh(&mut self, corners: &[Option<([f32; 3], [f32; 4])>], index: &[u32]) {
        for t in index.as_chunks::<3>().0 {
            let (Some(a), Some(b), Some(c)) = (corners[t[0] as usize], corners[t[1] as usize], corners[t[2] as usize])
            else {
                continue;
            };
            // Counterclockwise from outside is clockwise on the image, its y down: the others face away.
            let area = (b.0[0] - a.0[0]) * (c.0[1] - a.0[1]) - (b.0[1] - a.0[1]) * (c.0[0] - a.0[0]);
            if area > 0.0 {
                self.back([a.0, b.0, c.0]);
                continue;
            }
            self.tri([a.0, b.0, c.0], [a.1, b.1, c.1]);
        }
    }

    /// An opaque block ([`super::piece::BLOCK_FLOATS`]), each face lit flat. Not drawn when any of it is behind
    /// the near plane.
    fn block(&mut self, i: &[f32]) {
        let f = self.frame;
        let c = v3(i, 0);
        let taper = i[3];
        let axes = [v3(i, 4), v3(i, 8), v3(i, 12)];
        let color = [i[16], i[17], i[18], i[19] * f.place.opacity];
        let light = v3(i, 20);
        let corners = CUBE.map(|[x, y, z]| {
            let x = if y > 0.0 { x * (1.0 - taper) } else { x };
            add(add(add(c, scale(axes[0], x)), scale(axes[1], y)), scale(axes[2], z))
        });
        let put = corners.map(|p| f.place.put(p));
        let Some(projected) = put.iter().map(|&p| self.project(p)).collect::<Option<Vec<_>>>() else {
            return;
        };
        // Normals through the axes' inverse: each over its length squared.
        let inv = axes.map(|a| scale(a, 1.0 / dot(a, a)));
        for (k, (face, n)) in CUBE_FACES.into_iter().enumerate() {
            if k == 1 && taper >= 1.0 {
                continue;
            }
            let ny = if n[0] != 0.0 { taper / 2.0 } else { n[1] };
            let Some(mut n) = unit(add(add(scale(inv[0], n[0]), scale(inv[1], ny)), scale(inv[2], n[2]))) else {
                continue;
            };
            // Axes that turn the block inside out turn its normals in.
            if dot(n, sub(corners[face[0]], c)) < 0.0 {
                n = scale(n, -1.0);
            }
            if dot(f.place.facing(n), f.toward_eye(put[face[0]])) <= 0.0 {
                let q = face.map(|i| projected[i]);
                self.back([q[0], q[1], q[2]]);
                self.back([q[0], q[2], q[3]]);
                continue;
            }
            let n = f.place.spin(n);
            let lit = |p: Vec3| lit(color, n, light, unit(f.toward_eye(p)).unwrap_or(f.forward));
            let q = face.map(|i| (projected[i], lit(put[i])));
            self.tri([q[0].0, q[1].0, q[2].0], [q[0].1, q[1].1, q[2].1]);
            self.tri([q[0].0, q[2].0, q[3].0], [q[0].1, q[2].1, q[3].1]);
        }
    }

    /// The triangles of `m`, both sides of them, cut where they're behind the near plane; lit at their corners where
    /// they have normals.
    fn triangles(&mut self, m: &MeshPiece) {
        let f = self.frame;
        type Corner = (Vec3, [f32; 4]);
        let corners: Vec<Corner> = (m.verts.iter())
            .map(|v| {
                let p = f.place.put([0, 1, 2].map(|k| f32::from_bits(v[k])));
                let mut c = super::piece::unpack(v[3]);
                c[3] *= f.place.opacity;
                if let (Some(n), Some(l)) = (unit(unpack_dir(v[4])), unit(unpack_dir(v[5]))) {
                    let shine = if is_matte(v[5]) { 0.0 } else { SHINE };
                    let eye = unit(f.toward_eye(p)).unwrap_or(f.forward);
                    c = shone(c, f.place.spin(n), l, eye, shine);
                }
                (f.view(p), c)
            })
            .collect();
        let shown: Vec<[f32; 3]> = corners.iter().map(|q| self.shown(q.0)).collect();
        for t in m.index.as_chunks::<3>().0 {
            let t = t.map(|i| i as usize);
            let closed = is_closed(m.verts[t[0]][4]);
            if t.iter().all(|&i| corners[i].0[2] >= f.near) {
                let p = t.map(|i| shown[i]);
                self.tri(p, t.map(|i| corners[i].1));
                self.end(p, closed);
                continue;
            }
            // What of it is ahead of the near plane: nothing, a triangle or two.
            let mut cut: Vec<Corner> = Vec::with_capacity(4);
            for k in 0..3 {
                let (a, b) = (corners[t[k]], corners[t[(k + 1) % 3]]);
                if a.0[2] >= f.near {
                    cut.push(a);
                }
                if (a.0[2] >= f.near) != (b.0[2] >= f.near) {
                    let k = (f.near - a.0[2]) / (b.0[2] - a.0[2]);
                    let l = |x: f32, y: f32| x + (y - x) * k;
                    let mut q = [0, 1, 2].map(|i| l(a.0[i], b.0[i]));
                    q[2] = f.near;
                    cut.push((q, std::array::from_fn(|i| l(a.1[i], b.1[i]))));
                }
            }
            let at: Vec<[f32; 3]> = cut.iter().map(|q| self.shown(q.0)).collect();
            for k in 1..cut.len().saturating_sub(1) {
                let p = [at[0], at[k], at[k + 1]];
                self.tri(p, [cut[0].1, cut[k].1, cut[k + 1].1]);
                self.end(p, closed);
            }
        }
    }

    /// Adds a mesh's triangle to where solids end, but the near side of a closed one.
    fn end(&mut self, p: [[f32; 3]; 3], closed: bool) {
        let area = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
        if !closed || area > 0.0 {
            self.back(p);
        }
    }

    /// The view's flat shapes' triangles in the order drawn: the lines solids hide (their hidden pass) first, then
    /// all of them, each model's (`models`, those in sight) where the view records it. The shapes are shared out on `jobs` as bands are, by their corners ([`CORNER_WORK`]), each one's
    /// triangles made apart and joined in order, so they're the same however many threads there are.
    fn flat_triangles(
        &self,
        r: &Render3d,
        models: &[Sighted],
        jobs: &dyn crate::jobs::Jobs,
        least: usize,
    ) -> Vec<flats::FlatTri> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Mutex, PoisonError};
        let mut chunks: Vec<(&Chunk, bool, Placement)> = Vec::new();
        for hidden in [true, false] {
            let (mut left, mut nth) = (models, 0);
            for s in &r.pieces.list {
                if let Some(c) = s.chunk.as_ref().filter(|_| s.hides || !hidden) {
                    chunks.push((c, hidden, Placement::HERE));
                }
                if matches!(s.piece, Piece::Model(_)) {
                    let (own, rest) = left.split_at(left.partition_point(|m| m.nth <= nth));
                    let own = own.iter().filter(|m| m.model.hides || !hidden);
                    chunks.extend(own.map(|m| (&m.model.flat, hidden, m.place)));
                    (left, nth) = (rest, nth + 1);
                }
            }
        }
        let corners: usize = chunks.iter().map(|(c, ..)| c.verts.len()).sum();
        let threads = threads_for(jobs.threads(), corners.saturating_mul(CORNER_WORK), chunks.len(), least);
        let make = |(c, hidden, place): &(&Chunk, bool, Placement), out: &mut Vec<flats::FlatTri>| {
            flats::triangles(
                &self.frame.placed(*place),
                &c.verts,
                &c.index,
                *hidden,
                self.ss,
                self.size,
                out,
            );
        };
        let mut out = Vec::new();
        if threads <= 1 {
            for chunk in &chunks {
                make(chunk, &mut out);
            }
            return out;
        }
        let made: Vec<Mutex<Vec<flats::FlatTri>>> = chunks.iter().map(|_| Mutex::default()).collect();
        let next = AtomicUsize::new(0);
        jobs.run(threads, &|_| {
            loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(chunk) = chunks.get(k) else {
                    break;
                };
                let mut tris = Vec::new();
                make(chunk, &mut tris);
                *made[k].lock().unwrap_or_else(PoisonError::into_inner) = tris;
            }
        });
        out.reserve(made.iter().map(|m| m.lock().map_or(0, |m| m.len())).sum());
        for m in made {
            out.append(&mut m.into_inner().unwrap_or_else(PoisonError::into_inner));
        }
        out
    }

    /// Draws the triangles band by band into `out`, `size` pixels, on as many of `jobs`' threads as there's work
    /// for, `least` samples a thread.
    fn draw(&self, out: &mut [u8], size: (usize, usize), jobs: &dyn crate::jobs::Jobs, least: usize) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::{Mutex, PoisonError};
        let (sw, sh) = self.size;
        // Each band's triangles (solids' by their place in `tris`, then flat ones' after them), and the columns of
        // samples they reach.
        let mut bands: Vec<(Vec<u32>, [usize; 2])> = vec![(Vec::new(), [sw, 0]); sh.div_ceil(BAND)];
        let solids = self.tris.iter().chain(&self.backs).map(|t| (t.p, t.rows));
        let flats = self.flats.iter().map(|t| (t.p, t.rows));
        // The samples in the triangles' boxes: a rough measure of the work.
        let mut work = 0usize;
        for (k, (p, rows)) in solids.chain(flats).enumerate() {
            let xs = p.map(|p| p[0]);
            let x0 = (xs.iter().copied().fold(f32::INFINITY, f32::min) - 0.5).max(0.0) as usize;
            let x1 = ((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) + 1.5).max(0.0) as usize).min(sw);
            work = work.saturating_add(x1.saturating_sub(x0) * (rows[1] - rows[0]));
            for (band, span) in &mut bands[rows[0] / BAND..rows[1].div_ceil(BAND)] {
                band.push(k as u32);
                *span = [span[0].min(x0), span[1].max(x1)];
            }
        }
        let ends = self.tris.len();
        let n = ends + self.backs.len();
        let (ssx, ssy) = self.ss;
        let pw = size.0;
        // Each band is drawn apart from the others, into its own rows of `out`, so the pixels are the same however
        // they're shared out. Bands with nothing in them stay clear.
        // A band to draw: where it is, its triangles and their span, and its rows of `out`.
        type Item<'a> = Mutex<(usize, &'a (Vec<u32>, [usize; 2]), &'a mut [u8])>;
        let items: Vec<Item<'_>> = bands
            .iter()
            .zip(out.chunks_mut(BAND / ssy * pw * 4))
            .enumerate()
            .filter(|(_, ((tris, span), _))| !tris.is_empty() && span[0] < span[1])
            .map(|(b, (band, out))| Mutex::new((b, band, out)))
            .collect();
        let threads = threads_for(jobs.threads(), work, items.len(), least);
        // Each thread takes the next band left once it's done with one, so one with much in it holds up none.
        let next = AtomicUsize::new(0);
        let task = |_: usize| {
            // A band's samples, their depth (where there are solids) and color: clear, and cleared again as each
            // band's are averaged down, so only what a band drew is ever cleared.
            let mut depth = vec![0f32; if n > 0 { sw * BAND } else { 0 }];
            let mut color = vec![[0f32; 4]; sw * BAND];
            let mut back = vec![0f32; if self.backs.is_empty() { 0 } else { sw * BAND }];
            while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                let mut item = item.lock().unwrap_or_else(PoisonError::into_inner);
                let (b, (tris, span), out) = &mut *item;
                // Whole pixels round the span.
                let cols = [span[0] / ssx, span[1].div_ceil(ssx).min(pw)];
                let span = [cols[0] * ssx, cols[1] * ssx];
                let rows = [*b * BAND, ((*b + 1) * BAND).min(sh)];
                // Solids come first. Where a band has none, flat shapes test no depth and the hidden pass is empty.
                let solids = tris.partition_point(|&k| (k as usize) < n);
                let mut depth = (solids > 0).then_some(&mut depth[..]);
                if let Some(depth) = &mut depth {
                    for y in 0..rows[1] - rows[0] {
                        depth[y * sw + span[0]..y * sw + span[1]].fill(0.0);
                    }
                }
                match depth {
                    Some(depth) => {
                        let near = tris.partition_point(|&k| (k as usize) < ends);
                        for &k in &tris[..near] {
                            raster(&self.tris[k as usize], rows, self.ss, sw, depth, &mut color);
                        }
                        if !back.is_empty() {
                            for y in 0..rows[1] - rows[0] {
                                back[y * sw + span[0]..y * sw + span[1]].fill(0.0);
                            }
                        }
                        for &k in &tris[near..solids] {
                            raster(&self.backs[k as usize - ends], rows, self.ss, sw, &mut back, &mut color);
                        }
                        for &k in &tris[solids..] {
                            flats::raster(
                                &self.flats[k as usize - n],
                                rows,
                                self.ss,
                                sw,
                                Some((&*depth, &back)),
                                &mut color,
                            );
                        }
                    }
                    None => {
                        for &k in tris.iter() {
                            flats::raster(&self.flats[k as usize - n], rows, self.ss, sw, None, &mut color);
                        }
                    }
                }
                self.resolve(&mut color, rows, cols, out, pw);
                debug_assert!(color.iter().all(|c| *c == [0.0; 4]), "a band drew outside its span");
            }
        };
        if threads > 1 {
            jobs.run(threads, &task);
        } else {
            task(0);
        }
    }

    /// Averages band `rows` of samples into `out`'s pixels (the band's rows of the image, `width` pixels wide),
    /// those in columns `cols`, and clears the samples for the next band. Pixels nothing covers stay as they are:
    /// clear.
    fn resolve(&self, color: &mut [[f32; 4]], rows: [usize; 2], cols: [usize; 2], out: &mut [u8], width: usize) {
        let (sx, sy) = self.ss;
        let sw = self.size.0;
        let k = 255.0 / (sx * sy) as f32;
        for py in 0..(rows[1] - rows[0]) / sy {
            for px in cols[0]..cols[1] {
                let mut sum = [0f32; 4];
                for y in 0..sy {
                    let row = (py * sy + y) * sw;
                    for x in 0..sx {
                        let c = std::mem::take(&mut color[row + px * sx + x]);
                        sum = [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2], sum[3] + c[3]];
                    }
                }
                if sum == [0.0; 4] {
                    continue;
                }
                let o = (py * width + px) * 4;
                for (d, v) in out[o..o + 4].iter_mut().zip(sum) {
                    *d = (v * k + 0.5).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// How many of `threads` threads to draw `bands` bands holding `work` samples of triangles' boxes on: one for each
/// `least` samples, at most [`MAX_WORKERS`], and at least one.
pub(super) fn threads_for(threads: usize, work: usize, bands: usize, least: usize) -> usize {
    threads
        .min(MAX_WORKERS)
        .min(work.div_ceil(least.max(1)))
        .min(bands)
        .max(1)
}

/// A triangle's edge: one of its two corners, the step from its first to its next, and the least value of its edge function a sample on it
/// may have to be inside (the top-left rule).
pub(super) type Edge = ([f32; 3], f32, f32, f32);

/// The edge from `p` to `q` of a triangle wound so that its inside is where (q - p) x (s - p) is positive for a sample
/// s. It keeps samples on it when it's a top edge (flat, going right, as y goes down) or a left one (going up), as a
/// GPU's do: a view that looks straight at a grid has whole lines of them.
///
/// It's measured from the same corner whichever way it runs. So for the two triangles that share it, a sample's values are
/// exact opposites, and rounding can't leave the sample outside both: a hole.
pub(super) fn edge(p: [f32; 3], q: [f32; 3]) -> Edge {
    let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
    let keep = (dy == 0.0 && dx > 0.0) || dy < 0.0;
    let from = if (q[0], q[1]) < (p[0], p[1]) { q } else { p };
    // The least number there is: past 0, so what isn't in one triangle is in the other.
    (from, dx, dy, if keep { 0.0 } else { f32::from_bits(1) })
}

/// The columns in `x0..x1` whose samples on the row through `sy` may be inside the triangle with `edges`: where
/// every edge function is at least its bias there, a column wider each side so rounding never loses one. Thin
/// triangles (a line's, a fan's) cover a sliver of their box; this keeps a row to what it covers.
pub(super) fn row_span(edges: &[Edge; 3], sy: f32, x0: usize, x1: usize) -> std::ops::Range<usize> {
    let (mut lo, mut hi) = (x0 as f32, x1 as f32);
    for (p, dx, dy, bias) in edges {
        // dx (sy - p.y) - dy (sx - p.x) >= bias, for the sample's sx = x + 0.5.
        let c = dx * (sy - p[1]) + dy * p[0] - bias;
        if *dy > 0.0 {
            hi = hi.min(c / dy - 0.5 + 1.0);
        } else if *dy < 0.0 {
            lo = lo.max(c / dy - 0.5 - 1.0);
        } else if c < 0.0 {
            return x0..x0;
        }
    }
    // Not a number keeps the whole box.
    let lo = if lo.is_nan() {
        x0
    } else {
        lo.max(x0 as f32).ceil() as usize
    };
    let hi = if hi.is_nan() {
        x1
    } else {
        (hi.floor() as usize + 1).min(x1)
    };
    lo..hi.max(lo)
}

/// The pixels a triangle may cover on the band's pixel row `py`, `ss` samples a pixel: those holding a sample
/// [`row_span`] keeps on any of the pixel's sample rows, of sample columns `x0..x1`.
pub(super) fn pixel_span(edges: &[Edge; 3], py: usize, ss: (usize, usize), x0: usize, x1: usize) -> [usize; 2] {
    let (mut lo, mut hi) = (usize::MAX, 0);
    for j in 0..ss.1 {
        let r = row_span(edges, (py * ss.1 + j) as f32 + 0.5, x0, x1);
        if !r.is_empty() {
            lo = lo.min(r.start);
            hi = hi.max(r.end);
        }
    }
    if lo >= hi {
        [0, 0]
    } else {
        [lo / ss.0, hi.div_ceil(ss.0)]
    }
}

/// Draws solid triangle `t` over sample rows `rows` (whole pixels) of buffers `sw` samples wide, `ss` a pixel,
/// where it's nearer than what's there: samples at their centers, edges shared by two triangles drawn by one
/// (the top-left rule). Its color is worked out once a pixel, at the first sample it takes, as a GPU's
/// multisampling does.
fn raster(t: &Tri, rows: [usize; 2], ss: (usize, usize), sw: usize, depth: &mut [f32], color: &mut [[f32; 4]]) {
    let [a, b, c] = t.p;
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area == 0.0 || !area.is_finite() {
        return;
    }
    // Wound so each edge's inside is where its function is positive.
    let (b, c, cb, cc) = if area > 0.0 {
        (b, c, t.c[1], t.c[2])
    } else {
        (c, b, t.c[2], t.c[1])
    };
    let ca = t.c[0];
    let area = area.abs();
    // Weights: for corner a the edge b to c, and so on.
    let edges = [edge(b, c), edge(c, a), edge(a, b)];
    let xs = [a[0], b[0], c[0]];
    let x0 = (xs.iter().copied().fold(f32::INFINITY, f32::min) - 0.5).max(0.0).ceil() as usize;
    let x1 =
        ((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) - 0.5).floor() + 1.0).clamp(0.0, sw as f32) as usize;
    let (y0, y1) = (t.rows[0].max(rows[0]), t.rows[1].min(rows[1]));
    if y0 >= y1 {
        return;
    }
    let iz = [a[2], b[2], c[2]];
    let per_area = 1.0 / area;
    for py in y0 / ss.1..y1.div_ceil(ss.1) {
        let [p0, p1] = pixel_span(&edges, py, ss, x0, x1);
        for px in p0..p1 {
            let mut shade: Option<[f32; 4]> = None;
            for j in 0..ss.1 {
                let y = py * ss.1 + j;
                let sy = y as f32 + 0.5;
                let row = (y - rows[0]) * sw;
                for i in 0..ss.0 {
                    let x = px * ss.0 + i;
                    let sx = x as f32 + 0.5;
                    let mut w = [0f32; 3];
                    let mut inside = true;
                    for (k, (p, dx, dy, bias)) in edges.iter().enumerate() {
                        let e = dx * (sy - p[1]) - dy * (sx - p[0]);
                        if e < *bias {
                            inside = false;
                            break;
                        }
                        w[k] = e * per_area;
                    }
                    if !inside {
                        continue;
                    }
                    let z = w[0] * iz[0] + w[1] * iz[1] + w[2] * iz[2];
                    let at = row + x;
                    if z <= depth[at] {
                        continue;
                    }
                    depth[at] = z;
                    if t.over == Over::Hides {
                        continue;
                    }
                    let src = *shade.get_or_insert_with(|| {
                        let k = if t.even { 1.0 } else { 1.0 / z };
                        std::array::from_fn(|i| (w[0] * ca[i] + w[1] * cb[i] + w[2] * cc[i]) * k)
                    });
                    color[at] = if t.over == Over::Blends {
                        std::array::from_fn(|i| src[i] + color[at][i] * (1.0 - src[3]))
                    } else {
                        src
                    };
                }
            }
        }
    }
}
