//! A baked display list as bytes: every command, with the images it draws and the effects' shapes it recorded.

use super::wire::{CaptureError, Reader, Writer};
use super::*;
use crate::fx::Instance;
use crate::paint::vector::{Dash as PathDash, FillRule, LineCap, LineJoin, Path, PathStyle, Seg, Stroke};

/// The images and paths that written commands draw, each once.
#[derive(Default)]
pub(crate) struct Tables {
    pub(crate) images: Vec<Arc<image::Image>>,
    /// The paths, when commands name them by number (see [`Tables::with_paths`]).
    pub(crate) paths: Option<Vec<Arc<Path>>>,
    /// The images' and paths' numbers by where they are in memory: the lists above keep them there.
    images_at: SlimMap<usize, u32>,
    paths_at: SlimMap<usize, u32>,
    /// The paths' numbers by [`Path::key`], as one made again for each frame is somewhere else each time.
    paths_by_key: FastMap<u64, u32>,
}

impl Tables {
    /// Tables for commands of many lists: a path is in the table too, and commands name it by its number rather than
    /// hold its segments.
    pub(crate) fn with_paths() -> Tables {
        Tables {
            paths: Some(Vec::new()),
            ..Tables::default()
        }
    }

    fn image(&mut self, image: &Arc<image::Image>) -> u32 {
        *self.images_at.entry(Arc::as_ptr(image) as usize).or_insert_with(|| {
            self.images.push(image.clone());
            (self.images.len() - 1) as u32
        })
    }

    /// Writes `p`, or its number.
    fn path(&mut self, w: &mut Writer, p: &Arc<Path>) {
        let Some(paths) = &mut self.paths else {
            return path(w, p);
        };
        let place = Arc::as_ptr(p) as usize;
        if let Some(&k) = self.paths_at.get(&place) {
            return w.u32(k);
        }
        let k = match self.paths_by_key.get(&p.key()) {
            Some(&k) if *paths[k as usize] == **p => k,
            _ => {
                paths.push(p.clone());
                let k = (paths.len() - 1) as u32;
                self.paths_at.insert(place, k);
                self.paths_by_key.insert(p.key(), k);
                k
            }
        };
        w.u32(k);
    }
}

/// What commands name by number, to read them with: [`Tables`], read back.
#[derive(Clone, Copy)]
pub(crate) struct Named<'a> {
    pub(crate) images: &'a [Arc<image::Image>],
    /// The paths, when the commands were written [`with_paths`](Tables::with_paths).
    pub(crate) paths: Option<&'a [Arc<Path>]>,
}

impl Named<'_> {
    fn image(&self, r: &mut Reader<'_>) -> Result<Arc<image::Image>, CaptureError> {
        let k = r.u32()? as usize;
        let image = self.images.get(k).cloned();
        image.ok_or_else(|| r.error(format!("image {k} isn't in the capture")))
    }

    fn path(&self, r: &mut Reader<'_>, live: bool) -> Result<Arc<Path>, CaptureError> {
        let Some(paths) = self.paths else {
            let path = read_path(r)?;
            return Ok(Arc::new(if live { path.live() } else { path }));
        };
        let k = r.u32()? as usize;
        let path = paths.get(k).cloned();
        path.ok_or_else(|| r.error(format!("path {k} isn't in the capture")))
    }
}

fn rect(w: &mut Writer, r: Rect) {
    w.f32s(&[r.x, r.y, r.w, r.h]);
}

fn rrect(w: &mut Writer, r: &RRect) {
    rect(w, r.rect);
    w.f32s(&r.radii);
}

pub(crate) fn color(w: &mut Writer, c: Color) {
    w.f32s(&[c.r, c.g, c.b, c.a]);
}

fn stops(w: &mut Writer, stops: &[Stop]) {
    w.len(stops.len());
    for s in stops {
        w.f32(s.offset);
        color(w, s.color);
    }
}

fn tile(w: &mut Writer, t: &Tile) {
    w.f32s(&t.origin);
    w.f32s(&t.size);
    w.bool(t.repeat[0]);
    w.bool(t.repeat[1]);
    w.f32s(&t.gap);
}

fn opt_tile(w: &mut Writer, t: &Option<Arc<Tile>>) {
    w.bool(t.is_some());
    if let Some(t) = t {
        tile(w, t);
    }
}

