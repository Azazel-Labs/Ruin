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
use super::piece::{CUBE, CUBE_FACES, Piece, add, capsule_mesh, cross, dot, scale, sub, unit};
use super::render3d::{Frame3d, Render3d, lit};

/// Sample rows a band has.
const BAND: usize = 64;

/// A triangle on the image, its corners in sample coordinates (`x, y`, then 1 / depth), and its corners' colors,
/// premultiplied, each by its corner's 1 / depth so they're interpolated with perspective.
struct Tri {
    p: [[f32; 3]; 3],
    c: [[f32; 4]; 3],
    /// Its rows of samples, first and past the last.
    rows: [usize; 2],
}

/// What's drawn into a view's image.
struct Target {
    frame: Frame3d,
    /// Samples a pixel across and down.
    ss: (usize, usize),
    /// The image's size in samples.
    size: (usize, usize),
    tris: Vec<Tri>,
    /// Flat shapes' triangles, in the order drawn.
    flats: Vec<flats::FlatTri>,
    /// Capsule meshes made, by points round.
    meshes: HashMap<u32, (Vec<[f32; 4]>, Vec<u32>)>,
}

/// `r`'s pixels: premultiplied sRGB, four bytes a pixel, rows top down.
pub(super) fn draw(r: &Render3d) -> Vec<u8> {
    let (w, h) = r.size();
    let mut out = vec![0; w as usize * h as usize * 4];
    let Some(frame) = r.frame() else {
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
        flats: Vec::new(),
        meshes: HashMap::new(),
    };
    for s in &r.pieces.list {
        match &s.piece {
            Piece::Round(i) => t.round(i),
            Piece::Block(i) => t.block(i),
            Piece::None => {}
        }
    }
    for hidden in [true, false] {
        for s in &r.pieces.list {
            if let (Some(c), true) = (&s.chunk, s.hides || !hidden) {
                flats::triangles(&t.frame, &c.verts, &c.index, hidden, t.ss, t.size, &mut t.flats);
            }
        }
    }
    t.draw(&mut out, (w as usize, h as usize));
    out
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

impl Target {
    /// Scene point `p` in sample coordinates and 1 / its depth, or `None` behind the near plane.
    fn project(&self, p: Vec3) -> Option<[f32; 3]> {
        let q = self.frame.view(p);
        if q[2] < self.frame.near {
            return None;
        }
        let s = self.frame.screen(q);
        Some([s[0] * self.ss.0 as f32, s[1] * self.ss.1 as f32, 1.0 / q[2]])
    }

    /// Adds the triangle between projected corners `p`, colored `c` (sRGB, straight alpha).
    fn tri(&mut self, p: [[f32; 3]; 3], c: [[f32; 4]; 3]) {
        let y0 = p.iter().map(|q| q[1]).fold(f32::INFINITY, f32::min);
        let y1 = p.iter().map(|q| q[1]).fold(f32::NEG_INFINITY, f32::max);
        let bottom = self.size.1 as f32;
        if !(y1 >= 0.0 && y0 <= bottom) {
            return;
        }
        let rows = [
            (y0 - 0.5).max(0.0).ceil() as usize,
            ((y1 - 0.5).floor() + 1.0).clamp(0.0, bottom) as usize,
        ];
        if rows[0] >= rows[1] {
            return;
        }
        let c = std::array::from_fn(|k| {
            let [r, g, b, a] = c[k];
            let w = p[k][2];
            [r * a * w, g * a * w, b * a * w, a * w]
        });
        self.tris.push(Tri { p, c, rows });
    }

    /// An opaque sphere or capsule ([`super::piece::ROUND_FLOATS`]), tessellated as finely as its size needs,
    /// lit at its vertices. Not drawn when any of it is behind the near plane.
    fn round(&mut self, i: &[f32]) {
        let f = self.frame;
        let (a, b) = (v3(i, 0), v3(i, 4));
        let (za, zb) = (f.view(a)[2], f.view(b)[2]);
        let r = f.units(i[3], i[7], (za + zb) / 2.0);
        if !(r > 0.0 && r.is_finite()) || za.min(zb) - r < f.near {
            return;
        }
        let color = [i[8], i[9], i[10], i[11]];
        let light = v3(i, 12);
        // Its axes: the second end's way, or for a sphere toward the eye, so its outline is an even polygon.
        let z = unit(sub(b, a))
            .or_else(|| unit(sub(f.eye, a)))
            .unwrap_or([0.0, 0.0, 1.0]);
        let x = unit(cross(z, [0.0, 1.0, 0.0]))
            .or_else(|| unit(cross(z, [1.0, 0.0, 0.0])))
            .unwrap_or([1.0, 0.0, 0.0]);
        let y = cross(z, x);
        // Fine enough that a side's middle is within a quarter sample of the round.
        let px = r * f.px_per_unit(za.min(zb)) * self.ss.0.max(self.ss.1) as f32;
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
                let p = add(if v[3] == 0.0 { a } else { b }, scale(n, r));
                let eye = unit(sub(f.eye, p)).unwrap_or(f.forward);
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
        let color = [i[16], i[17], i[18], i[19]];
        let light = v3(i, 20);
        let corners = CUBE.map(|[x, y, z]| {
            let x = if y > 0.0 { x * (1.0 - taper) } else { x };
            add(add(add(c, scale(axes[0], x)), scale(axes[1], y)), scale(axes[2], z))
        });
        let Some(projected) = corners.iter().map(|&p| self.project(p)).collect::<Option<Vec<_>>>() else {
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
            if dot(n, sub(corners[face[0]], f.eye)) >= 0.0 {
                continue;
            }
            let lit = |p: Vec3| lit(color, n, light, unit(sub(f.eye, p)).unwrap_or(f.forward));
            let q = face.map(|i| (projected[i], lit(corners[i])));
            self.tri([q[0].0, q[1].0, q[2].0], [q[0].1, q[1].1, q[2].1]);
            self.tri([q[0].0, q[2].0, q[3].0], [q[0].1, q[2].1, q[3].1]);
        }
    }

    /// Draws the triangles band by band into `out`, `size` pixels.
    fn draw(&self, out: &mut [u8], size: (usize, usize)) {
        let (sw, sh) = self.size;
        // Each band's triangles (solids' by their place in `tris`, then flat ones' after them), and the columns of
        // samples they reach.
        let mut bands: Vec<(Vec<u32>, [usize; 2])> = vec![(Vec::new(), [sw, 0]); sh.div_ceil(BAND)];
        let solids = self.tris.iter().map(|t| (t.p, t.rows));
        let flats = self.flats.iter().map(|t| (t.p, t.rows));
        for (k, (p, rows)) in solids.chain(flats).enumerate() {
            let xs = p.map(|p| p[0]);
            let x0 = (xs.iter().copied().fold(f32::INFINITY, f32::min) - 0.5).max(0.0) as usize;
            let x1 = ((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) + 1.5).max(0.0) as usize).min(sw);
            for (band, span) in &mut bands[rows[0] / BAND..rows[1].div_ceil(BAND)] {
                band.push(k as u32);
                *span = [span[0].min(x0), span[1].max(x1)];
            }
        }
        let n = self.tris.len();
        let mut depth = vec![0f32; sw * BAND];
        let mut color = vec![[0f32; 4]; sw * BAND];
        for (b, (tris, span)) in bands.iter().enumerate() {
            if tris.is_empty() || span[0] >= span[1] {
                continue;
            }
            // Whole pixels round the span.
            let span = [span[0] / self.ss.0 * self.ss.0, span[1].div_ceil(self.ss.0) * self.ss.0];
            let span = [span[0], span[1].min(sw)];
            let rows = [b * BAND, ((b + 1) * BAND).min(sh)];
            for y in 0..rows[1] - rows[0] {
                depth[y * sw + span[0]..y * sw + span[1]].fill(0.0);
                color[y * sw + span[0]..y * sw + span[1]].fill([0.0; 4]);
            }
            for &k in tris {
                match self.tris.get(k as usize) {
                    Some(t) => raster(t, rows, sw, &mut depth, &mut color),
                    None => flats::raster(&self.flats[k as usize - n], rows, sw, &depth, &mut color),
                }
            }
            self.resolve(&color, rows, [span[0] / self.ss.0, span[1] / self.ss.0], out, size);
        }
    }

    /// Averages band `rows` of samples into `out`'s pixels, those in columns `cols`.
    fn resolve(&self, color: &[[f32; 4]], rows: [usize; 2], cols: [usize; 2], out: &mut [u8], size: (usize, usize)) {
        let (sx, sy) = self.ss;
        let sw = self.size.0;
        let k = 255.0 / (sx * sy) as f32;
        for py in rows[0] / sy..rows[1].div_ceil(sy) {
            for px in cols[0]..cols[1].min(size.0) {
                let mut sum = [0f32; 4];
                for y in 0..sy {
                    let row = (py * sy + y - rows[0]) * sw;
                    for x in 0..sx {
                        let c = color[row + px * sx + x];
                        sum = [sum[0] + c[0], sum[1] + c[1], sum[2] + c[2], sum[3] + c[3]];
                    }
                }
                let o = (py * size.0 + px) * 4;
                for (d, v) in out[o..o + 4].iter_mut().zip(sum) {
                    *d = (v * k + 0.5).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
}

/// Draws opaque triangle `t` over sample rows `rows` of buffers `sw` samples wide, where it's nearer than what's
/// there: samples at their centers, edges shared by two triangles drawn by one (the top-left rule).
fn raster(t: &Tri, rows: [usize; 2], sw: usize, depth: &mut [f32], color: &mut [[f32; 4]]) {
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
    // Edge from p to q, for point s: (q - p) x (s - p), positive inside.
    let edge = |p: [f32; 3], q: [f32; 3]| {
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        // Top-left: a top edge (flat, going right) or a left edge (going down) keeps samples on it.
        let keep = (dy == 0.0 && dx > 0.0) || dy > 0.0;
        (p, dx, dy, if keep { 0.0 } else { f32::EPSILON })
    };
    // Weights: for corner a the edge b to c, and so on.
    let edges = [edge(b, c), edge(c, a), edge(a, b)];
    let xs = [a[0], b[0], c[0]];
    let x0 = (xs.iter().copied().fold(f32::INFINITY, f32::min) - 0.5).max(0.0).ceil() as usize;
    let x1 =
        ((xs.iter().copied().fold(f32::NEG_INFINITY, f32::max) - 0.5).floor() + 1.0).clamp(0.0, sw as f32) as usize;
    let y0 = t.rows[0].max(rows[0]);
    let y1 = t.rows[1].min(rows[1]);
    let iz = [a[2], b[2], c[2]];
    for y in y0..y1 {
        let sy = y as f32 + 0.5;
        let row = (y - rows[0]) * sw;
        for x in x0..x1 {
            let sx = x as f32 + 0.5;
            let mut w = [0f32; 3];
            let mut inside = true;
            for (k, (p, dx, dy, bias)) in edges.iter().enumerate() {
                let e = dx * (sy - p[1]) - dy * (sx - p[0]);
                if e < *bias {
                    inside = false;
                    break;
                }
                w[k] = e / area;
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
            let k = 1.0 / z;
            color[at] = std::array::from_fn(|i| (w[0] * ca[i] + w[1] * cb[i] + w[2] * cc[i]) * k);
        }
    }
}
