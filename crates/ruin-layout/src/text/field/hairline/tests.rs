
use crate::text::{FIELD_EM, OutlineSegment, sized_field};

/// How many texels the em of a letter with contours of these points, in texels, gets.
fn em(contours: &[&[[f32; 2]]]) -> f32 {
    let outline: Vec<Vec<_>> = contours
        .iter()
        .map(|p| {
            (0..p.len())
                .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % p.len()]].map(|q| q.map(|v| v / FIELD_EM))))
                .collect()
        })
        .collect();
    sized_field(&outline, 0.0, 0.0, FIELD_EM).1
}

#[test]
fn edges_of_any_height_cost_no_more_than_the_limit() {
    for tall in [1e4, 1e6, 6.4e7, 1e18, f64::INFINITY, f64::NAN] {
        for edge in [[0.0, 0.0, 0.5, tall], [0.5, tall, 0.0, 0.0], [0.0, -tall, 0.5, tall]] {
            let mut hits = Vec::new();
            let all = super::cross(&[edge; 8], &mut hits);
            assert!(hits.capacity() <= super::MOST_HITS, "{tall}: {}", hits.capacity());
            assert!(!all || hits.is_empty(), "{tall}");
        }
    }
    // Letters of a hundred ems, and of a million: fields of the size any has at most.
    for ems in [100.0, 1e6] {
        let tall = ems * FIELD_EM;
        let bar = [[0.0, 0.0], [0.5, 0.0], [0.5, tall], [0.0, tall]];
        assert!(em(&[&bar]) < 1024.0 / ems, "{ems}");
    }
}

#[test]
fn letters_with_hairlines_have_finer_fields() {
    let bar = |w: f32| em(&[&[[3.3, 0.0], [3.3 + w, 0.0], [3.3 + w, 40.0], [3.3, 40.0]]]);
    assert_eq!([bar(0.3), bar(0.9), bar(1.1), bar(9.0)], [128.0, 128.0, 64.0, 64.0]);
    // Lying down, and leaning.
    assert_eq!(em(&[&[[0.0, 5.2], [40.0, 5.2], [40.0, 6.0], [0.0, 6.0]]]), 128.0);
    assert_eq!(em(&[&[[0.0, 0.0], [0.8, 0.0], [20.8, 40.0], [20.0, 40.0]]]), 128.0);
    // A box drawn with a thin line, and one that's filled.
    let outer: &[[f32; 2]] = &[[0.0, 0.0], [30.0, 0.0], [30.0, 30.0], [0.0, 30.0]];
    let inner: &[[f32; 2]] = &[[0.7, 0.7], [0.7, 29.3], [29.3, 29.3], [29.3, 0.7]];
    assert_eq!([em(&[outer, inner]), em(&[outer])], [128.0, 64.0]);
    // A corner's tip is thin, but not for long.
    assert_eq!(em(&[&[[0.0, 0.0], [30.0, 0.0], [15.0, 40.0]]]), 64.0);
}