pub(crate) fn path(w: &mut Writer, p: &Path) {
    w.len(p.segs().len());
    for s in p.segs() {
        match *s {
            Seg::Move(a) => {
                w.u8(0);
                w.f32s(&a);
            }
            Seg::Line(a) => {
                w.u8(1);
                w.f32s(&a);
            }
            Seg::Quad(c, a) => {
                w.u8(2);
                w.f32s(&c);
                w.f32s(&a);
            }
            Seg::Cubic(c1, c2, a) => {
                w.u8(3);
                w.f32s(&c1);
                w.f32s(&c2);
                w.f32s(&a);
            }
            Seg::Close => w.u8(4),
        }
    }
}

fn rule(w: &mut Writer, r: FillRule) {
    w.u8(match r {
        FillRule::NonZero => 0,
        FillRule::EvenOdd => 1,
    });
}

fn filter_steps(w: &mut Writer, steps: &[FilterStep]) {
    w.len(steps.len());
    for s in steps {
        match *s {
            FilterStep::Blur(sigma) => {
                w.u8(0);
                w.f32(sigma);
            }
            FilterStep::Matrix(m) => {
                w.u8(1);
                w.f32s(&m);
            }
            FilterStep::Shadow {
                offset,
                sigma,
                color: c,
            } => {
                w.u8(2);
                w.f32s(&offset);
                w.f32(sigma);
                color(w, c);
            }
            FilterStep::ShadowOnly {
                offset,
                sigma,
                color: c,
            } => {
                w.u8(3);
                w.f32s(&offset);
                w.f32(sigma);
                color(w, c);
            }
            FilterStep::Tritone {
                dark,
                midtone,
                bright,
                blend,
            } => {
                w.u8(4);
                color(w, dark);
                color(w, midtone);
                color(w, bright);
                w.f32(blend);
            }
        }
    }
}

fn paint(w: &mut Writer, p: &Paint) {
    match p {
        Paint::Solid(c) => {
            w.u8(0);
            color(w, *c);
        }
        Paint::Linear {
            start,
            end,
            stops: s,
            repeat,
            tile: t,
        } => {
            w.u8(1);
            w.f32s(start);
            w.f32s(end);
            stops(w, s);
            w.bool(*repeat);
            opt_tile(w, t);
        }
        Paint::Radial {
            center,
            radius,
            stops: s,
            repeat,
            tile: t,
        } => {
            w.u8(2);
            w.f32s(center);
            w.f32s(radius);
            stops(w, s);
            w.bool(*repeat);
            opt_tile(w, t);
        }
        Paint::Conic {
            center,
            from,
            aspect,
            stops: s,
            repeat,
            tile: t,
        } => {
            w.u8(3);
            w.f32s(center);
            w.f32(*from);
            w.f32(*aspect);
            stops(w, s);
            w.bool(*repeat);
            opt_tile(w, t);
        }
    }
}

fn bools4(w: &mut Writer, b: [bool; 4]) {
    w.u8(b.iter().enumerate().fold(0, |m, (k, &on)| m | (u8::from(on) << k)));
}

fn instance(w: &mut Writer, i: &Instance) {
    for v in i.u {
        w.u32(v);
    }
    w.f32s(&i.ab);
    w.f32s(&i.pn);
    w.f32s(&i.rg);
    w.f32s(&i.dash);
}

/// Writes a baked list (see [`bake`]): no tracks, no animated shadows, its effects replaying what they drew.
pub(crate) fn write_list(w: &mut Writer, list: &DisplayList, tables: &mut Tables, effects: &[EffectDraw]) {
    w.f32(list.size.0);
    w.f32(list.size.1);
    color(w, list.canvas);
    w.f64(list.time);
    w.len(list.cmds.len());
    for (i, cmd) in list.cmds.iter().enumerate() {
        let drawn = effects
            .binary_search_by_key(&(i as u32), |e| e.cmd)
            .map_or(&[][..], |k| &effects[k].instances[..]);
        write_cmd(w, cmd, list, tables, drawn);
    }
}

