use super::*;
use crate::paint::vector::{IDENTITY, Stroke, parse_path_data};

/// The stretches passed over have no pixel that a program covers, and those filled none that it doesn't cover whole, moved
/// and scaled, and most of a chart's line's box is passed over; through a turn there are none to go by.
#[test]
fn the_pixels_skipped_are_covered_alike() {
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
            let tiles = prog.tiles().expect("upright");
            let mut reached = Reached::new(&tiles, &xf).expect("upright");
            let (mut read, mut whole) = (0, 0);
            for y in 0..320 {
                let mut x = 0;
                let rest = (420, TileCover::Outside);
                for (to, cover) in reached.row(y).iter().copied().chain([rest]) {
                    for x in x..to.min(420) {
                        let a = edges::coverage(&prog.stops, local(&xf, x, y), xf.axes(x, y));
                        let at = format!("{name}: pixel ({x}, {y}) through {fwd:?}");
                        match cover {
                            TileCover::Outside => assert_eq!(a, 0.0, "{at}"),
                            TileCover::Inside => assert_eq!(a, 1.0, "{at}"),
                            TileCover::Edges => read += 1,
                        }
                        whole += usize::from(cover == TileCover::Inside);
                    }
                    x = x.max(to);
                }
            }
            assert!(read < most, "{name}: {read} pixels read through {fwd:?}");
            assert!(
                whole > 5_000 || name == "line",
                "{name}: {whole} pixels filled through {fwd:?}"
            );
            assert!(Reached::new(&tiles, &Xf::new([0.9, 0.1, -0.1, 0.9, 0.0, 0.0])).is_none());
        }
    }
}
