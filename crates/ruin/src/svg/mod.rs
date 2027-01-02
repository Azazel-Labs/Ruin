//! Export a laid-out frame as static SVG with [`Document::render_svg`](crate::Document::render_svg), or a
//! display list with [`render`]. The canvas keeps its alpha. Transitions are sampled at the list's time.
//! Text is positioned glyph outlines, independent of installed fonts and no longer selectable, and color emoji
//! are their font's own shapes. Images travel inside the SVG as PNGs. No markup, scripts or external URLs are
//! copied from the page.
//!
//! Shapes, text, gradients, clips, masks and filters are vectors. What SVG has no way to say is drawn by Ruin and
//! embedded as a picture of just that part, at twice the page's size: what's behind a `backdrop-filter`, custom
//! effects, canvases, and in perspective whatever isn't a plain shape or text. A canvas shows what's under it, as
//! in [`Document::render`](crate::Document::render), unless its host draws it: [`render_with`] asks for that.
//!
//! The SVG viewer does its own antialiasing, image sampling, gradient interpolation and filter composition.
//! What can't be exported, such as an image that is only in the GPU's memory, returns an [`Error`] that says which
//! command it was.

mod bands;
mod brushes;
mod emoji;
mod filters;
mod geometry;
mod images;
mod masks;
mod perspective;
mod pictures;
mod reach;
#[cfg(test)]
mod tests;

use crate::Rect;
use crate::hash::FastMap;
use crate::paint::{self, Cmd, DisplayList, FilterStep, Rgba8, cpu, vector};
use crate::style::computed::BlendMode;
use crate::style::values::Color;
use crate::text::{FontId, GlyphSource};
use geometry::{matrix, path, shape};
use std::borrow::Cow;
use std::fmt::{self, Write};
use vector::Transform;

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
/// Returns an error instead of leaving out what it can't draw. Canvases show what's under them.
pub fn render(list: &DisplayList, fonts: &mut dyn GlyphSource) -> Result<String, Error> {
    render_with(list, fonts, &mut |_| None)
}

