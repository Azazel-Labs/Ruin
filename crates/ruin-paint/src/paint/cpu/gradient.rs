//! A projected one-pixel box filter for repeating linear gradients. No samples or extra draws per repeat.

use super::*;

/// `axes` is how local coordinates change across the device at the pixel ([`Xf::axes`]).
pub(super) fn footprint(paint: &Paint, axes: [f32; 4]) -> f32 {
    let Paint::Linear {
        start,
        end,
        repeat: true,
        ..
    } = paint
    else {
        return 0.0;
    };
    let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
    let len2 = dx * dx + dy * dy;
    if len2 <= 0.0 {
        return 0.0;
    }
    ((dx * axes[0] + dy * axes[1]).abs() + (dx * axes[2] + dy * axes[3]).abs()) / len2
}

/// Integrate a straight premultiplied color ramp over its intersection with an interval.
fn segment(a: Stop, b: Stop, lo: f32, hi: f32) -> [f32; 4] {
    let left = lo.max(a.offset);
    let right = hi.min(b.offset);
    if right <= left || b.offset <= a.offset {
        return [0.0; 4];
    }
    let mid = ((left - a.offset) + (right - a.offset)) * 0.5 / (b.offset - a.offset);
    let (ca, cb) = (premul(a.color), premul(b.color));
    [0, 1, 2, 3].map(|k| (ca[k] + (cb[k] - ca[k]) * mid) * (right - left))
}

pub(super) fn repeated(stops: &[Stop], t: f32, width: f32) -> [f32; 4] {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return [0.0; 4];
    };
    let span = last.offset - first.offset;
    if span <= 0.0 || width <= 0.0 {
        return sample(stops, t);
    }
    // Whole periods plus at most two partial intervals. Reduce in repeat units before rescaling to
    // avoid cancellation at a seam. Integrating local segments avoids subtracting large antiderivatives.
    let full = (width / span).floor();
    let rest = (width - full * span).max(0.0);
    let phase = (t - width * 0.5 - first.offset) / span;
    let lo = first.offset + (phase - phase.floor()) * span;
    let hi = lo + rest;
    let end = first.offset + (hi - last.offset).max(0.0);
    let mut color = [0.0; 4];
    for pair in stops.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        // Most pixels stay within one ramp. Its box average is the midpoint color, without integrating
        // or normalizing three intervals. Only a pixel crossing a stop or seam needs the general path.
        if full == 0.0 && lo >= a.offset && hi <= b.offset && b.offset > a.offset {
            let mid = ((lo - a.offset) + rest * 0.5) / (b.offset - a.offset);
            let (ca, cb) = (premul(a.color), premul(b.color));
            return [0, 1, 2, 3].map(|k| ca[k] + (cb[k] - ca[k]) * mid);
        }
        let one = segment(a, b, lo, hi.min(last.offset));
        let two = segment(a, b, first.offset, end);
        let whole = if full > 0.0 {
            segment(a, b, first.offset, last.offset)
        } else {
            [0.0; 4]
        };
        for k in 0..4 {
            color[k] += one[k] + two[k] + full * whole[k];
        }
        if full == 0.0 && end == first.offset && b.offset >= hi {
            break;
        }
    }
    color.map(|v| (v / width).clamp(0.0, 1.0))
}

/// A gradient fill's paint made ready once for all its pixels ([`Prepared::at`]), as [`paint_at`] works each out:
/// a linear gradient's `t` one dot product and a radial's a square root, and its stops premultiplied, each with how
/// its color changes up to the next. Any other paint is [`paint_at`]'s.
pub(crate) struct Prepared<'a> {
    paint: &'a Paint,
    /// The gradient made ready, when the paint is one.
    gradient: Option<Gradient<'a>>,
}

pub(crate) struct Gradient<'a> {
    pub(crate) shape: Shape,
    tile: Option<Tile>,
    pub(super) ramp: smallvec::SmallVec<[Ramp; 8]>,
    stops: &'a [Stop],
    repeat: bool,
}

/// How a gradient's `t` is found from a point.
#[derive(Clone, Copy)]
pub(crate) enum Shape {
    /// `t` is the point's offset from `start` dotted with `k`, the gradient line over its length squared: its
    /// distance along the line over the line's length.
    Linear {
        start: [f32; 2],
        k: [f32; 2],
    },
    /// `t` is the length of the point's offset from `center`, each axis times `inverse` (one over its radius).
    Radial {
        center: [f32; 2],
        inverse: [f32; 2],
    },
    Conic {
        center: [f32; 2],
        from: f32,
        aspect: f32,
    },
}

/// A stop, premultiplied, and how much its color changes for each unit of `t` up to the next stop.
#[derive(Clone, Copy)]
pub(crate) struct Ramp {
    pub(super) offset: f32,
    pub(super) color: [f32; 4],
    pub(super) slope: [f32; 4],
}

