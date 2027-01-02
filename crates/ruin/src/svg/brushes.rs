//! SVG paint servers and filters in the drawing's local coordinates.

use super::*;
use paint::{Brush, Paint, Spread, Stop, Tile};
use vector::{LineCap, LineJoin, PathStyle, Transform};

impl Writer {
    pub(super) fn brush(&mut self, style: &PathStyle, brush: &Brush) -> Result<String, String> {
        let (attr, mut attrs) = match style {
            PathStyle::Fill(rule) => ("fill", format!(r#"fill-rule="{}""#, geometry::rule(*rule))),
            PathStyle::Stroke(s) => {
                let cap = match s.cap {
                    LineCap::Butt => "butt",
                    LineCap::Round => "round",
                    LineCap::Square => "square",
                };
                let join = match s.join {
                    LineJoin::Miter => "miter",
                    LineJoin::Round => "round",
                    LineJoin::Bevel => "bevel",
                };
                let mut attrs = format!(
                    r#"fill="none" stroke-width="{}" stroke-linecap="{cap}" stroke-linejoin="{join}" stroke-miterlimit="{}""#,
                    s.width, s.miter_limit
                );
                if let Some(d) = &s.dash {
                    let pattern = d.lengths().iter().map(f32::to_string).collect::<Vec<_>>().join(" ");
                    write!(
                        attrs,
                        r#" stroke-dasharray="{pattern}" stroke-dashoffset="{}""#,
                        d.offset
                    )
                    .unwrap();
                }
                ("stroke", attrs)
            }
        };
        attrs.push(' ');
        match brush {
            Brush::Solid(c) => attrs.push_str(&ink(attr, *c, self.alpha)),
            Brush::Gradient(g) => {
                let map = vector::invert(&g.to_unit).ok_or("singular gradient")?;
                attrs.push_str(&self.gradient(attr, map, g.focal, g.spread, &g.stops, [0., 1.]));
            }
        }
        Ok(attrs)
    }

    pub(super) fn fill(&mut self, paint: &Paint, bounds: Rect) -> Result<String, String> {
        let (map, focal, stops, repeat, tile) = match paint {
            Paint::Solid(c) => return Ok(ink("fill", *c, self.alpha)),
            Paint::Conic { .. } => return Err("conic gradient".into()),
            Paint::Linear {
                start: [x, y],
                end: [u, v],
                stops,
                repeat,
                tile,
            } => {
                let (dx, dy) = (u - x, v - y);
                ([dx, dy, -dy, dx, *x, *y], None, stops, repeat, tile)
            }
            Paint::Radial {
                center: [x, y],
                radius: [rx, ry],
                stops,
                repeat,
                tile,
            } => ([*rx, 0., 0., *ry, *x, *y], Some([0., 0.]), stops, repeat, tile),
        };
        let spread = if *repeat { Spread::Repeat } else { Spread::Pad };
        let first = stops.first().ok_or("gradient without stops")?.offset;
        let last = stops.last().unwrap().offset;
        if focal.is_some() && (first < 0. || (*repeat && first != 0.)) {
            return Err("radial gradient with a negative or offset repeating start".into());
        }
        let range = if *repeat {
            [first, last]
        } else {
            [first.min(0.), last.max(1.)]
        };
        let fill = self.gradient("fill", map, focal, spread, stops, range);
        if let Some(t) = tile {
            let rect = Rect::new(t.origin[0], t.origin[1], t.size[0], t.size[1]);
            let element = format!("<rect {} {fill}/>", geometry::area(rect));
            return Ok(self.pattern(t, bounds, &element));
        }
        Ok(fill)
    }

    /// The columns of map are the axes of the unit gradient. A CSS gradient's first and
    /// last stops need not be at 0 and 1. SVG clamps stops, so move the ends instead.
    fn gradient(
        &mut self,
        attr: &str,
        map: Transform,
        focal: Option<[f32; 2]>,
        spread: Spread,
        stops: &[Stop],
        [start, end]: [f32; 2],
    ) -> String {
        let span = end - start;
        if span <= 0. {
            return ink(attr, stops.last().unwrap().color, self.alpha);
        }
        let id = self.id();
        let spread = match spread {
            Spread::Pad => "pad",
            Spread::Repeat => "repeat",
            Spread::Reflect => "reflect",
        };
        let (tag, coords) = match focal {
            None => ("linearGradient", format!(r#"x1="{start}" y1="0" x2="{end}" y2="0""#)),
            Some([x, y]) => (
                "radialGradient",
                format!(r#"cx="0" cy="0" r="{end}" fx="{x}" fy="{y}""#),
            ),
        };
        let [a, b, c, d, e, f] = map;
        write!(self.defs,r#"<{tag} id="r{id}" gradientUnits="userSpaceOnUse" {coords} gradientTransform="matrix({a} {b} {c} {d} {e} {f})" spreadMethod="{spread}">"#).unwrap();
        for stop in stops {
            let offset = (stop.offset - start) / span;
            let color = ink("stop", stop.color, self.alpha);
            write!(self.defs, r#"<stop offset="{offset}" {color}/>"#).unwrap();
        }
        writeln!(self.defs, "</{tag}>").unwrap();
        format!(r#"{attr}="url(#r{id})""#)
    }

    /// The viewBox keeps the original coordinates of a tile. On a nonrepeating
    /// axis, make the period big enough to put both neighbors outside the clip.
    pub(super) fn pattern(&mut self, t: &Tile, bounds: Rect, element: &str) -> String {
        let id = self.id();
        let [x, y] = t.origin;
        let [w, h] = std::array::from_fn(|i| {
            if t.repeat[i] {
                t.size[i] + t.gap[i]
            } else {
                t.size[i] + [bounds.w, bounds.h][i] + (t.origin[i] - [bounds.x, bounds.y][i]).abs()
            }
        });
        writeln!(self.defs,r#"<pattern id="r{id}" patternUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}">{element}</pattern>"#).unwrap();
        format!(r#"fill="url(#r{id})""#)
    }

    pub(super) fn blur(&mut self, sigma: f32, bounds: Rect) -> String {
        if sigma <= 0. {
            return String::new();
        }
        let id = self.id();
        writeln!(
            self.defs,
            r#"<filter id="r{id}" filterUnits="userSpaceOnUse" {}><feGaussianBlur stdDeviation="{sigma}"/></filter>"#,
            geometry::area(bounds)
        )
        .unwrap();
        format!(r#" filter="url(#r{id})""#)
    }

    pub(super) fn filter(&mut self, steps: &[FilterStep]) -> Result<String, String> {
        let id = self.id();
        write!(
            self.defs,
            r#"<filter id="r{id}" color-interpolation-filters="sRGB" x="-100%" y="-100%" width="300%" height="300%">"#
        )
        .unwrap();
        for step in steps {
            match *step {
                FilterStep::Blur(s) => write!(self.defs, r#"<feGaussianBlur stdDeviation="{s}"/>"#).unwrap(),
                FilterStep::Matrix(m) => {
                    // SVG matrices act on straight RGBA, Ruin's on premultiplied RGBA.
                    if m[12..15] != [0.; 3] {
                        return Err("filter with color-dependent alpha".into());
                    }
                    let a = m[15];
                    self.defs.push_str(r#"<feColorMatrix type="matrix" values=""#);
                    for row in m[..12].as_chunks::<4>().0 {
                        let k = if a == 0. { 0. } else { 1. / a };
                        write!(
                            self.defs,
                            "{} {} {} 0 {} ",
                            row[0] * k,
                            row[1] * k,
                            row[2] * k,
                            row[3] * k
                        )
                        .unwrap();
                    }
                    write!(self.defs, r#"0 0 0 {a} 0"/>"#).unwrap();
                }
                FilterStep::Shadow {
                    offset: [x, y],
                    sigma,
                    color,
                } => {
                    let flood = ink("flood", color, 1.);
                    write!(
                        self.defs,
                        r#"<feDropShadow dx="{x}" dy="{y}" stdDeviation="{sigma}" {flood}/>"#
                    )
                    .unwrap();
                }
                FilterStep::ShadowOnly { .. } => return Err("standalone shadow filter".into()),
                FilterStep::Tritone { .. } => return Err("tritone filter".into()),
            }
        }
        self.defs.push_str("</filter>\n");
        Ok(format!(r#" filter="url(#r{id})""#))
    }
}
