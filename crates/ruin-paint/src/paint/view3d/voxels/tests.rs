use super::*;
use crate::paint::Rect;
use crate::paint::view3d::{Camera, Geometry, View3d, raster, render3d::Render3d};

/// Numbers that look random and are the same every time.
struct Dice(u64);

impl Dice {
    /// From -1 to 1.
    fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 23) as f32 - 1.0
    }
}

const GRASS: Color = Color::rgba(0.4, 0.6, 0.3, 1.0);

/// Every corner solid or air by chance.
fn noise(cells: [usize; 3], seed: u64) -> Voxels {
    let mut dice = Dice(seed);
    let mut v = Voxels::new(cells, 1.0);
    v.fill(|_| Voxel::new(dice.roll(), GRASS));
    v
}

/// A ball of ground.
fn ball(cells: usize, radius: f32) -> Voxels {
    let mut v = Voxels::new([cells; 3], 1.0).at([-(cells as f32) / 2.0; 3]);
    v.fill(|p| Voxel::new(radius - dot(p, p).sqrt(), GRASS));
    v
}

/// The meshes of all its chunks.
fn meshes(v: &Voxels) -> Vec<Mesh> {
    let n = v.chunks();
    let all = (0..n[2]).flat_map(|z| (0..n[1]).flat_map(move |y| (0..n[0]).map(move |x| [x, y, z])));
    all.map(|c| v.mesh(c)).collect()
}

/// The triangles of `v`, by where their corners are.
fn triangles(v: &Voxels) -> Vec<[Vec3; 3]> {
    let all = meshes(v);
    let of = |m: &Mesh| -> Vec<[Vec3; 3]> {
        let at = |t: &[u32; 3]| t.map(|i| m.points()[i as usize]);
        m.triangles().iter().map(at).collect()
    };
    all.iter().flat_map(of).collect()
}

/// The sides triangles have without another going the other way along each: none round a closed surface.
fn open(triangles: &[[Vec3; 3]]) -> Vec<[Vec3; 2]> {
    let key = |p: Vec3| p.map(|v| (v + 0.0).to_bits());
    let mut sides: HashMap<[[u32; 3]; 2], (i32, [Vec3; 2])> = HashMap::new();
    for t in triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(a), key(b));
            match ka.cmp(&kb) {
                std::cmp::Ordering::Less => sides.entry([ka, kb]).or_insert((0, [a, b])).0 += 1,
                std::cmp::Ordering::Greater => sides.entry([kb, ka]).or_insert((0, [a, b])).0 -= 1,
                std::cmp::Ordering::Equal => {}
            }
        }
    }
    sides.into_values().filter(|s| s.0 != 0).map(|s| s.1).collect()
}

/// How much `triangles` enclose: over 0 when they're counterclockwise from outside.
fn volume(triangles: &[[Vec3; 3]]) -> f32 {
    triangles.iter().map(|[a, b, c]| dot(*a, cross(*b, *c)) / 6.0).sum()
}

#[test]
fn every_case_uses_each_crossed_edge_and_no_other() {
    for (solid, case) in CASES.iter().enumerate() {
        let crossed = |e: usize| {
            let (a, axis) = EDGES[e];
            (solid >> a & 1) != (solid >> (a | 1 << axis) & 1)
        };
        for e in 0..12 {
            let used = case.iter().flatten().any(|&u| usize::from(u) == e);
            assert_eq!(used, crossed(e), "case {solid:08b}, edge {e}");
        }
        assert!(case.len() <= 5, "case {solid:08b}: {}", case.len());
    }
    // One corner, and all but one: a triangle, facing away from the solid.
    assert_eq!(CASES[1].len(), 1);
    assert_eq!(CASES[254].len(), 1);
}

#[test]
fn a_surface_has_no_holes_whatever_is_solid() {
    for seed in 1..12 {
        // More than a chunk across, so the chunks have to meet too.
        let v = noise([CHUNK + 5, 6, 7], seed * 7919);
        let edge = v.bounds();
        for [a, b] in open(&triangles(&v)) {
            let on = |k: usize, side: usize| a[k] == edge[side][k] && b[k] == edge[side][k];
            assert!(
                (0..3).any(|k| on(k, 0) || on(k, 1)),
                "a hole inside, from {a:?} to {b:?} (seed {seed})"
            );
        }
        let closed = triangles(&v.walls(true));
        assert_eq!(open(&closed), Vec::<[Vec3; 2]>::new(), "seed {seed}");
        assert!(volume(&closed) > 0.0);
    }
}

#[test]
fn a_ball_is_as_big_as_it_was_asked_for_and_faces_out() {
    let v = ball(40, 15.0);
    let t = triangles(&v);
    assert!(open(&t).is_empty());
    let want = 4.0 / 3.0 * std::f32::consts::PI * 15f32.powi(3);
    let got = volume(&t);
    assert!((got / want - 1.0).abs() < 0.01, "{got} for {want}");
    for m in meshes(&v) {
        for (i, &p) in m.points().iter().enumerate() {
            assert!((dot(p, p).sqrt() - 15.0).abs() < 0.05, "{p:?}");
            let n = m.normal(i).unwrap();
            assert!(dot(n, unit(p).unwrap()) > 0.99, "{n:?} at {p:?}");
        }
    }
}

