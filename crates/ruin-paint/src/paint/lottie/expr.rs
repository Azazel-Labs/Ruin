//! The few expressions a Lottie player can run without a script engine, recognized by their text: `loopOut` and
//! `loopIn` (cycle, ping-pong, offset and continue, over all keyframes or the last or first few), `wiggle`, and
//! `time` times a number. Anything else is diagnosed and its property plays its keyframes.

use super::*;

/// How a loop repeats its keyframes past their end (or before their start).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopMode {
    /// Over again from the start.
    Cycle,
    /// Back, then forward, and so on.
    PingPong,
    /// Over again, each time on from where the last ended.
    Offset,
    /// On at the speed it ended at.
    Continue,
}

/// A recognized expression.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expr {
    /// `loopOut(mode, n)` (`out`) or `loopIn(mode, n)`: repeats the span of the last (or first) `n` keyframes, all
    /// of them when `n` is 0.
    Loop { out: bool, mode: LoopMode, n: usize },
    /// `time * k + c`, with `k` in units a frame.
    Time { k: f32, c: f32 },
    /// `wiggle(freq, amp, octaves, amp_mult)` on top of the keyframes, `freq` in wiggles a frame.
    Wiggle {
        freq: f32,
        amp: f32,
        octaves: u32,
        amp_mult: f32,
    },
}

/// Most wiggle octaves worked out, so a file asking for millions costs a few.
const MAX_OCTAVES: u32 = 16;

impl Expr {
    /// Recognizes `src`, an expression as Bodymovin writes one (`var $bm_rt; $bm_rt = loopOut('cycle');`), with
    /// `fps` frames a second for those that read the time.
    pub(crate) fn parse(src: &str, fps: f32) -> Option<Expr> {
        let text: String = src.chars().filter(|c| !c.is_whitespace()).collect();
        let mut body = text.as_str();
        body = body.strip_prefix("var$bm_rt;").unwrap_or(body);
        body = body.strip_prefix("$bm_rt=").unwrap_or(body);
        while let Some(b) = body.strip_suffix(';') {
            body = b;
        }
        if body.contains(';') {
            return None;
        }
        let call = |name: &str| -> Option<Vec<&str>> {
            let args = body.strip_prefix(name)?.strip_prefix('(')?.strip_suffix(')')?;
            Some(if args.is_empty() {
                Vec::new()
            } else {
                args.split(',').collect()
            })
        };
        let number = |s: &str| s.parse::<f32>().ok().filter(|n| n.is_finite());
        for (name, out) in [("loopOut", true), ("loopIn", false)] {
            let Some(args) = call(name) else { continue };
            let mode = match args.first().map(|a| a.trim_matches(['\'', '"'])) {
                None | Some("cycle") => LoopMode::Cycle,
                Some("pingpong") => LoopMode::PingPong,
                Some("offset") => LoopMode::Offset,
                Some("continue") => LoopMode::Continue,
                Some(_) => return None,
            };
            let n = match args.get(1) {
                Some(n) => number(n).filter(|n| *n >= 0.0)? as usize,
                None => 0,
            };
            return (args.len() <= 2).then_some(Expr::Loop { out, mode, n });
        }
        if let Some(args) = call("wiggle") {
            let n: Vec<f32> = args.iter().map(|a| number(a)).collect::<Option<_>>()?;
            return match n[..] {
                [freq, amp, ref rest @ ..] if rest.len() <= 2 => Some(Expr::Wiggle {
                    freq: freq / fps,
                    amp,
                    octaves: rest.first().map_or(1, |o| (o.max(0.0) as u32).min(MAX_OCTAVES)),
                    amp_mult: rest.get(1).copied().unwrap_or(0.5),
                }),
                _ => None,
            };
        }
        // `time`, times a number either side, plus one: as written or as Bodymovin's `$bm_mul` and `$bm_sum`.
        let (mut product, mut c) = (body, 0.0);
        if let Some(inner) = body.strip_prefix("$bm_sum(").and_then(|b| b.strip_suffix(')')) {
            let (a, b) = inner.rsplit_once(',')?;
            (product, c) = (a, number(b)?);
        } else if let Some((a, b)) = body.rsplit_once('+') {
            (product, c) = (a, number(b)?);
        }
        let product = product
            .strip_prefix("$bm_mul(")
            .and_then(|p| p.strip_suffix(')'))
            .map_or(product, |p| p);
        let k = if product == "time" {
            1.0
        } else {
            let (a, b) = product.split_once([',', '*'])?;
            match (a, b) {
                ("time", n) | (n, "time") => number(n)?,
                _ => return None,
            }
        };
        Some(Expr::Time { k: k / fps, c })
    }

