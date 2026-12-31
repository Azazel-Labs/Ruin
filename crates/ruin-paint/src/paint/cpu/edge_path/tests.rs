
use super::*;
use crate::paint::vector::{IDENTITY, Stroke, parse_path_data};

/// The stretches a program's tiles reach hold every pixel it covers, moved and scaled, and leave most of a
/// chart's line's box out; through a turn there are none to skip by.
#[test]
fn the_pixels_skipped_are_those_nothing_covers() {
    let line = PathStyle::Stroke(Stroke {
        width: 3.0,
        ..Stroke::default()
    });
    let fill = PathStyle::Fill(FillRule::EvenOdd);
    let chart = "M10 200C100 -100 200 400 300 90S380 300 390 20";
    for (name, d, style, most) in [
        ("line", chart, &line, 30_000),
        ("ring", "M20 20H380V280H20ZM60 60H340V240H60Z", &fill, 80_000),
    ] {
        let (path, _) = parse_path_data(d);
        for fwd in [
            IDENTITY,
            [1.0, 0.0, 0.0, 1.0, 7.4, -3.6],
            [0.8, 0.0, 0.0, 1.0, 12.3, 20.7],
        ] {
            let xf = Xf::new(fwd);
            let bounds = edges::bounds_through(&path, &IDENTITY).unwrap();
            let unit = edges::unit_of(&xf, &IDENTITY, bounds).unwrap();
            let prog = edges::program(&path, &IDENTITY, style, unit).unwrap();
            let reached = Reached::new(&prog, &xf).expect("upright");
            let mut read = 0;
            for y in 0..320 {
                let mut held = vec![false; 420];
                let mut x = 0;
                while let Some((from, to)) = reached.next(x, y) {
                    let (from, to) = (from.max(x), to.min(420));
                    held.get_mut(from..to).into_iter().flatten().for_each(|h| *h = true);
                    x = to.max(from);
                    if x >= 420 {
                        break;
                    }
                }
                for (x, held) in held.into_iter().enumerate() {
                    read += usize::from(held);
                    let a = edges::coverage(&prog.stops, local(&xf, x, y), xf.axes(x, y));
                    assert!(held || a == 0.0, "{name}: pixel ({x}, {y}) through {fwd:?} is covered");
                }
            }
            assert!(read < most, "{name}: {read} pixels read through {fwd:?}");
            assert!(Reached::new(&prog, &Xf::new([0.9, 0.1, -0.1, 0.9, 0.0, 0.0])).is_none());
        }
    }
}
