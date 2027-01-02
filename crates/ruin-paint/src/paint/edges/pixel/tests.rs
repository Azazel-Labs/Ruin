use super::*;
use crate::paint::cpu::local;
use crate::paint::vector::{IDENTITY, Stroke, parse_path_data};

/// A row's pixels are covered as each is by itself, to the bit, those between edges as the first of them: shapes big and small,
/// curved, thin, open, over themselves, and along the pixels' own centers, still, moved, scaled, mirrored and turned.
#[test]
fn a_row_is_covered_as_its_pixels_are() {
    let shapes = [
        "M10 20L300 30L280 190L20 180Z",
        "M10.5 20.5H300.5V100.5H10.5Z",
        "M150 5C290 5 290 195 150 195S10 5 150 5ZM150 60L100 150H200Z",
        "M5 5L290 190L5 190L290 5ZM50 5H50.4V190H50Z",
        "M0 100Q150 -100 300 100T600 100M20 60Q160 60.4 290 60",
        "M100 20Q100 190 101 190Q280 190 280 20Z",
        "M10 10L12 190L14 10L16 190L18 10L20 190L22 10Z",
    ];
    let through = [
        IDENTITY,
        [1.0, 0.0, 0.0, 1.0, 0.37, -3.5],
        [3.2, 0.0, 0.0, 3.2, -310.0, -120.0],
        [0.4, 0.0, 0.0, 1.7, 12.3, -20.7],
        [-1.0, 0.0, 0.0, 1.0, 300.0, 0.0],
        [0.8, 0.3, -0.3, 0.8, 30.0, 0.0],
    ];
    let styles = [
        PathStyle::Fill(FillRule::NonZero),
        PathStyle::Fill(FillRule::EvenOdd),
        PathStyle::Stroke(Stroke {
            width: 5.0,
            ..Stroke::default()
        }),
    ];
    for d in shapes {
        let path = parse_path_data(d).0;
        for fwd in through {
            let xf = Xf::new(fwd);
            for style in &styles {
                let bounds = bounds_through(&path, &IDENTITY).unwrap();
                let unit = unit_of(&xf, &IDENTITY, bounds).unwrap();
                let Some(prog) = program(&path, &IDENTITY, style, unit) else {
                    continue;
                };
                let flat = Flat::new(&prog.stops, xf.axes(0, 0));
                let upright = fwd[0] > 0.0 && fwd[1] == 0.0 && !matches!(style, PathStyle::Stroke(_));
                let rows = FillRows::new(flat);
                assert_eq!(rows.is_ok(), upright, "{fwd:?} {style:?}");
                let Ok(mut rows) = rows else { continue };
                // From the left of the page, and from within the shape.
                for (x0, y) in (0..200).flat_map(|y| [(0, y), (150, y)]) {
                    let covered = |x: usize| rows.flat.coverage(local(&xf, x, y));
                    let own = |x: usize| coverage(&prog.stops, local(&xf, x, y), xf.axes(x, y));
                    let first: Vec<f32> = (x0..320).map(covered).collect();
                    let near = rows.near(local(&xf, x0, y), 320 - x0).to_vec();
                    let mut from = x0;
                    for (x, v) in (x0..).zip(&first) {
                        let at = format!("({x}, {y}) of {d} {style:?} {fwd:?}");
                        assert_eq!(v.to_bits(), own(x).to_bits(), "{at}: {v}");
                        match near.iter().any(|r| r.contains(&(x - x0))) {
                            true => from = x + 1,
                            false => assert_eq!(*v, first[from - x0], "{at}: {v}, unlike ({from}, {y})"),
                        }
                    }
                }
            }
        }
    }
}

/// Few of a big shape's pixels are worked out: about as many as its edges pass.
#[test]
fn a_row_works_out_few_pixels() {
    let path = parse_path_data("M10 20L300 30L280 190L20 180Z").0;
    let xf = Xf::new(IDENTITY);
    let prog = program(&path, &IDENTITY, &PathStyle::Fill(FillRule::NonZero), 1.0).unwrap();
    let mut rows = FillRows::new(Flat::new(&prog.stops, xf.axes(0, 0)))
        .ok()
        .expect("upright");
    let mut near = 0;
    for y in 0..200 {
        near += rows.near(local(&xf, 0, y), 320).iter().map(Range::len).sum::<usize>();
    }
    assert!((900..3000).contains(&near), "{near} of {}", 320 * 200);
}
