//! Path geometry, clip chains and the two contours of a CSS border.

use super::*;
use paint::{ClipPath, Dash, ExactShape, RRect};
use vector::{FillRule, Seg, Transform};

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

fn contour(s: RRect) -> String {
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

impl Writer {
    pub(super) fn clip(&mut self, parts: &str) {
        let id = self.id();
        writeln!(
            self.defs,
            r#"<clipPath id="r{id}" clipPathUnits="userSpaceOnUse">{parts}</clipPath>"#
        )
        .unwrap();
        self.group(&format!(r#"clip-path="url(#r{id})""#));
    }

    pub(super) fn clip_path(&mut self, clip: &ClipPath) -> Result<(), String> {
        let mut parts = String::new();
        for part in clip.parts.iter() {
            if !part.is_plain() {
                return Err("compound clip operation".into());
            }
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
        Ok(())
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
        let inner = outer.inset(widths);
        let band = ring(outer, inner);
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
            let (x, y) = match i {
                0 => (r.x, r.y + w / 2.),
                1 => (r.right() - w / 2., r.y),
                2 => (r.x, r.bottom() - w / 2.),
                _ => (r.x + w / 2., r.y),
            };
            let turn = if i % 2 == 0 { 0 } else { 90 };
            let stroke = ink("stroke", color, self.alpha);
            let pattern = if dash[i] == Dash::Dashed {
                let unit = 3. * w.max(1.);
                format!(r#"stroke-dasharray="{unit} {unit}" stroke-dashoffset="{}""#, -corner)
            } else {
                let n = ((len - w) / (2. * w)).round().max(1.);
                let step = ((len - w) / n).max(w);
                format!(
                    r#"stroke-linecap="round" stroke-dasharray="0 {step}" stroke-dashoffset="{}""#,
                    -0.5 * w.min(len)
                )
            };
            writeln!(self.body,r#"<path transform="translate({x} {y}) rotate({turn})" d="M0 0H{len}" fill="none" {stroke} stroke-width="{w}" {pattern}/>"#).unwrap();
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
