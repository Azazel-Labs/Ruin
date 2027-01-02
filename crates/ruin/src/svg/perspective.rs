//! What's seen in perspective, which SVG's transforms can't do: plain shapes and letters are written where each of their
//! points is seen, and the rest as pictures.

use super::*;
use paint::{Brush, ExactShape, Paint, RRect};
use vector::{FillRule, PathStyle, Point, Polylines, Projective, Seg};

/// How far from the curve it stands for a piece of one may stray, in the page's pixels.
const STRAY: f32 = 0.05;

/// What's seen through a projection.
struct View<'a> {
    /// From the coordinates inside each transform that's open to those the projection is in.
    maps: Vec<Projective>,
    /// What opened each, outermost first.
    opened: Vec<&'a Cmd>,
    /// Pixels of the page to one of what the projection is in.
    zoom: f32,
}

impl Writer {
    /// Draws the projection that command `index` opens, and returns the index of the one after it.
    pub(super) fn projection(&mut self, p: &Projective, index: usize, from: &mut Source<'_>) -> Result<usize, String> {
        let list = from.list;
        let end = end_of(&list.cmds, index);
        let Some(all) = list.cmds.get(index..=end) else {
            return Err("unclosed drawing group".into());
        };
        let pixels = paint::projection_layers(all, paint::DrawnIn::Page)[0];
        if pixels || all.iter().any(|c| matches!(c, Cmd::PushMask { .. })) {
            let cmds = std::iter::once(Cmd::PushTransform(self.at()))
                .chain(all.iter().cloned())
                .chain([Cmd::PopTransform])
                .collect();
            self.picture(cmds, end, from)?;
            return Ok(end + 1);
        }
        let mut view = View {
            maps: vec![*p],
            opened: vec![&all[0]],
            zoom: vector::max_scale(&self.at()),
        };
        for cmd in &all[1..all.len() - 1] {
            self.seen_through(&mut view, cmd, end, from)?;
        }
        Ok(end + 1)
    }

