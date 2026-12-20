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

#[cfg(test)]
mod tests {
    use super::*;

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
