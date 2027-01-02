//! Ground that can be dug: solids kept as values on a grid of voxels, and drawn by marching cubes.
//!
//! [`Voxels`] holds, at each corner of its cells, how deep inside the solid that corner is and what color it is there.
//! The surface is where the depth passes 0. In each cell it's a few triangles between the points where the cell's edges
//! cross it, and which edges those are depends only on which of the cell's eight corners are solid: 256 cases
//! (`CASES`). They're worked out here from one rule a cell's face at a time (corners that are solid only diagonally
//! are kept apart), not read from a table: two cells that share a face always draw the same lines across it, so the
//! surface has no holes, caves and overhangs included.
//!
//! The grid is drawn in chunks, each a model of its own ([`Model3d`]), so an edit makes only the chunks it touched
//! again, and only those are sent to the GPU.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

use super::piece::{add, cross, dot, pack, scale, sub, unit, unpack};
use super::{Color, LIGHT, Mesh, Model3d, Vec3};

/// Cells on a side of a chunk.
const CHUNK: usize = 32;

/// Where a cell's edges are: the corner each starts at and the axis it runs along. A corner's bits are its x, y and z.
const EDGES: [(usize, usize); 12] = [
    (0, 0),
    (2, 0),
    (4, 0),
    (6, 0),
    (0, 1),
    (1, 1),
    (4, 1),
    (5, 1),
    (0, 2),
    (1, 2),
    (2, 2),
    (3, 2),
];

/// The edge between two corners beside each other.
fn edge(a: usize, b: usize) -> u8 {
    let axis = (a ^ b).trailing_zeros() as usize;
    EDGES.iter().position(|&e| e == (a & b, axis)).unwrap_or(0) as u8
}

/// The corners of a cell's face, square to `axis` on its near (0) or far (1) side, counterclockwise from outside.
fn face(axis: usize, side: usize) -> [usize; 4] {
    let (u, v) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
    let at = side << axis;
    let round = [at, at | u, at | u | v, at | v];
    if side == 1 {
        round
    } else {
        [round[0], round[3], round[2], round[1]]
    }
}

/// The solid parts of a face whose corners are `round`, of a cell whose solid corners are the bits of `solid`: for
/// each, where in `round` its first corner is and how many it has. There are two where they touch only diagonally.
fn runs(round: [usize; 4], solid: usize) -> impl Iterator<Item = (usize, usize)> {
    let is = move |i: usize| solid >> round[i % 4] & 1 == 1;
    let whole = (0..4).all(is);
    let starts = (0..4).filter(move |&i| (whole && i == 0) || (is(i) && !is(i + 3)));
    starts.map(move |i| (i, (0..4).take_while(|n| is(i + n)).count()))
}

/// The triangles of a cell whose solid corners are the index's bits, each corner of them on an edge ([`EDGES`]),
/// counterclockwise from outside the solid.
static CASES: LazyLock<[Vec<[u8; 3]>; 256]> = LazyLock::new(|| std::array::from_fn(case));

fn case(solid: usize) -> Vec<[u8; 3]> {
    // Across each face, the surface runs from the edge where the solid begins to the one where it ends. Two faces share
    // an edge, going opposite ways along it, so the lines join up into loops.
    let mut next = [None; 12];
    for (axis, side) in (0..3).flat_map(|a| [(a, 0), (a, 1)]) {
        let round = face(axis, side);
        for (from, n) in runs(round, solid).filter(|r| r.1 < 4) {
            let enter = edge(round[(from + 3) % 4], round[from]);
            next[enter as usize] = Some(edge(round[(from + n - 1) % 4], round[(from + n) % 4]));
        }
    }
    let mut out = Vec::new();
    for first in 0..12u8 {
        let Some(mut a) = next[first as usize].take() else {
            continue;
        };
        while let Some(b) = next[a as usize].take() {
            if b != first {
                out.push([first, a, b]);
            }
            a = b;
        }
    }
    out
}

