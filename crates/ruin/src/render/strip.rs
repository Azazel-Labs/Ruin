//! Gradient strips: a fill gradient's colors baked once, after its stops, into a strip that a fragment reads
//! one interval of instead of walking the stops (paint.wgsl `ramp`).
//!
//! When its cold record's `aux1[0]` has [`GRADIENT_RAMP`], a fill gradient's stops are followed in the stops
//! buffer by its header, [`HEADER`] records:
//!
//! 1. where it's clear: before the offset, and past the `f32` its bits hold, every stop it would mix is
//!    transparent;
//! 2. its first stop's offset, and the strip's intervals per unit of `t` (`f32` bits): 0 for no strip, when the
//!    stop loop colors it all (fewer than [`MIN_STOPS`] stops, where walking them costs less, or none apart);
//! 3. its strip's interval count `n`, as an `f32`.
//!
//! The strip's `n + 3` points follow, two records each: the point before its first stop's offset, then `n + 1`
//! points evenly from its first stop's offset to its last's, then one after. A point holds its color, the stops
//! mixed there in premultiplied sRGB as the loop mixes them (premultiplied 8-bit colors), as four 16-bit unorms
//! in the two records' color words (red and green, then blue and alpha); and in its first record's offset, 1 when
//! the interval it starts holds a stop where the colors bend or jump, and 0 when they run straight from it to the
//! next point. A fragment mixes the two points around its `t`, unless the first says the interval bends: then the
//! stop loop colors it, so hard stops stay hard and every bend is exact. Before the first stop's offset the color
//! is the first stop's, and past the last's the last's (the end points' intervals, read with no mixing).
//!
//! Points are 16 bits a channel, a 256th of an 8-bit step: a color from the strip rounds to the loop's but at the
//! odd value within that much of halfway.

use super::*;

/// The records of a fill gradient's header.
pub(crate) const HEADER: usize = 3;
/// The fewest stops a strip is baked for: walking fewer costs less than reading the strip.
const MIN_STOPS: usize = 5;
/// Intervals a strip has for each stretch between two stops.
const PER_STRETCH: usize = 16;
/// The most intervals a strip has.
const MAX_INTERVALS: usize = 1024;
/// How far, in intervals, from a stop's offset the GPU may place a `t` the stop's on: such an interval is the
/// loop's too. More than that rounds anyway.
const NEAR: f64 = 1e-3;

/// Whether a stop is transparent: its premultiplied color is zero.
fn transparent(s: &StopRecord) -> bool {
    s.color >> 24 == 0
}

/// Where `stops` are clear: before the first value, and past the second, every stop the loop would mix is
/// transparent (infinities for nowhere: an infinite `t`, as a radial gradient of no size has, mixes the end
/// stops too).
pub(crate) fn clear(stops: &[StopRecord]) -> (f32, f32) {
    let lead = stops.iter().take_while(|s| transparent(s)).count();
    if lead == stops.len() {
        return (f32::INFINITY, f32::INFINITY);
    }
    let trail = stops.iter().rev().take_while(|s| transparent(s)).count();
    (
        if lead > 0 {
            stops[lead - 1].offset
        } else {
            f32::NEG_INFINITY
        },
        if trail > 0 {
            stops[stops.len() - trail].offset
        } else {
            f32::INFINITY
        },
    )
}

/// A stop's color, premultiplied, as the shader's `premul` makes it.
fn premul(c: u32) -> [f64; 4] {
    let ch = |k: u32| f64::from((c >> (8 * k)) & 0xff) / 255.0;
    let a = ch(3);
    [ch(0) * a, ch(1) * a, ch(2) * a, a]
}

/// The stop loop's color at `t` (paint.wgsl `sample`), in `f64`.
fn sample(stops: &[StopRecord], t: f64) -> [f64; 4] {
    let first = &stops[0];
    if t <= f64::from(first.offset) {
        return premul(first.color);
    }
    for w in stops.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t <= f64::from(b.offset) {
            let span = f64::from(b.offset) - f64::from(a.offset);
            let f = if span > 0.0 {
                (t - f64::from(a.offset)) / span
            } else {
                1.0
            };
            let (pa, pb) = (premul(a.color), premul(b.color));
            return std::array::from_fn(|k| pa[k] + (pb[k] - pa[k]) * f);
        }
    }
    premul(stops[stops.len() - 1].color)
}