pub(crate) fn write_cmd(w: &mut Writer, cmd: &Cmd, list: &DisplayList, tables: &mut Tables, drawn: &[Instance]) {
    match cmd {
        Cmd::Fill { shape, paint: p, joins } => {
            w.u8(0);
            rrect(w, shape);
            paint(w, p);
            bools4(w, *joins);
        }
        Cmd::Border {
            outer,
            widths,
            colors,
            dash,
            light,
        } => {
            // Tag 1 has no light, as before there was any.
            w.u8(if light.is_some() { 29 } else { 1 });
            rrect(w, outer);
            w.f32s(widths);
            for c in colors {
                w.u32(c.0);
            }
            for d in dash {
                w.u8(*d as u8);
            }
            for c in light.iter().flat_map(|l| l.iter()) {
                color(w, *c);
            }
        }
        Cmd::Shadow {
            shape,
            color: c,
            sigma,
            clip_out,
        } => {
            w.u8(2);
            rrect(w, shape);
            color(w, *c);
            w.f32(*sigma);
            rrect(w, clip_out);
        }
        Cmd::InsetShadow {
            shape,
            hole,
            color: c,
            sigma,
        } => {
            w.u8(3);
            rrect(w, shape);
            rrect(w, hole);
            color(w, *c);
            w.f32(*sigma);
        }
        // Baked away; drawn as what it shows.
        Cmd::AnimatedShadow(s) => write_cmd(w, &s.draw(s.value), list, tables, drawn),
        Cmd::SeamUnderlay(s) => {
            w.u8(4);
            rrect(w, &s.child);
            rrect(w, &s.bound);
            rrect(w, &s.hole);
            color(w, s.color);
        }
        Cmd::Glyphs {
            font,
            size,
            color: c,
            skew,
            blur,
            stroke,
            mask,
            origin,
            glyphs,
        } => {
            w.u8(5);
            w.u32(font.to_bits());
            w.f32(*size);
            color(w, *c);
            w.f32(*skew);
            w.f32(*blur);
            w.f32(*stroke);
            w.bool(*mask);
            w.f32s(origin);
            let run = list.run(*glyphs);
            w.len(run.len());
            for g in run {
                w.u32(g.glyph);
                w.f32(g.x);
                w.f32(g.y);
            }
        }
        Cmd::PushClip(r) => {
            w.u8(6);
            rrect(w, r);
        }
        Cmd::PushClipPath(c) => {
            w.u8(7);
            w.f32s(&c.transform);
            w.len(c.parts.len());
            for part in c.parts.iter() {
                tables.path(w, &part.path);
                rule(w, part.rule);
                w.u8(part.op as u8);
                w.bool(part.inverted);
                w.f32(part.alpha);
                match &part.exact {
                    None => w.u8(0),
                    Some(ExactShape::Ellipse { center, radii }) => {
                        w.u8(1);
                        w.f32s(center);
                        w.f32s(radii);
                    }
                    Some(ExactShape::Rounded(r)) => {
                        w.u8(2);
                        rrect(w, r);
                    }
                    Some(ExactShape::Polygon(points)) => {
                        w.u8(3);
                        w.len(points.len());
                        for p in points.iter() {
                            w.f32s(p);
                        }
                    }
                    Some(ExactShape::Cut { points, edges }) => {
                        w.u8(4);
                        w.len(points.len());
                        for p in points.iter() {
                            w.f32s(p);
                        }
                        w.u32(*edges);
                    }
                }
            }
        }
        Cmd::PopClip => w.u8(8),
        Cmd::PushLayer {
            opacity,
            blend: BlendMode::Normal,
        } => {
            w.u8(9);
            w.f32(*opacity);
        }
        Cmd::PushLayer { opacity, blend } => {
            w.u8(27);
            w.f32(*opacity);
            w.u8(*blend as u8);
        }
        Cmd::PopLayer => w.u8(10),
        Cmd::PushOpacity { opacity } => {
            w.u8(11);
            w.f32(*opacity);
        }
        Cmd::PopOpacity => w.u8(12),
        Cmd::PushFilter(steps) => {
            w.u8(13);
            filter_steps(w, steps);
        }
        Cmd::PopFilter => w.u8(14),
        Cmd::Backdrop { rect: r, steps } => {
            w.u8(15);
            rect(w, *r);
            filter_steps(w, steps);
        }
        Cmd::PushMask { luminance, inverted } => {
            w.u8(16);
            w.bool(*luminance);
            w.bool(*inverted);
        }
        Cmd::MaskContent => w.u8(17),
        Cmd::PopMask => w.u8(18),
        Cmd::PushTransform(t) => {
            w.u8(19);
            w.f32s(t);
        }
        Cmd::PopTransform => w.u8(20),
        Cmd::PushProjection(p) => {
            w.u8(21);
            w.f32s(p);
        }
        Cmd::PopProjection => w.u8(22),
        Cmd::Path {
            path: p,
            transform,
            style,
            brush,
        } => {
            // A live path is tagged apart, so a replay covers it from its edges as the frame did.
            w.u8(if p.is_live() { 28 } else { 23 });
            tables.path(w, p);
            w.f32s(transform);
            match style {
                PathStyle::Fill(r) => {
                    w.u8(0);
                    rule(w, *r);
                }
                PathStyle::Stroke(s) => {
                    w.u8(1);
                    w.f32(s.width);
                    w.u8(s.cap as u8);
                    w.u8(s.join as u8);
                    w.f32(s.miter_limit);
                    w.bool(s.dash.is_some());
                    if let Some(d) = &s.dash {
                        w.len(d.lengths().len());
                        w.f32s(d.lengths());
                        w.f32(d.offset);
                    }
                }
            }
            match brush {
                Brush::Solid(c) => {
                    w.u8(0);
                    color(w, *c);
                }
                Brush::Gradient(g) => {
                    w.u8(1);
                    w.f32s(&g.to_unit);
                    w.bool(g.focal.is_some());
                    if let Some(f) = g.focal {
                        w.f32s(&f);
                    }
                    w.u8(g.spread as u8);
                    stops(w, &g.stops);
                }
            }
        }
        Cmd::Image {
            image,
            region,
            tint,
            tile: t,
            shape,
            filter,
            joins,
        } => {
            w.u8(24);
            let k = tables.image(image);
            w.u32(k);
            for v in region {
                w.u32(*v);
            }
            for v in tint {
                w.u8(*v);
            }
            tile(w, t);
            rrect(w, shape);
            w.u8(match filter {
                ImageFilter::Crisp => 0,
                ImageFilter::Smooth => 1,
                ImageFilter::Pixelated => 2,
            });
            bools4(w, *joins);
        }
        Cmd::Host { node, shape } => {
            w.u8(25);
            w.u64(node.to_bits());
            rrect(w, shape);
        }
        Cmd::Effect {
            node,
            shape,
            scale,
            call,
        } => {
            w.u8(26);
            w.u64(node.to_bits());
            rrect(w, shape);
            w.f32(*scale);
            w.str(call.name());
            w.u32(call.seed);
            w.f32(call.reach);
            w.len(drawn.len());
            for i in drawn {
                instance(w, i);
            }
        }
    }
}

