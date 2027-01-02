//! Path geometry, clip chains and the two contours of a CSS border.

use super::*;
use paint::{ClipPart, ClipPath, Dash, ExactShape, RRect};
use vector::{FillRule, Seg, Transform};

/// How far a cubic's controls are along a quarter turn's tangents, in radii.
const ROUND: f32 = 0.552_284_8;

pub(super) fn matrix(t: &Transform) -> String {
    if *t == vector::IDENTITY {
        return String::new();
    }
    let [a, b, c, d, e, f] = *t;
    format!(r#" transform="matrix({a} {b} {c} {d} {e} {f})""#)
}

pub(super) fn path(p: &vector::Path) -> String {
    let mut s = String::new();
    for &seg in p.segs() {
        match seg {
            Seg::Move([x, y]) => write!(s, "M{x} {y}"),
            Seg::Line([x, y]) => write!(s, "L{x} {y}"),
            Seg::Quad([a, b], [x, y]) => write!(s, "Q{a} {b} {x} {y}"),
            Seg::Cubic([a, b], [c, d], [x, y]) => write!(s, "C{a} {b} {c} {d} {x} {y}"),
            Seg::Close => s.write_char('Z'),
        }
        .unwrap();
    }
    s
}

pub(super) fn contour(s: RRect) -> String {
    if s.rect.w <= 0. || s.rect.h <= 0. {
        return String::new();
    }
    path(&ExactShape::Rounded(s).path())
}

pub(super) fn area(r: Rect) -> String {
    let Rect { x, y, w, h } = r;
    format!(r#"x="{x}" y="{y}" width="{w}" height="{h}""#)
}

/// An element open for paint attributes.
pub(super) fn shape(s: RRect) -> String {
    if s.radii == [s.radii[0]; 4] && !s.is_elliptical() {
        let mut rect = format!("<rect {}", area(s.rect));
        if s.radii[0] > 0. {
            write!(rect, r#" rx="{}""#, s.radii[0]).unwrap();
        }
        rect
    } else {
        format!(r#"<path d="{}""#, contour(s))
    }
}

pub(super) fn rule(r: FillRule) -> &'static str {
    match r {
        FillRule::NonZero => "nonzero",
        FillRule::EvenOdd => "evenodd",
    }
}

fn ring(outer: RRect, inner: RRect) -> String {
    format!(
        r#"<path d="{}{}" fill-rule="evenodd" clip-rule="evenodd""#,
        contour(outer),
        contour(inner)
    )
}

/// A corner's turn from side to side, clockwise from the top left one, as a cubic.
fn corner(s: RRect, i: usize) -> [[f32; 2]; 4] {
    let r = s.rect;
    let [rx, ry] = crate::style::corner::radii(s.radii[i]);
    let k = 1. - ROUND;
    let (left, top) = (i.is_multiple_of(3), i < 2);
    let x = |t: f32| if left { r.x + rx * t } else { r.right() - rx * t };
    let y = |t: f32| if top { r.y + ry * t } else { r.bottom() - ry * t };
    let mut turn = [[x(0.), y(1.)], [x(0.), y(k)], [x(k), y(0.)], [x(1.), y(0.)]];
    if left != top {
        turn.reverse();
    }
    turn
}

/// The ring of `outer` that's `widths` wide. Where a side has no width it's open: two edges in the same place would
/// leave a faint line there.
fn frame(outer: RRect, widths: [f32; 4]) -> String {
    let inner = outer.inset(widths);
    let wide = |i: usize| widths[i % 4] > 0.;
    let Some(first) = (0..4).find(|&i| wide(i) && !wide(i + 3)) else {
        return ring(outer, inner);
    };
    if inner.rect.w <= 0. || inner.rect.h <= 0. {
        return shape(outer);
    }
    let mut d = String::new();
    let mut i = first;
    while i < first + 4 {
        if !wide(i) {
            i += 1;
            continue;
        }
        let end = (i + 1..).find(|&j| !wide(j)).unwrap_or(i + 1);
        let out = (i..=end).map(|i| corner(outer, i % 4));
        let back = (i..=end).rev().map(|i| {
            let mut turn = corner(inner, i % 4);
            turn.reverse();
            turn
        });
        let mut op = 'M';
        for [[x, y], [a, b], [c, e], [u, v]] in out.chain(back) {
            write!(d, "{op}{x} {y}").unwrap();
            if [x, y] != [u, v] {
                write!(d, "C{a} {b} {c} {e} {u} {v}").unwrap();
            }
            op = 'L';
        }
        d.push('Z');
        i = end;
    }
    format!(r#"<path d="{d}""#)
}

impl Writer {
    pub(super) fn clip(&mut self, parts: &str) {
        let id = self.clip_of(parts);
        self.group(&format!(r#"clip-path="url(#r{id})""#), Kind::Clip);
    }

    pub(super) fn clip_of(&mut self, parts: &str) -> usize {
        self.shared_as(parts.into(), |id, parts| {
            format!(r#"<clipPath id="r{id}" clipPathUnits="userSpaceOnUse">{parts}</clipPath>"#)
        })
    }

    pub(super) fn clip_path(&mut self, clip: &ClipPath) {
        if !clip.parts.iter().all(ClipPart::is_plain) {
            return self.combined_clip(clip);
        }
        let mut parts = String::new();
        for part in clip.parts.iter() {
            write!(
                parts,
                r#"<path d="{}" clip-rule="{}"{}/>"#,
                path(&part.path),
                rule(part.rule),
                matrix(&clip.transform)
            )
            .unwrap();
        }
        self.clip(&parts);
    }

    pub(super) fn clip_out(&mut self, r: Rect, hole: RRect) {
        let outer = RRect::new(enclose(r, hole.rect), [0.; 4]);
        self.clip(&format!("{}/>", ring(outer, hole)));
    }

    pub(super) fn shadow(&mut self, s: RRect, other: RRect, c: Color, sigma: f32, inset: bool) -> Result<(), String> {
        if c.a <= 0. {
            return Ok(());
        }
        let bounds = s.outset(4. * sigma + 1.).rect;
        let element = if inset {
            self.clip(&format!("{}/>", shape(s)));
            ring(RRect::new(enclose(bounds, other.rect), [0.; 4]), other)
        } else {
            self.clip_out(bounds, other);
            shape(s)
        };
        let blur = self.blur(sigma, bounds);
        writeln!(self.body, "{element} {}{blur}/>", ink("fill", c, self.alpha)).unwrap();
        self.end()
    }

    pub(super) fn border(
        &mut self,
        outer: RRect,
        widths: [f32; 4],
        colors: [Rgba8; 4],
        dash: [Dash; 4],
    ) -> Result<(), String> {
        let band = frame(outer, widths);
        if colors == [colors[0]; 4] && dash == [Dash::Solid; 4] {
            writeln!(self.body, "{band} {}/>", ink("fill", colors[0].color(), self.alpha)).unwrap();
            return Ok(());
        }
        // The nearest edge in units of its own width wins. Each adjacent pair meets on
        // the line through the two corners, extended into the curved part of the ring.
        let r = outer.rect;
        let [t, rt, b, l] = widths;
        let k = (r.w / (l + rt)).min(r.h / (t + b));
        let corners = |k: f32| {
            [
                [r.x + k * l, r.y + k * t],
                [r.right() - k * rt, r.y + k * t],
                [r.right() - k * rt, r.bottom() - k * b],
                [r.x + k * l, r.bottom() - k * b],
            ]
        };
        let a = corners(0.);
        let z = corners(k);
        self.clip(&format!("{band}/>"));
        for i in 0..4 {
            let w = widths[i];
            if w <= 0. || colors[i].is_transparent() {
                continue;
            }
            let j = (i + 1) % 4;
            let mut d = String::new();
            for (op, [x, y]) in [('M', a[i]), ('L', a[j]), ('L', z[j]), ('L', z[i])] {
                write!(d, "{op}{x} {y}").unwrap();
            }
            let color = colors[i].color();
            if dash[i] == Dash::Solid {
                writeln!(self.body, r#"<path d="{d}Z" {}/>"#, ink("fill", color, self.alpha)).unwrap();
                continue;
            }
            self.clip(&format!(r#"<path d="{d}Z"/>"#));
            let (len, corner) = if i % 2 == 0 { (r.w, l) } else { (r.h, t) };
            let turn = if i % 2 == 0 { 0 } else { 90 };
            let stroke = ink("stroke", color, self.alpha);
            // A dot is as wide as its side and a dash as deep as the box: that's what it has of a side's round ends.
            let deep = if dash[i] == Dash::Dashed { r.w.max(r.h) } else { w };
            let (x, y) = match i {
                0 => (r.x, r.y + deep / 2.),
                1 => (r.right() - deep / 2., r.y),
                2 => (r.x, r.bottom() - deep / 2.),
                _ => (r.x + deep / 2., r.y),
            };
            let (line, pattern) = if dash[i] == Dash::Dashed {
                // A side starts with its corner and a dash.
                let unit = 3. * w.max(1.);
                let mut line = String::new();
                let n = (corner / unit).ceil();
                for k in 0..n as usize {
                    let at = |k: f32| corner * k / n;
                    write!(line, "M{} 0H{}", at(k as f32), at(k as f32 + 1.)).unwrap();
                }
                write!(line, "M{corner} 0H{}", len.max(corner)).unwrap();
                (line, format!(r#"stroke-dasharray="{unit}""#))
            } else {
                let n = ((len - w) / (2. * w)).round().max(1.);
                let step = ((len - w) / n).max(w);
                let pattern = format!(
                    r#"stroke-linecap="round" stroke-dasharray="0 {step}" stroke-dashoffset="{}""#,
                    -0.5 * w.min(len)
                );
                (format!("M0 0H{len}"), pattern)
            };
            writeln!(self.body,r#"<path transform="translate({x} {y}) rotate({turn})" d="{line}" fill="none" {stroke} stroke-width="{deep}" {pattern}/>"#).unwrap();
            self.end()?;
        }
        self.end()
    }
}

fn enclose(a: Rect, b: Rect) -> Rect {
    let x = a.x.min(b.x);
    let y = a.y.min(b.y);
    Rect::new(x, y, a.right().max(b.right()) - x, a.bottom().max(b.bottom()) - y)
}
