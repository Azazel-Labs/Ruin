
use super::*;

/// A few rows to draw, as a hovered button's, are cut into thin bands, a few for each thread; a whole page
/// into bands of about [`PIXELS`].
#[test]
fn bands_are_shared_among_threads() {
    let (iw, ih, tasks) = (2560, 1440, 5);
    let rows = |rects: &[Region]| (PIXELS / iw).min(rows_each(rects, ih, tasks)).clamp(4, 64);
    let button = Region {
        x0: 100,
        y0: 200,
        x1: 400,
        y1: 264,
    };
    let moved = Region {
        y0: 600,
        y1: 664,
        ..button
    };
    assert_eq!(rows(&[button, moved]), 128 / (tasks * SHARE));
    assert_eq!(rows(&[button]), 4, "never thinner than 4 rows");
    assert_eq!(rows(&[Region::all(iw, ih)]), PIXELS / iw);
    assert_eq!(rows_each(&[], ih, tasks), 0);
}