fn read_rect(r: &mut Reader<'_>) -> Result<Rect, CaptureError> {
    let [x, y, w, h] = r.f32s()?;
    Ok(Rect::new(x, y, w, h))
}

fn read_rrect(r: &mut Reader<'_>) -> Result<RRect, CaptureError> {
    Ok(RRect::new(read_rect(r)?, r.f32s()?))
}

pub(crate) fn read_color(r: &mut Reader<'_>) -> Result<Color, CaptureError> {
    let [cr, g, b, a] = r.f32s()?;
    Ok(Color { r: cr, g, b, a })
}

fn read_stops(r: &mut Reader<'_>) -> Result<Arc<[Stop]>, CaptureError> {
    let n = r.len(20)?;
    (0..n)
        .map(|_| {
            Ok(Stop {
                offset: r.f32()?,
                color: read_color(r)?,
            })
        })
        .collect()
}

fn read_tile(r: &mut Reader<'_>) -> Result<Tile, CaptureError> {
    Ok(Tile {
        origin: r.f32s()?,
        size: r.f32s()?,
        repeat: [r.bool()?, r.bool()?],
        gap: r.f32s()?,
    })
}

fn read_opt_tile(r: &mut Reader<'_>) -> Result<Option<Arc<Tile>>, CaptureError> {
    Ok(if r.bool()? { Some(Arc::new(read_tile(r)?)) } else { None })
}

pub(crate) fn read_path(r: &mut Reader<'_>) -> Result<Path, CaptureError> {
    let n = r.len(1)?;
    let mut segs = Vec::with_capacity(n);
    for _ in 0..n {
        segs.push(match r.u8()? {
            0 => Seg::Move(r.f32s()?),
            1 => Seg::Line(r.f32s()?),
            2 => Seg::Quad(r.f32s()?, r.f32s()?),
            3 => Seg::Cubic(r.f32s()?, r.f32s()?, r.f32s()?),
            4 => Seg::Close,
            k => return Err(r.error(format!("{k} isn't a path segment"))),
        });
    }
    Ok(Path::from_segs(segs))
}

