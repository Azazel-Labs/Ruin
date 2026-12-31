
use super::*;

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn grouping_properties_flatten_preserve_3d() {
    let kept = ComputedStyle {
        transform_style: TransformStyle::Preserve3d,
        ..ComputedStyle::default()
    };
    assert!(kept.preserves_3d());
    assert!(!ComputedStyle::default().preserves_3d());
    let flattened = [
        ComputedStyle {
            opacity: 0.5,
            ..kept.clone()
        },
        ComputedStyle {
            isolation: Isolation::Isolate,
            ..kept.clone()
        },
        ComputedStyle {
            overflow_x: crate::style::computed::Overflow::Hidden,
            overflow_y: crate::style::computed::Overflow::Hidden,
            ..kept.clone()
        },
    ];
    for s in flattened {
        assert!(!s.preserves_3d());
    }
}

#[test]
fn turning_about_y_shows_the_back_half_way_round() {
    assert!(!back_facing(&rotate(0.0, 1.0, 0.0, 30.0)));
    assert!(back_facing(&rotate(0.0, 1.0, 0.0, 120.0)));
    assert!(back_facing(&mul(
        &perspective(Some(500.0)),
        &rotate(0.0, 1.0, 0.0, 180.0)
    )));
    // A mirror isn't a turn: its front still faces the viewer.
    assert!(!back_facing(&scale(-1.0, 1.0, 1.0)));
}

#[test]
fn a_turn_about_z_is_rotate() {
    let m = rotate(0.0, 0.0, 1.0, 90.0);
    let p = as_2d(&flatten(&m)).expect("2D");
    // rotate(90deg) takes x to y.
    assert!(close(p[0], 0.0) && close(p[1], 1.0) && close(p[2], -1.0) && close(p[3], 0.0));
}

#[test]
fn perspective_shrinks_what_turns_away() {
    // rotateY(60deg) under perspective(100px): x = 50 goes back 43.3 px, so it's drawn nearer the middle
    // than without the eye (25).
    let m = mul(&perspective(Some(100.0)), &rotate(0.0, 1.0, 0.0, 60.0));
    let p = flatten(&m);
    let w = p[6] * 50.0 + p[8];
    let x = (p[0] * 50.0 + p[4]) / w;
    assert!(x > 0.0 && x < 25.0, "{x}");
    assert!(as_2d(&p).is_none());
    // Without perspective, the same turn is a squeeze.
    assert!(as_2d(&flatten(&rotate(0.0, 1.0, 0.0, 60.0))).is_some());
}
