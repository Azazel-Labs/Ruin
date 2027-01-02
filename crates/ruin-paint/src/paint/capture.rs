//! A display list kept by value, to draw again later with nothing of the page that made it: what a frame capture
//! keeps of what was drawn.
//!
//! [`ListCapture::record`] bakes a list: its transitions are applied at the list's time (and dropped), animated
//! shadows become the shadows they show, and each effect is replaced by the shapes it drew. It keeps the outline
//! of every glyph its runs draw and every image's pixels, so [`ListCapture::render`] draws the same pixels with
//! the CPU renderer from the capture alone, on another machine or after the page changed. [`ListCapture::write`]
//! and [`ListCapture::read`] save and load it, in a versioned binary form of the capture's own (see [`wire`]).

pub mod wire;

mod list;
#[doc(hidden)]
pub mod set;

use ruin_css::sort::Sort as _;
use std::sync::Mutex;

use super::*;
use crate::fx::Instance;
use crate::fx::effect::{Call, Effect, Frame, Inputs, Param};
use crate::text::{ColorArt, ColorPicture, GlyphSource, Outline, OutlineSegment};
use list::{Named, Tables, read_list, write_list};
pub use wire::{CaptureError, Reader, Writer};

/// The shapes an effect drew, as a capture keeps them: drawn again, they're the same pixels.
#[derive(Clone, Debug)]
pub struct EffectDraw {
    /// The effect's command in the list.
    pub cmd: u32,
    pub instances: Arc<[Instance]>,
}

/// An effect that draws the shapes it was given: a recorded effect, played back.
struct Replay {
    instances: Arc<[Instance]>,
    reach: f32,
}

impl Effect for Replay {
    fn params(&self) -> Vec<Param> {
        Vec::new()
    }

    fn reach(&self, _: &Inputs<'_>) -> f32 {
        self.reach
    }

    fn paint(&self, fx: &mut crate::fx::Fx, _: &Frame<'_>) {
        fx.extend_instances(&self.instances);
    }
}

/// A call drawing `draw`'s shapes, named and seeded as the one recorded.
fn replay_call(name: &str, seed: u32, reach: f32, draw: &EffectDraw) -> Call {
    let replay = Replay {
        instances: draw.instances.clone(),
        reach,
    };
    let mut call = Call::of(name, Arc::new(replay), seed);
    call.reach = reach;
    call
}

/// An effect that draws as another does and keeps what it drew.
struct Recorder {
    inner: Arc<dyn Effect>,
    drawn: Mutex<Option<Vec<Instance>>>,
}

impl Effect for Recorder {
    fn params(&self) -> Vec<Param> {
        self.inner.params()
    }

    fn reach(&self, inputs: &Inputs<'_>) -> f32 {
        self.inner.reach(inputs)
    }

    fn paint(&self, fx: &mut crate::fx::Fx, frame: &Frame<'_>) {
        let from = fx.len();
        self.inner.paint(fx, frame);
        let drawn = fx.instances()[from..].to_vec();
        *self.drawn.lock().unwrap_or_else(|e| e.into_inner()) = Some(drawn);
    }
}

/// The glyph outlines a capture recorded, served as a [`GlyphSource`]: a glyph it doesn't have has none.
#[derive(Clone, Debug, Default)]
pub struct RecordedGlyphs {
    outlines: SlimMap<(u32, u32), Outline>,
    /// The color ones, each as a picture of it [`RECORDED_PPEM`] pixels to the em.
    colors: SlimMap<(u32, u32), ColorPicture>,
}

/// How big a capture keeps a color glyph, in pixels to the em.
const RECORDED_PPEM: f64 = 256.0;

impl RecordedGlyphs {
    /// How many glyphs it has.
    pub fn len(&self) -> usize {
        self.outlines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.outlines.is_empty()
    }

    /// Records the outline of every glyph `list`'s runs draw, from `engine`.
    pub fn record(list: &DisplayList, engine: &mut dyn GlyphSource) -> RecordedGlyphs {
        let mut glyphs = RecordedGlyphs::default();
        glyphs.add(list, engine);
        glyphs
    }