/// What's at one corner of a [`Voxels`]' cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voxel {
    /// How deep inside the solid it is, in scene units: over 0 inside and under 0 in the air. It needn't be exact.
    /// What counts is where it passes 0, and that it changes evenly there.
    pub depth: f32,
    /// The solid's color there, opaque. In the air it isn't seen.
    pub color: Color,
}

impl Voxel {
    pub fn new(depth: f32, color: Color) -> Voxel {
        Voxel { depth, color }
    }
}

/// Where a ray meets the surface ([`Voxels::hit`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelHit {
    pub at: Vec3,
    /// The way the surface faces there, a unit long.
    pub normal: Vec3,
    /// How far along the ray it is, in lengths of its direction.
    pub far: f32,
}

/// Terrain made of voxels: ground with caves and overhangs, that can be dug into and built on.
///
/// It's a box of cells with a depth and a color at each corner ([`Voxel`]). The surface between solid and air is found
/// by marching cubes, smooth however coarse the cells, and lit. A view draws it with [`super::Draw3d::voxels`]; the GPU
/// keeps it, and a change sends only the part that changed.
///
/// ```
/// # extern crate ruin_paint as ruin;
/// use ruin::paint::view3d::{Camera, Color, View3d, Voxel, Voxels};
///
/// let (grass, earth) = (Color::from_hex(0x6f9a4a), Color::from_hex(0x7a5a3c));
/// let mut ground = Voxels::new([48, 24, 48], 0.5).at([-12.0, -8.0, -12.0]).walls(true);
/// ground.fill(|[x, y, z]| {
///     let depth = (x * 0.5).sin() + (z * 0.4).cos() - y;
///     Voxel::new(depth, if depth < 0.8 { grass } else { earth })
/// });
/// let mut view = View3d::new(Camera::orbit([0.0; 3], 30.0, 35.0, 30.0));
/// // A click digs where it lands.
/// if let Some(hit) = ground.hit(view.camera.eye, [-1.0, -1.4, -1.7]) {
///     ground.dig(hit.at, 2.0);
/// }
/// view.record(|d| {
///     d.voxels(&ground);
/// });
/// ```
#[derive(Debug)]
pub struct Voxels {
    /// Cells along each axis, and how wide one is.
    cells: [usize; 3],
    cell: f32,
    origin: Vec3,
    walls: bool,
    /// The corners' depths and colors ([`pack`]), x fastest, then y.
    depths: Vec<f32>,
    colors: Vec<u32>,
    kept: Mutex<Kept>,
}

/// The models drawn last, for the chunks that are still as they were.
#[derive(Clone, Debug, Default)]
struct Kept {
    /// The light they were made with.
    light: Option<[u32; 3]>,
    chunks: Vec<Option<Model3d>>,
    whole: Option<Model3d>,
}

impl Clone for Voxels {
    fn clone(&self) -> Voxels {
        Voxels {
            depths: self.depths.clone(),
            colors: self.colors.clone(),
            kept: Mutex::new(self.kept.lock().unwrap_or_else(|e| e.into_inner()).clone()),
            ..*self
        }
    }
}

/// Equal when they hold the same.
impl PartialEq for Voxels {
    fn eq(&self, o: &Voxels) -> bool {
        (self.cells, self.cell, self.origin, self.walls) == (o.cells, o.cell, o.origin, o.walls)
            && self.depths == o.depths
            && self.colors == o.colors
    }
}

/// Triangles as they're gathered.
#[derive(Default)]
struct Sheet {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    colors: Vec<Color>,
    triangles: Vec<[u32; 3]>,
}

impl Sheet {
    fn point(&mut self, p: Vec3, n: Vec3, color: u32) -> u32 {
        let [r, g, b, a] = unpack(color);
        self.points.push(p);
        self.normals.push(n);
        self.colors.push(Color::rgba(r, g, b, a));
        self.points.len() as u32 - 1
    }
}