    /// The value at frame `f` of `base` (the property's keyframes) under the expression, into `out`.
    pub(crate) fn value(&self, base: &Prop, f: f32, out: &mut [f32]) {
        match *self {
            Expr::Time { k, c } => {
                base.value(f, out);
                if let Some(v) = out.first_mut() {
                    *v = f * k + c;
                }
            }
            Expr::Wiggle {
                freq,
                amp,
                octaves,
                amp_mult,
            } => {
                base.value(f, out);
                for (d, v) in out.iter_mut().enumerate() {
                    let (mut freq, mut amp) = (freq, amp);
                    for o in 0..octaves {
                        *v += noise(f * freq, 1_000_000 * (d as i64 + 1) + i64::from(o)) * amp;
                        freq *= 2.0;
                        amp *= amp_mult;
                    }
                }
            }
            Expr::Loop { out: after, mode, .. } => {
                let Prop::Keys(keys) = base else {
                    return base.value(f, out);
                };
                let Some(lap) = self.lap(|k| keys[k].t, keys.len(), f) else {
                    return base.value(f, out);
                };
                if matches!(mode, LoopMode::Cycle | LoopMode::PingPong) {
                    return base.value(lap.frame(after, mode), out);
                }
                let n = out.len().min(MAX_DIMS);
                let (mut a, mut z) = ([0.0; MAX_DIMS], [0.0; MAX_DIMS]);
                let (a, z) = (&mut a[..n], &mut z[..n]);
                a.copy_from_slice(&out[..n]);
                z.copy_from_slice(&out[..n]);
                base.value(lap.start, a);
                base.value(lap.end, z);
                if mode == LoopMode::Offset {
                    // The span again, on by its change once for each time round.
                    let times = if after { lap.laps + 1.0 } else { -(lap.laps + 1.0) };
                    base.value(lap.frame(after, LoopMode::Cycle), out);
                    for d in 0..n {
                        out[d] += (z[d] - a[d]) * times;
                    }
                } else {
                    // On from the end (or back from the start) at the speed there.
                    const STEP: f32 = 0.01;
                    let (edge, near, by) = if after {
                        (&*z, lap.end - STEP, lap.past)
                    } else {
                        (&*a, lap.start + STEP, -lap.past)
                    };
                    base.value(near, out);
                    for d in 0..n {
                        let speed = if after { edge[d] - out[d] } else { out[d] - edge[d] } / STEP;
                        out[d] = edge[d] + speed * by;
                    }
                }
            }
        }
    }

    /// Where `f` is in a loop over keyframes at `times` (`count` of them), when it's past their end (`loopOut`) or
    /// before their start (`loopIn`).
    fn lap(&self, times: impl Fn(usize) -> f32, count: usize, f: f32) -> Option<Lap> {
        let Expr::Loop { out: after, n, .. } = *self else {
            return None;
        };
        if count < 2 {
            return None;
        }
        let span = n.clamp(1, count - 1);
        let (start, end) = if after {
            (times(count - 1 - span), times(count - 1))
        } else {
            (times(0), times(span))
        };
        let d = end - start;
        if d <= 0.0 || (after && f <= end) || (!after && f >= start) {
            return None;
        }
        let past = if after { f - end } else { start - f };
        let laps = (past / d).floor();
        Some(Lap {
            start,
            end,
            past,
            laps,
            into: past - laps * d,
        })
    }

    /// The frame to draw a path whose keyframes are at `times` at, under a cycling or ping-ponging loop.
    pub(crate) fn frame(&self, times: impl Fn(usize) -> f32, count: usize, f: f32) -> f32 {
        match (self, self.lap(times, count, f)) {
            (Expr::Loop { out, mode, .. }, Some(lap)) => lap.frame(*out, *mode),
            _ => f,
        }
    }
}

/// Where a frame is in a loop: the span looped, how far past it (or before it), in whole spans and into the next.
struct Lap {
    start: f32,
    end: f32,
    past: f32,
    laps: f32,
    into: f32,
}

impl Lap {
    /// The keyframes' own frame to show: cycling, or ping-ponging (the first lap going back).
    fn frame(&self, after: bool, mode: LoopMode) -> f32 {
        let back = mode == LoopMode::PingPong && self.laps as i64 % 2 == 0;
        if after != back {
            self.start + self.into
        } else {
            self.end - self.into
        }
    }
}
/// Most dimensions an offset or continued loop works out.
const MAX_DIMS: usize = 16;

/// Smooth noise along `x`, between about -1.5 and 1.5, different for each `seed`: gradients of ±1 at whole
/// numbers, eased between.
fn noise(x: f32, seed: i64) -> f32 {
    let x0 = x.floor();
    let t = x - x0;
    let fade = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let gradient = |at: f32| {
        let h = ((at as i64).wrapping_mul(100_000).wrapping_add(seed))
            .wrapping_mul(1_103_515_245)
            .wrapping_add(12_345)
            & 0x7fff_ffff;
        if (h as f64 / 2_147_483_647.0) < 0.5 { -1.0 } else { 1.0 }
    };
    let (d0, d1) = (gradient(x0) * t, gradient(x0 + 1.0) * (t - 1.0));
    (d0 + (d1 - d0) * fade) * 3.0
}
