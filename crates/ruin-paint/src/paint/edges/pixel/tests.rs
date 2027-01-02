use super::*;
use crate::paint::cpu::local;
use crate::paint::vector::{IDENTITY, Stroke, parse_path_data};

/// A row's pixels are covered as each is by itself, to the bit, whichever of them are worked out: shapes big and small,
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
                for y in 0..200 {
                    for x0 in (0..320).step_by(64) {
                        let mut row = [9.0; 64];
                        coverage_row(&prog.stops, |i| local(&xf, x0 + i, y), xf.axes(x0, y), &mut row);
                        for (i, v) in row.iter().enumerate() {
                            let own = coverage(&prog.stops, local(&xf, x0 + i, y), xf.axes(x0 + i, y));
                            let at = (x0 + i, y);
                            assert_eq!(
                                v.to_bits(),
                                own.to_bits(),
                                "{at:?} of {d} {style:?} {fwd:?}: {v}, {own}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Most of a big shape's pixels near its edges aren't worked out.
#[test]
fn a_row_works_out_few_pixels() {
    let path = parse_path_data("M10 20L300 30L280 190L20 180Z").0;
    let xf = Xf::new(IDENTITY);
    let prog = program(&path, &IDENTITY, &PathStyle::Fill(FillRule::NonZero), 1.0).unwrap();
    let (mut listed, mut near) = (0, 0);
    for y in 0..200 {
        for x in (0..320).step_by(8) {
            let p = vector::apply(&matrix(&prog.stops), local(&xf, x, y));
            if let Some(tile) = Tile::at(&prog.stops, p).filter(|t| t.alike(&prog.stops).is_none()) {
                let frame = Frame::new(&matrix(&prog.stops), p, xf.axes(x, y));
                listed += 8;
                near += (tile.near(&prog.stops, &frame, p, 1.0) & 255).count_ones();
            }
        }
    }
    assert!(near * 2 < listed, "{near} of {listed}");
}
