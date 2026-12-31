//! Lottie (Bodymovin) animations: a file is parsed once into a model, then drawn at any frame as [`Cmd::Path`]s,
//! so an animation is vector drawing like an svg's, with the same masks, gradients and caches.
//!
//! The parser reads to the Lottie Animation Format 1.0.1 (`spec`: each object, the spec's types it's made of, and
//! the extensions it also reads), its defaults included; a key in neither is named in a warning.
//!
//! Drawn: shape layers (groups, paths, rectangles, ellipses, stars and polygons, rounded or not; fills, strokes
//! with dashes, linear and radial gradient fills and strokes; trim paths, repeaters, round corners, offset paths,
//! pucker and bloat, zig-zags, merge paths filled), solid layers, image layers, null layers, precompositions with
//! time remapping, clipped to their size, slots, auto-orient, parenting, layer masks (every mode, inverted,
//! expanded, feathered, with opacity), track mattes (alpha and luma, inverted or not), and every transform
//! property, with Bézier easing, holds, curved motion paths and the loop, wiggle and time expressions, the blur,
//! drop shadow, fill, tint, tritone and stroke effects, and text layers (aligned, tracked, wrapped in a box,
//! stroked) set in the glyphs the file carries or, through [`Animation::set_fonts`], in a text engine's fonts.
//! What a file uses beyond that is listed in [`Animation::warnings`] and left out: other effects, text animators'
//! skews, text on a path, other expressions, 3D, blend modes, layer styles, strokes of merged paths (they follow each
//! shape's outline) and twist.
mod animators;
mod effects;
mod expr;
mod frame;
mod image;
mod keys;
mod model;
mod modifiers;
mod outline;
mod playback;
mod shapes;
mod spec;
mod star;
mod text;

use animators::*;
use effects::*;
use expr::*;
pub use frame::*;
use image::*;
use keys::*;
use model::*;
use modifiers::*;
use outline::*;
pub use playback::{Marker, Playback};
use ruin_css::sort::Sort as _;
use ruin_css::{Change, SetError};
use shapes::*;
use spec::*;
use star::*;
use text::*;

use crate::hash::FastMap;
use std::sync::Arc;

use crate::dom::json::{self, Value};
use crate::style::values::Color;

use crate::paint::vector::{
    self, Dash, FillRule, IDENTITY, LineCap, LineJoin, Path, PathBuilder, PathStyle, Point, Polylines, Seg, Stroke,
    Transform,
};
use crate::paint::{Brush, ClipOp, ClipPart, ClipPath, Cmd, ExactShape, PathGradient, RRect, Rect, Spread, Stop, Tile};

/// How deep precompositions may nest, and parent chains run, before the rest is dropped (a file that loops).
const MAX_DEPTH: u32 = 16;

/// The circle's Bézier constant: control points this far along the tangent, over the radius.
const KAPPA: f32 = 0.552_284_8;

/// What an animation does when it gets to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Repeat {
    /// It holds its last frame.
    #[default]
    Once,
    /// It goes round again.
    Loop,
}

ruin_css::when!(Repeat: Loop else Once);

/// A parsed Lottie animation.
#[derive(Clone, Debug)]
pub struct Animation {
    /// The composition's size, in its own units.
    pub width: f32,
    pub height: f32,
    /// Frames per second.
    pub fps: f32,
    /// The first frame, and the frame after the last.
    pub in_point: f32,
    pub out_point: f32,
    layers: Vec<Layer>,
    comps: FastMap<String, Vec<Layer>>,
    /// The image assets, by id.
    images: FastMap<String, ImageAsset>,
    /// The fonts it lists, with the glyphs it carries for them.
    fonts: Vec<Font>,
    /// The stretches of its timeline it names, in the file's order.
    pub markers: Vec<Marker>,
    /// What the file uses that isn't drawn, once each.
    pub warnings: Vec<String>,
    /// Which parse it came from (its clones share it), for [`Scratch`] to know its frames by.
    id: u64,
}

/// The id of the next animation parsed.
static NEXT_ID: crate::atomic::AtomicU64 = crate::atomic::AtomicU64::new(0);

