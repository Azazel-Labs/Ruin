use super::*;
use crate::paint::Spread;
use crate::paint::vector::IDENTITY;

/// A row of a gradient's colors is what each pixel's own place along it comes to, however its stops are and through any
/// transform.
#[test]
fn a_gradients_rows_are_its_pixels() {
    let stop = |offset, r, a| Stop {
        offset,
        color: Color::rgba(r, 0.3, 1.0 - r, a),
    };
    let rows: [&[Stop]; 5] = [
        &[],
        &[stop(0.4, 0.2, 0.5)],
        &[stop(0.0, 0.1, 1.0), stop(1.0, 0.9, 0.2)],
        &[
            stop(0.2, 0.1, 1.0),
            stop(0.5, 0.9, 0.2),
            stop(0.5, 0.0, 1.0),
            stop(0.9, 1.0, 1.0),
        ],
        // Out of order, as one made by hand may be.
        &[stop(0.6, 0.1, 1.0), stop(0.3, 0.9, 0.2), stop(0.8, 0.4, 0.7)],
    ];
    let moved = [1.0, 0.0, 0.0, 1.0, 3.25, -7.5];
    for stops in rows {
        for spread in [Spread::Pad, Spread::Repeat, Spread::Reflect] {
            let gradients = [
                PathGradient::linear([5.0, 9.0], [60.0, 33.0], &IDENTITY, spread, stops.into()),
                PathGradient::radial([30.5, 20.5], 17.0, [30.5, 20.5], &IDENTITY, spread, stops.into()),
                PathGradient::radial([30.0, 20.0], 17.0, [41.0, 12.0], &IDENTITY, spread, stops.into()),
            ];
            for g in gradients.into_iter().flatten() {
                let ink = Ink::gradient(&g);
                let ramp = ink.gradient.as_ref().unwrap();
                for xf in [IDENTITY, moved, [0.7, 0.2, -0.3, 0.6, 4.0, 1.0]].map(Xf::new) {
                    for y in 0..50 {
                        let mut row = [[9.0; 4]; 61];
                        ramp.row(&xf, (2, y), Blend::Srgb, &mut row);
                        for (i, c) in row.iter().enumerate() {
                            let own = sample(&g.stops, g.t(local(&xf, 2 + i, y)));
                            assert_eq!(c.map(f32::to_bits), own.map(f32::to_bits), "({i}, {y}) of {g:?}");
                        }
                    }
                }
            }
        }
    }
}
