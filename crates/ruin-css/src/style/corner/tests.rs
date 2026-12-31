
use super::*;

#[test]
fn two_radii_go_in_one_number_and_come_back() {
    for pair in [
        [30.0, 12.5],
        [0.03125, 255.0],
        [507.5, 0.03125],
        [1.0, 2.0],
        [1920.0, 120.5],
        [8000.0, 3.0],
        [32000.0, 16000.0],
    ] {
        let r = corner(pair);
        assert!(r < 0.0 && r.is_normal() && r != -1.0 && r != -2.0, "{pair:?} is {r}");
        assert_eq!(radii(r), pair);
    }
    // A circle's corner is its radius, whatever it is, and a corner without one of its radii is square.
    assert_eq!(corner([7.03, 7.03]), 7.03);
    assert_eq!(corner([7.0, 0.0]), 0.0);
    assert_eq!(corner([-1.0, 4.0]), 0.0);
    assert_eq!(radii(0.0), [0.0; 2]);
    // Past the longest, the longest.
    assert_eq!(radii(corner([1e9, 64.0])), [32511.0, 64.0]);
}

#[test]
fn corners_grow_and_shrink_by_each_side() {
    assert_eq!(radii(grow(corner([20.0, 10.0]), [-4.0, -2.0])), [16.0, 8.0]);
    assert_eq!(grow(corner([20.0, 10.0]), [-4.0, -10.0]), 0.0);
    assert_eq!(radii(grow(8.0, [-4.0, -2.0])), [4.0, 6.0]);
    assert_eq!(grow(8.0, [-4.0, -4.0]), 4.0);
    assert_eq!(grow(0.0, [4.0, 4.0]), 0.0);
    assert_eq!(radii(scale(corner([20.0, 10.0]), 1.5)), [30.0, 15.0]);
    assert_eq!(
        (longest(corner([20.0, 10.0])), round(corner([20.0, 10.0]))),
        (20.0, 10.0)
    );
}

#[test]
fn corners_mix_radius_by_radius() {
    assert_eq!(mix(4.0, 8.0, 0.5), 6.0);
    assert_eq!(radii(mix(4.0, corner([8.0, 16.0]), 0.5)), [6.0, 10.0]);
    // `20px / 0` is square, and keeps its 20px on the way to a round corner.
    let [x, y] = radii(mix(animated([20.0, 0.0]), 20.0, 0.5));
    assert!(x == 20.0 && (y - 10.0).abs() < 0.02, "{x} {y}");
    assert_eq!(corner([20.0, 0.0]), 0.0);
}

#[test]
fn overlapping_corners_are_reduced_together() {
    // `border-radius: 50% / 60% 60% 40% 40%`, an egg, fits; twice as long down, everything is halved.
    let egg = |y: [f32; 4]| fit(y.map(|y| animated([50.0, y])), (100.0, 100.0)).map(radii);
    assert_eq!(
        egg([60.0, 60.0, 40.0, 40.0]),
        [[50.0, 60.0], [50.0, 60.0], [50.0, 40.0], [50.0, 40.0]]
    );
    assert_eq!(
        egg([120.0, 120.0, 80.0, 80.0]),
        [[25.0, 60.0], [25.0, 60.0], [25.0, 40.0], [25.0, 40.0]]
    );
    // A pill, and a corner rounder than half its box, which no neighbor reduces.
    assert_eq!(fit([9999.0; 4], (100.0, 20.0)), [10.0; 4]);
    let tab = fit([16.0, 16.0, 0.0, 0.0], (100.0, 20.0));
    assert!(tab[0] < 0.0 && tab[2] == 0.0);
    assert_eq!(radii(tab[0]), [16.0; 2]);
}
