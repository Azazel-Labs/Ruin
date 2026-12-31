
use super::*;

/// A square from 0 to 1, and a stem from 2 to 2.5 going down to -0.5.
fn shapes() -> Vec<Vec<OutlineSegment>> {
    let poly = |p: &[[f32; 2]]| {
        (0..p.len())
            .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % p.len()]]))
            .collect::<Vec<_>>()
    };
    vec![
        poly(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
        poly(&[[2.0, -0.5], [2.5, -0.5], [2.5, 1.0], [2.0, 1.0]]),
    ]
}

#[test]
fn a_band_below_the_baseline_crosses_only_the_descender() {
    let mut out = Vec::new();
    crossings(&shapes(), -0.2, -0.1, &mut out);
    assert_eq!(out, [[2.0, 2.5]]);
}

#[test]
fn a_band_inside_a_shape_crosses_its_whole_width() {
    let mut out = Vec::new();
    crossings(&shapes(), 0.4, 0.6, &mut out);
    assert_eq!(out, [[0.0, 1.0], [2.0, 2.5]]);
    crossings(&shapes(), 1.1, 1.2, &mut out);
    assert!(out.is_empty());
}
