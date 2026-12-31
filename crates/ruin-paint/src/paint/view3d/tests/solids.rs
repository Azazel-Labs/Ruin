//! Round solids, outlines pulled up and meshes as wires: closed, the size they say, and nothing when there's nothing of them.

use std::f32::consts::PI;

use super::super::math::{cross, dot, sub, unit};
use super::*;

const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);
const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

/// How much room `mesh` takes up. Every triangle has an area and faces the way its corners are lit from, and it's closed: one that
/// isn't takes up more or less of it from somewhere else.
fn room(mesh: &Mesh) -> f32 {
    let from = |o: Vec3| -> f32 {
        let parts = mesh.triangles().iter().map(|t| {
            let [p, q, r] = t.map(|i| sub(mesh.points()[i as usize], o));
            dot(p, cross(q, r)) / 6.0
        });
        parts.sum()
    };
    for t in mesh.triangles() {
        let [p, q, r] = t.map(|i| mesh.points()[i as usize]);
        let face = unit(cross(sub(q, p), sub(r, p))).expect("every triangle has an area");
        for i in t {
            let n = mesh.normal(*i as usize).expect("every corner is lit");
            assert!(dot(n, face) > 0.9, "{n:?} isn't the way {face:?} faces");
        }
    }
    let here = from([0.0; 3]);
    for o in [[7.0, 0.0, 0.0], [0.0, 7.0, 0.0], [0.0, 0.0, 7.0]] {
        assert!((from(o) - here).abs() < 1e-2 * here.abs().max(0.1), "it's open");
    }
    here
}

#[track_caller]
fn takes_up(mesh: &Mesh, want: f32) {
    let got = room(mesh);
    assert!((got / want - 1.0).abs() < 0.02, "{got} isn't {want}");
}