/// Draws `list` as [`render`] does, asking `host` for each canvas's content, as [`cpu::render_with`] does: an image
/// the size of the slot's region, which is embedded. One of another size is an error.
pub fn render_with(
    list: &DisplayList,
    fonts: &mut dyn GlyphSource,
    host: &mut dyn FnMut(&cpu::HostSlot) -> Option<cpu::Image>,
) -> Result<String, Error> {
    profiling::scope!("ruin svg export");
    let (w, h) = list.size;
    if !(w.is_finite() && h.is_finite() && w > 0. && h > 0.) {
        return Err(Error::Size);
    }
    let list = &*still(list);
    let mut svg = Writer {
        alpha: 1.,
        page: list.size,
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
    let mut from = Source { list, fonts, host };
    let mut index = 0;
    while let Some(cmd) = list.cmds.get(index) {
        let next = match cmd {
            Cmd::PushProjection(p) => svg.projection(p, index, &mut from),
            _ => svg.command(cmd, index, &mut from).map(|()| index + 1),
        };
        index = next.map_err(|reason| Error::Command { index, reason })?;
    }
    if !svg.groups.is_empty() || !svg.fades.is_empty() || !svg.masks.is_empty() {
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

/// `list` with what its transitions change as it is at its time.
fn still(list: &DisplayList) -> Cow<'_, DisplayList> {
    if list.animated.is_empty() {
        return Cow::Borrowed(list);
    }
    let mut still = list.clone();
    for changes in list.animated.chunk_by(|a, b| a.0 == b.0) {
        let index = changes[0].0 as usize;
        if let Some(cmd) = list.cmds.get(index) {
            still.cmds[index] = paint::animated_tracks(cmd, &list.tracks, changes, list.time);
        }
    }
    still.animated.clear();
    Cow::Owned(still)
}

/// What a drawing is made from.
struct Source<'a> {
    /// Its commands, as they are at its time.
    list: &'a DisplayList,
    fonts: &'a mut dyn GlyphSource,
    host: &'a mut dyn FnMut(&cpu::HostSlot) -> Option<cpu::Image>,
}

#[derive(Default)]
struct Writer {
    defs: String,
    body: String,
    next: usize,
    /// The groups that are open, outermost first.
    groups: Vec<Group>,
    alpha: f32,
    fades: Vec<f32>,
    masks: Vec<masks::Open>,
    /// Light to add when the layer it's in is done: that layer's index in the groups, and what draws it.
    lights: Vec<(usize, String)>,
    page: (f32, f32),
    /// The commands that opened what's open, by index.
    open: Vec<usize>,
    /// From the coordinates inside each transform that's open to the page's.
    at: Vec<Transform>,
    // Font, glyph, size, slant and whether to merge the contours for a stroke.
    glyphs: FastMap<(FontId, u32, u32, u32, bool), Option<usize>>,
    images: FastMap<(u64, [u32; 4], [u8; 4]), usize>,
    // Font, glyph and the color of the text around it, when the art takes that.
    emoji: FastMap<(FontId, u32, u32), Option<usize>>,
    // What's drawn in more than one place, by its markup.
    shared: FastMap<String, usize>,
}

/// A group that's open.
struct Group {
    attrs: String,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Only changes where what's in it goes.
    Place,
    /// Cuts what's in it. A viewer draws it apart from what's behind, as it does a layer, which Ruin doesn't.
    Clip,
    /// What's in it is drawn apart from what's behind.
    Layer,
    /// A layer that only fades what's in it, by its opacity.
    Fade(f32),
}

impl Kind {
    fn is_layer(self) -> bool {
        matches!(self, Kind::Layer | Kind::Fade(_))
    }
}

/// The attribute of a layer, which a group that's opaque is only when it says so.
fn layer(opacity: f32) -> String {
    if opacity < 1. {
        format!(r#"opacity="{opacity}""#)
    } else {
        r#"style="isolation:isolate""#.into()
    }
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

/// `v` to a hundredth, as short as it's written.
fn short(v: f32) -> f32 {
    // Adding 0 makes -0 a plain 0.
    (v * 100.).round() / 100. + 0.
}

impl Writer {
    /// From the coordinates things are drawn in now to the page's.
    fn at(&self) -> Transform {
        self.at.last().copied().unwrap_or(vector::IDENTITY)
    }

    /// Writes `content` once, however often it's drawn, for a `<use>` by the id.
    fn shared(&mut self, content: String) -> usize {
        self.shared_as(content, |id, content| format!(r#"<g id="r{id}">{content}</g>"#))
    }

    /// [`Self::shared`], in the element that `element` writes around the content, by its id.
    fn shared_as(&mut self, content: String, element: impl Fn(usize, &str) -> String) -> usize {
        let key = element(0, &content);
        if let Some(&id) = self.shared.get(&key) {
            return id;
        }
        let id = self.id();
        writeln!(self.defs, "{}", element(id, &content)).unwrap();
        self.shared.insert(key, id);
        id
    }

    fn id(&mut self) -> usize {
        self.next += 1;
        self.next
    }

    fn group(&mut self, attrs: &str, kind: Kind) {
        let attrs = attrs.trim_start();
        let gap = if attrs.is_empty() { "" } else { " " };
        writeln!(self.body, "<g{gap}{attrs}>").unwrap();
        self.groups.push(Group {
            attrs: attrs.into(),
            kind,
        });
    }

    fn end(&mut self) -> Result<(), String> {
        self.groups.pop().ok_or("unmatched group end")?;
        self.body.push_str("</g>\n");
        Ok(())
    }

    /// Opens a layer that blends with what's behind it. In a clip a viewer would show it nothing to blend with, so it goes
    /// around the clips that are open, until [`Self::end_layer`].
    fn blend(&mut self, attrs: &str) {
        let under = self.groups.iter().rposition(|g| g.kind.is_layer());
        let first = under.map_or(0, |i| i + 1);
        if self.groups[first..].iter().all(|g| g.kind == Kind::Place) {
            return self.group(attrs, Kind::Layer);
        }
        let inside = self.reopened(first);
        self.group(attrs, Kind::Layer);
        for g in inside {
            self.group(&g.attrs, g.kind);
        }
    }

    fn end_layer(&mut self) -> Result<(), String> {
        let at = self.groups.iter().rposition(|g| g.kind.is_layer());
        let at = at.ok_or("unmatched layer end")?;
        let kind = self.groups[at].kind;
        let inside = self.reopened(at + 1);
        self.end()?;
        for g in inside {
            self.group(&g.attrs, g.kind);
        }
        match kind {
            Kind::Fade(opacity) => self.lights(at, opacity),
            _ => Ok(()),
        }
    }

    /// Closes the groups from the one at `first` in, to open again elsewhere.
    fn reopened(&mut self, first: usize) -> Vec<Group> {
        let inside = self.groups.split_off(first);
        for _ in &inside {
            self.body.push_str("</g>");
        }
        inside
    }

    fn command(&mut self, cmd: &Cmd, index: usize, from: &mut Source<'_>) -> Result<(), String> {
        match cmd {
            Cmd::Fill { shape, paint, .. } => self.fill(*shape, paint)?,
            Cmd::Border {
                outer,
                widths,
                colors,
                dash,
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
            Cmd::AnimatedShadow(s) => return self.command(&s.draw(s.value), index, from),
            Cmd::SeamUnderlay(s) => {
                self.clip_out(s.shape().rect, s.hole);
                writeln!(self.body, "{} {}/>", shape(s.shape()), ink("fill", s.color, self.alpha)).unwrap();
                self.end()?;
            }
            Cmd::Glyphs { .. } => self.glyphs(cmd, from)?,
            Cmd::Path {
                path: outline,
                transform,
                style,
                brush,
            } => {
                if let Some(attrs) = self.brush(style, brush) {
                    writeln!(
                        self.body,
                        r#"<path d="{}"{} {attrs}/>"#,
                        path(outline),
                        matrix(transform)
                    )
                    .unwrap();
                }
            }
            Cmd::Image {
                image,
                region,
                tint,
                tile,
                shape,
                filter,
                ..
            } => self.image(image, (*region, *tint), tile, *shape, *filter)?,
            Cmd::Backdrop { rect, steps } => self.backdrop(rect, steps, index, from)?,
            Cmd::Host { .. } => self.canvas(cmd, from)?,
            Cmd::Effect { .. } => self.effect(cmd, index, from)?,
            _ => self.nest(cmd, index, from.list)?,
        }
        Ok(())
    }

    /// Opens or closes what's around the commands that follow.
    fn nest(&mut self, cmd: &Cmd, index: usize, list: &DisplayList) -> Result<(), String> {
        match cmd {
            Cmd::PushClip(r) => self.clip(&format!("{}/>", shape(*r))),
            Cmd::PushClipPath(clip) => self.clip_path(clip),
            Cmd::PushTransform(t) => {
                self.at.push(vector::concat(&self.at(), t));
                self.group(&matrix(t), Kind::Place);
            }
            Cmd::PushLayer { opacity, blend } => {
                if *blend == BlendMode::Normal {
                    self.group(&layer(*opacity), Kind::Fade(*opacity));
                } else {
                    let blend = blend.name();
                    self.blend(&format!(r#"opacity="{opacity}" style="mix-blend-mode:{blend}""#));
                }
            }
            Cmd::PushOpacity { opacity } => {
                // A fade multiplies each draw. Only a layer composites its children as a group.
                self.fades.push(self.alpha);
                self.alpha *= opacity;
            }
            Cmd::PushFilter(steps) => {
                let inside = index + 1..end_of(&list.cmds, index);
                let drawn = reach::of(&list.cmds[inside], list, &self.at());
                // What's inside is drawn whole, and the result is what fades.
                let filter = format!("{}{}", layer(self.alpha), self.filter(steps, drawn)?);
                self.fades.push(self.alpha);
                self.alpha = 1.;
                self.group(&filter, Kind::Layer);
            }
            Cmd::PushMask { luminance, inverted } => self.open_mask(*luminance, *inverted),
            Cmd::MaskContent => {
                self.mask_content()?;
                // What's drawn from here on is in a layer of its own.
                if let Some(open) = self.open.last_mut() {
                    *open = index;
                }
                return Ok(());
            }
            Cmd::PopOpacity => self.alpha = self.fades.pop().ok_or("unmatched opacity end")?,
            Cmd::PopFilter => {
                self.alpha = self.fades.pop().ok_or("unmatched filter end")?;
                self.end()?;
            }
            Cmd::PopTransform => {
                self.at.pop();
                self.end()?;
            }
            Cmd::PopLayer => self.end_layer()?,
            Cmd::PopClip | Cmd::PopMask => self.end()?,
            _ => return Err("unmatched drawing command".into()),
        }
        if opens(cmd) {
            self.open.push(index);
        } else {
            self.open.pop();
        }
        Ok(())
    }

    fn glyphs(&mut self, cmd: &Cmd, from: &mut Source<'_>) -> Result<(), String> {
        let Cmd::Glyphs {
            font,
            size,
            color,
            skew,
            blur,
            stroke,
            mask,
            origin,
            glyphs,
        } = cmd
        else {
            return Ok(());
        };
        let run = from.list.glyphs.get(glyphs.range()).ok_or("invalid glyph run")?;
        let colored = !mask && *blur == 0. && from.fonts.has_color(*font);
        // Drawn from its outline as it is here, big and turned text keeps its own place. The rest is on the quarters of
        // a pixel it's drawn at on a screen.
        let own_place = cpu::Xf::new(self.at()).draws_from_fields(&from.list.text_fields, *size, *blur);
        let mut attrs = if *stroke > 0. {
            format!(
                r#"fill="none" {} stroke-width="{stroke}""#,
                ink("stroke", *color, self.alpha)
            )
        } else {
            ink("fill", *color, self.alpha)
        };
        if *blur > 0. {
            let drawn = reach::of(std::slice::from_ref(cmd), from.list, &self.at());
            attrs.push_str(&self.filter(&[FilterStep::Blur(*blur)], drawn)?);
        }
        self.group(&attrs, Kind::Layer);
        for g in run {
            if colored && let Some(id) = self.emoji(*font, g.glyph, *color, from.fonts)? {
                // A stroke goes around letters, not pictures.
                if *stroke == 0. {
                    let at = cpu::emoji_at(*origin, g, cpu::EmojiAt::when(own_place));
                    self.place_emoji(id, *size, *skew, color.a, at);
                }
                continue;
            }
            let key = (*font, g.glyph, size.to_bits(), skew.to_bits(), *stroke > 0.);
            let id = if let Some(id) = self.glyphs.get(&key) {
                *id
            } else {
                let outline = outline(from.fonts, *font, g.glyph, *size, *skew, *stroke > 0.);
                let id = (!outline.is_empty()).then(|| {
                    let id = self.id();
                    writeln!(self.defs, r#"<path id="r{id}" d="{}"/>"#, path(&outline)).unwrap();
                    id
                });
                self.glyphs.insert(key, id);
                id
            };
            if let Some(id) = id {
                let [x, y] = glyph_at(*origin, g, own_place);
                writeln!(self.body, r##"<use href="#r{id}" x="{x}" y="{y}"/>"##).unwrap();
            }
        }
        self.end()
    }
}

/// Where a letter's origin goes.
fn glyph_at(origin: [f32; 2], g: &paint::GlyphPos, own_place: bool) -> [f32; 2] {
    if own_place {
        return [origin[0] + g.x, origin[1] + g.y];
    }
    let (x, y, sub) = cpu::snap_glyph_at(origin, g.x, g.y);
    [x + f32::from(sub) * 0.25, y]
}

/// A glyph's outline at `size`, one contour around all of it for a stroke.
fn outline(fonts: &mut dyn GlyphSource, font: FontId, glyph: u32, size: f32, skew: f32, stroked: bool) -> vector::Path {
    let outline = fonts.outline(font, glyph);
    let merged = if stroked {
        crate::text::merged_outline(&outline)
    } else {
        None
    };
    cpu::glyph_path(merged.as_deref().unwrap_or(&outline), size, skew)
}

/// Whether `cmd` is around the commands that follow it, up to one that closes it.
fn opens(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::PushClip(_)
            | Cmd::PushClipPath(_)
            | Cmd::PushTransform(_)
            | Cmd::PushLayer { .. }
            | Cmd::PushOpacity { .. }
            | Cmd::PushFilter(_)
            | Cmd::PushMask { .. }
            | Cmd::PushProjection(_)
    )
}

fn closes(cmd: &Cmd) -> bool {
    matches!(
        cmd,
        Cmd::PopClip
            | Cmd::PopTransform
            | Cmd::PopLayer
            | Cmd::PopOpacity
            | Cmd::PopFilter
            | Cmd::PopMask
            | Cmd::PopProjection
    )
}

/// The index of the command that closes what `cmds[open]` opens, or their end.
fn end_of(cmds: &[Cmd], open: usize) -> usize {
    let mut depth = 0usize;
    for (i, cmd) in cmds.iter().enumerate().skip(open) {
        if opens(cmd) {
            depth += 1;
        } else if closes(cmd) {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return i;
            }
        }
    }
    cmds.len()
}
