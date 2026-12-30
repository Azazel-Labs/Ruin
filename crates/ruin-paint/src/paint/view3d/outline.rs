//! What's made of an outline or of a mesh's own edges: a room pulled up from its floor, and any mesh as wires.

use std::collections::HashMap;

use super::math::{add, cross, dot, sides, sub, unit};
use super::scene::Transform;
use super::{Added, Draw3d, Mesh, Vec3};

/// `points` with none twice in a row, or none at all when one isn't finite or they don't go round anything.
fn round(points: &[Vec3], up: Vec3) -> Option<Vec<Vec3>> {
    let mut out: Vec<Vec3> = Vec::with_capacity(points.len());
    for p in points {
        if out.last() != Some(p) {
            out.push(*p);
        }
    }
    while out.len() > 1 && out.first() == out.last() {
        out.pop();
    }
    let there = out.iter().chain([&up]).flatten().all(|v| v.is_finite());
    (there && out.len() > 2 && unit(up).is_some()).then_some(out)
}

/// Twice the area of the triangle `a`, `b`, `c`: more than 0 when they go round counterclockwise.
fn area([a, b, c]: [[f32; 2]; 3]) -> f32 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The triangles inside an outline that goes round counterclockwise, by the places of their corners in it: its corners cut off
/// one at a time, each where the triangle it makes with the two beside it has no other corner in it.
fn inside(points: &[[f32; 2]]) -> Vec<[usize; 3]> {
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut out = Vec::with_capacity(points.len());
    let mut at = 0;
    while left.len() > 3 {
        let n = left.len();
        let corner = |i: usize| [left[(i + n - 1) % n], left[i % n], left[(i + 1) % n]];
        let clear = |i: &usize| {
            let t = corner(*i);
            let [a, b, c] = t.map(|k| points[k]);
            area([a, b, c]) > 0.0
                && left.iter().filter(|k| !t.contains(k)).all(|&k| {
                    let p = points[k];
                    // One that's at a corner of it doesn't count: an outline that touches itself.
                    [a, b, c].contains(&p) || [[a, b, p], [b, c, p], [c, a, p]].into_iter().any(|t| area(t) < 0.0)
                })
        };
        // On from where the last one was, so that a round one isn't cut into slivers from one corner. One that crosses itself can
        // run out of corners to cut: any will do then.
        let i = (at..at + n).map(|i| i % n).find(clear).unwrap_or(at % n);
        out.push(corner(i));
        left.remove(i);
        at = i + 1;
    }
    out.extend(<[usize; 3]>::try_from(left).ok());
    out.retain(|t| area(t.map(|k| points[k])) != 0.0);
    out
}

/// The outline as seen from where `up` points, and whether it goes round counterclockwise there.
pub(super) fn seen(points: &[Vec3], up: Vec3) -> (Vec<[f32; 2]>, f32) {
    let [u, v] = sides(up);
    let flat: Vec<[f32; 2]> = points
        .iter()
        .map(|p| {
            let p = sub(*p, points[0]);
            [dot(p, u), dot(p, v)]
        })
        .collect();
    let twice = (1..flat.len() - 1).map(|i| area([flat[0], flat[i], flat[i + 1]])).sum();
    (flat, twice)
}

impl Mesh {
    /// The solid between `outline`, a floor's corners in turn, and the same moved by `up`: a room, a trigger's reach, where
    /// something may walk. The corners can go round either way and be at different heights, and the outline can have dents
    /// but not cross itself. It's in the fill it's drawn with, each side flat. Fewer than 3 corners, ones in a line as
    /// seen along `up`, or an `up` with no length make an empty mesh.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Mesh;
    ///
    /// // An L-shaped room, 3 high.
    /// let floor = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, 2.0], [2.0, 5.0], [0.0, 5.0]].map(|[x, z]| [x, 0.0, z]);
    /// let room = Mesh::prism(&floor, [0.0, 3.0, 0.0]);
    /// # assert_eq!(room.triangles().len(), 4 * 2 + 6 * 2);
    /// ```
    pub fn prism(outline: &[Vec3], up: Vec3) -> Mesh {
        let Some(mut floor) = round(outline, up) else {
            return Mesh::default();
        };
        let (_, turn) = seen(&floor, up);
        if turn < 0.0 {
            floor.reverse();
        }
        let (flat, _) = seen(&floor, up);
        let caps = inside(&flat);
        if caps.is_empty() {
            return Mesh::default();
        }
        let (mut points, mut normals, mut triangles) = (Vec::new(), Vec::new(), Vec::new());
        let mut face = |corners: &[Vec3], n: Vec3| {
            let first = points.len() as u32;
            points.extend(corners);
            normals.extend(corners.iter().map(|_| n));
            triangles.extend((2..corners.len() as u32).map(|i| [first, first + i - 1, first + i]));
        };
        for t in caps {
            let [a, b, c] = t.map(|k| floor[k]);
            let n = cross(sub(b, a), sub(c, a));
            face(&[a, c, b], n.map(|v| -v));
            face(&[a, b, c].map(|p| add(p, up)), n);
        }
        for (i, &a) in floor.iter().enumerate() {
            let b = floor[(i + 1) % floor.len()];
            let n = cross(sub(b, a), up);
            if unit(n).is_some() {
                face(&[a, b, add(b, up), add(a, up)], n);
            }
        }
        Mesh::new(points, triangles).normals(normals)
    }