    /// Records the glyphs of `list` that it hasn't yet. They're all of one page's fonts: another page numbers its own the
    /// same.
    fn add(&mut self, list: &DisplayList, engine: &mut dyn GlyphSource) {
        for cmd in &list.cmds {
            let Cmd::Glyphs {
                font, color, glyphs, ..
            } = cmd
            else {
                continue;
            };
            let in_color = engine.has_color(*font);
            for g in list.run(*glyphs) {
                let key = (font.to_bits(), g.glyph);
                if self.outlines.contains_key(&key) {
                    continue;
                }
                if in_color && let Some(p) = picture_of(engine, *font, g.glyph, Rgba8::pack(*color)) {
                    self.colors.insert(key, p);
                }
                self.outlines.insert(key, engine.outline(*font, g.glyph));
            }
        }
    }

    /// Those of them that `list` draws.
    fn only(&self, list: &DisplayList) -> RecordedGlyphs {
        let mut out = RecordedGlyphs::default();
        for cmd in &list.cmds {
            let Cmd::Glyphs { font, glyphs, .. } = cmd else {
                continue;
            };
            for g in list.run(*glyphs) {
                let key = (font.to_bits(), g.glyph);
                if out.outlines.contains_key(&key) {
                    continue;
                }
                if let Some(outline) = self.outlines.get(&key) {
                    out.outlines.insert(key, outline.clone());
                }
                if let Some(picture) = self.colors.get(&key) {
                    out.colors.insert(key, picture.clone());
                }
            }
        }
        out
    }

    fn write(&self, w: &mut Writer) {
        let mut keys: Vec<_> = self.outlines.keys().copied().collect();
        keys.order();
        w.len(keys.len());
        for key in keys {
            w.u32(key.0);
            w.u32(key.1);
            let outline = &self.outlines[&key];
            w.len(outline.len());
            for contour in outline.iter() {
                w.len(contour.len());
                for seg in contour {
                    let points: &[[f32; 2]] = match seg {
                        OutlineSegment::Line(p) => {
                            w.u8(0);
                            p
                        }
                        OutlineSegment::Quad(p) => {
                            w.u8(1);
                            p
                        }
                        OutlineSegment::Cubic(p) => {
                            w.u8(2);
                            p
                        }
                    };
                    for p in points {
                        w.f32s(p);
                    }
                }
            }
        }
        let mut keys: Vec<_> = self.colors.keys().copied().collect();
        keys.order();
        w.len(keys.len());
        for key in keys {
            let p = &self.colors[&key];
            w.u32(key.0);
            w.u32(key.1);
            w.f64(p.ppem);
            w.f64(p.origin[0]);
            w.f64(p.origin[1]);
            w.blob(&p.png);
        }
    }

    fn read(r: &mut Reader<'_>) -> Result<RecordedGlyphs, CaptureError> {
        let n = r.len(12)?;
        let mut outlines = SlimMap::default();
        for _ in 0..n {
            let key = (r.u32()?, r.u32()?);
            let contours = r.len(4)?;
            let mut outline = Vec::with_capacity(contours);
            for _ in 0..contours {
                let segs = r.len(17)?;
                let mut contour = Vec::with_capacity(segs);
                for _ in 0..segs {
                    contour.push(match r.u8()? {
                        0 => OutlineSegment::Line([r.f32s()?, r.f32s()?]),
                        1 => OutlineSegment::Quad([r.f32s()?, r.f32s()?, r.f32s()?]),
                        2 => OutlineSegment::Cubic([r.f32s()?, r.f32s()?, r.f32s()?, r.f32s()?]),
                        k => return Err(r.error(format!("{k} isn't an outline segment"))),
                    });
                }
                outline.push(contour);
            }
            outlines.insert(key, outline.into());
        }
        let mut colors = SlimMap::default();
        for _ in 0..r.len(36)? {
            let key = (r.u32()?, r.u32()?);
            let picture = ColorPicture {
                ppem: r.f64()?,
                origin: [r.f64()?, r.f64()?],
                png: r.blob()?.to_vec(),
            };
            colors.insert(key, picture);
        }
        Ok(RecordedGlyphs { outlines, colors })
    }
}

impl GlyphSource for RecordedGlyphs {
    fn outline(&mut self, font: FontId, glyph: u32) -> Outline {
        self.outlines
            .get(&(font.to_bits(), glyph))
            .cloned()
            .unwrap_or_else(|| Arc::from(Vec::new()))
    }