impl Voxels {
    /// `cells` cells across (x), high (y) and deep (z), each `cell` scene units wide, all air. Its least corner is at
    /// the origin until [`Voxels::at`] says otherwise. Each corner takes 8 bytes, so 128 by 64 by 128 cells take 9 MB.
    pub fn new(cells: [usize; 3], cell: f32) -> Voxels {
        let cell = if cell > 0.0 && cell.is_finite() { cell } else { 1.0 };
        let n = cells.map(|c| c + 1).iter().product();
        let chunks = cells.map(|c| c.div_ceil(CHUNK)).iter().product();
        Voxels {
            cells,
            cell,
            origin: [0.0; 3],
            walls: false,
            // Further out than a brush reaches past its edge.
            depths: vec![-4.0 * cell; n],
            colors: vec![u32::MAX; n],
            kept: Mutex::new(Kept {
                chunks: vec![None; chunks],
                ..Kept::default()
            }),
        }
    }

    /// Puts its least corner at `origin`.
    pub fn at(mut self, origin: Vec3) -> Voxels {
        self.origin = origin;
        self.forget();
        self
    }

    /// Whether it's closed where its box cuts through the solid, as a block of ground shows its layers. Without, the
    /// solid is open there, for boxes set side by side: they meet with no gap where they hold the same.
    pub fn walls(mut self, walls: bool) -> Voxels {
        self.walls = walls;
        self.forget();
        self
    }

    /// The box round its cells: its least and greatest corners.
    pub fn bounds(&self) -> [Vec3; 2] {
        [self.origin, self.place(self.cells)]
    }

    /// How many cells it has along each axis.
    pub fn cells(&self) -> [usize; 3] {
        self.cells
    }

    /// How wide a cell is.
    pub fn cell(&self) -> f32 {
        self.cell
    }

    /// What's at `p`: how deep inside the solid it is, blended between the corners round it, and the color of the nearest
    /// solid one. `None` outside its box.
    pub fn voxel(&self, p: Vec3) -> Option<Voxel> {
        let at = scale(sub(p, self.origin), 1.0 / self.cell);
        if self.cells.contains(&0) || !(0..3).all(|k| at[k] >= 0.0 && at[k] <= self.cells[k] as f32) {
            return None;
        }
        let c = [0, 1, 2].map(|k| (at[k] as usize).min(self.cells[k] - 1));
        let t = [0, 1, 2].map(|k| at[k] - c[k] as f32);
        let mut depth = 0.0;
        // The nearest solid corner's color, and with none round it, that of the solid beside the nearest corner: where
        // the surface runs right through a corner.
        let (mut near, mut color) = (0.0, None);
        for i in 0..8 {
            let share: f32 = (0..3)
                .map(|k| if i >> k & 1 == 1 { t[k] } else { 1.0 - t[k] })
                .product();
            let j = self.index(corner(c, i));
            depth += self.depths[j] * share;
            if self.depths[j] > 0.0 && share >= near {
                (near, color) = (share, Some(self.colors[j]));
            }
        }
        let at = at.map(|v| v.round() as usize);
        let color = color.unwrap_or_else(|| {
            let beside = (0..3).flat_map(|k| {
                let (mut a, mut b) = (at, at);
                a[k] = a[k].saturating_sub(1);
                b[k] = (b[k] + 1).min(self.cells[k]);
                [a, b]
            });
            let deepest = beside
                .map(|c| self.index(c))
                .max_by(|&a, &b| self.depths[a].total_cmp(&self.depths[b]));
            self.colors[deepest.filter(|&i| self.depths[i] > 0.0).unwrap_or(self.index(at))]
        });
        let [r, g, b, a] = unpack(color);
        Some(Voxel::new(depth, Color::rgba(r, g, b, a)))
    }

    /// Sets every corner to what `f` says is there.
    pub fn fill(&mut self, mut f: impl FnMut(Vec3) -> Voxel) {
        self.change([[0; 3], self.cells], |p, v| *v = f(p));
    }