    /// The lines along its edges, each once and as long as it can be: one that ends where it starts closes. Only those where
    /// its triangles bend by `least_deg` degrees or more are among them, with the ones at its border, so 0 is every edge and
    /// 20 leaves out those inside a flat side or round a smooth one.
    ///
    /// ```
    /// # extern crate ruin_paint as ruin;
    /// use ruin::paint::view3d::Mesh;
    ///
    /// // A box's 12 edges, without the ones across its sides.
    /// let chest = Mesh::cut_pyramid([0.0; 3], [0.0, 1.0, 0.0], [[2.0, 1.0]; 2], [1.0, 0.0, 0.0]);
    /// let edges = chest.edges(20.0);
    /// # assert_eq!(edges.iter().map(|l| l.len() - 1).sum::<usize>(), 12);
    /// ```
    pub fn edges(&self, least_deg: f32) -> Vec<Vec<Vec3>> {
        let (places, corner) = corners(self.points());
        struct Edge {
            ends: [usize; 2],
            /// The way the first triangle at it faces, going from the first end to the second.
            faces: Vec3,
            count: usize,
            bent: bool,
        }
        let mut edges: Vec<Edge> = Vec::new();
        let mut known: HashMap<[usize; 2], usize> = HashMap::new();
        let flat = least_deg.to_radians().cos();
        for t in self.triangles() {
            let t = t.map(|i| corner[i as usize]);
            let [a, b, c] = t.map(|k| places[k]);
            let Some(faces) = unit(cross(sub(b, a), sub(c, a))) else {
                continue;
            };
            for [i, j] in [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]] {
                let next = edges.len();
                match edges.get_mut(*known.entry([i.min(j), i.max(j)]).or_insert(next)) {
                    Some(e) => {
                        // The one beside it goes the other way along the edge when both face out.
                        let way = if e.ends == [i, j] { -1.0 } else { 1.0 };
                        e.bent |= least_deg <= 0.0 || dot(e.faces, faces) * way < flat;
                        e.count += 1;
                    }
                    None => edges.push(Edge {
                        ends: [i, j],
                        faces,
                        count: 1,
                        bent: false,
                    }),
                }
            }
        }
        let shown: Vec<[usize; 2]> = (edges.iter().filter(|e| e.bent || e.count != 2))
            .map(|e| e.ends)
            .collect();
        chains(&places, &shown)
    }
}

/// The places `points` are at, and which of them each point is: a mesh's sides can have corners of their own at the same place, and
/// where one that goes round meets itself they're a rounding apart.
fn corners(points: &[Vec3]) -> (Vec<Vec3>, Vec<usize>) {
    let (mut low, mut high) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for (k, v) in points
        .iter()
        .flat_map(|p| p.iter().enumerate())
        .filter(|v| v.1.is_finite())
    {
        (low[k], high[k]) = (low[k].min(*v), high[k].max(*v));
    }
    let most = (0..3).map(|k| (high[k] - low[k]).max(high[k].abs()).max(low[k].abs()));
    let near = most.fold(0.0, f32::max).clamp(f32::MIN_POSITIVE, f32::MAX) * 2e-6;
    let mut places: Vec<Vec3> = Vec::new();
    // By which of a grid's cells they're in, 8 times `near` wide. A point near a cell's side looks past it too: an eighth of a cell
    // off, as `near` added to the point itself can be past what a number holds.
    let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    let cell = |p: Vec3, by: f32| p.map(|v| (v / (near * 8.0) + by).floor() as i64);
    let ids = points.iter().map(|p| {
        let (a, b) = (cell(*p, -0.125), cell(*p, 0.125));
        let round = (a[0]..=b[0]).flat_map(|x| (a[1]..=b[1]).flat_map(move |y| (a[2]..=b[2]).map(move |z| [x, y, z])));
        let known = (round.filter_map(|c| cells.get(&c)).flatten().copied())
            .find(|i| (0..3).all(|k| (places[*i][k] - p[k]).abs() <= near));
        known.unwrap_or_else(|| {
            places.push(*p);
            cells.entry(cell(*p, 0.0)).or_default().push(places.len() - 1);
            places.len() - 1
        })
    });
    let ids = ids.collect();
    (places, ids)
}