impl<'a> Prepared<'a> {
    pub(crate) fn new(paint: &'a Paint) -> Prepared<'a> {
        let (shape, stops, repeat, tile) = match paint {
            Paint::Solid(_) => {
                return Prepared { paint, gradient: None };
            }
            Paint::Linear {
                start,
                end,
                stops,
                repeat,
                tile,
            } => {
                let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
                let len2 = dx * dx + dy * dy;
                let k = match len2 > 0.0 {
                    true => [dx / len2, dy / len2],
                    false => [0.0; 2],
                };
                (Shape::Linear { start: *start, k }, stops, repeat, tile)
            }
            Paint::Radial {
                center,
                radius,
                stops,
                repeat,
                tile,
            } => (
                Shape::Radial {
                    center: *center,
                    inverse: radius.map(|r| 1.0 / r),
                },
                stops,
                repeat,
                tile,
            ),
            Paint::Conic {
                center,
                from,
                aspect,
                stops,
                repeat,
                tile,
            } => (
                Shape::Conic {
                    center: *center,
                    from: *from,
                    aspect: *aspect,
                },
                stops,
                repeat,
                tile,
            ),
        };
        let ramp = (0..stops.len())
            .map(|i| {
                let color = premul(stops[i].color);
                let slope = match stops.get(i + 1) {
                    Some(b) if b.offset > stops[i].offset => {
                        let (next, span) = (premul(b.color), b.offset - stops[i].offset);
                        [0, 1, 2, 3].map(|k| (next[k] - color[k]) / span)
                    }
                    _ => [0.0; 4],
                };
                Ramp {
                    offset: stops[i].offset,
                    color,
                    slope,
                }
            })
            .collect();
        Prepared {
            paint,
            gradient: Some(Gradient {
                shape,
                tile: tile.as_deref().copied(),
                ramp,
                stops,
                repeat: *repeat,
            }),
        }
    }

    /// The paint's premultiplied color at local point (`x`, `y`), a pixel `width` long along a repeating linear
    /// gradient: [`paint_at`]'s.
    pub(crate) fn at(&self, x: f32, y: f32, width: f32) -> [f32; 4] {
        let Some(Gradient {
            shape,
            tile,
            ramp,
            stops,
            repeat,
        }) = &self.gradient
        else {
            return paint_at(self.paint, x, y, width);
        };
        let [x, y] = tile.map_or([x, y], |t| t.place([x, y]));
        let t = match *shape {
            Shape::Linear { start, k } => linear_t(start, k, x, y),
            Shape::Radial { center, inverse } => radial_t(center, inverse, x, y),
            Shape::Conic { center, from, aspect } => conic_t(center, from, aspect, x, y),
        };
        match (*repeat, shape) {
            (true, Shape::Linear { .. }) if width > 0.0 => repeated(stops, t, width),
            _ => ramped(ramp, if *repeat { wrap(stops, t) } else { t }),
        }
    }

    /// The gradient made ready, when the paint is one.
    pub(crate) fn gradient(&self) -> Option<&Gradient<'a>> {
        self.gradient.as_ref()
    }
}

impl Gradient<'_> {
    /// Whether its color is its stops' at `t` alone: it has some, doesn't repeat, and has no tile.
    pub(crate) fn is_plain(&self) -> bool {
        !self.repeat && self.tile.is_none() && !self.ramp.is_empty()
    }

    /// [`Prepared::at`] local point `p`, whose `t` `t_at` finds as the gradient's shape does: for a loop over
    /// pixels made for one shape.
    pub(crate) fn color(&self, p: [f32; 2], width: f32, t_at: impl Fn(f32, f32) -> f32) -> [f32; 4] {
        let [x, y] = self.tile.map_or(p, |t| t.place(p));
        let t = t_at(x, y);
        match (self.repeat, self.shape) {
            (true, Shape::Linear { .. }) if width > 0.0 => repeated(self.stops, t, width),
            _ => ramped(&self.ramp, if self.repeat { wrap(self.stops, t) } else { t }),
        }
    }
}

/// A linear gradient's `t` at (`x`, `y`): its offset from `start` dotted with `k`.
pub(crate) fn linear_t(start: [f32; 2], k: [f32; 2], x: f32, y: f32) -> f32 {
    (x - start[0]) * k[0] + (y - start[1]) * k[1]
}

/// A radial gradient's `t` at (`x`, `y`): a square root rather than `hypot`, as paint.wgsl's `length`, as no point
/// is far enough out to overflow.
pub(crate) fn radial_t(center: [f32; 2], inverse: [f32; 2], x: f32, y: f32) -> f32 {
    let (u, v) = ((x - center[0]) * inverse[0], (y - center[1]) * inverse[1]);
    (u * u + v * v).sqrt()
}

/// A conic gradient's `t` at (`x`, `y`): clockwise from up, in turns from `from`.
pub(crate) fn conic_t(center: [f32; 2], from: f32, aspect: f32, x: f32, y: f32) -> f32 {
    let a = ((x - center[0]) / aspect).atan2(center[1] - y);
    let t = (a - from) / std::f32::consts::TAU;
    t - t.floor()
}

/// The color at `t` of a gradient whose stops are `ramp`: [`sample`]'s.
fn ramped(ramp: &[Ramp], t: f32) -> [f32; 4] {
    let Some(first) = ramp.first() else { return [0.0; 4] };
    if t <= first.offset {
        return first.color;
    }
    for w in ramp.windows(2) {
        if t <= w[1].offset {
            let (a, d) = (w[0], t - w[0].offset);
            return [0, 1, 2, 3].map(|k| a.color[k] + a.slope[k] * d);
        }
    }
    ramp[ramp.len() - 1].color
}

#[cfg(test)]
mod tests {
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
}