    /// Changes the corners in the box from `lo` to `hi`: `f` is given where each is and what's there. Only the chunks
    /// round those it changes are drawn again. To shape the surface smoothly, give what's just outside it a depth too,
    /// a cell or two into the air. An `f` that only looks reads them out, to save. They come in order: along x first, then
    /// y, then z.
    pub fn edit(&mut self, lo: Vec3, hi: Vec3, f: impl FnMut(Vec3, &mut Voxel)) {
        if let Some(corners) = self.corners(lo, hi) {
            self.change(corners, f);
        }
    }

    /// Changes `size` corners along each axis from corner `first`, as [`Voxels::edit`] does those in a box, and says
    /// whether it has them all. With none along an axis, or some that aren't there, it changes nothing.
    #[doc(hidden)]
    pub fn edit_corners(&mut self, first: [usize; 3], size: [usize; 3], f: impl FnMut(Vec3, &mut Voxel)) -> bool {
        let mut last = first;
        for k in 0..3 {
            match first[k].checked_add(size[k]) {
                Some(end) if size[k] > 0 && end <= self.cells[k] + 1 => last[k] = end - 1,
                _ => return false,
            }
        }
        self.change([first, last], f);
        true
    }

    /// The first and the last corner in the box from `lo` to `hi`.
    fn corners(&self, lo: Vec3, hi: Vec3) -> Option<[[usize; 3]; 2]> {
        let mut out = [[0; 3]; 2];
        for k in 0..3 {
            let a = ((lo[k] - self.origin[k]) / self.cell).ceil().max(0.0);
            let b = (hi[k] - self.origin[k]) / self.cell;
            let b = b.floor().min(self.cells[k] as f32);
            if a > b || lo[k].is_nan() || hi[k].is_nan() {
                return None;
            }
            (out[0][k], out[1][k]) = (a as usize, b as usize);
        }
        Some(out)
    }

    /// Takes a ball of it away.
    pub fn dig(&mut self, center: Vec3, radius: f32) {
        self.brush(center, radius, |far, v| v.depth = v.depth.min(far));
    }

    /// Adds a ball of `color` to it. What's solid already keeps its color.
    pub fn build(&mut self, center: Vec3, radius: f32, color: Color) {
        self.brush(center, radius, |far, v| {
            if -far > v.depth {
                if v.depth <= 0.0 {
                    v.color = color;
                }
                v.depth = -far;
            }
        });
    }

