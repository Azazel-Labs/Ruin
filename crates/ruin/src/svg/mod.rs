//! Export a laid-out frame as static SVG with [`Document::render_svg`](crate::Document::render_svg), or a
//! display list with [`render`]. The canvas keeps its alpha. Transitions are sampled at the list's time.
//! Text is positioned glyph outlines, independent of installed fonts and no longer selectable.
//! Raster images travel inside the SVG as PNGs. No markup, scripts or external URLs are copied from the page.
//!
//! The SVG viewer does its own antialiasing, image sampling, gradient interpolation and filter composition.
//! Commands that need the host, a backdrop, perspective, color glyph artwork, conic gradients or
//! unsupported clip, mask or filter operations return an [`Error`] identifying the command.

mod brushes;
mod geometry;
mod images;
#[cfg(test)]
mod tests;

use crate::Rect;
use crate::hash::FastMap;
use crate::paint::{self, Cmd, DisplayList, FilterStep, Rgba8, cpu, vector};
use crate::style::computed::BlendMode;
use crate::style::values::Color;
use crate::text::{FontId, GlyphSource};
use geometry::{matrix, path, shape};
use std::fmt::{self, Write};

/// Why a complete standalone SVG could not be made.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// The page has no finite positive area.
    Size,
    /// An unsupported drawing, with its zero-based index in [`DisplayList::cmds`].
    Command { index: usize, reason: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Size => f.write_str("SVG needs a finite, positive page size"),
            Self::Command { index, reason } => write!(f, "SVG export failed at command {index}: {reason}"),
        }
    }
}

impl std::error::Error for Error {}

/// Draws `list` as an SVG with a viewBox in page units, using the fonts that shaped the list.
/// Returns an error instead of dropping unsupported content or flattening the frame to pixels.
pub fn render(list: &DisplayList, fonts: &mut dyn GlyphSource) -> Result<String, Error> {
    profiling::scope!("ruin svg export");
    let (w, h) = list.size;
    if !(w.is_finite() && h.is_finite() && w > 0. && h > 0.) {
        return Err(Error::Size);
    }
    let mut svg = Writer {
        alpha: 1.,
        ..Writer::default()
    };
    if list.canvas.a > 0. {
        writeln!(
            svg.body,
            r#"<rect width="{w}" height="{h}" {}/>"#,
            ink("fill", list.canvas, 1.)
        )
        .unwrap();
    }
    let mut animated = list.animated.as_slice();
    for (index, cmd) in list.cmds.iter().enumerate() {
        let sample;
        let cmd = if animated.first().is_some_and(|&(i, _)| i as usize == index) {
            let n = animated.partition_point(|&(i, _)| i as usize == index);
            sample = paint::animated_tracks(cmd, &list.tracks, &animated[..n], list.time);
            animated = &animated[n..];
            &sample
        } else {
            cmd
        };
        svg.command(cmd, list, fonts)
            .map_err(|reason| Error::Command { index, reason })?;
    }
    if svg.groups != 0 || !svg.fades.is_empty() || !svg.masks.is_empty() {
        return Err(Error::Command {
            index: list.cmds.len(),
            reason: "unclosed drawing group".into(),
        });
    }
    let mut out = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);
    out.push('\n');
    if !svg.defs.is_empty() {
        writeln!(out, "<defs>{}</defs>", svg.defs).unwrap();
    }
    out.push_str(&svg.body);
    out.push_str("</svg>\n");
    Ok(out)
}

#[derive(Default)]
struct Writer {
    defs: String,
    body: String,
    next: usize,
    groups: usize,
    alpha: f32,
    fades: Vec<f32>,
    masks: Vec<(usize, f32)>,
    // Font, glyph, size, slant and whether to merge the contours for a stroke.
    glyphs: FastMap<(FontId, u32, u32, u32, bool), Option<usize>>,
    images: FastMap<(u64, [u32; 4], [u8; 4]), usize>,
}

