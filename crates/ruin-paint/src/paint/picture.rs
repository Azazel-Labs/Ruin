//! Vector images: an SVG file named by an `img`'s `src` or a `url()`, drawn as the shapes it is rather than as
//! pixels, so it's sharp at any size and scale.
//!
//! A [`Picture`] is what drawing the file made, once: commands in its own coordinates, from `(0, 0)` to its
//! natural size. Drawing it in a box replays them through a transform that fits it there, once for each tile a
//! background repeats it in, inside the box's clip.

use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::atomic::AtomicU64;
use crate::text::{GlyphSource, OutlineSegment, TextEngine};

use crate::paint::cpu::Emoji;
use crate::paint::vector::{FillRule, Path, PathBuilder, PathStyle, Stroke};
use crate::paint::{Brush, Cmd, DisplayList, GlyphPos, RRect, Rect, Rgba8, Tile};
use crate::style::NaturalSize;

/// How many tiles of a repeated picture are drawn at most, in one box: past that, the box's far side is left
/// empty rather than its commands growing without bound.
pub const MAX_PICTURE_TILES: usize = 4096;

/// A vector image: commands that draw it from `(0, 0)` to its natural `size`, in CSS pixels.
#[derive(Debug)]
pub struct Picture {
    /// The size it's drawn at to begin with: its natural size, with 300 by 150, or its `viewBox` fitted in that, for
    /// what the file doesn't give.
    pub size: (f32, f32),
    /// Whether it keeps its proportions in a box of others (an SVG with a `viewBox`, whose `preserveAspectRatio`
    /// isn't `none`): drawn as big as fits, centered, rather than stretched.
    pub uniform: bool,
    /// What the file gives of its size, which is what an `img` showing it is sized by. A background or list marker
    /// fits what's missing to the area or the marker's 1em square.
    pub natural: NaturalSize,
    pub cmds: Vec<Cmd>,
    /// What in the file it doesn't draw, or drew otherwise than a browser would: for the page's diagnostics.
    pub warnings: Vec<String>,
    id: u64,
}

static NEXT_PICTURE: AtomicU64 = AtomicU64::new(1);

impl PartialEq for Picture {
    /// The same picture: one made once, however many boxes show it.
    fn eq(&self, other: &Picture) -> bool {
        self.id == other.id
    }
}

impl Picture {
    /// The picture `list` draws, `size` big: its glyphs as the shapes of their outlines in `engine`'s fonts, so
    /// it draws the same in any page, whatever fonts that has.
    pub fn from_list(list: &DisplayList, engine: &mut TextEngine, size: (f32, f32), warnings: Vec<String>) -> Picture {
        let mut cmds = Vec::with_capacity(list.cmds.len());
        for cmd in &list.cmds {
            match cmd {
                Cmd::Glyphs {
                    font,
                    size,
                    color,
                    skew,
                    blur,
                    stroke,
                    origin,
                    glyphs,
                    ..
                } => {
                    // A text shadow's blurred copy has no outline to stand for it.
                    if *blur > 0.0 {
                        continue;
                    }
                    let mut run = &list.glyphs[glyphs.range()];
                    let mut plain = Vec::new();
                    if engine.has_color(*font) {
                        let color = Rgba8::pack(*color);
                        for g in run {
                            match Emoji::in_drawing(engine, *font, g.glyph, *size, *skew, color) {
                                Some(_) if *stroke > 0.0 => {}
                                Some(e) => {
                                    cmds.push(e.draw([origin[0] + g.x, origin[1] + g.y], color.0.to_le_bytes()[3]));
                                }
                                None => plain.push(*g),
                            }
                        }
                        run = &plain;
                    }
                    let path = outlines(engine, *font, *size, *skew, *origin, run);
                    let style = if *stroke > 0.0 {
                        PathStyle::Stroke(Stroke {
                            width: *stroke,
                            ..Stroke::default()
                        })
                    } else {
                        // A font's outlines are drawn nonzero.
                        PathStyle::Fill(FillRule::NonZero)
                    };
                    cmds.push(Cmd::Path {
                        path: Arc::new(path),
                        transform: crate::paint::vector::IDENTITY,
                        style,
                        brush: Brush::Solid(*color),
                    });
                }
                cmd => cmds.push(cmd.clone()),
            }
        }
        Picture {
            size,
            uniform: false,
            natural: NaturalSize::of(size.0, size.1),
            cmds,
            warnings,
            id: NEXT_PICTURE.fetch_add(1, Ordering::Relaxed),
        }
    }

