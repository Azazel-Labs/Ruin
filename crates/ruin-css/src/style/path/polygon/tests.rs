
use super::*;

const SQUARE: [[f32; 2]; 4] = [[0.0, 0.0], [100.0, 0.0], [100.0, 100.0], [0.0, 100.0]];

#[test]
fn a_squares_corners_are_arcs_as_long_as_there_is_room() {
    let text = |round: f32| {
        let p = PathNumbers::polygon(&SQUARE, round);
        PathNumbers::text(&p.commands, &p.numbers)
    };
    let same = PathNumbers::parse(
        "M0 20A20 20 0 0 1 20 0L80 0A20 20 0 0 1 100 20L100 80A20 20 0 0 1 80 100L20 100A20 20 0 0 1 0 80Z",
    );
    let near = |a: &PathNumbers, b: &PathNumbers| {
        assert_eq!(a.commands, b.commands);
        for (x, y) in a.numbers.iter().zip(&b.numbers) {
            assert!((x - y).abs() < 1.0e-3, "{a:?} {b:?}");
        }
    };
    near(&PathNumbers::polygon(&SQUARE, 20.0), &same.unwrap());
    // Past half a side, the circle that fits.
    near(
        &PathNumbers::polygon(&SQUARE, 9999.0),
        &PathNumbers::polygon(&SQUARE, 50.0),
    );
    // Turned the other way, its arcs turn too.
    let turned: Vec<_> = SQUARE.into_iter().rev().collect();
    let arcs = PathNumbers::polygon(&turned, 20.0);
    assert_eq!(arcs.numbers[6], 0.0, "{}", text(20.0));
}

#[test]
fn points_that_make_no_corner_are_only_points() {
    let numbers = |points: &[[f32; 2]]| {
        let p = PathNumbers::polygon(points, 5.0);
        assert!(p.numbers.iter().all(|v| v.is_finite()), "{p:?}");
        String::from_utf8(p.commands).unwrap()
    };
    assert_eq!(numbers(&[]), "");
    assert_eq!(numbers(&[[3.0, 4.0]; 5]), "MZ");
    assert_eq!(numbers(&[[0.0, 0.0], [9.0, 0.0]]), "MLZ");
    // The second is on a side, the last folds back on itself.
    assert_eq!(
        numbers(&[[0.0, 0.0], [20.0, 0.0], [40.0, 0.0], [40.0, 40.0]]),
        "MALLALAZ"
    );
    assert_eq!(numbers(&[[0.0, 0.0], [40.0, 0.0], [20.0, 0.0]]), "MLLZ");
}