fn read_rule(r: &mut Reader<'_>) -> Result<FillRule, CaptureError> {
    match r.u8()? {
        0 => Ok(FillRule::NonZero),
        1 => Ok(FillRule::EvenOdd),
        k => Err(r.error(format!("{k} isn't a fill rule"))),
    }
}

fn read_steps(r: &mut Reader<'_>) -> Result<Arc<[FilterStep]>, CaptureError> {
    let n = r.len(5)?;
    (0..n)
        .map(|_| {
            Ok(match r.u8()? {
                0 => FilterStep::Blur(r.f32()?),
                1 => FilterStep::Matrix(r.f32s()?),
                2 => FilterStep::Shadow {
                    offset: r.f32s()?,
                    sigma: r.f32()?,
                    color: read_color(r)?,
                },
                3 => FilterStep::ShadowOnly {
                    offset: r.f32s()?,
                    sigma: r.f32()?,
                    color: read_color(r)?,
                },
                4 => FilterStep::Tritone {
                    dark: read_color(r)?,
                    midtone: read_color(r)?,
                    bright: read_color(r)?,
                    blend: r.f32()?,
                },
                k => return Err(r.error(format!("{k} isn't a filter step"))),
            })
        })
        .collect()
}

fn read_paint(r: &mut Reader<'_>) -> Result<Paint, CaptureError> {
    Ok(match r.u8()? {
        0 => Paint::Solid(read_color(r)?),
        1 => Paint::Linear {
            start: r.f32s()?,
            end: r.f32s()?,
            stops: read_stops(r)?,
            repeat: r.bool()?,
            tile: read_opt_tile(r)?,
        },
        2 => Paint::Radial {
            center: r.f32s()?,
            radius: r.f32s()?,
            stops: read_stops(r)?,
            repeat: r.bool()?,
            tile: read_opt_tile(r)?,
        },
        3 => Paint::Conic {
            center: r.f32s()?,
            from: r.f32()?,
            aspect: r.f32()?,
            stops: read_stops(r)?,
            repeat: r.bool()?,
            tile: read_opt_tile(r)?,
        },
        k => return Err(r.error(format!("{k} isn't a paint"))),
    })
}

fn read_bools4(r: &mut Reader<'_>) -> Result<[bool; 4], CaptureError> {
    let m = r.u8()?;
    Ok(std::array::from_fn(|k| m & (1 << k) != 0))
}

fn read_instance(r: &mut Reader<'_>) -> Result<Instance, CaptureError> {
    Ok(Instance {
        u: [r.u32()?, r.u32()?, r.u32()?, r.u32()?],
        ab: r.f32s()?,
        pn: r.f32s()?,
        rg: r.f32s()?,
        dash: r.f32s()?,
    })
}

fn read_node(r: &mut Reader<'_>) -> Result<NodeId, CaptureError> {
    let bits = r.u64()?;
    NodeId::from_bits(bits).ok_or_else(|| r.error("a node id of zero"))
}

fn read_dash(r: &mut Reader<'_>) -> Result<Dash, CaptureError> {
    Ok(match r.u8()? {
        0 => Dash::Solid,
        1 => Dash::Dashed,
        2 => Dash::Dotted,
        k => return Err(r.error(format!("{k} isn't a border dash"))),
    })
}

/// Reads a list [`write_list`] wrote, drawing the images and paths of `named`.
pub(crate) fn read_list(
    r: &mut Reader<'_>,
    named: Named<'_>,
    effects: &mut Vec<EffectDraw>,
) -> Result<DisplayList, CaptureError> {
    let mut list = DisplayList {
        size: (r.f32()?, r.f32()?),
        canvas: read_color(r)?,
        time: r.f64()?,
        ..DisplayList::default()
    };
    let n = r.len(1)?;
    list.cmds.reserve(n);
    for i in 0..n {
        let cmd = read_cmd(r, i as u32, &mut list.glyphs, named, effects)?;
        list.cmds.push(cmd);
    }
    Ok(list)
}

