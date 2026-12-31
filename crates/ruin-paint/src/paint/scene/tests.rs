
use super::*;

fn plane(i: u32, m: M4, extent: [f32; 4]) -> ScenePlane {
    ScenePlane {
        i,
        m,
        extends: false,
        shown: true,
        extent,
        hollow: false,
    }
}

fn sorted(planes: Vec<ScenePlane>) -> Scene {
    let mut planes = planes;
    let mut polys = Vec::new();
    for (k, p) in planes.iter_mut().enumerate() {
        let poly = seen(p);
        p.shown = poly.is_some();
        if let Some(points) = poly {
            polys.push(Poly {
                plane: k as u32,
                points,
                cuts: Vec::new(),
            });
        }
    }
    let mut pieces = Vec::new();
    order(&planes, polys, &mut pieces, &mut MAX_PIECES.clone());
    Scene { planes, pieces }
}

/// Seen from 800 px in front of (100, 100).
fn eye(m: &M4) -> M4 {
    crate::style::transition::placed([0.0; 4], [100.0, 100.0, 800.0], m)
}

#[test]
fn nearer_planes_draw_later_whatever_their_order() {
    let near = plane(0, eye(&t3::translate(0.0, 0.0, 50.0)), [0.0, 0.0, 200.0, 200.0]);
    let far = plane(1, eye(&t3::translate(0.0, 0.0, -50.0)), [0.0, 0.0, 200.0, 200.0]);
    let s = sorted(vec![near, far]);
    let order: Vec<u32> = s.pieces.iter().map(|p| p.plane).collect();
    assert_eq!(order, [1, 0]);
    assert!(s.pieces.iter().all(|p| p.cuts.is_empty()));
}

#[test]
fn coplanar_planes_keep_the_boxes_order() {
    let a = plane(0, eye(&t3::rotate(0.0, 1.0, 0.0, 30.0)), [0.0, 0.0, 200.0, 200.0]);
    let b = plane(1, eye(&t3::rotate(0.0, 1.0, 0.0, 30.0)), [50.0, 50.0, 100.0, 100.0]);
    let s = sorted(vec![a.clone(), b.clone()]);
    assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
    let s = sorted(vec![b, a]);
    assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
}

#[test]
fn crossing_planes_are_cut_and_drawn_either_side() {
    // One flat, one turned about the vertical through the middle: each half of the flat one is on one side.
    let flat = plane(0, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0]);
    let turned = plane(
        1,
        eye(&crate::style::transition::placed(
            [100.0, 100.0, 100.0, 100.0],
            [0.0; 3],
            &t3::rotate(0.0, 1.0, 0.0, 60.0),
        )),
        [0.0, 0.0, 200.0, 200.0],
    );
    let s = sorted(vec![flat, turned]);
    assert_eq!(s.pieces.len(), 3, "{:?}", s.pieces);
    // The flat one splits the turned one: its back half, then the flat one, then its front half.
    assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [1, 0, 1]);
    assert!(s.pieces[1].cuts.is_empty());
    // The two halves meet along x = 100 on the page.
    let (back, front) = (&s.pieces[0], &s.pieces[2]);
    assert_eq!(back.cuts.len(), 1);
    let hit = |k: usize, x: f32| s.at(k, [x, 100.0]).is_some();
    assert!(hit(0, 90.0) != hit(0, 110.0));
    assert!(hit(2, 90.0) != hit(2, 110.0));
    assert!(hit(0, 90.0) != hit(2, 90.0));
    assert!(!front.cuts.is_empty());
    // Each half's clip keeps its own side.
    for k in [0, 2] {
        let clip = s.cut_clip(k, (0.0, 0.0)).expect("a cut");
        let Some(ExactShape::Cut { points, edges }) = &clip.parts[0].exact else {
            panic!("a cut");
        };
        let inside = |x: f32| cpu::cut_coverage(points, *edges, x, 100.0) > 0.5;
        assert_eq!(inside(80.0), hit(k, 80.5), "piece {k}");
        assert_eq!(inside(120.0), hit(k, 120.5), "piece {k}");
    }
}

#[test]
fn nothing_is_cut_along_a_hollow_plane() {
    // As above, but the flat one draws nothing of its own: the turned one is drawn whole.
    let flat = ScenePlane {
        extends: true,
        hollow: true,
        ..plane(0, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0])
    };
    let turned = plane(
        1,
        eye(&crate::style::transition::placed(
            [100.0, 100.0, 100.0, 100.0],
            [0.0; 3],
            &t3::rotate(0.0, 1.0, 0.0, 60.0),
        )),
        [0.0, 0.0, 200.0, 200.0],
    );
    let s = sorted(vec![flat, turned.clone()]);
    assert_eq!(
        s.pieces.len(),
        3,
        "the hollow one is cut by the turned one: {:?}",
        s.pieces
    );
    assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1, 0]);
    assert!(s.pieces[1].cuts.is_empty(), "the turned one is whole");
    // Two hollow planes keep the boxes' order, cutting nothing.
    let hollow = |p: ScenePlane| ScenePlane { hollow: true, ..p };
    let s = sorted(vec![
        hollow(turned),
        hollow(plane(1, eye(&t3::IDENTITY), [0.0, 0.0, 200.0, 200.0])),
    ]);
    assert_eq!(s.pieces.iter().map(|p| p.plane).collect::<Vec<_>>(), [0, 1]);
    assert!(s.pieces.iter().all(|p| p.cuts.is_empty()));
}

#[test]
fn what_is_behind_the_eye_is_cut_away_before_sorting() {
    // Turned so its right side reaches past the eye.
    let m = eye(&crate::style::transition::placed(
        [100.0, 100.0, 100.0, 100.0],
        [0.0; 3],
        &t3::rotate(0.0, 1.0, 0.0, -80.0),
    ));
    let p = plane(0, m, [-4000.0, 0.0, 4000.0, 200.0]);
    let points = seen(&p).expect("partly seen");
    let mw = wide(&m);
    for q in &points {
        assert!(lift(&mw, q[0], q[1])[3] >= f64::from(vector::NEAR_W) - 1e-9);
    }
    // Wholly behind it: not seen.
    let behind = plane(1, eye(&t3::translate(0.0, 0.0, 900.0)), [0.0, 0.0, 200.0, 200.0]);
    assert!(seen(&behind).is_none());
}

#[test]
fn planes_seen_edge_on_or_turned_away_are_dropped() {
    let edge = plane(
        0,
        crate::style::transition::placed([100.0, 100.0, 100.0, 100.0], [0.0; 3], &t3::rotate(0.0, 1.0, 0.0, 90.0)),
        [0.0, 0.0, 200.0, 200.0],
    );
    assert!(seen(&edge).is_none());
    let away = ScenePlane {
        shown: false,
        ..plane(1, t3::IDENTITY, [0.0, 0.0, 10.0, 10.0])
    };
    assert!(sorted(vec![away]).pieces.is_empty());
}