    fn has_color(&self, font: FontId) -> bool {
        self.colors.keys().any(|k| k.0 == font.to_bits())
    }

    fn color_art(&mut self, font: FontId, glyph: u32, _: [u8; 4]) -> Option<ColorArt> {
        self.colors
            .get(&(font.to_bits(), glyph))
            .cloned()
            .map(ColorArt::Picture)
    }
}

/// A color glyph's artwork as a picture.
fn picture_of(engine: &mut dyn GlyphSource, font: FontId, glyph: u32, color: Rgba8) -> Option<ColorPicture> {
    engine
        .color_art(font, glyph, (color.0 | 0xff00_0000).to_le_bytes())?
        .to_picture(RECORDED_PPEM)
}

/// A list baked, as it is at a time: see the [module docs](self).
struct Baked {
    list: DisplayList,
    effects: Vec<EffectDraw>,
    notes: Vec<String>,
}

impl Baked {
    fn of(list: &DisplayList, time: f64) -> Baked {
        let mut baked = list.clone();
        baked.time = time;
        baked.tracks.clear();
        baked.animated.clear();
        let mut tied = list.animated.as_slice();
        while let Some(&(c, _)) = tied.first() {
            let count = tied.partition_point(|&(k, _)| k == c);
            let (bindings, rest) = tied.split_at(count);
            tied = rest;
            if let Some(cmd) = list.cmds.get(c as usize) {
                baked.cmds[c as usize] = animated_tracks(cmd, &list.tracks, bindings, time);
            }
        }
        let mut recorders = Vec::new();
        let (mut hosts, mut textures) = (0, 0);
        for (i, cmd) in baked.cmds.iter_mut().enumerate() {
            match cmd {
                Cmd::AnimatedShadow(s) => *cmd = s.draw(s.value),
                Cmd::Effect { call, .. } => {
                    let recorder = Arc::new(Recorder {
                        inner: call.effect().clone(),
                        drawn: Mutex::new(None),
                    });
                    *call = Arc::new(call.with_effect(recorder.clone()));
                    recorders.push((i, recorder));
                }
                Cmd::Host { .. } => hosts += 1,
                Cmd::Image { image, .. } if !image.has_cpu_pixels() => textures += 1,
                _ => {}
            }
        }
        let mut effects = Vec::with_capacity(recorders.len());
        if !recorders.is_empty() {
            // What only draws, such as text and images, draws nothing the effects can see.
            let alone = DisplayList {
                size: baked.size,
                time: baked.time,
                cmds: baked.cmds.iter().filter(|c| !c.draws_only()).cloned().collect(),
                ..DisplayList::default()
            };
            cpu::render(&alone, &mut RecordedGlyphs::default());
            for (i, recorder) in recorders {
                let drawn = recorder.drawn.lock().unwrap_or_else(|e| e.into_inner()).take();
                let draw = EffectDraw {
                    cmd: i as u32,
                    instances: drawn.unwrap_or_default().into(),
                };
                if let Cmd::Effect { call, .. } = &mut baked.cmds[i] {
                    *call = Arc::new(replay_call(call.name(), call.seed, call.reach, &draw));
                }
                effects.push(draw);
            }
        }
        let mut notes = Vec::new();
        if hosts > 0 {
            notes.push(format!(
                "{hosts} canvas{} drew the host's own content, which a capture doesn't hold: replay leaves {} empty",
                if hosts == 1 { "" } else { "es" },
                if hosts == 1 { "it" } else { "them" },
            ));
        }
        if textures > 0 {
            notes.push(format!(
                "{textures} image{} came from host textures with no CPU pixels: replay draws them transparent, as \
                 the CPU renderer does",
                if textures == 1 { "" } else { "s" },
            ));
        }
        Baked {
            list: baked,
            effects,
            notes,
        }
    }
}

/// A display list kept by value: see the [module docs](self).
#[derive(Clone, Debug)]
pub struct ListCapture {
    /// The list, baked: no transitions, no animated shadows, its effects drawing what they drew.
    pub list: DisplayList,
    pub glyphs: RecordedGlyphs,
    /// What each effect drew, by command, in order.
    pub effects: Vec<EffectDraw>,
    /// What drawing it again can't show as the page did (a host's canvas, a texture only the GPU has), one
    /// sentence each.
    pub notes: Vec<String>,
}