impl Animation {
    /// Parses a Lottie JSON file (Composition § Animation). Without the feature `lottie`, it always fails.
    pub fn parse(text: &str) -> Result<Animation, String> {
        if cfg!(not(feature = "lottie")) {
            return Err("this program was built without Ruin's feature `lottie`, which plays them".into());
        }
        let v = json::parse(text).map_err(|e| format!("not JSON: {e}"))?;
        let num = |k: &str| v.at(k).as_f32().filter(|n| n.is_finite());
        let (Some(width), Some(height), Some(fps)) = (num("w"), num("h"), num("fr")) else {
            return Err("not a Lottie file: it needs `w`, `h` and `fr`".into());
        };
        if !(width > 0.0 && height > 0.0 && fps > 0.0) {
            return Err("a Lottie file's `w`, `h` and `fr` must be positive".into());
        }
        let mut w = Warnings {
            fps,
            ..Warnings::default()
        };
        let o = w.obj(&v, &ANIMATION);
        if let Some(ver) = o.int("ver") {
            w.version(ver);
        }
        if o.get("ip").is_none() || o.get("op").is_none() {
            w.add("the animation lacks `ip` or `op`, which Lottie 1.0.1 requires: it starts at 0 and has no frames");
        }
        if o.flag("ddd") == Some(true) {
            w.add("3D layers (`ddd`, an extension) are drawn flat");
        }
        if let Value::Object(slots) = o.at("slots") {
            for (sid, slot) in slots {
                let slot = w.obj(slot, &SLOT);
                w.slots.push((sid.clone(), slot.at("p").clone()));
            }
        }
        let fonts = fonts(o.at("fonts"), o.at("chars"), &mut w);
        let top = layers(o.at("layers"), &mut w);
        let (mut comps, mut images) = (FastMap::default(), FastMap::default());
        for a in o.at("assets").items() {
            match (a.at("id").as_str(), a.get("layers")) {
                (Some(id), Some(l)) => {
                    w.obj(a, &PRECOMPOSITION);
                    comps.insert(id.to_string(), layers(l, &mut w));
                }
                (Some(id), None) => {
                    images.insert(id.to_string(), ImageAsset::parse(a, &mut w));
                }
                (None, _) => w.add("assets without an `id`, which Lottie 1.0.1 requires, are left out"),
            }
        }
        check(top.iter().chain(comps.values().flatten()), &fonts, &mut w);
        Ok(Animation {
            width,
            height,
            fps,
            in_point: num("ip").unwrap_or(0.0),
            out_point: num("op").unwrap_or(0.0),
            layers: top,
            comps,
            images,
            fonts,
            markers: o
                .at("markers")
                .items()
                .iter()
                .filter_map(|m| {
                    let m = w.obj(m, &MARKER);
                    Some(Marker {
                        name: m.at("cm").as_str()?.to_string(),
                        start: m.at("tm").as_f32().filter(|t| t.is_finite())?,
                        duration: m.at("dr").as_f32().filter(|d| d.is_finite()).unwrap_or(0.0).max(0.0),
                    })
                })
                .collect(),
            warnings: w.list,
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        })
    }

    /// The image files its image layers show that aren't loaded yet, each once: folder and name as the file
    /// gives them, relative to the animation's own file. Images embedded in the file are loaded already.
    pub fn image_files(&self) -> Vec<&str> {
        let mut files: Vec<&str> = Vec::new();
        for a in self.images.values() {
            if let (Some(f), None) = (&a.file, &a.image)
                && !files.contains(&f.as_str())
            {
                files.push(f);
            }
        }
        files.order();
        files
    }

    /// Gives the image layers that show image file `file` (as [`Animation::image_files`] names it) its pixels.
    /// Frames kept in a [`Scratch`] from before are drawn again.
    pub fn set_image(&mut self, file: &str, image: Arc<crate::image::Image>) -> Change {
        let mut set = false;
        for a in self.images.values_mut() {
            if a.file.as_deref() == Some(file) {
                a.image = Some(Arc::clone(&image));
                set = true;
            }
        }
        if !set {
            return Change::Failed(SetError::NotTaken);
        }
        self.id = NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Change::Changed
    }

    /// Its marker named `name`, the first when it has more than one.
    pub fn marker(&self, name: &str) -> Option<&Marker> {
        self.markers.iter().find(|m| m.name == name)
    }

    /// How long it plays once, in seconds.
    pub fn duration(&self) -> f64 {
        f64::from((self.out_point - self.in_point).max(0.0) / self.fps)
    }

    /// The frame shown `seconds` after it starts: looping, or holding the last frame.
    pub fn frame_at(&self, seconds: f64, repeat: Repeat) -> f32 {
        let looping = repeat == Repeat::Loop;
        let frames = f64::from((self.out_point - self.in_point).max(0.0));
        let mut f = seconds.max(0.0) * f64::from(self.fps);
        if looping && frames > 0.0 {
            // The loops gone round, dropped by a conversion rather than `%`, which is a call into a software
            // fmod for every element drawn.
            let r = f - (f / frames) as u64 as f64 * frames;
            f = if r >= frames {
                r - frames
            } else if r < 0.0 {
                r + frames
            } else {
                r
            };
        } else {
            // Just before the out point, so what ends there is still drawn.
            f = f.min((frames - 1e-3).max(0.0));
        }
        self.in_point + f as f32
    }