    /// Draws one command of a projection that ends at command `end`.
    fn seen_through<'a>(
        &mut self,
        view: &mut View<'a>,
        cmd: &'a Cmd,
        end: usize,
        from: &mut Source<'_>,
    ) -> Result<(), String> {
        let map = *view.maps.last().ok_or("unmatched transform end")?;
        let further = |inner: &Projective| vector::concat_projective(&map, inner);
        match cmd {
            Cmd::PushTransform(t) => {
                view.maps.push(further(&vector::projective_of(t)));
                view.opened.push(cmd);
            }
            Cmd::PushProjection(p) => {
                view.maps.push(further(p));
                view.opened.push(cmd);
            }
            Cmd::PopTransform | Cmd::PopProjection => {
                view.maps.pop();
                view.opened.pop();
            }
            Cmd::PushClip(r) => {
                let d = view.outline(&outline_of(*r));
                self.clip(&format!(r#"<path d="{d}"/>"#));
            }
            Cmd::PopClip => self.end()?,
            Cmd::PushLayer { .. } | Cmd::PopLayer | Cmd::PushOpacity { .. } | Cmd::PopOpacity => {
                // `nest` keeps what backdrops read, and none of them is in here.
                let open = std::mem::take(&mut self.open);
                self.nest(cmd, 0, from.list)?;
                self.open = open;
            }
            _ => {
                let Some((d, ink)) = self.plain(view, cmd, from)? else {
                    return self.pictured(view, cmd, end, from);
                };
                if !d.is_empty() {
                    writeln!(self.body, r#"<path d="{d}" {ink}/>"#).unwrap();
                }
            }
        }
        Ok(())
    }

    /// Draws one command as a picture of it as it's seen.
    fn pictured(&mut self, view: &View<'_>, cmd: &Cmd, end: usize, from: &mut Source<'_>) -> Result<(), String> {
        let mut cmds = vec![Cmd::PushTransform(self.at())];
        cmds.extend(view.opened.iter().map(|&c| c.clone()));
        cmds.push(cmd.clone());
        cmds.extend(view.opened.iter().rev().map(|c| match c {
            Cmd::PushProjection(_) => Cmd::PopProjection,
            _ => Cmd::PopTransform,
        }));
        cmds.push(Cmd::PopTransform);
        self.picture(cmds, end, from)
    }

    /// What draws one command as a path, or `None` for one that takes more than that.
    fn plain(&mut self, view: &View<'_>, cmd: &Cmd, from: &mut Source<'_>) -> Result<Option<(String, String)>, String> {
        Ok(match cmd {
            Cmd::Fill {
                shape,
                paint: Paint::Solid(c),
                ..
            } => Some((view.outline(&outline_of(*shape)), ink("fill", *c, self.alpha))),
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
            } if *colors == [colors[0]; 4] && *dash == [paint::Dash::Solid; 4] => {
                let mut segs = outline_of(*outer).segs().to_vec();
                segs.extend_from_slice(outline_of(outer.inset(*widths)).segs());
                let ink = ink("fill", colors[0].color(), self.alpha);
                Some((
                    view.outline(&vector::Path::from_segs(segs)),
                    format!(r#"fill-rule="evenodd" {ink}"#),
                ))
            }
            Cmd::Path {
                path,
                transform,
                style,
                brush: Brush::Solid(c),
            } => {
                let ink = ink("fill", *c, self.alpha);
                Some(match style {
                    PathStyle::Fill(rule) => {
                        let rule = match rule {
                            FillRule::NonZero => "",
                            FillRule::EvenOdd => r#"fill-rule="evenodd" "#,
                        };
                        (view.outline(&path.transformed(transform)), format!("{rule}{ink}"))
                    }
                    PathStyle::Stroke(s) => (view.stroke(path, transform, s), ink),
                })
            }
            Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                mask,
                origin,
                glyphs,
            } if *blur == 0. && *stroke == 0. => {
                let run = from.list.glyphs.get(glyphs.range()).ok_or("invalid glyph run")?;
                let colored = !mask && from.fonts.has_color(*font);
                let opaque = Rgba8::pack(Color { a: 1., ..*color }).0.to_le_bytes();
                let mut d = String::new();
                for g in run {
                    if colored && from.fonts.color_art(*font, g.glyph, opaque).is_some() {
                        return Ok(None);
                    }
                    let letter = outline(from.fonts, *font, g.glyph, *size, *skew, false);
                    let place = [1., 0., 0., 1., origin[0] + g.x, origin[1] + g.y];
                    d.push_str(&view.outline(&letter.transformed(&place)));
                }
                Some((d, ink("fill", *color, self.alpha)))
            }
            _ => None,
        })
    }
}

fn outline_of(s: RRect) -> vector::Path {
    if s.rect.w <= 0. || s.rect.h <= 0. {
        return vector::Path::default();
    }
    ExactShape::Rounded(s).path()
}

impl View<'_> {
    fn map(&self) -> &Projective {
        self.maps.last().unwrap_or(&[1., 0., 0., 1., 0., 0., 0., 0., 1.])
    }

    /// `path` as it's seen: a path's `d`.
    fn outline(&self, path: &vector::Path) -> String {
        let map = self.map();
        let near = vector::near_w(map);
        let depth = |p: Point| map[6] * p[0] + map[7] * p[1] + map[8];
        let points = path.segs().iter().flat_map(|s| match *s {
            Seg::Move(p) | Seg::Line(p) => [Some(p), None, None],
            Seg::Quad(a, p) => [Some(a), Some(p), None],
            Seg::Cubic(a, b, p) => [Some(a), Some(b), Some(p)],
            Seg::Close => [None; 3],
        });
        let (least, most) = points
            .flatten()
            .map(depth)
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), w| (a.min(w), b.max(w)));
        if most.is_nan() || most <= near {
            return String::new();
        }
        if least <= near {
            // Some of it is behind the eye.
            let mut lines = Polylines::default();
            let scale = self.scale(path);
            vector::flatten(path, &[scale, 0., 0., scale, 0., 0.], &vector::IDENTITY, &mut lines);
            return self.polygons(&lines);
        }
        let mut d = String::new();
        let mut at = [0., 0.];
        let mut start = at;
        for seg in path.segs() {
            match *seg {
                Seg::Move(p) => {
                    self.step(&mut d, 'M', &[p]);
                    (at, start) = (p, p);
                }
                Seg::Line(p) => {
                    self.step(&mut d, 'L', &[p]);
                    at = p;
                }
                Seg::Quad(a, p) => {
                    // Its points are seen nearer and farther than one another, so a curve between them isn't the one
                    // that's seen, but in short enough pieces it is.
                    self.pieces([at, a, a, p], depth, |from, to| {
                        let mid = blossom2([at, a, p], from, to);
                        self.step(&mut d, 'Q', &[mid, blossom2([at, a, p], to, to)]);
                    });
                    at = p;
                }
                Seg::Cubic(a, b, p) => {
                    let c = [at, a, b, p];
                    self.pieces(c, depth, |from, to| {
                        let points = [
                            blossom3(c, [from, from, to]),
                            blossom3(c, [from, to, to]),
                            blossom3(c, [to; 3]),
                        ];
                        self.step(&mut d, 'C', &points);
                    });
                    at = p;
                }
                Seg::Close => {
                    d.push('Z');
                    at = start;
                }
            }
        }
        d
    }

    /// Calls `piece` with the ends of each piece of the curve through `c`.
    fn pieces(&self, c: [Point; 4], depth: impl Fn(Point) -> f32, mut piece: impl FnMut(f32, f32)) {
        let w = c.map(depth);
        let (least, most) = (w.into_iter().fold(w[0], f32::min), w.into_iter().fold(w[0], f32::max));
        let seen = c.map(|p| vector::project(self.map(), p).unwrap_or(p));
        let length: f32 = seen
            .windows(2)
            .map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]))
            .sum();
        // Twice the pieces stray a quarter as far.
        let stray = (most / least - 1.) * length * self.zoom / 4.;
        let n = (stray / STRAY).sqrt().ceil().clamp(1., 64.) as usize;
        for i in 0..n {
            piece(i as f32 / n as f32, (i + 1) as f32 / n as f32);
        }
    }

    fn step(&self, d: &mut String, op: char, points: &[Point]) {
        d.push(op);
        for (i, &p) in points.iter().enumerate() {
            let [x, y] = vector::project(self.map(), p).unwrap_or(p);
            let gap = if i == 0 { "" } else { " " };
            write!(d, "{gap}{} {}", fine(x), fine(y)).unwrap();
        }
    }

    /// Pixels of the page to one of `path`'s, where it's seen largest.
    fn scale(&self, path: &vector::Path) -> f32 {
        let Some([x0, y0, x1, y1]) = paint::edges::bounds_through(path, &vector::IDENTITY) else {
            return 1.;
        };
        let most = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
            .into_iter()
            .filter_map(|p| vector::projective_frame(self.map(), p))
            .map(|(_, [a, b, c, d])| vector::max_scale(&[a, b, c, d, 0., 0.]))
            .fold(0., f32::max);
        (most * self.zoom).clamp(0.01, 64.)
    }

    fn stroke(&self, path: &vector::Path, transform: &Transform, s: &vector::Stroke) -> String {
        let scale = self.scale(&path.transformed(transform)) * vector::max_scale(transform);
        let (mut lines, mut dashes, mut out) = (Polylines::default(), Polylines::default(), Polylines::default());
        vector::flatten(path, &[scale, 0., 0., scale, 0., 0.], &vector::IDENTITY, &mut lines);
        if let Some(d) = &s.dash {
            vector::dash(&lines, d, &mut dashes);
            lines = dashes;
        }
        vector::stroke(&lines, s, scale, &mut out);
        // All turned the same way, those that overlap add up instead of leaving holes.
        for i in 0..out.len() {
            let points = out.get_mut(i);
            if vector::signed_area(points) < 0. {
                points.reverse();
            }
            for p in points {
                *p = vector::apply(transform, *p);
            }
        }
        self.polygons(&out)
    }

    /// Polygons as they're seen, without what of them is behind the eye.
    fn polygons(&self, lines: &Polylines) -> String {
        let map = self.map();
        let near = vector::near_w(map);
        let depth = |p: Point| map[6] * p[0] + map[7] * p[1] + map[8];
        let mut d = String::new();
        for (points, _) in lines.iter() {
            let mut op = 'M';
            for (i, &p) in points.iter().enumerate() {
                let from = points[(i + points.len() - 1) % points.len()];
                let (a, b) = (depth(from), depth(p));
                if (a > near) != (b > near) {
                    // A little in front of where it can't be seen.
                    let t = (near * 1.01 - a) / (b - a);
                    let cut = [from[0] + (p[0] - from[0]) * t, from[1] + (p[1] - from[1]) * t];
                    self.step(&mut d, op, &[cut]);
                    op = 'L';
                }
                if b > near {
                    self.step(&mut d, op, &[p]);
                    op = 'L';
                }
            }
            if op == 'L' {
                d.push('Z');
            }
        }
        d
    }
}

/// `v` to a thousandth, and no farther away than a viewer can take.
fn fine(v: f32) -> f32 {
    (v.clamp(-1e6, 1e6) * 1000.).round() / 1000. + 0.
}

fn between(a: Point, b: Point, t: f32) -> Point {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}

/// The point of a quadratic curve that `s` and `t` have between them: the middle one of its piece from `s` to `t`.
fn blossom2([a, b, c]: [Point; 3], s: f32, t: f32) -> Point {
    between(between(a, b, s), between(b, c, s), t)
}

fn blossom3([a, b, c, d]: [Point; 4], [r, s, t]: [f32; 3]) -> Point {
    blossom2([between(a, b, r), between(b, c, r), between(c, d, r)], s, t)
}
