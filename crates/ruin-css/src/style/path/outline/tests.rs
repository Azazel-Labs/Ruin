
use super::*;

#[test]
fn outlines_follow_their_curves() {
    let of = |d: &str| PathNumbers::parse(d).unwrap().outlines(0.05);
    assert_eq!(
        of("M0 0H10V10Z L5 5"),
        [
            vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]],
            vec![[0.0, 0.0], [5.0, 5.0]]
        ]
    );
    // Both halves of a circle, whichever way they're drawn, stay on it.
    for d in [
        "M0 50A50 50 0 0 1 100 50A50 50 0 0 1 0 50Z",
        "M0 50A9 9 0 1 0 100 50A9 9 0 1 0 0 50Z",
    ] {
        let points = &of(d)[0];
        assert!(points.len() > 20, "{} points", points.len());
        for w in points.windows(2) {
            let middle = lerp(w[0], w[1], 0.5);
            let r = (middle[0] - 50.0).hypot(middle[1] - 50.0);
            assert!((49.94..50.01).contains(&r), "{r}");
        }
        assert!(points.iter().any(|p| p[1] < 1.0) && points.iter().any(|p| p[1] > 99.0));
    }
    // Very many curves are fewer lines each.
    let many = of(&format!("M0 0{}", "A9 9 0 0 1 900 0A9 9 0 0 1 0 0".repeat(10_000)));
    assert!(many.iter().map(Vec::len).sum::<usize>() <= 2 * MOST_LINES);
    // A smooth curve mirrors the last one's control point: this is a symmetric wave.
    for d in ["M0 0C10 20 20 20 30 0S50 -20 60 0", "M0 0Q15 20 30 0T60 0"] {
        let points = &of(d)[0];
        let (low, high) = points
            .iter()
            .fold((0.0f32, 0.0f32), |(l, h), p| (l.min(p[1]), h.max(p[1])));
        assert!(high > 9.0 && (low + high).abs() < 0.1, "{low} {high}");
    }
}
