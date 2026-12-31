
use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

#[test]
fn a_line_is_read_from_any_side_and_held_at_its_ends() {
    let t = ControlTrack::Line {
        from: [0.0, 0.0, 0.0],
        to: [100.0, 0.0, 0.0],
    };
    let from = |x: f64, y: f64| [x, y, 200.0];
    assert!(close(t.at(from(25.0, 0.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 0.25));
    // Off to the side of it, past its end, and at an angle.
    assert!(close(t.at(from(25.0, 40.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 0.25));
    assert!(close(t.at(from(500.0, 0.0), [0.0, 0.0, -1.0], (0.0, 0.5)).0, 1.0));
    assert!(close(t.at([75.0, -300.0, 300.0], [0.0, 1.0, -1.0], (0.0, 0.5)).0, 0.75));
    // Looking away from it says nothing.
    assert_eq!(t.at(from(25.0, 0.0), [0.0, 0.0, 1.0], (0.4, 0.5)), (0.4, 0.5));
    assert_eq!(t.at(from(25.0, 0.0), [0.0; 3], (0.4, 0.5)), (0.4, 0.5));
}

#[test]
fn an_arc_seen_edge_on_stays_on_the_side_it_is_on() {
    // Half a turn from +x over the top to -x, seen along x: 0.25 and 0.75 are the same height.
    let t = ControlTrack::Arc {
        pivot: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        start: [10.0, 0.0, 0.0],
        degrees: 180.0,
    };
    let h = 10.0 * std::f64::consts::FRAC_1_SQRT_2;
    let look = |now: f32| t.at([10_000.0, h, 0.0], [-1.0, 0.0, 0.0], (now, 0.5)).0;
    assert!((look(0.1) - 0.25).abs() < 0.01, "{}", look(0.1));
    assert!((look(0.9) - 0.75).abs() < 0.01, "{}", look(0.9));
}

#[test]
fn an_arc_turns_the_other_way_for_negative_degrees() {
    let t = ControlTrack::Arc {
        pivot: [5.0, 5.0, 0.0],
        axis: [0.0, 0.0, 2.0],
        start: [10.0, 0.0, 0.0],
        degrees: -90.0,
    };
    let [x, y, z] = t.point((1.0, 0.5));
    assert!((x - 5.0).abs() < 1e-9 && (y + 5.0).abs() < 1e-9 && z == 0.0);
    // The ray through each place on it reads that place back.
    for i in 0..=10 {
        let at = i as f32 / 10.0;
        let [x, y, _] = t.point((at, 0.5));
        assert!(close(t.at([x, y, 90.0], [0.0, 0.0, -1.0], (0.0, 0.5)).0, at), "{at}");
    }
}

#[test]
fn a_pad_is_read_across_and_down_even_when_it_is_skewed() {
    let t = ControlTrack::Pad {
        corner: [0.0, 10.0, 0.0],
        across: [20.0, 0.0, 0.0],
        down: [5.0, -10.0, 0.0],
    };
    for at in [(0.0, 0.0), (0.3, 0.8), (1.0, 1.0)] {
        let [x, y, _] = t.point(at);
        let got = t.at([x, y, 30.0], [0.0, 0.0, -1.0], (0.5, 0.5));
        assert!(close(got.0, at.0) && close(got.1, at.1), "{got:?} for {at:?}");
    }
    // Along it, the ray never lands.
    assert_eq!(t.at([-50.0, 5.0, 0.0], [1.0, 0.0, 0.0], (0.5, 0.2)), (0.5, 0.2));
}
