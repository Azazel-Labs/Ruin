
use super::*;

fn panel(degrees: f32) -> WorldPanel {
    bent(Bend::Y(degrees))
}

fn bent(bend: Bend) -> WorldPanel {
    WorldPanel {
        page: [800.0, 400.0],
        width: 2.0,
        bend,
    }
}

fn near(a: &[f32], b: &[f32], by: f32) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < by)
}

#[test]
fn a_curve_goes_around_its_reader() {
    let edge = |curve| panel(curve).place([800.0, 200.0]);
    assert_eq!(edge(0.0), ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]));
    // Half around: a half circle whose edges face each other, as far toward the reader as it's deep.
    let r = 2.0 / std::f32::consts::PI;
    for (curve, x) in [(180.0, -1.0), (-180.0, 1.0)] {
        let (at, faces) = edge(curve);
        assert!(near(&at, &[r, 0.0, -x * r], 1e-5), "{at:?}");
        assert!(near(&faces, &[x, 0.0, 0.0], 1e-5), "{faces:?}");
    }
}

#[test]
fn one_about_x_brings_its_top_and_bottom_nearer() {
    let r = 1.0 / std::f32::consts::PI;
    for (degrees, y) in [(180.0, -1.0), (-180.0, 1.0)] {
        let (at, faces) = bent(Bend::X(degrees)).place([600.0, 0.0]);
        assert!(near(&at, &[0.5, r, -y * r], 1e-5), "{at:?}");
        assert!(near(&faces, &[0.0, y, 0.0], 1e-5), "{faces:?}");
    }
}

#[test]
fn a_dome_brings_every_edge_nearer() {
    let r = 2.0 / std::f32::consts::PI;
    for (degrees, z) in [(180.0, r), (-180.0, -r)] {
        let dome = bent(Bend::Dome(degrees));
        assert_eq!(dome.place([400.0, 200.0]), ([0.0; 3], [0.0, 0.0, 1.0]));
        // The middle of its side is a quarter around, and that of its top, half as far, an eighth.
        let (at, faces) = dome.place([800.0, 200.0]);
        assert!(near(&at, &[r, 0.0, z], 1e-5), "{at:?}");
        assert!(near(&faces, &[-z / r, 0.0, 0.0], 1e-5), "{faces:?}");
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let (at, _) = dome.place([400.0, 0.0]);
        assert!(near(&at, &[0.0, r * half, z * (1.0 - half)], 1e-5), "{at:?}");
    }
}

#[test]
fn a_ray_finds_the_point_it_goes_to() {
    let eye = [0.4, 0.3, 2.5];
    for curve in [0.0, 70.0, -70.0]
        .into_iter()
        .flat_map(|a| [Bend::Y(a), Bend::X(a), Bend::Dome(a)])
    {
        let panel = bent(curve);
        for point in [[5.0, 5.0], [400.0, 200.0], [700.0, 390.0]] {
            let (to, _) = panel.place(point);
            let along: [f32; 3] = std::array::from_fn(|i| (to[i] - eye[i]) * 0.5);
            let (found, far) = panel.trace(eye, along).expect("it's in front");
            assert!(near(&found, &point, 0.01), "{found:?} for {point:?} bent {curve:?}");
            assert!((far - 2.0).abs() < 1e-4);
            assert_eq!(panel.follow(eye, along), found);
        }
    }
}

#[test]
fn only_the_front_is_met() {
    let flat = panel(0.0);
    assert_eq!(
        flat.trace([0.0, 0.0, 3.0], [0.0, 0.0, -1.0]),
        Some(([400.0, 200.0], 3.0))
    );
    for (from, along) in [(-3.0, 1.0), (3.0, 1.0)] {
        assert_eq!(flat.trace([0.0, 0.0, from], [0.0, 0.0, along]), None);
    }
    // Through the back of a page that goes most of the way around, to the front on its other side.
    let round = panel(300.0);
    let (point, _) = round.trace([0.0, 0.0, 3.0], [0.1, 0.0, -1.0]).expect("it's open there");
    assert!((point[0] - 400.0).abs() < 200.0);
    assert_eq!(round.trace([0.0, 0.0, -3.0], [0.0, 0.0, 1.0]), None);
}

/// The ray nearest to one that misses a bend is told of the way it left by, up and to the side as well.
#[test]
fn a_drag_goes_on_past_the_edges_of_a_dome_and_one_about_x() {
    let on = |bend: Bend, way: [f32; 2]| {
        let panel = bent(bend);
        let mut last = 0.0;
        for step in 1..60 {
            let (out, z) = (step as f32 * 0.02).sin_cos();
            let [x, y] = panel.follow([0.0, 0.0, 3.0], [way[0] * out, -way[1] * out, -z]);
            let [x, y] = [x - 400.0, y - 200.0];
            let far = x * way[0] + y * way[1];
            assert!(far > last, "{far} after {last}, step {step}, {bend:?} {way:?}");
            if let Bend::Dome(_) = bend {
                // Straight on.
                assert!((x * way[1] - y * way[0]).abs() < 1e-2, "{x} {y} {bend:?} {way:?}");
            }
            last = far;
        }
    };
    for degrees in [40.0, 90.0, -40.0, -90.0] {
        on(Bend::X(degrees), [0.0, 1.0]);
        on(Bend::X(degrees), [0.0, -1.0]);
        for way in [[1.0, 0.0], [0.0, 1.0], [-0.6, 0.8]] {
            on(Bend::Dome(degrees), way);
        }
    }
}

/// A slider that's dragged past the page's edge doesn't come back.
#[test]
fn a_drag_goes_on_past_the_edges() {
    for curve in [0.0, 40.0, 90.0, -40.0, -90.0, -170.0] {
        let panel = panel(curve);
        let mut last = 400.0;
        for step in 1..70 {
            let (x, z) = (step as f32 * 0.02).sin_cos();
            let [found, y] = panel.follow([0.0, 0.0, 3.0], [x, 0.0, -z]);
            assert!(found > last, "{found} after {last}, step {step}, bent {curve}");
            assert!((y - 200.0).abs() < 1e-3);
            last = found;
        }
        assert!(last > 900.0, "{last} bent {curve}");
    }
}