/// What `f` draws, seen from straight ahead at 10 pixels a unit, is `w` by `h` units round the middle, all of it lines.
#[track_caller]
fn wires(w: f32, h: f32, f: impl FnOnce(&mut Draw3d<'_>)) -> usize {
    wires_in([-w / 2.0, -h / 2.0, w / 2.0, h / 2.0], f)
}

/// As [`wires`], for one from `x0`, `y0` to `x1`, `y1` with y up.
#[track_caller]
fn wires_in([x0, y0, x1, y1]: [f32; 4], f: impl FnOnce(&mut Draw3d<'_>)) -> usize {
    let look = Camera::look_at([0.0, 0.0, 100.0], [0.0; 3]).orthographic(20.0);
    let v = record(look, |d| {
        d.fill(BLUE).stroke(Stroke::px(1.0).color(RED)).pick(5);
        f(d);
    });
    let (x, y) = (BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0);
    let want = [x + x0 * 10.0, y - y1 * 10.0, x + x1 * 10.0, y - y0 * 10.0];
    let ink = shot(&v).ink();
    assert!(
        ink.iter().zip(want).all(|(a, b)| (a - b).abs() <= 1.6),
        "{ink:?} isn't {want:?}"
    );
    assert!((v.shapes().iter()).all(|s| s.fill.is_none() && s.stroke.is_some() && s.pick == Some(5)));
    v.shapes().len()
}

#[test]
fn a_wedge_is_closed_and_holds_what_it_draws() {
    let (at, way) = ([1.0, 2.0, 3.0], [2.0, 0.5, -1.0]);
    for across in [40.0f32, 90.0, 200.0, 360.0] {
        for near in [0.0f32, 1.5] {
            let whole = 4.0f32.powi(3) - near.powi(3);
            for high in [30.0f32, 120.0, 180.0] {
                let w = Wedge::ball(at, way, 4.0, across, high).near(near);
                let want = across.to_radians() * 2.0 * (high / 2.0).to_radians().sin() * whole / 3.0;
                takes_up(&Mesh::wedge(&w), want);
                holds(&w, want);
            }
            let w = Wedge::cylinder(at, way, 4.0, across, 2.5).near(near).up(X);
            let want = across.to_radians() / 2.0 * (16.0 - near * near) * 2.5;
            takes_up(&Mesh::wedge(&w), want);
            holds(&w, want);
        }
    }
    let w = Wedge::ball(at, way, 4.0, 90.0, 30.0);
    for none in [
        Wedge { way: [0.0; 3], ..w },
        Wedge { across_deg: 0.0, ..w },
        Wedge {
            across_deg: f32::NAN,
            ..w
        },
        Wedge {
            height: WedgeHeight::Degrees(-1.0),
            ..w
        },
        Wedge {
            height: WedgeHeight::Units(0.0),
            ..w
        },
        Wedge { reach: [4.0, 4.0], ..w },
        Wedge {
            reach: [-1.0, 4.0],
            ..w
        },
        Wedge {
            reach: [0.0, f32::INFINITY],
            ..w
        },
        Wedge { at: [f32::NAN; 3], ..w },
    ] {
        assert!(Mesh::wedge(&none).triangles().is_empty(), "{none:?}");
        assert!(!none.holds(at));
    }
}

/// `w` holds as many points of an even grid as fit in `want` cubic units.
#[track_caller]
fn holds(w: &Wedge, want: f32) {
    let step = 0.21;
    let along = |k: usize| (0..42).map(move |i| w.at[k] + (i as f32 - 20.7) * step);
    let mut count = 0;
    for x in along(0) {
        for y in along(1) {
            count += along(2).filter(|z| w.holds([x, y, *z])).count();
        }
    }
    let got = count as f32 * step * step * step;
    assert!((got / want - 1.0).abs() < 0.06, "it holds {got}, not {want}: {w:?}");
}

#[test]
fn a_donut_a_stretched_ball_half_a_ball_and_an_arrow_are_closed_and_the_right_size() {
    let (at, way) = ([1.0, 2.0, 3.0], [2.0, 3.0, 6.0]);
    let donut = Torus::new(at, way, 3.0, 0.5);
    for sweep in [360.0f32, 720.0, 200.0, 45.0, -90.0] {
        let want = sweep.abs().min(360.0).to_radians() * PI * 3.0 * 0.25;
        for from in [X, way, [0.0; 3]] {
            takes_up(&Mesh::torus(&donut.part(from, sweep)), want);
        }
    }
    let place = Transform::translate(at).rotate(way, 50.0);
    for size in [[2.0, 1.0, 1.5], [1.0; 3], [-1.0, 2.0, 1.0]] {
        let want = 4.0 / 3.0 * PI * size.iter().product::<f32>().abs();
        takes_up(&Mesh::ellipsoid(&place.scale3(size)), want);
    }
    takes_up(&Mesh::half_sphere(at, way, 2.0), 2.0 / 3.0 * PI * 8.0);
    // 7 long: a head of 2 and a shaft of 5, then one all of whose length its head would take.
    let to = [3.0, 5.0, 9.0];
    for (r, head) in [(0.4f32, 2.0), (2.0, 4.2)] {
        let want = PI * r * r * (7.0 - head) + PI / 3.0 * (2.2 * r).powi(2) * head;
        takes_up(&Mesh::solid_arrow(at, to, r), want);
    }
    for none in [
        Mesh::torus(&Torus::new(at, [0.0; 3], 3.0, 0.5)),
        Mesh::torus(&Torus::new(at, way, 0.0, 0.5)),
        Mesh::torus(&Torus::new(at, way, 3.0, f32::NAN)),
        Mesh::torus(&donut.part(X, 0.0)),
        Mesh::ellipsoid(&place.scale3([1.0, 0.0, 1.0])),
        Mesh::ellipsoid(&place.scale3([1.0, f32::NAN, 1.0])),
        Mesh::half_sphere(at, [0.0; 3], 1.0),
        Mesh::half_sphere(at, way, -1.0),
        Mesh::solid_arrow(at, at, 1.0),
        Mesh::solid_arrow(at, to, 0.0),
    ] {
        assert!(none.triangles().is_empty());
    }
}

#[test]
fn an_outline_is_pulled_up_whichever_way_it_goes_round_and_with_dents() {
    let floor = |p: &[[f32; 2]]| -> Vec<Vec3> { p.iter().map(|[x, z]| [*x, 1.0, *z]).collect() };
    let l = floor(&[[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, 2.0], [2.0, 5.0], [0.0, 5.0]]);
    let star: Vec<[f32; 2]> = (0..14)
        .map(|i| {
            let (s, c) = (i as f32 * PI / 7.0).sin_cos();
            let r = [3.0, 1.0][i % 2];
            [c * r, s * r]
        })
        .collect();
    let spiral: Vec<[f32; 2]> = {
        let arm = |i: usize, out: f32| {
            let t = i as f32 * 0.3;
            let (s, c) = t.sin_cos();
            [c * (t * 0.3 + out), s * (t * 0.3 + out)]
        };
        (0..40)
            .map(|i| arm(i, 1.0))
            .chain((0..40).rev().map(|i| arm(i, 1.8)))
            .collect()
    };
    // Twice the area each goes round.
    let twice = |p: &[Vec3]| -> f32 {
        let n = p.len();
        (0..n)
            .map(|i| p[i][0] * p[(i + 1) % n][2] - p[(i + 1) % n][0] * p[i][2])
            .sum::<f32>()
            .abs()
    };
    for outline in [l.clone(), floor(&star), floor(&spiral)] {
        let area = twice(&outline) / 2.0;
        let back: Vec<Vec3> = outline.iter().rev().copied().collect();
        // Corners at heights of their own, one of them twice, and the first again at the end.
        let mut bumpy: Vec<Vec3> = outline.iter().map(|p| [p[0], p[1] + 0.1 * p[0], p[2]]).collect();
        bumpy.insert(1, bumpy[1]);
        bumpy.push(bumpy[0]);
        for outline in [outline, back, bumpy] {
            takes_up(&Mesh::prism(&outline, [0.0, 3.0, 0.0]), area * 3.0);
            takes_up(&Mesh::prism(&outline, [0.0, -3.0, 0.0]), area * 3.0);
        }
        // Leaning over, it's as high.
        takes_up(&Mesh::prism(&l, [1.0, 3.0, 0.5]), 14.0 * 3.0);
    }
    let up = Y;
    for none in [
        Mesh::prism(&l[..2], up),
        Mesh::prism(&[], up),
        Mesh::prism(&[l[0], l[0], l[0]], up),
        Mesh::prism(&[[0.0; 3], X, [2.0, 0.0, 0.0]], up),
        Mesh::prism(&l, [0.0; 3]),
        Mesh::prism(&l, [f32::NAN; 3]),
        Mesh::prism(&[l[0], l[1], [f32::NAN; 3]], up),
    ] {
        assert!(none.triangles().is_empty());
    }
    // One that crosses itself has to end, whatever it fills.
    Mesh::prism(&floor(&[[0.0, 0.0], [2.0, 2.0], [2.0, 0.0], [0.0, 2.0]]), up);
}

#[test]
fn a_mesh_as_wires_has_each_edge_once_and_leaves_out_flat_ones() {
    let count = |lines: &[Vec<Vec3>]| lines.iter().map(|l| l.len() - 1).sum::<usize>();
    let chest = Mesh::cut_pyramid([0.0; 3], Y, [[2.0, 1.0]; 2], X);
    assert_eq!(count(&chest.edges(20.0)), 12);
    // One more across each side.
    assert_eq!(count(&chest.edges(0.0)), 18);
    // It takes at least 4 lines to go over a box's 12 edges.
    assert!(chest.edges(20.0).len() <= 6, "{}", chest.edges(20.0).len());
    // Smooth all round, it has none, and an open one its border, in one line that closes.
    assert!(Mesh::ellipsoid(&Transform::IDENTITY).edges(20.0).is_empty());
    let sheet = Mesh::sheet([6, 4], |u, v| [u * 6.0, 0.0, v * 4.0]);
    let border = sheet.edges(20.0);
    assert_eq!((border.len(), count(&border)), (1, 20));
    assert_eq!(border[0].first(), border[0].last());
    // Where a triangle faces the other way than the one beside it, they're as flat.
    let turned = Mesh::new(vec![[0.0; 3], X, [1.0, 1.0, 0.0], Y], vec![[0, 1, 2], [0, 3, 2]]);
    assert_eq!(count(&turned.edges(20.0)), 4);
    assert!(Mesh::default().edges(0.0).is_empty());

    let place = Transform::translate([0.0, -2.0, 0.0]).scale3([3.0, 4.0, 1.0]);
    wires(6.0, 4.0, |d| _ = d.wire_mesh(&chest, &place, 20.0));
}

#[test]
fn the_edges_of_solids_are_lines_of_the_right_size() {
    let low = [0.0, -2.0, 0.0];
    let stood = Torus::new([0.0; 3], Z, 3.0, 0.5);
    wires(7.0, 7.0, |d| _ = d.wire_torus(&stood));
    wires_in([0.0, 0.0, 3.5, 3.5], |d| _ = d.wire_torus(&stood.part(X, 90.0)));
    wires(6.0, 2.0, |d| {
        _ = d.wire_ellipsoid(&Transform::IDENTITY.scale3([3.0, 1.0, 2.0]))
    });
    wires_in([-3.0, -2.0, 3.0, 1.0], |d| _ = d.wire_half_sphere(low, Y, 3.0));
    wires_in([-1.1, -2.0, 1.1, 5.0], |d| _ = d.wire_arrow(low, [0.0, 5.0, 0.0], 0.5));
    let floor = [
        [-2.0, -1.0, 1.0],
        [2.0, -1.0, 1.0],
        [2.0, -1.0, -1.0],
        [-2.0, -1.0, -1.0],
    ];
    assert_eq!(wires(4.0, 2.0, |d| _ = d.wire_prism(&floor, [0.0, 2.0, 0.0])), 2 + 4);
    // To the right, out to 4: from its middle to each side by the sine of half its angle.
    let across = Wedge::cylinder([0.0; 3], X, 4.0, 60.0, 3.0);
    wires_in([0.0, -1.5, 4.0, 1.5], |d| _ = d.wire_wedge(&across));
    let ball = Wedge::ball([0.0; 3], X, 4.0, 40.0, 60.0);
    wires_in([0.0, -2.0, 4.0, 2.0], |d| _ = d.wire_wedge(&ball));
    wires_in([1.0 * 0.75, -2.0, 4.0, 2.0], |d| _ = d.wire_wedge(&ball.near(1.0)));
    wires(8.0, 8.0, |d| {
        _ = d.wire_wedge(&Wedge::ball([0.0; 3], X, 4.0, 360.0, 180.0))
    });
    // All the way round there's no edge from its middle.
    let round = Wedge::cylinder([0.0; 3], X, 4.0, 360.0, 3.0);
    assert_eq!(wires(8.0, 3.0, |d| _ = d.wire_wedge(&round)), 2 + 4);
}

#[test]
fn solids_are_filled_and_picked() {
    let look = Camera::look_at([0.0, 0.0, 100.0], [0.0; 3]).orthographic(20.0);
    let v = record(look, |d| {
        d.fill(BLUE);
        d.pick(1).torus(&Torus::new([-5.0, 3.0, 0.0], Z, 2.0, 0.5));
        d.pick(2)
            .wedge(&Wedge::cylinder([0.0, 3.0, 0.0], X, 3.0, 90.0, 2.0).up(Z));
        d.pick(3).half_sphere([6.0, 2.0, 0.0], Y, 2.0);
        d.pick(4).solid_arrow([-7.0, -4.0, 0.0], [-3.0, -4.0, 0.0], 0.4);
        d.pick(5)
            .ellipsoid(&Transform::translate([1.0, -4.0, 0.0]).scale3([2.0, 1.0, 1.0]));
        d.pick(6).prism(
            &[[5.0, -5.0, 0.0], [7.0, -5.0, 0.0], [6.0, -5.0, -2.0]],
            [0.0, 2.0, 0.0],
        );
        // Nothing to draw.
        d.solid_arrow([0.0; 3], [0.0; 3], 1.0);
        d.wire_arrow([0.0; 3], [0.0; 3], 1.0);
        d.wire_wedge(&Wedge::ball([0.0; 3], X, 0.0, 90.0, 90.0));
    });
    assert_eq!(v.shapes().len(), 6);
    let (x, y) = (BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0);
    for (at, id) in [
        ([-3.0, 3.0], Some(1)),
        ([-5.0, 3.0], None),
        ([2.0, 3.5], Some(2)),
        ([-1.0, 3.0], None),
        ([1.0, 5.0], None),
        ([6.0, 3.0], Some(3)),
        ([6.0, 1.5], None),
        ([-6.5, -4.0], Some(4)),
        ([-6.5, -4.7], None),
        ([-4.7, -4.7], Some(4)),
        ([2.5, -4.0], Some(5)),
        ([1.0, -2.7], None),
        ([6.0, -4.0], Some(6)),
    ] {
        assert_eq!(v.pick(BOX, [x + at[0] * 10.0, y - at[1] * 10.0], 0.0), id, "{at:?}");
    }
}