    /// Its size in `room`, where CSS sizes an image by its natural size: its own when the file gives one, or
    /// else as big as fits keeping its shape, or without a shape, the room's for each side it doesn't give. `None`, to
    /// fill the room, when it gives nothing.
    pub fn size_in(&self, room: (f32, f32)) -> Option<(f32, f32)> {
        match self.natural {
            NaturalSize {
                width: None,
                height: None,
                ratio: None,
            } => None,
            NaturalSize {
                width: None,
                height: None,
                ratio: Some(_),
            } => {
                let (w, h) = (self.size.0.max(f32::MIN_POSITIVE), self.size.1.max(f32::MIN_POSITIVE));
                let s = (room.0 / w).min(room.1 / h);
                Some((w * s, h * s))
            }
            NaturalSize {
                width,
                height,
                ratio: None,
            } => Some((width.unwrap_or(room.0), height.unwrap_or(room.1))),
            _ => Some(self.size),
        }
    }

    /// The transform that draws it in `dest`: stretched to fill it, or for a uniform one, as big as fits,
    /// centered.
    pub fn fit(&self, dest: Rect) -> crate::paint::vector::Transform {
        let (w, h) = (self.size.0.max(f32::MIN_POSITIVE), self.size.1.max(f32::MIN_POSITIVE));
        let (sx, sy) = (dest.w / w, dest.h / h);
        if self.uniform {
            let s = sx.min(sy);
            let (x, y) = (dest.x + (dest.w - w * s) / 2.0, dest.y + (dest.h - h * s) / 2.0);
            [s, 0.0, 0.0, s, x, y]
        } else {
            [sx, 0.0, 0.0, sy, dest.x, dest.y]
        }
    }

    /// Draws it into `out` in each copy of `tile` that meets `shape`, clipped to `shape`.
    pub fn draw(&self, tile: Tile, shape: RRect, out: &mut Vec<Cmd>) {
        let bounds = tile.bounds(shape.rect);
        let [w, h] = tile.size;
        if self.cmds.is_empty() || bounds.w <= 0.0 || bounds.h <= 0.0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        // The copies on each axis that meet the bounds: from the first before its start, one step apart.
        let axis = |k: usize, lo: f32, hi: f32| -> (f32, f32, usize) {
            let (origin, size) = (tile.origin[k], tile.size[k]);
            if !tile.repeat[k] {
                return (origin, size, 1);
            }
            let step = size + tile.gap[k].max(0.0);
            let first = origin + ((lo - origin) / step).floor() * step;
            let n = ((hi - first) / step).ceil().max(1.0) as usize;
            (first, step, n)
        };
        let (x0, dx, nx) = axis(0, bounds.x, bounds.right());
        let (y0, dy, ny) = axis(1, bounds.y, bounds.bottom());
        out.push(Cmd::PushClip(shape));
        let mut drawn = 0;
        'rows: for j in 0..ny {
            for i in 0..nx {
                if drawn == MAX_PICTURE_TILES {
                    break 'rows;
                }
                let dest = Rect::new(x0 + i as f32 * dx, y0 + j as f32 * dy, w, h);
                if dest.right() <= bounds.x
                    || dest.x >= bounds.right()
                    || dest.bottom() <= bounds.y
                    || dest.y >= bounds.bottom()
                {
                    continue;
                }
                out.push(Cmd::PushTransform(self.fit(dest)));
                out.extend(self.cmds.iter().cloned());
                out.push(Cmd::PopTransform);
                drawn += 1;
            }
        }
        out.push(Cmd::PopClip);
    }
}

/// The outlines of `run`'s glyphs in `font` at `size` px, placed from `origin`, sheared by `skew`: one path.
fn outlines(
    engine: &mut TextEngine,
    font: crate::text::FontId,
    size: f32,
    skew: f32,
    origin: [f32; 2],
    run: &[GlyphPos],
) -> Path {
    let mut b = PathBuilder::new();
    for g in run {
        let outline = engine.outline(font, g.glyph);
        let (gx, gy) = (origin[0] + g.x, origin[1] + g.y);
        // Em units, y up, to pixels.
        let at = |p: [f32; 2]| [gx + (p[0] + skew * p[1]) * size, gy - p[1] * size];
        for contour in outline.iter() {
            let start = match contour.first() {
                Some(OutlineSegment::Line(p)) => p[0],
                Some(OutlineSegment::Quad(p)) => p[0],
                Some(OutlineSegment::Cubic(p)) => p[0],
                None => continue,
            };
            b.move_to(at(start));
            for seg in contour {
                match *seg {
                    OutlineSegment::Line([_, p]) => b.line_to(at(p)),
                    OutlineSegment::Quad([_, c, p]) => b.quad_to(at(c), at(p)),
                    OutlineSegment::Cubic([_, c1, c2, p]) => b.cubic_to(at(c1), at(c2), at(p)),
                }
            }
            b.close();
        }
    }
    b.finish()
}