fn ink(attr: &str, c: Color, alpha: f32) -> String {
    let [r, g, b, _] = Rgba8::pack(c).0.to_le_bytes();
    let key = match attr {
        "stop" => "stop-color",
        "flood" => "flood-color",
        _ => attr,
    };
    let mut s = format!(r##"{key}="#{r:02x}{g:02x}{b:02x}""##);
    let a = (c.a * alpha).clamp(0., 1.);
    if a != 1. {
        write!(s, r#" {attr}-opacity="{a}""#).unwrap();
    }
    s
}

impl Writer {
    fn id(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    fn group(&mut self, attrs: &str) {
        writeln!(self.body, "<g {attrs}>").unwrap();
        self.groups += 1;
    }

    fn end(&mut self) -> Result<(), String> {
        self.groups = self.groups.checked_sub(1).ok_or("unmatched group end")?;
        self.body.push_str("</g>\n");
        Ok(())
    }

    fn command(&mut self, cmd: &Cmd, list: &DisplayList, fonts: &mut dyn GlyphSource) -> Result<(), String> {
        match cmd {
            Cmd::Fill { shape: rect, paint, .. } => {
                let attrs = self.fill(paint, rect.rect)?;
                writeln!(self.body, "{} {attrs}/>", shape(*rect)).unwrap();
            }
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
                ..
            } => self.border(*outer, *widths, *colors, *dash)?,
            Cmd::Shadow {
                shape,
                color,
                sigma,
                clip_out,
            } => self.shadow(*shape, *clip_out, *color, *sigma, false)?,
            Cmd::InsetShadow {
                shape,
                hole,
                color,
                sigma,
            } => self.shadow(*shape, *hole, *color, *sigma, true)?,
            Cmd::AnimatedShadow(s) => return self.command(&s.draw(s.value), list, fonts),
            Cmd::SeamUnderlay(s) => {
                self.clip_out(s.shape().rect, s.hole);
                writeln!(self.body, "{} {}/>", shape(s.shape()), ink("fill", s.color, self.alpha)).unwrap();
                self.end()?;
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
            } => {
                let run = list.glyphs.get(glyphs.range()).ok_or("invalid glyph run")?;
                let colored = !mask && *blur == 0. && fonts.has_color(*font);
                let mut attrs = if *stroke > 0. {
                    format!(
                        r#"fill="none" {} stroke-width="{stroke}""#,
                        ink("stroke", *color, self.alpha)
                    )
                } else {
                    ink("fill", *color, self.alpha)
                };
                if *blur > 0. {
                    attrs.push_str(&self.filter(&[FilterStep::Blur(*blur)])?);
                }
                self.group(&attrs);
                for g in run {
                    if colored
                        && fonts
                            .color_art(*font, g.glyph, Rgba8::pack(*color).0.to_le_bytes())
                            .is_some()
                    {
                        return Err("color glyph artwork".into());
                    }
                    let key = (*font, g.glyph, size.to_bits(), skew.to_bits(), *stroke > 0.);
                    let id = if let Some(id) = self.glyphs.get(&key) {
                        *id
                    } else {
                        let outline = fonts.outline(*font, g.glyph);
                        let merged = if *stroke > 0. {
                            crate::text::merged_outline(&outline)
                        } else {
                            None
                        };
                        let outline = cpu::glyph_path(merged.as_deref().unwrap_or(&outline), *size, *skew);
                        let id = (!outline.is_empty()).then(|| {
                            let id = self.id();
                            writeln!(self.defs, r#"<path id="r{id}" d="{}"/>"#, path(&outline)).unwrap();
                            id
                        });
                        self.glyphs.insert(key, id);
                        id
                    };
                    if let Some(id) = id {
                        let (x, y, sub) = cpu::snap_glyph_at(*origin, g.x, g.y);
                        let x = x + f32::from(sub) * 0.25;
                        writeln!(self.body, r##"<use href="#r{id}" x="{x}" y="{y}"/>"##).unwrap();
                    }
                }
                self.end()?;
            }
            Cmd::Path {
                path: outline,
                transform,
                style,
                brush,
            } => {
                let attrs = self.brush(style, brush)?;
                writeln!(
                    self.body,
                    r#"<path d="{}"{} {attrs}/>"#,
                    path(outline),
                    matrix(transform)
                )
                .unwrap();
            }
            Cmd::PushClip(r) => self.clip(&format!("{}/>", shape(*r))),
            Cmd::PushClipPath(clip) => self.clip_path(clip)?,
            Cmd::PushTransform(t) => self.group(&matrix(t)),
            Cmd::PushLayer { opacity, blend } => {
                let mut attrs = format!(r#"opacity="{opacity}""#);
                if *blend != BlendMode::Normal {
                    write!(attrs, r#" style="mix-blend-mode:{}""#, blend.name()).unwrap();
                }
                self.group(&attrs);
            }
            Cmd::PushOpacity { opacity } => {
                // A fade multiplies each draw. Only a layer composites its children as a group.
                self.fades.push(self.alpha);
                self.alpha *= opacity;
            }
            Cmd::PopOpacity => self.alpha = self.fades.pop().ok_or("unmatched opacity end")?,
            Cmd::PushFilter(steps) => {
                let filter = self.filter(steps)?;
                self.group(&filter);
            }
            Cmd::PushMask { luminance, inverted } => {
                if *inverted {
                    return Err("inverted mask".into());
                }
                let id = self.id();
                self.masks.push((id, self.alpha));
                self.alpha = 1.;
                let kind = if *luminance { "luminance" } else { "alpha" };
                writeln!(self.body, r#"<mask id="r{id}" mask-type="{kind}">"#).unwrap();
            }
            Cmd::MaskContent => {
                let (id, alpha) = self.masks.pop().ok_or("missing mask")?;
                self.alpha = alpha;
                self.body.push_str("</mask>\n");
                self.group(&format!(r#"mask="url(#r{id})""#));
            }
            Cmd::PopClip | Cmd::PopTransform | Cmd::PopLayer | Cmd::PopFilter | Cmd::PopMask => self.end()?,
            Cmd::Image {
                image,
                region,
                tint,
                tile,
                shape,
                filter,
                ..
            } => self.image(image, (*region, *tint), tile, *shape, *filter)?,
            Cmd::Backdrop { .. } => return Err("backdrop filter".into()),
            Cmd::PushProjection(_) | Cmd::PopProjection => return Err("perspective projection".into()),
            Cmd::Host { .. } => return Err("canvas needs its host's drawing".into()),
            Cmd::Effect { .. } => return Err("custom effect".into()),
        }
        Ok(())
    }
}