/// Two 16-bit unorms in a word, the first low (WGSL's `unpack2x16unorm`).
fn unorm2(a: f64, b: f64) -> u32 {
    let q = |v: f64| (v.clamp(0.0, 1.0) * 65535.0).round() as u32;
    q(a) | q(b) << 16
}

/// A strip's interval count for `stops` and the intervals per unit of `t`, or `None` when the loop colors it:
/// fewer than [`MIN_STOPS`], offsets out of order or not finite, or none apart.
fn intervals(stops: &[StopRecord]) -> Option<(usize, f32)> {
    let c = stops.len();
    if c < MIN_STOPS
        || !stops.iter().all(|s| s.offset.is_finite())
        || stops.windows(2).any(|w| w[0].offset > w[1].offset)
    {
        return None;
    }
    let span = stops[c - 1].offset - stops[0].offset;
    let n = (PER_STRETCH * (c - 1)).min(MAX_INTERVALS);
    let scale = n as f32 / span;
    (span > 0.0 && scale.is_finite()).then_some((n, scale))
}

/// Appends what follows a fill gradient's stops, `out[start..]` (see the module): its header and strip, or
/// nothing when it has neither a clear end nor a strip. Returns whether it has a header. `lit` says the stops are of a
/// core that keeps light past white: a gradient through some has no strip, whose points stop at white.
pub(crate) fn extend(out: &mut Vec<StopRecord>, start: usize, lit: bool) -> bool {
    let c = out.len() - start;
    let (lead, trail) = clear(&out[start..]);
    let light = lit && out[start..].iter().any(|s| lights::named(s.color));
    let strip = if light { None } else { intervals(&out[start..]) };
    if strip.is_none() && lead == f32::NEG_INFINITY && trail == f32::INFINITY {
        return false;
    }
    let (n, scale) = strip.unwrap_or((0, 0.0));
    let t0 = out.get(start).map_or(0.0, |s| s.offset);
    out.push(StopRecord {
        offset: lead,
        color: trail.to_bits(),
    });
    out.push(StopRecord {
        offset: t0,
        color: scale.to_bits(),
    });
    out.push(StopRecord {
        offset: n as f32,
        color: 0,
    });
    if n == 0 {
        return true;
    }
    let (first, last) = (f64::from(t0), f64::from(out[start + c - 1].offset));
    // The intervals (from -1, before the first stop, to n, past the last) where a fragment's `t` may land near a
    // stop the colors bend or jump at: every stop between the ends, and an end that's a hard stop. The GPU works
    // `u` out in `f32` from `t` and the first offset, as far off as a few of their ulps.
    let scale = f64::from(scale);
    let ulp = 4.0 * f64::from(f32::EPSILON);
    let reach = NEAR + ulp * (first.abs() + last.abs()) * scale + ulp * n as f64;
    let mut bends = vec![false; n + 2];
    for k in 0..c {
        let o = out[start + k].offset;
        let hard_end = (k == 0 && out[start + 1].offset == o) || (k == c - 1 && out[start + c - 2].offset == o);
        if (k > 0 && k < c - 1) || hard_end {
            let u = (f64::from(o) - first) * scale;
            let lo = ((u - reach).floor() as i64).clamp(-1, n as i64);
            let hi = ((u + reach).floor() as i64).clamp(-1, n as i64);
            for j in lo..=hi {
                bends[(j + 1) as usize] = true;
            }
        }
    }
    let point = |out: &mut Vec<StopRecord>, color: [f64; 4], bends: bool| {
        out.push(StopRecord {
            offset: if bends { 1.0 } else { 0.0 },
            color: unorm2(color[0], color[1]),
        });
        out.push(StopRecord {
            offset: 0.0,
            color: unorm2(color[2], color[3]),
        });
    };
    point(out, premul(out[start].color), bends[0]);
    for k in 0..=n {
        let t = first + (last - first) * k as f64 / n as f64;
        let color = sample(&out[start..start + c], t);
        point(out, color, bends[k + 1]);
    }
    point(out, premul(out[start + c - 1].color), false);
    true
}

/// The records [`extend`] put after a header at `h` in `records`, the header's own included.
pub(crate) fn len_at(records: &[StopRecord], h: usize) -> usize {
    let n = records.get(h + 2).map_or(0, |r| r.offset as usize);
    HEADER + if n > 0 { 2 * (n + 3) } else { 0 }
}

#[cfg(test)]
mod tests;
