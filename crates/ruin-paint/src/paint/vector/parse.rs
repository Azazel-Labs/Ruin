//! Reading SVG's attribute syntax: path data, number lists and transforms.

use super::{Path, PathBuilder, Point, Transform};
use crate::paint::vector::{ArcSize, ArcTurn};
use crate::style::path::Numbers;

/// Reads SVG path data (`d`). Like SVG, it draws up to the first error, and reports whether there was one.
pub fn parse_path_data(d: &str) -> (Path, bool) {
    let mut p = PathBuilder::new();
    let mut r = Numbers::new(d);
    let mut cmd = 0u8;
    // The last curve's second control point, for `S` and `T` to reflect.
    let mut last_cubic: Option<Point> = None;
    let mut last_quad: Option<Point> = None;
    let mut ok = true;
    while let Some(c) = r.peek() {
        if c.is_ascii_alphabetic() {
            cmd = c;
            r.bump();
            if matches!(c, b'Z' | b'z') {
                p.close();
                (last_cubic, last_quad) = (None, None);
                continue;
            }
        } else if cmd == 0 || matches!(cmd, b'Z' | b'z') {
            ok = false;
            break;
        }
        let rel = cmd.is_ascii_lowercase();
        let o = if rel { p.current() } else { [0.0, 0.0] };
        let pt = |r: &mut Numbers<'_>| -> Option<Point> { Some([r.number()? + o[0], r.number()? + o[1]]) };
        let done = (|| -> Option<()> {
            let (mut cubic, mut quad) = (None, None);
            match cmd.to_ascii_uppercase() {
                b'M' => {
                    p.move_to(pt(&mut r)?);
                    // Pairs after a moveto are linetos.
                    cmd = if rel { b'l' } else { b'L' };
                }
                b'L' => p.line_to(pt(&mut r)?),
                b'H' => {
                    let x = r.number()? + o[0];
                    p.line_to([x, p.current()[1]]);
                }
                b'V' => {
                    let y = r.number()? + o[1];
                    p.line_to([p.current()[0], y]);
                }
                b'C' => {
                    let (c1, c2, e) = (pt(&mut r)?, pt(&mut r)?, pt(&mut r)?);
                    p.cubic_to(c1, c2, e);
                    cubic = Some(c2);
                }
                b'S' => {
                    let cur = p.current();
                    let c1 = last_cubic.map_or(cur, |c| [2.0 * cur[0] - c[0], 2.0 * cur[1] - c[1]]);
                    let (c2, e) = (pt(&mut r)?, pt(&mut r)?);
                    p.cubic_to(c1, c2, e);
                    cubic = Some(c2);
                }
                b'Q' => {
                    let (c, e) = (pt(&mut r)?, pt(&mut r)?);
                    p.quad_to(c, e);
                    quad = Some(c);
                }
                b'T' => {
                    let cur = p.current();
                    let c = last_quad.map_or(cur, |c| [2.0 * cur[0] - c[0], 2.0 * cur[1] - c[1]]);
                    let e = pt(&mut r)?;
                    p.quad_to(c, e);
                    quad = Some(c);
                }
                b'A' => {
                    let (rx, ry, rot) = (r.number()?, r.number()?, r.number()?);
                    let (large, sweep) = (r.flag()?, r.flag()?);
                    let e = pt(&mut r)?;
                    p.arc_to(rx, ry, rot, ArcSize::when(large), ArcTurn::when(sweep), e);
                }
                _ => return None,
            }
            (last_cubic, last_quad) = (cubic, quad);
            Some(())
        })();
        if done.is_none() {
            ok = false;
            break;
        }
    }
    (p.finish(), ok)
}

/// A list of numbers, as `points` and `viewBox` hold; `None` if anything else is in it.
pub fn parse_numbers(s: &str, out: &mut Vec<f32>) -> Option<()> {
    out.clear();
    let mut r = Numbers::new(s);
    while !r.at_end() {
        out.push(r.number()?);
    }
    Some(())
}

/// SVG's `transform` attribute, shared with the validator for `patternTransform`.
pub fn parse_transform(s: &str) -> Option<Transform> {
    crate::style::path::svg_transform(s)
}