#[test]
fn walls_close_a_block_of_ground() {
    let mut v = Voxels::new([8, 8, 8], 0.5).walls(true);
    v.fill(|p| Voxel::new(3.0 - p[1], GRASS));
    let t = triangles(&v);
    assert!(open(&t).is_empty());
    let got = volume(&t);
    assert!((got - 4.0 * 4.0 * 3.0).abs() < 1e-3, "{got}");
    // Without them only the top is there.
    let top = triangles(&v.walls(false));
    assert!(top.iter().flatten().all(|p| (p[1] - 3.0).abs() < 1e-5));
}

/// The keys of the models `v` draws, and what they draw.
fn whole(v: &Voxels) -> Vec<Model3d> {
    let m = v.model();
    m.0.models.iter().map(|m| Model3d(m.model.clone())).collect()
}

#[test]
fn an_edit_remakes_only_the_chunks_it_touches_and_draws_what_a_fresh_one_does() {
    let mut dice = Dice(4242);
    let mut v = Voxels::new([70, 40, 70], 1.0).walls(true);
    v.fill(|p| Voxel::new(20.0 + (p[0] * 0.2).sin() * 3.0 - p[1], GRASS));
    let before = whole(&v);
    v.dig([10.0, 20.0, 10.0], 4.0);
    let after = whole(&v);
    assert_eq!(before.len(), after.len());
    let same = |(a, b): &(&Model3d, &Model3d)| Arc::ptr_eq(&a.0, &b.0);
    let kept = before.iter().zip(&after).filter(same).count();
    assert_eq!(kept, before.len() - 1, "one chunk's worth of ground was dug");

    // Edits anywhere, on chunks' borders and across them, leave what a grid made afresh would draw.
    for i in 0..24 {
        let at = [35.0; 3].map(|v: f32| v + dice.roll() * 37.0);
        let r = 3.0 + dice.roll() * 2.0;
        match i % 4 {
            0 => v.dig(at, r),
            1 => v.build(at, r, Color::rgba(dice.roll().abs(), 0.5, 0.5, 1.0)),
            2 => v.smooth([at[0], 20.0, at[2]], 6.0, 0.8),
            // One corner.
            _ => {
                let p = at.map(f32::round);
                v.edit(p, p, |_, v| v.depth = -v.depth);
            }
        }
        let mut fresh = v.clone();
        fresh.forget();
        let (a, b) = (v.model(), fresh.model());
        assert!(!Arc::ptr_eq(&a.0, &b.0));
        assert_eq!(a, b, "after edit {i}");
    }
}

#[test]
fn unchanged_voxels_draw_the_same_model_and_the_light_makes_another() {
    let mut v = ball(20, 6.0);
    let a = v.model();
    assert!(Arc::ptr_eq(&a.0, &v.model().0));
    // An edit that changes nothing.
    v.dig([100.0; 3], 3.0);
    v.dig([f32::NAN; 3], 3.0);
    v.dig([0.0; 3], -1.0);
    v.edit([-3.0; 3], [3.0; 3], |_, _| {});
    assert!(Arc::ptr_eq(&a.0, &v.model().0));
    assert_ne!(a, v.drawn([1.0, 0.0, 0.0]));
    assert_eq!(a, v.model());
}

#[test]
fn a_ray_meets_what_is_drawn() {
    for (walls, seed) in [(false, 5u64), (true, 9), (true, 77)] {
        let mut dice = Dice(seed);
        let v = noise([9, 7, 8], seed * 31).at([-4.0, 2.0, 1.0]).walls(walls);
        let t = triangles(&v);
        for _ in 0..300 {
            let from = [dice.roll() * 15.0, 5.0 + dice.roll() * 15.0, 5.0 + dice.roll() * 15.0];
            let way = [dice.roll(), dice.roll(), dice.roll()];
            let all = t.iter().filter_map(|&t| triangle_hit(from, way, t));
            let want = all.fold(f32::INFINITY, f32::min);
            match v.hit(from, way) {
                Some(hit) => {
                    assert!((hit.far - want).abs() < 1e-2, "{} for {want}", hit.far);
                    let on = add(from, scale(way, hit.far));
                    assert!((0..3).all(|k| (on[k] - hit.at[k]).abs() < 1e-4));
                }
                None => assert!(want.is_infinite(), "missed one {want} away"),
            }
        }
    }
}