    /// Draws frame `frame`, with `to_page` mapping the composition's coordinates to the page.
    pub fn draw(&self, frame: f32, to_page: &Transform, out: &mut Vec<Cmd>) {
        self.draw_with(frame, to_page, out, &mut Scratch::default());
    }

    /// [`Animation::draw`] with working memory kept from earlier frames, so drawing allocates little or nothing.
    /// Each frame is drawn through `to_page` without its translation, kept, and moved into place: copies of the
    /// animation drawn at the same frame and size (a list of spinners) draw it once.
    pub fn draw_with(&self, frame: f32, to_page: &Transform, out: &mut Vec<Cmd>, scratch: &mut Scratch) {
        let k = self.drawn(frame, to_page, scratch);
        let by = [to_page[4], to_page[5]];
        out.extend(scratch.drawn[k].cmds.iter().map(|c| moved(c, by)));
    }

    /// How many commands [`Animation::draw_with`] draws for frame `frame` through `to_page`.
    pub fn drawn_len(&self, frame: f32, to_page: &Transform, scratch: &mut Scratch) -> usize {
        let k = self.drawn(frame, to_page, scratch);
        scratch.drawn[k].cmds.len()
    }

    /// Draws frame `frame` through `to_page` as [`Animation::draw_with`] would, over `into`, which holds as many
    /// commands as it draws (see [`Animation::drawn_len`]), none of them glyphs: what's unchanged stays, paths it
    /// held keep their memory, and `changed` is called with the index of each command that changed. Returns
    /// false, changing nothing, when `into` holds a different number.
    pub fn draw_in_place(
        &self,
        frame: f32,
        to_page: &Transform,
        into: &mut [Cmd],
        scratch: &mut Scratch,
        mut changed: impl FnMut(usize),
    ) -> bool {
        let k = self.drawn(frame, to_page, scratch);
        let Scratch { drawn, work, .. } = scratch;
        let cmds = &drawn[k].cmds;
        if cmds.len() != into.len() {
            return false;
        }
        let by = [to_page[4], to_page[5]];
        for (i, (to, c)) in into.iter_mut().zip(cmds).enumerate() {
            if place(to, c, by, work) {
                changed(i);
            }
        }
        true
    }

