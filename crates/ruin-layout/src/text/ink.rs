//! Where a glyph's ink crosses a band across it: the gaps an underline or overline leaves for descenders and
//! accents (CSS `text-decoration-skip-ink`). Found from the outline once for each glyph and band, and cached.

use ruin_css::sort::Sort as _;
use std::sync::Arc;

use crate::text::{FontId, OutlineSegment, TextEngine};

/// A band's edges are cached to this fraction of an em.
const STEP: f32 = 1.0 / 256.0;

/// How many crossings the engine keeps before it starts over.
const KEPT: usize = 16384;

/// The x intervals of a glyph's ink, in em, between two heights.
pub type Crossings = Arc<[[f32; 2]]>;

impl TextEngine {
    /// Where glyph `glyph` of `font` has ink between heights `lo` and `hi` (em above the baseline, `lo < hi`):
    /// the x intervals, in em from its origin, in order and apart. Cached by glyph and band.
    pub fn ink_crossings(&mut self, font: FontId, glyph: u32, lo: f32, hi: f32) -> Crossings {
        let key = (font, glyph, (lo / STEP).floor() as i32, (hi / STEP).ceil() as i32);
        if let Some(c) = self.ink.get(&key) {
            return c.clone();
        }
        if self.ink.len() >= KEPT {
            self.ink.clear();
        }
        let outline = self.outline(font, glyph);
        let mut out = Vec::new();
        crossings(&outline, key.2 as f32 * STEP, key.3 as f32 * STEP, &mut out);
        let c: Crossings = out.into();
        self.ink.insert(key, c.clone());
        c
    }
}

/// The x intervals where `outline` (em, y up, nonzero fill) has ink between heights `lo` and `hi`, merged into
/// `out` in order. Ink in the band is either an edge passing through it, or inside the outline all the way
/// across it, so it's where the edges are in the band and where the fill is along its two edges.
pub fn crossings(outline: &[Vec<OutlineSegment>], lo: f32, hi: f32, out: &mut Vec<[f32; 2]>) {
    out.clear();
    if outline.is_empty() || lo >= hi {
        return;
    }
    let mut lines = Vec::new();
    for contour in outline {
        for s in contour {
            flatten(s, &mut lines);
        }
    }
    for &[a, b] in &lines {
        if let Some(span) = clipped(a, b, lo, hi) {
            out.push(span);
        }
    }
    let mut hits = Vec::new();
    for y in [lo, hi] {
        hits.clear();
        for &[a, b] in &lines {
            // Half open, so a vertex on the scanline counts once.
            let (y0, y1) = (a[1], b[1]);
            if (y0 <= y) != (y1 <= y) {
                let t = (y - y0) / (y1 - y0);
                hits.push((a[0] + t * (b[0] - a[0]), if y1 > y0 { 1 } else { -1 }));
            }
        }
        hits.order_by(|p, q| p.0.total_cmp(&q.0));
        let mut winding = 0;
        for w in hits.windows(2) {
            winding += w[0].1;
            if winding != 0 && w[1].0 > w[0].0 {
                out.push([w[0].0, w[1].0]);
            }
        }
    }
    out.order_by(|p, q| p[0].total_cmp(&q[0]));
    let mut merged: Vec<[f32; 2]> = Vec::with_capacity(out.len());
    for &[x0, x1] in out.iter() {
        match merged.last_mut() {
            Some(last) if x0 <= last[1] => last[1] = last[1].max(x1),
            _ => merged.push([x0, x1]),
        }
    }
    *out = merged;
}

/// The x extent of line `a`–`b` between heights `lo` and `hi`, if it's there.
fn clipped(a: [f32; 2], b: [f32; 2], lo: f32, hi: f32) -> Option<[f32; 2]> {
    let (ya, yb) = (a[1], b[1]);
    if (ya < lo && yb < lo) || (ya > hi && yb > hi) {
        return None;
    }
    let at = |y: f32| a[0] + (y - ya) / (yb - ya) * (b[0] - a[0]);
    let (mut x0, mut x1) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut take = |x: f32| {
        x0 = x0.min(x);
        x1 = x1.max(x);
    };
    for p in [a, b] {
        if (lo..=hi).contains(&p[1]) {
            take(p[0]);
        }
    }
    if ya != yb {
        for y in [lo, hi] {
            if (ya.min(yb)..=ya.max(yb)).contains(&y) {
                take(at(y));
            }
        }
    }
    (x0 <= x1).then_some([x0, x1])
}

/// Appends segment `s` as lines, curves in a few steps each: enough for gaps a line's thickness wider.
fn flatten(s: &OutlineSegment, lines: &mut Vec<[[f32; 2]; 2]>) {
    let lerp = |a: [f32; 2], b: [f32; 2], t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
    match *s {
        OutlineSegment::Line([a, b]) => lines.push([a, b]),
        OutlineSegment::Quad([a, b, c]) => {
            let mut from = a;
            for k in 1..=8 {
                let t = k as f32 / 8.0;
                let to = lerp(lerp(a, b, t), lerp(b, c, t), t);
                lines.push([from, to]);
                from = to;
            }
        }
        OutlineSegment::Cubic([a, b, c, d]) => {
            let mut from = a;
            for k in 1..=12 {
                let t = k as f32 / 12.0;
                let (ab, bc, cd) = (lerp(a, b, t), lerp(b, c, t), lerp(c, d, t));
                let to = lerp(lerp(ab, bc, t), lerp(bc, cd, t), t);
                lines.push([from, to]);
                from = to;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square from 0 to 1, and a stem from 2 to 2.5 going down to -0.5.
    fn shapes() -> Vec<Vec<OutlineSegment>> {
        let poly = |p: &[[f32; 2]]| {
            (0..p.len())
                .map(|i| OutlineSegment::Line([p[i], p[(i + 1) % p.len()]]))
                .collect::<Vec<_>>()
        };
        vec![
            poly(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]),
            poly(&[[2.0, -0.5], [2.5, -0.5], [2.5, 1.0], [2.0, 1.0]]),
        ]
    }

    #[test]
    fn a_band_below_the_baseline_crosses_only_the_descender() {
        let mut out = Vec::new();
        crossings(&shapes(), -0.2, -0.1, &mut out);
        assert_eq!(out, [[2.0, 2.5]]);
    }

    #[test]
    fn a_band_inside_a_shape_crosses_its_whole_width() {
        let mut out = Vec::new();
        crossings(&shapes(), 0.4, 0.6, &mut out);
        assert_eq!(out, [[0.0, 1.0], [2.0, 2.5]]);
        crossings(&shapes(), 1.1, 1.2, &mut out);
        assert!(out.is_empty());
    }
}
