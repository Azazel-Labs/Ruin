//! What's from many points, and from land.

use super::super::super::math::{add, distance, dot, length, scale, sub, unit};
use super::super::super::render3d::Frame3d;
use super::super::super::tests::{BOX, RED, record, shot, with_text};
use super::super::super::{Camera, Color, Geometry, Mesh, Transform, World};
use super::super::rulers::Mark;
use super::super::*;
use super::near;

/// Points all round the middle, as thick as a bell each way: `wide` standard deviations along x, y and z.
fn cloud(many: usize, wide: Vec3) -> Vec<Vec3> {
    let mut seed = 7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let mut bell = || (0..12).map(|_| next()).sum::<f32>() - 6.0;
    (0..many).map(|_| wide.map(|w| w * bell())).collect()
}

/// Whether each side of a triangle is a side of one other: it holds water.
fn closed(mesh: &Mesh) -> bool {
    let mut sides = std::collections::HashMap::new();
    // Points at one place, such as a tube's end and its side, are one.
    let mut places = std::collections::HashMap::new();
    let one: Vec<usize> = (mesh.points().iter().enumerate())
        .map(|(i, p)| *places.entry(p.map(|v| (v * 1e4).round() as i64)).or_insert(i))
        .collect();
    for t in mesh.triangles() {
        let t = t.map(|i| one[i as usize]);
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if a != b {
                *sides.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
    }
    !sides.is_empty() && sides.values().all(|n| n % 2 == 0)
}

#[test]
fn a_shell_is_where_the_amount_is() {
    let ball = Mesh::shell([[-2.0; 3], [2.0; 3]], [20, 24, 28], 1.2, |p| 3.0 - length(p));
    assert!(closed(&ball));
    for (i, p) in ball.points().iter().enumerate() {
        let n = ball.normal(i).unwrap();
        assert!((length(*p) - 1.8).abs() < 0.02, "{p:?}");
        assert!(dot(n, unit(*p).unwrap()) > 0.99, "it faces out");
    }
    assert!(
        Mesh::shell([[0.0; 3], [1.0; 3]], [8; 3], 2.0, |_| 1.0)
            .points()
            .is_empty(),
        "nowhere"
    );
    assert!(
        Mesh::shell([[0.0; 3], [f32::NAN; 3]], [8; 3], 2.0, |_| 1.0)
            .points()
            .is_empty()
    );
    // One that's cut by the box is open there.
    let half = Mesh::shell([[0.0, -2.0, -2.0], [2.0; 3]], [16; 3], 1.5, |p| 3.0 - length(p));
    assert!(!half.triangles().is_empty() && !closed(&half));
}

#[test]
fn shells_hold_the_share_they_were_asked_for() {
    let points = cloud(1500, [1.0, 0.5, 0.7]);
    let shells = Shells::new(&points, &[0.9, 0.5, 0.0]);
    let [half, most] = shells.shells() else {
        panic!("two of them")
    };
    assert_eq!((half.share, most.share), (0.5, 0.9), "the innermost first");
    assert_eq!(shells.between(), [most.density, half.density]);
    for shell in [half, most] {
        assert!(closed(&shell.mesh));
        // A ray out from each point crosses a shell it's in once, or three times.
        let held = points
            .iter()
            .filter(|p| {
                let mut from = **p;
                let mut crossed = 0;
                while let Some(hit) = shell.mesh.hit([from, [0.31, 0.93, 0.17]]) {
                    crossed += 1;
                    from = add(hit.at, scale([0.31, 0.93, 0.17], 1e-3));
                }
                crossed % 2 == 1
            })
            .count() as f32
            / points.len() as f32;
        assert!((held - shell.share).abs() < 0.02, "{held} of {}", shell.share);
    }
    assert!(Shells::new(&[], &[0.5]).shells().is_empty());
    assert_eq!(
        Shells::new(&[[1.0; 3]], &[0.5]).shells().len(),
        1,
        "one point has a ball round it"
    );
    assert!((Shells::with_reach(&points, &[0.5], 0.4).reach() - 0.4).abs() < 1e-6);
}

#[test]
fn a_spread_is_as_wide_and_turned_as_its_points() {
    let place = Transform::translate([3.0, 1.0, -2.0]).rotate([0.0, 0.0, 1.0], 30.0);
    let points: Vec<Vec3> = cloud(4000, [1.5, 0.4, 0.8]).into_iter().map(|p| place.put(p)).collect();
    let spread = Spread::of(&points).unwrap();
    assert!(distance(spread.middle, [3.0, 1.0, -2.0]) < 0.1);
    let long = spread.axes.map(length);
    assert!(
        (long[0] - 1.5).abs() < 0.06 && (long[1] - 0.8).abs() < 0.04 && (long[2] - 0.4).abs() < 0.02,
        "{long:?}"
    );
    let way = sub(place.put([1.0, 0.0, 0.0]), place.translate);
    assert!(dot(unit(spread.axes[0]).unwrap(), way).abs() > 0.998);
    // A bell's in three dimensions.
    assert!((spread.out(0.95) - 2.795).abs() < 0.01 && (spread.out(0.5) - 1.538).abs() < 0.01);
    for share in [0.5, 0.95] {
        let held = points.iter().filter(|p| spread.holds(**p, share)).count() as f32 / points.len() as f32;
        assert!((held - share).abs() < 0.02, "{held} of {share}");
    }
    // Flat and straight ones have two and one, and their own distances out.
    let flat = Spread::of(&cloud(2000, [1.0, 0.0, 1.0])).unwrap();
    assert_eq!(flat.axes[2], [0.0; 3]);
    assert!((flat.out(0.95) - 2.448).abs() < 0.01);
    let line = Spread::of(&cloud(2000, [1.0, 0.0, 0.0])).unwrap();
    assert!((line.out(0.95) - 1.96).abs() < 0.01);
    assert_eq!(
        (Spread::of(&[[1.0; 3]]), Spread::of(&[[1.0; 3]; 3]).unwrap().out(0.9)),
        (None, 0.0)
    );
}

#[test]
fn a_tube_is_closed_and_as_thick_as_it_says() {
    let bent = [
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [1.0, 1.0, 2.0],
    ];
    let tube = Mesh::tube(&bent, &[0.1], &[]);
    assert!(closed(&tube));
    let on = |p: Vec3| {
        let far = |[a, b]: [Vec3; 2]| {
            let t = dot(sub(p, a), sub(b, a)) / dot(sub(b, a), sub(b, a));
            distance(p, add(a, scale(sub(b, a), t.clamp(0.0, 1.0))))
        };
        [[bent[0], bent[1]], [bent[1], bent[3]], [bent[3], bent[4]]]
            .into_iter()
            .map(far)
            .fold(f32::MAX, f32::min)
    };
    assert!(
        tube.points().iter().all(|p| (0.095..0.145).contains(&on(*p))),
        "no thinner at its corners"
    );
    let grown = Mesh::tube(&[[0.0; 3], [0.0, 2.0, 0.0], [0.0, 3.0, 0.0]], &[0.1, 0.3], &[RED]);
    assert!(grown.points().iter().all(|p| {
        let want = if p[1] == 0.0 { 0.1 } else { 0.3 };
        (p[0].hypot(p[2]) - want).abs() < 1e-5
    }));
    for none in [&bent[..1], &[[1.0; 3], [1.0; 3]], &[]] {
        assert!(Mesh::tube(none, &[0.1], &[]).points().is_empty());
    }
    assert!(Mesh::tube(&bent, &[], &[]).points().is_empty());
}

#[test]
fn a_stream_stays_on_its_way() {
    // Round and round, as far out as it started.
    let whirl = |[x, _, z]: Vec3| [-z, 0.0, x];
    let space = [[-2.0; 3], [2.0; 3]];
    let round = Stream::follow(whirl, [1.5, 0.0, 0.0], space);
    assert_eq!(round.points.len(), 2400, "it never leaves");
    assert!(round.points.iter().all(|p| (length(*p) - 1.5).abs() < 0.01));
    assert!(round.speeds.iter().all(|v| (v - 1.5).abs() < 0.01));
    // Faster as it goes: it's thinner there, and still carries as much.
    let falls = Stream::follow(|[x, _, _]| [2.0 + x, 0.0, 0.0], [-1.0, 0.0, 0.0], space);
    assert!(falls.points.last().unwrap()[0] > 1.9);
    let scale = ColorScale::lines([1.0, 4.0]);
    let tube = falls.tube(0.1, &scale);
    let end = tube.points().iter().filter(|p| p[0] > 1.9).map(|p| p[1].hypot(p[2]));
    assert!((end.fold(0.0, f32::max) - 0.05).abs() < 0.002);
    let still = Stream::follow(|_| [0.0; 3], [0.0; 3], space);
    assert!(still.points.is_empty() && still.tube(0.1, &scale).points().is_empty());
}

#[test]
fn rulers_put_amounts_where_they_say() {
    let points = [[12.0, 34.0, 6.2], [40.0, 81.0, 1.1]];
    let rulers = Rulers::over(&points, [[-2.0, 0.0, -1.5], [2.0, 2.4, 1.5]]);
    assert_eq!(rulers.amounts, [[10.0, 30.0, 1.0], [40.0, 90.0, 7.0]]);
    assert!(near(rulers.at([10.0, 90.0, 4.0]), [-2.0, 2.4, 0.0]));
    assert!(near(rulers.amounts_at(rulers.at([22.0, 41.0, 3.0])), [22.0, 41.0, 3.0]));
}

#[test]
fn rulers_leave_open_the_side_they_are_seen_from() {
    let rulers =
        Rulers::new([[0.0; 3], [10.0, 100.0, 1.0]], [[-1.0, 0.0, -1.0], [1.0, 2.0, 1.0]]).names(["a", "b", "c"]);
    for (yaw, pitch) in [(30.0, 20.0), (120.0, 35.0), (-140.0, -20.0), (0.0, 0.0), (90.0, 89.0)] {
        for flat in [false, true] {
            let camera = Camera::orbit([0.0, 1.0, 0.0], yaw, pitch, 9.0);
            let camera = if flat { camera.orthographic(4.0) } else { camera };
            let view = with_text(camera, |d| {
                d.stroke(Stroke::px(1.0).color(RED)).rulers(&rulers, &camera);
                d.shadows(&rulers, &[[5.0, 50.0, 0.5], [5.0, 120.0, 0.5]], 0.05, &camera);
            });
            let far = |p: Vec3| distance(p, camera.eye);
            let middle = far([0.0, 1.0, 0.0]);
            let mut walls = 0;
            for shape in view.shapes() {
                // Each wall's middle is no nearer than the box's.
                if let Geometry::Polyline { points, closed: true } = &shape.geometry {
                    walls += 1;
                    let sum = points.iter().fold([0.0; 3], |a, p| add(a, *p));
                    assert!(far(scale(sum, 0.25)) > middle - 0.06, "{yaw} {pitch}");
                }
            }
            assert_eq!(walls, 3);
        }
    }
}

#[test]
fn what_rulers_say_is_never_on_top_of_itself() {
    let rulers = Rulers::new([[0.0; 3], [20.0, 80.0, 40.0]], [[-1.9, 0.0, -1.5], [1.9, 2.3, 1.5]])
        .names(["Range, m", "Damage", "Shots/s"]);
    // Nearer to along one of them, its own numbers are too close together to read at this size.
    for yaw in [28.0, 50.0, 118.0, -40.0, -130.0] {
        for pitch in [14.0, 20.0, 32.0] {
            let camera = Camera::orbit([0.0, 0.95, 0.0], yaw, pitch, 11.0).fov_deg(32.0);
            let axes = Frame3d::axes(&camera).unwrap();
            // Each one's box in a view 270 pixels high.
            let boxes: Vec<_> = rulers
                .marks(&camera, axes)
                .into_iter()
                .map(|m| {
                    let to = sub(m.at, camera.eye);
                    let focal = 135.0 / 16.0_f32.to_radians().tan() / dot(to, axes[2]);
                    let [w, h] = Mark::half(&m.text).map(|v| v * m.px);
                    let x = dot(to, axes[0]) * focal + m.off[0] * m.px;
                    let y = dot(to, axes[1]) * focal + (m.off[1] + 0.36) * m.px;
                    (m.text, x, y, w, h)
                })
                .collect();
            assert!(boxes.len() > 12);
            for (i, a) in boxes.iter().enumerate() {
                assert!(a.1.abs() + a.3 < 168.0, "{} leaves the view at {yaw} {pitch}", a.0);
                for b in &boxes[..i] {
                    let apart = (a.1 - b.1).abs() >= a.3 + b.3 || (a.2 - b.2).abs() >= a.4 + b.4;
                    assert!(apart, "{} is on {} at {yaw} {pitch}", a.0, b.0);
                }
            }
        }
    }
}

#[test]
fn land_is_dark_behind_a_hill() {
    // A ridge along z with the sun low to its left.
    let ridge = |x: f32, _: f32| 1.5 * (-(x * x) * 4.0).exp();
    let mut land = Terrain::new([[-4.0, -2.0], [4.0, 2.0]], [161, 21], ridge);
    land.sun = [-1.0, 0.5, 0.0];
    land.cover = Cover::Plain(Color::WHITE);
    let mesh = land.mesh();
    let at = |x: f32| {
        let i = ((x + 4.0) / 0.05).round() as usize;
        mesh.color(10 * 161 + i, Color::WHITE).g
    };
    assert!(
        at(1.5) < at(-1.5) * 0.65,
        "{} in its shadow, {} in the sun",
        at(1.5),
        at(-1.5)
    );
    // 1.5 high with the sun half as high as it's far: its shadow is over some 3 to its right.
    assert!((at(3.8) - at(-3.0)).abs() < 0.05, "{} past it", at(3.8));
    assert!((land.height(0.0, 0.3) - 1.5).abs() < 1e-3 && land.height(99.0, 0.0) < 1e-3);
    assert_eq!((land.points(), land.heights().len()), ([161, 21], 161 * 21));
}

#[test]
fn land_from_a_height_map() {
    let area = [[0.0, 0.0], [2.0, 1.0]];
    let land = Terrain::from_heights(area, 3, [0.0, 1.0, 2.0, 0.0, 1.0, 4.0]).unwrap();
    assert_eq!((land.points(), land.between()), ([3, 2], [0.0, 4.0]));
    assert_eq!((land.height(0.5, 0.0), land.height(2.0, 0.5)), (0.5, 3.0));
    for bad in [0, 1, 4, 5, 6] {
        assert!(Terrain::from_heights(area, bad, vec![0.0; 6]).is_none(), "{bad}");
    }
    // Lines of the same height, water, and all of it as one model.
    let mut land = Terrain::new([[-3.0, -3.0], [3.0, 3.0]], [40, 40], |x, z| 2.0 - (x * x + z * z) * 0.2);
    let dry = land.model();
    land.water = Some(1.0);
    let model = land.model();
    assert!(model != dry && !model.is_empty());
    let camera = Camera::orbit([0.0; 3], 0.0, 60.0, 12.0);
    let view = record(camera, |d| {
        d.model(&model);
    });
    let at = view.project(BOX, [2.7, 1.0, 2.7]).unwrap();
    let [r, _, b, _] = shot(&view).at(at[0], at[1]);
    assert!(b > r, "water over its corner");
}

#[test]
fn towers_are_as_high_as_there_is_much() {
    let bounds = [[0.0, 1.0, 0.0], [4.0, 5.0, 2.0]];
    let points = [
        [0.5, 0.0, 0.5],
        [0.6, 9.0, 0.5],
        [0.4, 0.0, 0.2],
        [0.5, 0.0, 0.9],
        [3.5, 0.0, 1.5],
        [9.0, 0.0, 0.5],
    ];
    let towers = Towers::count(&points, bounds, [4, 2]);
    assert_eq!(towers.amounts(), [4.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        (towers.most(), towers.amount([3, 1]), towers.amount([4, 0])),
        (Some(([0, 0], 4.0)), 1.0, 0.0)
    );
    assert_eq!(
        (towers.top([0, 0]), towers.top([3, 1])),
        ([0.5, 5.0, 0.5], [3.5, 2.0, 1.5])
    );
    // From above it's the one under, and from the side the first of them, or past them.
    assert_eq!(towers.hit([[3.5, 9.0, 1.5], [0.0, -1.0, 0.0]]), Some([3, 1]));
    assert_eq!(towers.hit([[-3.0, 1.5, 0.5], [1.0, 0.0, 0.0]]), Some([0, 0]));
    assert_eq!(towers.hit([[-3.0, 3.0, 1.5], [1.0, 0.0, 0.0]]), None);
    let view = record(Camera::orbit([2.0, 2.0, 1.0], 30.0, 30.0, 12.0), |d| {
        d.towers(&towers, &towers.scale());
    });
    assert_eq!(view.shapes().len(), 2, "none where there's nothing");
    let none = Towers::new(bounds, [2, 2], &[]);
    assert_eq!(
        (none.most(), none.hit([[0.5, 9.0, 0.5], [0.0, -1.0, 0.0]])),
        (None, None)
    );
}

#[test]
fn nothing_is_drawn_of_what_is_not_there() {
    let view = record(Camera::orbit([0.0; 3], 30.0, 30.0, 9.0), |d| {
        d.shells(&Shells::default(), &ColorScale::new([0.0, 1.0]));
        let still = Spread::of(&[[1.0; 3]; 4]).unwrap();
        d.spread(&still, 0.95);
        let flat = Rulers::new([[0.0; 3]; 2], [[0.0; 3], [1.0; 3]]);
        d.rulers(&flat, &Camera::orbit([0.0; 3], 30.0, 30.0, 9.0));
        d.sphere([0.0; 3], World(1.0));
    });
    assert_eq!(view.shapes().len(), 1);
}