#[test]
fn a_ray_straight_down_finds_the_ground_and_digging_there_lowers_it() {
    let mut v = Voxels::new([32, 16, 32], 0.5).at([-8.0, -4.0, -8.0]);
    v.fill(|p| Voxel::new(0.25 - p[1], GRASS));
    let down = [0.0, -1.0, 0.0];
    let hit = v.hit([1.0, 20.0, 1.0], down).unwrap();
    assert!((hit.at[1] - 0.25).abs() < 1e-4, "{hit:?}");
    assert!(hit.normal[1] > 0.999);
    v.dig(hit.at, 2.0);
    let dug = v.hit([1.0, 20.0, 1.0], down).unwrap();
    assert!((dug.at[1] + 1.75).abs() < 0.1, "{dug:?}");
    v.build([1.0, 0.0, 1.0], 3.0, Color::WHITE);
    let built = v.hit([1.0, 20.0, 1.0], down).unwrap();
    assert!((built.at[1] - 3.0).abs() < 0.1, "{built:?}");
    assert!(v.hit([100.0, 20.0, 1.0], down).is_none());
    assert!(v.hit([0.0; 3], [0.0; 3]).is_none());
    assert!(Voxels::new([0, 4, 4], 1.0).hit([1.0; 3], down).is_none());
}

#[test]
fn a_point_is_as_deep_as_the_ground_over_it_and_has_its_color() {
    let mut v = Voxels::new([8, 8, 8], 0.5);
    let color = |y: f32| {
        if y > 1.2 {
            Color::rgba(0.0, 1.0, 0.0, 1.0)
        } else {
            GRASS
        }
    };
    v.fill(|p| Voxel::new(2.0 - p[1], color(p[1])));
    let at = |p: Vec3| v.voxel(p).unwrap();
    assert!((at([1.3, 0.7, 2.2]).depth - 1.3).abs() < 1e-5);
    assert!((at([4.0, 4.0, 4.0]).depth + 2.0).abs() < 1e-5);
    // At the surface, what's under it.
    assert_eq!(at([1.0, 2.0, 1.0]).color, color(1.5));
    assert_eq!(pack(at([1.0, 0.1, 1.0]).color), pack(GRASS));
    assert_eq!(v.voxel([-0.1, 1.0, 1.0]), None);
    assert_eq!(v.voxel([f32::NAN; 3]), None);
}

#[test]
fn values_that_are_not_numbers_are_air() {
    let mut v = Voxels::new([6, 6, 6], 1.0).walls(true);
    v.fill(|p| Voxel::new(if p[0] > 3.0 { f32::NAN } else { f32::INFINITY }, GRASS));
    let t = triangles(&v);
    assert!(open(&t).is_empty());
    assert!(t.iter().flatten().flatten().all(|v| v.is_finite()));
    assert!(volume(&t) > 36.0 * 3.0 - 1.0);
}

#[test]
fn nothing_solid_draws_nothing() {
    assert!(Voxels::new([40, 8, 8], 1.0).model().is_empty());
    assert!(Voxels::new([0, 8, 8], 1.0).walls(true).model().is_empty());
}

const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 120.0,
    h: 120.0,
};

/// The middle pixel of what `view` draws, on the CPU.
fn middle(view: &View3d) -> [u8; 4] {
    let r = Render3d::new(0, view.pieces(), view.camera, BOX, 1.0, 1).unwrap();
    let ((w, h), px) = (r.size(), raster::draw(&r));
    let k = (h as usize / 2 * w as usize + w as usize / 2) * 4;
    [0, 1, 2, 3].map(|c| px[k + c])
}

#[test]
fn a_view_draws_them_in_their_colors_with_no_highlight() {
    let v = ball(24, 8.0);
    let mut view = View3d::new(Camera::look_at([0.0, 0.0, 30.0], [0.0; 3]));
    // Lit from the eye, where a ball would have its highlight, so all of its own color.
    view.record(|d| {
        d.light([0.0, 0.0, 1.0]).voxels(&v);
    });
    assert!(matches!(view.shapes()[0].geometry, Geometry::Model { .. }));
    let got = middle(&view);
    let want = unpack(pack(GRASS)).map(|c| (c * 255.0) as u8);
    assert!((0..4).all(|k| got[k].abs_diff(want[k]) <= 4), "{got:?} for {want:?}");
    // Turned away it's dark.
    view.record(|d| {
        d.light([0.0, 0.0, -1.0]).voxels(&v);
    });
    assert!(middle(&view)[1] < want[1] / 2);
}

#[test]
fn a_ray_through_a_point_goes_where_the_camera_draws_it() {
    let view = View3d::new(Camera::orbit([1.0, 2.0, 3.0], 35.0, 40.0, 25.0));
    let content = Rect {
        x: 30.0,
        y: 10.0,
        w: 300.0,
        h: 200.0,
    };
    for p in [[1.0, 2.0, 3.0], [4.0, 0.0, 1.0], [-3.0, 5.0, 6.0]] {
        let [eye, way] = view.ray(content, view.project(content, p).unwrap()).unwrap();
        let to = sub(p, eye);
        let off = sub(to, scale(way, dot(to, way)));
        assert!(dot(off, off).sqrt() < 1e-2, "{p:?} is {off:?} off");
    }
}
