
use super::*;

/// A gradient made ready draws what working each pixel out from the paint does, to well under a level of 8 bits.
#[test]
fn prepared_gradients_match_their_paints() {
    let stop = |offset, r, g, b, a| Stop {
        offset,
        color: Color::rgba(r, g, b, a),
    };
    let stops: Arc<[Stop]> = Arc::from(vec![
        stop(-0.2, 1.0, 0.0, 0.0, 0.5),
        stop(0.1, 0.0, 1.0, 0.0, 1.0),
        stop(0.1, 0.0, 0.0, 1.0, 0.25),
        stop(0.7, 1.0, 1.0, 0.0, 0.75),
        stop(1.3, 0.2, 0.4, 0.6, 1.0),
    ]);
    let tile = Some(Arc::new(Tile {
        origin: [3.0, -2.0],
        size: [37.0, 23.0],
        repeat: [true, false],
        gap: [0.0; 2],
    }));
    let mut paints = Vec::new();
    for repeat in [false, true] {
        for tile in [None, tile.clone()] {
            let stops = stops.clone();
            paints.push(Paint::Linear {
                start: [5.0, 9.0],
                end: [61.0, 30.0],
                stops: stops.clone(),
                repeat,
                tile: tile.clone(),
            });
            paints.push(Paint::Linear {
                start: [5.0, 9.0],
                end: [5.0, 9.0],
                stops: stops.clone(),
                repeat,
                tile: tile.clone(),
            });
            paints.push(Paint::Radial {
                center: [20.0, 15.0],
                radius: [30.0, 12.0],
                stops: stops.clone(),
                repeat,
                tile: tile.clone(),
            });
            paints.push(Paint::Conic {
                center: [20.0, 15.0],
                from: 0.3,
                aspect: 1.5,
                stops,
                repeat,
                tile,
            });
        }
    }
    paints.push(Paint::Solid(Color::rgba(0.2, 0.4, 0.6, 0.8)));
    for paint in &paints {
        let prepared = Prepared::new(paint);
        for y in -10..60 {
            for x in -10..90 {
                let (x, y) = (x as f32 + 0.5, y as f32 * 1.25 + 0.5);
                for width in [0.0, 0.03, 0.4] {
                    let (a, b) = (prepared.at(x, y, width), paint_at(paint, x, y, width));
                    for k in 0..4 {
                        assert!((a[k] - b[k]).abs() < 1e-4, "{paint:?} at {x},{y}: {a:?} != {b:?}");
                    }
                    // As a loop made for the gradient's shape works it out, it's the same to the bit.
                    if let Some(g) = prepared.gradient() {
                        let c = match g.shape {
                            Shape::Linear { start, k } => g.color([x, y], width, |x, y| linear_t(start, k, x, y)),
                            Shape::Radial { center, inverse } => {
                                g.color([x, y], width, |x, y| radial_t(center, inverse, x, y))
                            }
                            Shape::Conic { center, from, aspect } => {
                                g.color([x, y], width, |x, y| conic_t(center, from, aspect, x, y))
                            }
                        };
                        assert_eq!(c, a, "{paint:?} at {x},{y}");
                    }
                }
            }
        }
    }
}

#[test]
fn periodic_integrals_match_independent_area_samples() {
    let stops = [
        Stop {
            offset: -0.25,
            color: Color::rgba(1.0, 0.0, 0.0, 0.5),
        },
        Stop {
            offset: 0.0,
            color: Color::rgba(1.0, 0.0, 0.0, 0.5),
        },
        Stop {
            offset: 0.0,
            color: Color::rgba(0.0, 0.0, 1.0, 1.0),
        },
        Stop {
            offset: 0.25,
            color: Color::rgba(0.0, 1.0, 0.0, 0.25),
        },
    ];
    for t in [-12.25, -0.5, -0.25, -0.01, 0.0, 0.1, 0.25, 0.49, 7.0] {
        for width in [0.005, 0.125, 0.5, 1.25, 16.0] {
            let actual = repeated(&stops, t, width);
            let mut expected = [0.0; 4];
            let samples = (f64::from(width).max(0.5) / 0.5 * 32768.0).ceil() as u32;
            for i in 0..samples {
                let x = t as f64 + ((f64::from(i) + 0.5) / f64::from(samples) - 0.5) * width as f64;
                let x = (x + 0.25).rem_euclid(0.5) - 0.25;
                // Independent closed-form pieces, with premultiplied-alpha interpolation.
                let c = if x < 0.0 {
                    [0.5, 0.0, 0.0, 0.5]
                } else {
                    let f = x / 0.25;
                    [0.0, 0.25 * f, 1.0 - f, 1.0 - 0.75 * f]
                };
                for k in 0..4 {
                    expected[k] += c[k] / f64::from(samples);
                }
            }
            for k in 0..4 {
                assert!(
                    (actual[k] as f64 - expected[k]).abs() < 0.0003,
                    "t={t} width={width}: {actual:?} != {expected:?}"
                );
            }
        }
    }
    // Half of each color at the sharp jump; the seam also integrates its two sides.
    let middle = repeated(&stops, 0.0, 0.0001);
    assert!((middle[0] - 0.25).abs() < 0.0002 && (middle[2] - 0.5).abs() < 0.0002);
}