/// `edges` between `places` joined into as few lines as go on without turning back sharply.
fn chains(places: &[Vec3], edges: &[[usize; 2]]) -> Vec<Vec<Vec3>> {
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); places.len()];
    for (i, e) in edges.iter().enumerate() {
        for k in e {
            at[*k].push(i);
        }
    }
    let mut used = vec![false; edges.len()];
    let other = |edge: usize, k: usize| {
        let [a, b] = edges[edge];
        if a == k { b } else { a }
    };
    let way = |a: usize, b: usize| unit(sub(places[b], places[a])).unwrap_or_default();
    let mut lines = Vec::new();
    for first in 0..edges.len() {
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut line = edges[first].to_vec();
        // On from its end, then, turned round, from its start.
        for _ in 0..2 {
            while let [.., before, end] = line[..] {
                if end == line[0] {
                    break;
                }
                let ahead = way(before, end);
                let next = (at[end].iter().copied().filter(|e| !used[*e]))
                    .map(|e| (e, dot(ahead, way(end, other(e, end)))))
                    .max_by(|a, b| a.1.total_cmp(&b.1));
                let Some((edge, _)) = next.filter(|(_, on)| *on > -0.1) else {
                    break;
                };
                used[edge] = true;
                line.push(other(edge, end));
            }
            line.reverse();
        }
        lines.push(line.into_iter().map(|k| places[k]).collect());
    }
    lines
}

impl Draw3d<'_> {
    /// The solid between `outline` and the same moved by `up` ([`Mesh::prism`]), in the fill, each side shaded flat by the light: with a
    /// see-through fill, a trigger or a room. [`Draw3d::wire_prism`] draws its edges.
    pub fn prism(&mut self, outline: &[Vec3], up: Vec3) -> Added<'_> {
        self.made(Mesh::prism(outline, up))
    }

    /// The edges of the solid between `outline` and the same moved by `up`, in the stroke: both ends, and a line up at each corner
    /// that isn't part of a curve.
    pub fn wire_prism(&mut self, outline: &[Vec3], up: Vec3) -> &mut Self {
        let Some(floor) = round(outline, up).filter(|f| seen(f, up).1 != 0.0) else {
            return self;
        };
        let n = floor.len();
        let sharp = |i: &usize| {
            let [a, b, c] = [i + n - 1, *i, i + 1].map(|k| floor[k % n]);
            match (unit(sub(b, a)), unit(sub(c, b))) {
                (Some(u), Some(v)) => dot(u, v) < 0.94,
                _ => false,
            }
        };
        let mut corners: Vec<usize> = (0..n).filter(sharp).collect();
        if corners.is_empty() {
            corners = (0..4).map(|i| i * n / 4).collect();
        }
        self.wires(|d| {
            d.polygon(&floor);
            let top: Vec<Vec3> = floor.iter().map(|p| add(*p, up)).collect();
            d.polygon(&top);
            for i in corners {
                d.segment(floor[i], top[i]);
            }
        })
    }

    /// `mesh` as its edges, in the stroke, placed by `place`: a collider made of triangles. Only those where it bends by
    /// `least_deg` degrees or more are drawn, with the ones at its border: 0 draws every one, and 20 leaves out those inside a
    /// flat side or round a smooth one.
    ///
    /// It finds them each time ([`Mesh::edges`]), so what's drawn often is recorded once in a [`Model3d`](super::Model3d) and that is
    /// drawn each frame.
    pub fn wire_mesh(&mut self, mesh: &Mesh, place: &Transform, least_deg: f32) -> &mut Self {
        if !place.valid() {
            return self;
        }
        let mut lines = mesh.edges(least_deg);
        for p in lines.iter_mut().flatten() {
            *p = place.put(*p);
        }
        self.wired(&lines)
    }
}