impl ListCapture {
    /// Bakes `list` and records the outlines and images it draws: see the [module docs](self). A list with effects
    /// has them drawn once on the CPU to record their shapes.
    pub fn record(list: &DisplayList, engine: &mut dyn GlyphSource) -> ListCapture {
        let baked = Baked::of(list, list.time);
        let glyphs = RecordedGlyphs::record(&baked.list, engine);
        ListCapture {
            list: baked.list,
            glyphs,
            effects: baked.effects,
            notes: baked.notes,
        }
    }

    /// Draws it with the CPU renderer, from what it holds alone.
    pub fn render(&self) -> cpu::Image {
        cpu::render(&self.list, &mut self.glyphs.clone())
    }

    /// Writes it (see [`wire`]): its images, then its list, then its glyphs, then its notes.
    pub fn write(&self, w: &mut Writer) {
        let mut tables = Tables::default();
        let mut cmds = Writer::new();
        write_list(&mut cmds, &self.list, &mut tables, &self.effects);
        write_images(w, &tables.images);
        w.bytes.extend_from_slice(&cmds.bytes);
        self.glyphs.write(w);
        w.len(self.notes.len());
        for n in &self.notes {
            w.str(n);
        }
    }

    /// Reads what [`ListCapture::write`] wrote.
    pub fn read(r: &mut Reader<'_>) -> Result<ListCapture, CaptureError> {
        let images = read_images(r)?;
        let named = Named {
            images: &images,
            paths: None,
        };
        let mut effects = Vec::new();
        let list = read_list(r, named, &mut effects)?;
        let glyphs = RecordedGlyphs::read(r)?;
        let n = r.len(4)?;
        let notes: Result<Vec<_>, _> = (0..n).map(|_| r.str()).collect();
        Ok(ListCapture {
            list,
            glyphs,
            effects,
            notes: notes?,
        })
    }
}

fn write_images(w: &mut Writer, images: &[Arc<image::Image>]) {
    w.len(images.len());
    for image in images {
        write_image(w, image);
    }
}

fn read_images(r: &mut Reader<'_>) -> Result<Vec<Arc<image::Image>>, CaptureError> {
    let n = r.len(9)?;
    (0..n).map(|_| read_image(r).map(Arc::new)).collect()
}

/// An image as its pixels: those it was made with (each level a file's blocks had, decoded), or for a host's
/// texture its size and key.
fn write_image(w: &mut Writer, image: &image::Image) {
    let (width, height) = image.size();
    let key = image.texture_key().unwrap_or(0);
    if !image.has_cpu_pixels() {
        w.u8(1);
        w.u32(width);
        w.u32(height);
        w.u64(key);
        return;
    }
    w.u8(0);
    w.u32(width);
    w.u32(height);
    w.u64(key);
    // Levels made by halving are made the same again; a file's own levels are kept.
    let levels = if image.blocks_at(0).is_some() {
        image.levels()
    } else {
        1
    };
    w.len(levels as usize);
    for level in 0..levels {
        w.blob(image.rgba(level));
    }
}

fn read_image(r: &mut Reader<'_>) -> Result<image::Image, CaptureError> {
    let kind = r.u8()?;
    let (width, height, key) = (r.u32()?, r.u32()?, r.u64()?);
    let bad = |r: &Reader<'_>, e: image::Error| r.error(format!("an image: {e}"));
    match kind {
        1 => image::Image::external(width, height, key).map_err(|e| bad(r, e)),
        0 => {
            let n = r.len(4)?;
            let levels: Result<Vec<Vec<u8>>, _> = (0..n).map(|_| r.blob().map(<[u8]>::to_vec)).collect();
            let image = image::Image::from_premultiplied_levels(width, height, levels?).map_err(|e| bad(r, e))?;
            if key == 0 {
                Ok(image)
            } else {
                image.with_texture(key).map_err(|e| bad(r, e))
            }
        }
        k => Err(r.error(format!("{k} isn't an image kind"))),
    }
}