pub(crate) fn read_cmd(
    r: &mut Reader<'_>,
    at: u32,
    glyphs: &mut Vec<GlyphPos>,
    named: Named<'_>,
    effects: &mut Vec<EffectDraw>,
) -> Result<Cmd, CaptureError> {
    Ok(match r.u8()? {
        0 => Cmd::Fill {
            shape: read_rrect(r)?,
            paint: read_paint(r)?,
            joins: read_bools4(r)?,
        },
        tag @ (1 | 29) => Cmd::Border {
            outer: read_rrect(r)?,
            widths: r.f32s()?,
            colors: [Rgba8(r.u32()?), Rgba8(r.u32()?), Rgba8(r.u32()?), Rgba8(r.u32()?)],
            dash: [read_dash(r)?, read_dash(r)?, read_dash(r)?, read_dash(r)?],
            light: match tag {
                29 => Some(Arc::new([
                    read_color(r)?,
                    read_color(r)?,
                    read_color(r)?,
                    read_color(r)?,
                ])),
                _ => None,
            },
        },
        2 => Cmd::Shadow {
            shape: read_rrect(r)?,
            color: read_color(r)?,
            sigma: r.f32()?,
            clip_out: read_rrect(r)?,
        },
        3 => Cmd::InsetShadow {
            shape: read_rrect(r)?,
            hole: read_rrect(r)?,
            color: read_color(r)?,
            sigma: r.f32()?,
        },
        4 => Cmd::SeamUnderlay(Arc::new(SeamUnderlay {
            child: read_rrect(r)?,
            bound: read_rrect(r)?,
            hole: read_rrect(r)?,
            color: read_color(r)?,
        })),
        5 => {
            let font = FontId::from_bits(r.u32()?);
            let size = r.f32()?;
            let color = read_color(r)?;
            let (skew, blur, stroke) = (r.f32()?, r.f32()?, r.f32()?);
            let mask = r.bool()?;
            let origin = r.f32s()?;
            let n = r.len(12)?;
            let start = glyphs.len() as u32;
            for _ in 0..n {
                glyphs.push(GlyphPos {
                    glyph: r.u32()?,
                    x: r.f32()?,
                    y: r.f32()?,
                });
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
                glyphs: GlyphRun {
                    start,
                    end: glyphs.len() as u32,
                },
            }
        }
        6 => Cmd::PushClip(read_rrect(r)?),
        7 => {
            let transform = r.f32s()?;
            let n = r.len(8)?;
            let mut parts = Vec::with_capacity(n);
            for _ in 0..n {
                let path = named.path(r, false)?;
                let rule = read_rule(r)?;
                let op = match r.u8()? {
                    0 => ClipOp::Union,
                    1 => ClipOp::Subtract,
                    2 => ClipOp::Intersect,
                    3 => ClipOp::Difference,
                    k => return Err(r.error(format!("{k} isn't a clip op"))),
                };
                let inverted = r.bool()?;
                let alpha = r.f32()?;
                let exact = match r.u8()? {
                    0 => None,
                    1 => Some(ExactShape::Ellipse {
                        center: r.f32s()?,
                        radii: r.f32s()?,
                    }),
                    2 => Some(ExactShape::Rounded(read_rrect(r)?)),
                    3 => {
                        let n = r.len(8)?;
                        let points: Result<Vec<_>, _> = (0..n).map(|_| r.f32s()).collect();
                        Some(ExactShape::Polygon(points?.into()))
                    }
                    4 => {
                        let n = r.len(8)?;
                        let points: Result<Vec<_>, _> = (0..n).map(|_| r.f32s()).collect();
                        Some(ExactShape::Cut {
                            points: points?.into(),
                            edges: r.u32()?,
                        })
                    }
                    k => return Err(r.error(format!("{k} isn't an exact clip shape"))),
                };
                parts.push(ClipPart {
                    path,
                    rule,
                    op,
                    inverted,
                    alpha,
                    exact,
                });
            }
            Cmd::PushClipPath(ClipPath {
                parts: parts.into(),
                transform,
            })
        }
        8 => Cmd::PopClip,
        9 => Cmd::PushLayer {
            opacity: r.f32()?,
            blend: BlendMode::Normal,
        },
        27 => {
            let opacity = r.f32()?;
            let n = r.u8()?;
            let blend = BlendMode::ALL
                .get(n as usize)
                .copied()
                .ok_or_else(|| r.error(format!("blend mode {n}, which there isn't")))?;
            Cmd::PushLayer { opacity, blend }
        }
        10 => Cmd::PopLayer,
        11 => Cmd::PushOpacity { opacity: r.f32()? },
        12 => Cmd::PopOpacity,
        13 => Cmd::PushFilter(read_steps(r)?),
        14 => Cmd::PopFilter,
        15 => Cmd::Backdrop {
            rect: read_rect(r)?,
            steps: read_steps(r)?,
        },
        16 => Cmd::PushMask {
            luminance: r.bool()?,
            inverted: r.bool()?,
        },
        17 => Cmd::MaskContent,
        18 => Cmd::PopMask,
        19 => Cmd::PushTransform(r.f32s()?),
        20 => Cmd::PopTransform,
        21 => Cmd::PushProjection(r.f32s()?),
        22 => Cmd::PopProjection,
        tag @ (23 | 28) => {
            let path = named.path(r, tag == 28)?;
            let transform = r.f32s()?;
            let style = match r.u8()? {
                0 => PathStyle::Fill(read_rule(r)?),
                1 => {
                    let width = r.f32()?;
                    let cap = match r.u8()? {
                        0 => LineCap::Butt,
                        1 => LineCap::Round,
                        2 => LineCap::Square,
                        k => return Err(r.error(format!("{k} isn't a line cap"))),
                    };
                    let join = match r.u8()? {
                        0 => LineJoin::Miter,
                        1 => LineJoin::Round,
                        2 => LineJoin::Bevel,
                        k => return Err(r.error(format!("{k} isn't a line join"))),
                    };
                    let miter_limit = r.f32()?;
                    let dash = if r.bool()? {
                        let n = r.len(4)?;
                        let lengths: Result<Vec<f32>, _> = (0..n).map(|_| r.f32()).collect();
                        let offset = r.f32()?;
                        Some(Arc::new(
                            PathDash::new(&lengths?, offset).ok_or_else(|| r.error("a dash pattern draws nothing"))?,
                        ))
                    } else {
                        None
                    };
                    PathStyle::Stroke(Stroke {
                        width,
                        cap,
                        join,
                        miter_limit,
                        dash,
                    })
                }
                k => return Err(r.error(format!("{k} isn't a path style"))),
            };
            let brush = match r.u8()? {
                0 => Brush::Solid(read_color(r)?),
                1 => {
                    let to_unit = r.f32s()?;
                    let focal = if r.bool()? { Some(r.f32s()?) } else { None };
                    let spread = match r.u8()? {
                        0 => Spread::Pad,
                        1 => Spread::Reflect,
                        2 => Spread::Repeat,
                        k => return Err(r.error(format!("{k} isn't a gradient spread"))),
                    };
                    Brush::Gradient(Arc::new(PathGradient {
                        to_unit,
                        focal,
                        spread,
                        stops: read_stops(r)?,
                    }))
                }
                k => return Err(r.error(format!("{k} isn't a brush"))),
            };
            Cmd::Path {
                path,
                transform,
                style,
                brush,
            }
        }
        24 => {
            let image = named.image(r)?;
            Cmd::Image {
                image,
                region: [r.u32()?, r.u32()?, r.u32()?, r.u32()?],
                tint: [r.u8()?, r.u8()?, r.u8()?, r.u8()?],
                tile: read_tile(r)?,
                shape: read_rrect(r)?,
                // 0 and 1 were "smooth" off and on before pixelated images had a filter of their own.
                filter: match r.u8()? {
                    0 => ImageFilter::Crisp,
                    1 => ImageFilter::Smooth,
                    2 => ImageFilter::Pixelated,
                    v => return Err(r.error(format!("{v} isn't an image filter"))),
                },
                joins: read_bools4(r)?,
            }
        }
        25 => Cmd::Host {
            node: read_node(r)?,
            shape: read_rrect(r)?,
        },
        26 => {
            let node = read_node(r)?;
            let shape = read_rrect(r)?;
            let scale = r.f32()?;
            let name = r.str()?;
            let seed = r.u32()?;
            let reach = r.f32()?;
            let n = r.len(80)?;
            let instances: Result<Arc<[Instance]>, _> = (0..n).map(|_| read_instance(r)).collect();
            let draw = EffectDraw {
                cmd: at,
                instances: instances?,
            };
            let call = replay_call(&name, seed, reach, &draw);
            effects.push(draw);
            Cmd::Effect {
                node,
                shape,
                scale,
                call: Arc::new(call),
            }
        }
        k => return Err(r.error(format!("{k} isn't a command"))),
    })
}