    /// Wears its bumps down in a ball, by `share` from 0 to 1, the most in the ball's middle.
    pub fn smooth(&mut self, center: Vec3, radius: f32, share: f32) {
        let r = [radius; 3];
        let Some([lo, hi]) = self.corners(sub(center, r), add(center, r)) else {
            return;
        };
        // Each corner's from those round it as they are now, so all of them before any changes.
        let mut worn = Vec::new();
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    let c = [x, y, z];
                    let was = self.depths[self.index(c)];
                    let d = sub(self.place(c), center);
                    let near = (1.0 - dot(d, d) / (radius * radius)).max(0.0) * share.clamp(0.0, 1.0);
                    let (mut sum, mut n) = (0.0, 0.0);
                    for k in 0..3 {
                        // Only along the axes it has neighbors both ways on, so a slope at the edge keeps its slope.
                        if c[k] > 0 && c[k] < self.cells[k] {
                            let (mut a, mut b) = (c, c);
                            a[k] -= 1;
                            b[k] += 1;
                            sum += self.depths[self.index(a)] + self.depths[self.index(b)];
                            n += 2.0;
                        }
                    }
                    worn.push(if n > 0.0 { was + (sum / n - was) * near } else { was });
                }
            }
        }
        let mut worn = worn.into_iter();
        self.change([lo, hi], |_, v| v.depth = worn.next().unwrap_or(v.depth));
    }

    /// Changes the corners in a ball and a little round it, given how far outside the ball each is.
    fn brush(&mut self, center: Vec3, radius: f32, f: impl Fn(f32, &mut Voxel)) {
        if radius.is_nan() || radius <= 0.0 {
            return;
        }
        let r = [radius + 2.0 * self.cell; 3];
        self.edit(sub(center, r), add(center, r), |p, v| {
            let d = sub(p, center);
            f(dot(d, d).sqrt() - radius, v);
        });
    }

    /// Changes the corners from the first of `corners` to the second, both included.
    fn change(&mut self, [lo, hi]: [[usize; 3]; 2], mut f: impl FnMut(Vec3, &mut Voxel)) {
        profiling::scope!("ruin voxels change");
        let mut changed: Option<[[usize; 3]; 2]> = None;
        for z in lo[2]..=hi[2] {
            for y in lo[1]..=hi[1] {
                for x in lo[0]..=hi[0] {
                    let i = self.index([x, y, z]);
                    let [r, g, b, a] = unpack(self.colors[i]);
                    let was = Voxel::new(self.depths[i], Color::rgba(r, g, b, a));
                    let mut v = was;
                    f(self.place([x, y, z]), &mut v);
                    let depth = if v.depth.is_nan() {
                        -4.0 * self.cell
                    } else {
                        v.depth.clamp(-1e9, 1e9)
                    };
                    let color = pack(v.color.with_alpha(1.0));
                    if (depth, color) == (self.depths[i], self.colors[i]) {
                        continue;
                    }
                    (self.depths[i], self.colors[i]) = (depth, color);
                    let [a, b] = changed.get_or_insert([[x, y, z]; 2]);
                    for (k, c) in [x, y, z].into_iter().enumerate() {
                        a[k] = a[k].min(c);
                        b[k] = b[k].max(c);
                    }
                }
            }
        }
        let Some([a, b]) = changed else { return };
        if self.cells.contains(&0) {
            return;
        }
        // A corner is part of the cells on both sides of it, and of how its neighbors' are lit.
        let near = [0, 1, 2].map(|k| a[k].saturating_sub(2) / CHUNK);
        let far = [0, 1, 2].map(|k| (b[k] + 1).min(self.cells[k] - 1) / CHUNK);
        let n = self.chunks();
        let kept = self.kept.get_mut().unwrap_or_else(|e| e.into_inner());
        kept.whole = None;
        for z in near[2]..=far[2] {
            for y in near[1]..=far[1] {
                for x in near[0]..=far[0] {
                    kept.chunks[x + n[0] * (y + n[1] * z)] = None;
                }
            }
        }
    }

    /// Lets go of all that's been drawn.
    fn forget(&mut self) {
        let kept = self.kept.get_mut().unwrap_or_else(|e| e.into_inner());
        kept.whole = None;
        kept.chunks.fill(None);
    }

    fn chunks(&self) -> [usize; 3] {
        self.cells.map(|c| c.div_ceil(CHUNK))
    }

    fn index(&self, [x, y, z]: [usize; 3]) -> usize {
        x + (self.cells[0] + 1) * (y + (self.cells[1] + 1) * z)
    }

    /// Where corner `c` is in the scene.
    fn place(&self, c: [usize; 3]) -> Vec3 {
        [0, 1, 2].map(|k| self.origin[k] + c[k] as f32 * self.cell)
    }

    /// Which corners of cell `c` are solid, a bit each.
    fn solid(&self, c: [usize; 3]) -> usize {
        (0..8)
            .filter(|&i| self.depths[self.index(corner(c, i))] > 0.0)
            .fold(0, |s, i| s | 1 << i)
    }

    /// Where the surface crosses the edge from corner `a` along `axis`: how far along it, and the point.
    fn crossing(&self, a: [usize; 3], axis: usize) -> (f32, Vec3) {
        let mut b = a;
        b[axis] += 1;
        let (da, db) = (self.depths[self.index(a)], self.depths[self.index(b)]);
        let t = (da / (da - db)).clamp(0.0, 1.0);
        let mut p = self.place(a);
        p[axis] += t * self.cell;
        (t, p)
    }

    /// Which way is out of the solid at corner `c`, and how fast.
    fn out(&self, c: [usize; 3]) -> Vec3 {
        [0, 1, 2].map(|k| {
            let (mut a, mut b) = (c, c);
            a[k] = a[k].saturating_sub(1);
            b[k] = (b[k] + 1).min(self.cells[k]);
            (self.depths[self.index(a)] - self.depths[self.index(b)]) / (b[k] - a[k]).max(1) as f32
        })
    }

    /// The sides of cell `c` its box ends at, where it has walls: each side's axis and which end.
    fn sides(&self, c: [usize; 3]) -> impl Iterator<Item = (usize, usize)> {
        let (cells, walls) = (self.cells, self.walls);
        (0..3)
            .flat_map(|k| [(k, 0), (k, 1)])
            .filter(move |&(k, side)| walls && if side == 0 { c[k] == 0 } else { c[k] + 1 == cells[k] })
    }

    /// The triangles in chunk `at`.
    fn mesh(&self, at: [usize; 3]) -> Mesh {
        profiling::scope!("ruin voxels mesh");
        let lo = at.map(|c| c * CHUNK);
        let hi = [0, 1, 2].map(|k| (lo[k] + CHUNK).min(self.cells[k]));
        // The points made so far, by the edge they're on: its first corner in the chunk, and its axis.
        let wide = [0, 1, 2].map(|k| hi[k] - lo[k] + 1);
        let mut slots = vec![u32::MAX; wide.iter().product::<usize>() * 3];
        let mut out = Sheet::default();
        let mut walls: HashMap<(usize, usize), u32> = HashMap::new();
        for z in lo[2]..hi[2] {
            for y in lo[1]..hi[1] {
                // A cell's near corners along x are the far ones of the cell before it.
                let row = [[y, z], [y + 1, z], [y, z + 1], [y + 1, z + 1]].map(|[y, z]| self.index([0, y, z]));
                let bits = |x: usize| (0..4).fold(0, |s, i| s | usize::from(self.depths[row[i] + x] > 0.0) << (2 * i));
                let mut near = bits(lo[0]);
                for x in lo[0]..hi[0] {
                    let far = bits(x + 1);
                    let solid = near | far << 1;
                    near = far;
                    if solid == 0 {
                        continue;
                    }
                    for t in &CASES[solid] {
                        let t = t.map(|e| {
                            let (from, axis) = EDGES[e as usize];
                            let a = corner([x, y, z], from);
                            let c = [0, 1, 2].map(|k| a[k] - lo[k]);
                            let slot = &mut slots[(c[0] + wide[0] * (c[1] + wide[1] * c[2])) * 3 + axis];
                            if *slot == u32::MAX {
                                *slot = self.surface(&mut out, a, axis);
                            }
                            *slot
                        });
                        out.triangles.push(t);
                    }
                    for side in self.sides([x, y, z]) {
                        self.wall(&mut out, &mut walls, [x, y, z], side, solid);
                    }
                }
            }
        }
        Mesh::new(out.points, out.triangles)
            .normals(out.normals)
            .colors(out.colors)
            .matte()
    }

    /// Adds the surface's point on the edge from corner `a` along `axis`.
    fn surface(&self, out: &mut Sheet, a: [usize; 3], axis: usize) -> u32 {
        let (t, p) = self.crossing(a, axis);
        let mut b = a;
        b[axis] += 1;
        let n = add(scale(self.out(a), 1.0 - t), scale(self.out(b), t));
        out.point(p, unit(n).unwrap_or([0.0, 1.0, 0.0]), self.inner(a, b))
    }

    /// The color of whichever of two corners is solid.
    fn inner(&self, a: [usize; 3], b: [usize; 3]) -> u32 {
        let i = self.index(a);
        self.colors[if self.depths[i] > 0.0 { i } else { self.index(b) }]
    }

    /// Adds the wall on one side of cell `c`, where its corners `solid` are.
    fn wall(
        &self,
        out: &mut Sheet,
        made: &mut HashMap<(usize, usize), u32>,
        c: [usize; 3],
        (axis, side): (usize, usize),
        solid: usize,
    ) {
        let mut n = [0.0; 3];
        n[axis] = if side == 1 { 1.0 } else { -1.0 };
        self.rims(c, (axis, side), solid, |ring| {
            let ring: Vec<u32> = (ring.iter())
                .map(|&(a, along)| {
                    // A corner by its number, and a point on an edge by its first corner's and its axis.
                    let key = (self.index(a) * 4 + along.unwrap_or(3), axis * 2 + side);
                    *made.entry(key).or_insert_with(|| match along {
                        Some(k) => {
                            let mut b = a;
                            b[k] += 1;
                            out.point(self.crossing(a, k).1, n, self.inner(a, b))
                        }
                        None => out.point(self.place(a), n, self.colors[self.index(a)]),
                    })
                })
                .collect();
            for w in ring[1..].windows(2) {
                out.triangles.push([ring[0], w[0], w[1]]);
            }
        });
    }

    /// Gives `f` each solid part of one side of cell `c`: the corners round it, counterclockwise from outside, each a
    /// corner of the cells or the point on the edge from one along an axis.
    fn rims(
        &self,
        c: [usize; 3],
        (axis, side): (usize, usize),
        solid: usize,
        mut f: impl FnMut(&[([usize; 3], Option<usize>)]),
    ) {
        let round = face(axis, side);
        let on = |a: usize, b: usize| {
            let (from, along) = EDGES[edge(a, b) as usize];
            (corner(c, from), Some(along))
        };
        for (from, n) in runs(round, solid) {
            let mut ring = Vec::with_capacity(6);
            if n < 4 {
                ring.push(on(round[(from + 3) % 4], round[from]));
            }
            ring.extend((from..from + n).map(|i| (corner(c, round[i % 4]), None)));
            if n < 4 {
                ring.push(on(round[(from + n - 1) % 4], round[(from + n) % 4]));
            }
            f(&ring);
        }
    }

    /// It as a model, lit by the light views start with ([`super::LIGHT`]): for a scene (`Shape::model`), or to draw
    /// many times. It stays as it is now when the voxels change; ask again after.
    pub fn model(&self) -> Model3d {
        self.drawn(LIGHT)
    }

    /// It as a model lit from `light`: the chunks that are as they were are the same models, so long as the light is.
    pub(super) fn drawn(&self, light: Vec3) -> Model3d {
        let mut kept = self.kept.lock().unwrap_or_else(|e| e.into_inner());
        if kept.light != Some(light.map(f32::to_bits)) {
            kept.light = Some(light.map(f32::to_bits));
            kept.whole = None;
            kept.chunks.fill(None);
        }
        if let Some(m) = &kept.whole {
            return m.clone();
        }
        profiling::scope!("ruin voxels");
        let n = self.chunks();
        for (i, slot) in kept.chunks.iter_mut().enumerate() {
            slot.get_or_insert_with(|| {
                let mesh = Arc::new(self.mesh([i % n[0], i / n[0] % n[1], i / n[0] / n[1]]));
                Model3d::record(|d| {
                    d.no_stroke().fill(Color::WHITE).light(light).mesh(&mesh);
                })
            });
        }
        let whole = Model3d::record(|d| {
            for m in kept.chunks.iter().flatten().filter(|m| !m.is_empty()) {
                d.model(m);
            }
        });
        kept.whole = Some(whole.clone());
        whole
    }

    /// Where a ray from `from` toward `way` first meets its surface or its walls, in its own space: where a click lands
    /// (the page's `Document::ray3d` gives the click's ray), how high the ground is under something, what a shot hits.
    pub fn hit(&self, from: Vec3, way: Vec3) -> Option<VoxelHit> {
        if self.cells.contains(&0) || !from.iter().chain(&way).all(|v| v.is_finite()) || way == [0.0; 3] {
            return None;
        }
        // In cells, from its least corner.
        let o = scale(sub(from, self.origin), 1.0 / self.cell);
        let d = scale(way, 1.0 / self.cell);
        let (mut enter, mut leave) = (0f32, f32::INFINITY);
        for k in 0..3 {
            let wide = self.cells[k] as f32;
            if d[k] == 0.0 {
                if o[k] < 0.0 || o[k] > wide {
                    return None;
                }
                continue;
            }
            let (a, b) = (-o[k] / d[k], (wide - o[k]) / d[k]);
            enter = enter.max(a.min(b));
            leave = leave.min(a.max(b));
        }
        if enter > leave {
            return None;
        }
        let mut c = [0, 1, 2].map(|k| ((o[k] + d[k] * enter).max(0.0) as usize).min(self.cells[k] - 1));
        loop {
            if let Some(hit) = self.hit_in(c, from, way) {
                return Some(hit);
            }
            // On into the next cell the ray enters.
            let ends = [0, 1, 2].map(|k| match d[k] {
                0.0 => f32::INFINITY,
                v if v > 0.0 => (c[k] as f32 + 1.0 - o[k]) / v,
                v => (c[k] as f32 - o[k]) / v,
            });
            let k = (0..3).fold(0, |m, k| if ends[k] < ends[m] { k } else { m });
            let on = if d[k] > 0.0 {
                Some(c[k] + 1).filter(|&n| n < self.cells[k])
            } else {
                c[k].checked_sub(1)
            };
            c[k] = on?;
        }
    }

    /// The nearest the ray meets the triangles in cell `c`.
    fn hit_in(&self, c: [usize; 3], from: Vec3, way: Vec3) -> Option<VoxelHit> {
        let solid = self.solid(c);
        if solid == 0 {
            return None;
        }
        let mut best: Option<(f32, Vec3)> = None;
        let mut look = |t: [Vec3; 3]| {
            if let Some(far) = triangle_hit(from, way, t)
                && best.is_none_or(|b| far < b.0)
            {
                best = Some((far, cross(sub(t[1], t[0]), sub(t[2], t[0]))));
            }
        };
        for t in &CASES[solid] {
            look(t.map(|e| {
                let (a, axis) = EDGES[e as usize];
                self.crossing(corner(c, a), axis).1
            }));
        }
        for side in self.sides(c) {
            self.rims(c, side, solid, |ring| {
                let p: Vec<Vec3> = (ring.iter())
                    .map(|&(a, along)| along.map_or_else(|| self.place(a), |k| self.crossing(a, k).1))
                    .collect();
                p[1..].windows(2).for_each(|w| look([p[0], w[0], w[1]]));
            });
        }
        let (far, n) = best?;
        Some(VoxelHit {
            at: add(from, scale(way, far)),
            normal: unit(n).unwrap_or([0.0, 1.0, 0.0]),
            far,
        })
    }
}

/// Corner `i` of cell `c`.
fn corner(c: [usize; 3], i: usize) -> [usize; 3] {
    [0, 1, 2].map(|k| c[k] + (i >> k & 1))
}

/// How many times `d` from `o` triangle `t` is ahead, its edges a hair wider than they are, so a ray never slips
/// between two.
fn triangle_hit(o: Vec3, d: Vec3, t: [Vec3; 3]) -> Option<f32> {
    let (e1, e2) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let p = cross(d, e2);
    let det = dot(e1, p);
    if det == 0.0 {
        return None;
    }
    let s = sub(o, t[0]);
    let u = dot(s, p) / det;
    let q = cross(s, e1);
    let v = dot(d, q) / det;
    let far = dot(e2, q) / det;
    let hair = -1e-4;
    (u >= hair && v >= hair && u + v <= 1.0 - hair && far >= 0.0 && far.is_finite()).then_some(far)
}

#[cfg(test)]
mod tests;