    /// The index in `scratch` of frame `frame` drawn through `to_page` without its translation, drawn now unless
    /// it's the one kept for this animation.
    fn drawn(&self, frame: f32, to_page: &Transform, scratch: &mut Scratch) -> usize {
        // There's no animation to draw then (see [`Animation::parse`]), and what draws one is left out of the program.
        if cfg!(not(feature = "lottie")) {
            if scratch.drawn.is_empty() {
                scratch.drawn.push(Drawn::default());
            }
            return 0;
        }
        let (w, h) = (self.width, self.height);
        let linear = [to_page[0], to_page[1], to_page[2], to_page[3], 0.0, 0.0];
        let key = [frame, w, h, linear[0], linear[1], linear[2], linear[3]].map(f32::to_bits);
        match scratch.drawn.iter().position(|d| d.id == self.id) {
            Some(k) if scratch.drawn[k].key == key => k,
            found => {
                let k = found.unwrap_or_else(|| {
                    if scratch.drawn.len() < DRAWN {
                        scratch.drawn.push(Drawn::default());
                        scratch.drawn.len() - 1
                    } else {
                        let k = scratch.next_drawn;
                        scratch.next_drawn = (k + 1) % DRAWN;
                        k
                    }
                });
                let mut old = std::mem::take(&mut scratch.drawn[k].cmds);
                let mut cmds = std::mem::take(&mut scratch.spare_cmds);
                scratch.frame = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(|p| vector::apply(&linear, p));
                self.draw_comp(&self.layers, frame, &linear, 1.0, 0, &mut cmds, scratch);
                // A path drawn just as the last frame drew it is that frame's: lists holding both then compare
                // it by identity, once per copy of the animation, instead of point by point.
                if found == Some(k) {
                    for (new, was) in cmds.iter_mut().zip(&old) {
                        if let (Cmd::Path { path, .. }, Cmd::Path { path: last, .. }) = (new, was)
                            && !Arc::ptr_eq(path, last)
                            && **path == **last
                        {
                            let fresh = std::mem::replace(path, Arc::clone(last));
                            recycle(&mut scratch.work.paths, fresh);
                        }
                    }
                }
                for c in old.drain(..) {
                    recycle_cmd(&mut scratch.work, c);
                }
                scratch.spare_cmds = old;
                scratch.drawn[k] = Drawn { id: self.id, key, cmds };
                k
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_comp(
        &self,
        layers: &[Layer],
        f: f32,
        base: &Transform,
        opacity: f32,
        depth: u32,
        out: &mut Vec<Cmd>,
        sc: &mut Scratch,
    ) {
        if depth > MAX_DEPTH {
            return;
        }
        // This composition's layers' transforms, after the ones of the compositions it's in.
        let at = sc.worlds.len();
        sc.worlds.resize(at + layers.len(), None);
        // The first layer is on top.
        for (i, layer) in layers.iter().enumerate().rev() {
            if layer.hidden || layer.matte || !(layer.ip <= f && f < layer.op) {
                continue;
            }
            // A track matte: the layer it names (or the one above it) is a mask over it.
            let source = layer.track.and_then(|_| match layer.matte_parent {
                Some(p) => layers.iter().position(|l| l.ind == Some(p)),
                None => i.checked_sub(1),
            });
            match (layer.track, source.filter(|&s| s != i)) {
                (Some((luminance, inverted)), Some(s)) => {
                    out.push(Cmd::PushMask { luminance, inverted });
                    self.draw_layer(layers, s, f, base, opacity, depth, at, out, sc);
                    out.push(Cmd::MaskContent);
                    self.draw_layer(layers, i, f, base, opacity, depth, at, out, sc);
                    out.push(Cmd::PopMask);
                }
                _ => self.draw_layer(layers, i, f, base, opacity, depth, at, out, sc),
            }
        }
        sc.worlds.truncate(at);
    }

    /// Draws layer `i` of a composition at its frame `f`, when it's showing; `at` is where the composition's
    /// layers' transforms start in the scratch's.
    #[allow(clippy::too_many_arguments)]
    fn draw_layer(
        &self,
        layers: &[Layer],
        i: usize,
        f: f32,
        base: &Transform,
        opacity: f32,
        depth: u32,
        at: usize,
        out: &mut Vec<Cmd>,
        sc: &mut Scratch,
    ) {
        let layer = &layers[i];
        if !(layer.ip <= f && f < layer.op) {
            return;
        }
        let lf = layer.local(f);
        let o = opacity * layer.ks.o.get(lf, 100.0) / 100.0;
        if o <= 0.0 {
            return;
        }
        let world = vector::concat(base, &world(layers, i, f, &mut sc.worlds[at..], 0));
        // A stroke effect masks the layer in place of its masks, and the effects run inside them.
        let stroked = stroke(&layer.effects).is_some_and(|s| push_stroke(s, &layer.masks, lf, &world, out, sc));
        let feathered = !stroked && layer.masks.iter().any(|m| m.feather.is_some());
        let masked = !stroked
            && !layer.masks.is_empty()
            && if feathered {
                push_feathered(&layer.masks, lf, &world, out, sc)
            } else {
                push_masks(&layer.masks, lf, &world, out, sc)
            };
        let filtered = !layer.effects.is_empty() && {
            let steps = steps(&layer.effects, lf, &world);
            !steps.is_empty() && {
                out.push(Cmd::PushFilter(steps.into()));
                true
            }
        };
        match &layer.content {
            Content::Shapes(items) => draw_shapes(items, lf, &world, o, out, sc),
            Content::Precomp { id, remap, clip } => {
                if let Some(comp) = self.comps.get(id) {
                    let cf = remap.as_ref().map_or(lf, |t| t.get(lf, 0.0) * self.fps);
                    // Layers § Precomposition Layer: `w` and `h` clip what it draws.
                    if let Some(parts) = clip {
                        out.push(Cmd::PushClipPath(ClipPath {
                            parts: Arc::clone(parts),
                            transform: world,
                        }));
                    }
                    self.draw_comp(comp, cf, &world, o, depth + 1, out, sc);
                    if clip.is_some() {
                        out.push(Cmd::PopClip);
                    }
                }
            }
            Content::Solid { color, rect } => {
                let c = color.with_alpha(color.a * o);
                if !c.is_transparent() {
                    out.push(Cmd::Path {
                        path: Arc::clone(rect),
                        transform: world,
                        style: PathStyle::Fill(FillRule::NonZero),
                        brush: Brush::Solid(c),
                    });
                }
            }
            Content::Image(id) => {
                if let Some(asset) = self.images.get(id) {
                    asset.draw(&world, o, out);
                }
            }
            Content::Text(text) => draw_text(text, &self.fonts, lf, &world, o, out),
            Content::Null => {}
        }
        if filtered {
            out.push(Cmd::PopFilter);
        }
        if stroked {
            out.push(Cmd::PopMask);
        }
        if masked {
            out.push(if feathered { Cmd::PopMask } else { Cmd::PopClip });
        }
    }
}

#[cfg(all(test, feature = "lottie"))]
mod coverage;
#[cfg(all(test, feature = "lottie"))]
mod tests;

#[cfg(all(test, not(feature = "lottie")))]
#[test]
fn a_build_without_lottie_says_so() {
    let why = Animation::parse(r#"{"v":"5.7.0","fr":30,"ip":0,"op":30,"w":40,"h":40,"layers":[]}"#).err();
    assert!(why.is_some_and(|w| w.contains("`lottie`")));
}
