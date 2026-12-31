//! A page: a Ruin document opened from Godot's files, updated each frame and drawn on the GPU (with
//! [`Gpu`]) or by Ruin's CPU renderer into an [`ImageTexture`].

use std::sync::Arc;

use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, ProjectSettings, Texture2D};
use godot::prelude::*;
use ruin::cook::Cooked;
use ruin::document::SceneEvent;
use ruin::render::WorldView;
use ruin::view3d::scene::SceneNode;
use ruin::{Damage, Document, EventCursor, EventKind, NodeId, PageFiles, ScreenDensity, Viewport};

use crate::files::{self, Watched};
use crate::gpu::Gpu;
use crate::gpu::world::Scene;
use crate::input::GodotClipboard;
use crate::sync::Synced;
#[cfg(feature = "inspector")]
use ruin::reflector::PageFrame;

/// How a page is drawn.
enum Renderer {
    Gpu {
        // Boxed: both are much bigger than the CPU variant.
        synced: Box<Synced>,
        gpu: Box<Gpu>,
        /// What the CPU draws while the graphics driver compiles what the page needs, seconds the first time a
        /// computer runs the game: the GPU takes over after.
        meanwhile: Option<Picture>,
    },
    Cpu(Picture),
}

/// The page as Ruin's CPU renderer draws it.
#[derive(Default)]
struct Picture {
    texture: Option<Gd<ImageTexture>>,
}

impl Picture {
    /// Draws `doc`'s frame at `scale`, unless it's there and nothing `changed`. Returns whether it drew.
    fn draw(&mut self, doc: &mut Document, scale: f32, changed: bool) -> bool {
        let draw = changed || self.texture.is_none();
        if draw && let Some(image) = cpu_image(doc, scale) {
            draw_image(&mut self.texture, image);
        }
        draw
    }
}

/// What a user did to an element that the game may act on: [`crate::view::RuinView`]'s signals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    Activated(NodeId),
    Changed(NodeId),
    Submitted(NodeId),
    Focused(NodeId),
    /// Clicked a node of the 3D scene in the element.
    ClickedScene(NodeId, SceneNode),
}

pub struct Page {
    pub doc: Document,
    /// Its files, while they're watched.
    pub files: Option<Watched>,
    /// Where [`Page::happened`] got to in the document's event log.
    seen: EventCursor,
    #[cfg(feature = "inspector")]
    pub inspector: crate::inspector::Inspector,
    renderer: Renderer,
    /// The size drawn last, in device pixels, and the device pixels per CSS pixel.
    size: (u32, u32),
    scale: f32,
    /// The time drawn last, and whether something moved then: the inspector sets its document's clock before the frame.
    time: f64,
    moving: bool,
    /// Whether it stands in the game's world: cameras draw it straight into the scene ([`Page::draw_in_world`]).
    in_world: bool,
    /// The gamepad the page shows the buttons of, by Godot's number for it.
    pub pad: Option<i32>,
    /// The kind of damage the last frame's update had: "none", "paint", "splice" or "full".
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub damage: &'static str,
}

impl Page {
    /// Opens the HTML file at `path` (`res://` or a file path) with its style sheets, images and animations,
    /// to draw on the GPU when `gpu` is on and the device has a RenderingDevice, else on the CPU.
    pub fn open(path: &str, gpu: bool) -> Result<Page, String> {
        let html = String::from_utf8(files::read(path)?).map_err(|_| format!("{path} isn't UTF-8"))?;
        Ok(Self::with_files(path, path, &html, files::cooked(path).as_ref(), gpu))
    }

    /// Opens `html` as [`Page::open`] does a file's, with what it links to read from folder `base`.
    pub fn from_markup(html: &str, base: &str, gpu: bool) -> Page {
        let slash = if base.is_empty() || base.ends_with('/') {
            ""
        } else {
            "/"
        };
        Self::with_files("markup", &format!("{base}{slash}"), html, None, gpu)
    }

    /// The page of `html`, which diagnostics call `name`, with what it links to read from beside `path`.
    fn with_files(name: &str, path: &str, html: &str, cooked: Option<&Arc<Cooked>>, gpu: bool) -> Page {
        let mut doc = Document::from_cooked(name, html, cooked);
        #[cfg(feature = "emoji")]
        ruin_emoji::add_to(&mut doc);
        let mut files = PageFiles::new(path, &doc);
        files.load(&mut doc, files::read);
        doc.set_clipboard(Some(Box::new(GodotClipboard)));
        doc.set_event_log(true);
        // Godot's DPI is the system's guess, as Ruin's density API calls it.
        let dpi = godot::classes::DisplayServer::singleton().screen_get_dpi();
        if dpi > 0 {
            doc.set_screen_density(ScreenDensity::guessed(dpi as f32));
        }
        Page {
            files: Watched::new(files),
            ..Self::from_document(doc, gpu)
        }
    }

    pub fn from_document(mut doc: Document, gpu: bool) -> Page {
        doc.set_jobs(crate::jobs::pool());
        doc.set_samples3d(samples_of_the_project());
        let renderer = match gpu.then(Gpu::new) {
            Some(Ok(gpu)) => Renderer::Gpu {
                synced: Box::new(Synced::new(gpu.max_texture(), gpu.reads_blocks())),
                gpu: Box::new(gpu),
                meanwhile: None,
            },
            Some(Err(e)) => {
                godot_warn!("Ruin draws on the CPU instead: {e}");
                Renderer::Cpu(Picture::default())
            }
            None => Renderer::Cpu(Picture::default()),
        };
        Page {
            #[cfg(feature = "inspector")]
            inspector: Default::default(),
            doc,
            files: None,
            seen: EventCursor::default(),
            renderer,
            size: (0, 0),
            scale: 1.0,
            time: f64::NAN,
            moving: false,
            in_world: false,
            pad: None,
            damage: "none",
        }
    }

    pub fn input(&mut self, input: ruin::Input<'_>) -> crate::input::InputResult {
        #[cfg(feature = "inspector")]
        if !self.in_world && (self.inspector.is_open() || is_for_developers()) {
            let gpu = self.on_gpu();
            if self.inspector.input(&mut self.doc, input, gpu) {
                return crate::input::InputResult {
                    taken: true,
                    outcome: ruin::KeyOutcome::Ignored,
                };
            }
        }
        let r = self.doc.input(ruin::User::FIRST, input);
        crate::input::InputResult {
            taken: r.taken,
            outcome: r.outcome,
        }
    }

    /// Takes the place of `old`, which is this page before its files changed: what the player did there is done here, and
    /// the inspector moves over.
    pub fn follow(&mut self, old: &mut Page) {
        self.doc.keep_state_from(&old.doc);
        #[cfg(feature = "inspector")]
        {
            self.inspector = std::mem::take(&mut old.inspector);
            self.inspector.replace_page(&old.doc, &mut self.doc);
        }
    }

    /// Whether the page has the pointer at a place in CSS pixels, or lets it by to what's behind the page. The open inspector
    /// has all of it.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        #[cfg(feature = "inspector")]
        if self.inspector.is_open() {
            return true;
        }
        self.doc.covers(x, y)
    }

    /// Presses what has the key or the gamepad's button in `input` as its `accesskey`.
    pub fn access_key(&mut self, input: ruin::Input<'_>) -> crate::input::InputResult {
        let r = self.doc.access_key(ruin::User::FIRST, input);
        crate::input::InputResult {
            taken: r.taken,
            outcome: r.outcome,
        }
    }

    /// Opens Ruin's inspector over the page, or closes it. A build without it does nothing, nor does a page in the world.
    #[cfg_attr(not(feature = "inspector"), allow(unused_variables, clippy::unused_self))]
    pub fn show_inspector(&mut self, open: bool) {
        #[cfg(feature = "inspector")]
        if !self.in_world {
            let gpu = self.on_gpu();
            self.inspector.show(&mut self.doc, open, gpu);
        }
    }

    /// What users did since this was last asked: ask after each input, and after each frame (a held key repeats in
    /// one). Empty for a document whose event log is off.
    pub fn happened(&mut self) -> Vec<Happened> {
        let events = self.seen.read(&self.doc);
        events
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::Activated => Some(Happened::Activated(e.node)),
                EventKind::Edited => Some(Happened::Changed(e.node)),
                EventKind::Submitted => Some(Happened::Submitted(e.node)),
                EventKind::Focused => Some(Happened::Focused(e.node)),
                EventKind::Scene {
                    node,
                    event: SceneEvent::Click,
                } => Some(Happened::ClickedScene(e.node, node)),
                _ => None,
            })
            .collect()
    }

    pub fn cursor(&self) -> &str {
        #[cfg(feature = "inspector")]
        if let Some(cursor) = self.inspector.cursor() {
            return cursor;
        }
        self.doc.cursor(ruin::User::FIRST)
    }

    /// The document being typed in: the page's, or the open inspector's while it has the keyboard.
    pub fn typed_in(&self) -> &Document {
        #[cfg(feature = "inspector")]
        if let Some(doc) = self.inspector.typed_in() {
            return doc;
        }
        &self.doc
    }

    /// Whether it draws on the GPU rather than the CPU, now or as soon as it can. Both uploaded textures are
    /// premultiplied.
    #[cfg(any(feature = "inspector", feature = "selftest"))]
    pub fn on_gpu(&self) -> bool {
        matches!(self.renderer, Renderer::Gpu { .. })
    }

    /// Whether the GPU drew [`Page::texture`], so [`Gpu::scene`] is in it.
    pub fn drawn_by_gpu(&self) -> bool {
        matches!(self.renderer, Renderer::Gpu { meanwhile: None, .. })
    }

    /// The GPU backend, when it draws on the GPU.
    pub fn gpu(&mut self) -> Option<&mut Gpu> {
        match &mut self.renderer {
            Renderer::Gpu { gpu, .. } => Some(gpu),
            Renderer::Cpu(_) => None,
        }
    }

    /// Stands the page in the game's world, or takes it back to the screen.
    pub fn set_in_world(&mut self, on: bool) {
        if self.in_world == on {
            return;
        }
        self.in_world = on;
        self.doc.set_in_world(on);
        self.size = (0, 0);
        match &mut self.renderer {
            Renderer::Gpu { gpu, meanwhile, .. } => {
                gpu.in_world = on;
                *meanwhile = None;
            }
            Renderer::Cpu(picture) => *picture = Picture::default(),
        }
    }

    /// Draws the page, which is in the world, into what a camera sees, where `view` says it is from there: it has the panel's
    /// place for a page of the size given to it here, in pixels, with its pixels to a CSS pixel. Returns whether it could: not
    /// before its first frame, on the CPU, or while the graphics driver compiles what it needs.
    pub fn draw_in_world(&mut self, scene: Scene, view: impl FnOnce([f32; 2], f32) -> WorldView) -> bool {
        let Renderer::Gpu { synced, gpu, .. } = &mut self.renderer else {
            return false;
        };
        let mut view = view([self.size.0 as f32, self.size.1 as f32], self.scale);
        view.time = (self.time % 1000.0) as f32;
        match gpu.draw_in_world(&synced.core, scene, &view) {
            Ok(drew) => drew,
            Err(e) => {
                godot_warn!("Ruin can't draw a page in the world: {e}");
                self.renderer = Renderer::Cpu(Picture::default());
                false
            }
        }
    }

    /// Draws the last frame again, with the three shaders that stand in for the page's while it's compiled: for tests.
    #[cfg(feature = "selftest")]
    pub fn draw_in_parts(&mut self) {
        if let Renderer::Gpu { synced, gpu, .. } = &mut self.renderer {
            gpu.in_parts = true;
            if gpu.ready(&mut synced.core) == Ok(true) {
                gpu.draw(&synced.core);
            }
            gpu.in_parts = false;
        }
    }

    /// Whether it changes with every frame, as an animated picture doesn't.
    fn moves(&self) -> bool {
        self.doc.next_frame_at().is_some_and(|t| t <= self.doc.time())
    }

    /// Brings the page up to `time` seconds on its clock, lays it out `size` device pixels big at `scale`
    /// device pixels per CSS pixel, and draws it when that changed what it shows. Returns whether it drew.
    pub fn frame(&mut self, size: (u32, u32), scale: f32, time: f64) -> bool {
        let size = (size.0.max(1), size.1.max(1));
        // An animation moves to its end in the first frame after it, and back when the clock is set back.
        let ticked = self.time != time;
        self.doc.set_time(time);
        let moves = ticked && (self.moving || self.moves());
        let damage = self.doc.update(Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        });
        let changed = self.size != size || self.scale != scale || damage != Damage::None || moves;
        let mut failed = None;
        #[cfg_attr(not(feature = "inspector"), allow(unused_mut))]
        let mut drew = match &mut self.renderer {
            Renderer::Gpu { synced, gpu, meanwhile } => {
                synced.sync(&mut self.doc, &damage, scale, size, moves);
                gpu.upload(&mut synced.core, size, changed);
                // While the CPU draws it, the GPU's picture is stale, so this asks each frame whether it can take over.
                if gpu.is_stale() {
                    match gpu.ready(&mut synced.core) {
                        Ok(true) => {
                            gpu.draw(&synced.core);
                            *meanwhile = None;
                            true
                        }
                        // The CPU has no part in a 3D scene.
                        Ok(false) if self.in_world => false,
                        Ok(false) => meanwhile.get_or_insert_default().draw(&mut self.doc, scale, changed),
                        Err(e) => {
                            failed = Some((e, meanwhile.take().unwrap_or_default()));
                            true
                        }
                    }
                } else {
                    false
                }
            }
            Renderer::Cpu(_) if self.in_world => false,
            Renderer::Cpu(picture) => picture.draw(&mut self.doc, scale, changed),
        };
        if let Some((e, mut picture)) = failed {
            godot_warn!("Ruin draws on the CPU instead: {e}");
            if !self.in_world {
                picture.draw(&mut self.doc, scale, changed);
            }
            self.renderer = Renderer::Cpu(picture);
        }
        self.damage = match damage {
            Damage::None => "none",
            Damage::Paint(_) => "paint",
            Damage::Splice(_) => "splice",
            Damage::Full => "full",
        };
        #[cfg(feature = "inspector")]
        {
            // While the CPU stands in for the GPU, the core has the frame all the same.
            let drawn = match &self.renderer {
                Renderer::Gpu { synced, .. } => synced.list().map(|list| (&synced.core, list)),
                Renderer::Cpu(_) => None,
            };
            let mut frame = PageFrame::new(scale).with_changed(damage != Damage::None);
            frame.drawn = drawn;
            drew |= self.inspector.frame(&mut self.doc, frame, size, time);
        }
        self.doc.give_back_damage(damage);
        self.size = size;
        self.scale = scale;
        self.time = time;
        self.moving = self.moves();
        drew
    }

    /// The page drawn by Ruin's CPU renderer at `scale`: straight-alpha RGBA, the size of its display list.
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub fn cpu_image(&mut self, scale: f32) -> Option<ruin::Image> {
        cpu_image(&mut self.doc, scale)
    }

    /// The texture that shows the page.
    pub fn texture(&self) -> Option<Gd<Texture2D>> {
        match &self.renderer {
            Renderer::Gpu {
                gpu, meanwhile: None, ..
            } => Some(gpu.texture.clone().upcast()),
            Renderer::Gpu {
                meanwhile: Some(picture),
                ..
            }
            | Renderer::Cpu(picture) => picture.texture.clone().map(Gd::upcast),
        }
    }
}

/// Whether the game runs from the editor, or as a debug export: Ctrl+Shift+W does nothing in what players have.
#[cfg(feature = "inspector")]
pub fn is_for_developers() -> bool {
    godot::classes::Os::singleton().is_debug_build()
}

/// The samples a pixel the project draws 3D with (Project Settings, Anti Aliasing, MSAA 3D), for the page's 3D views.
fn samples_of_the_project() -> u8 {
    let setting = ProjectSettings::singleton().get_setting("rendering/anti_aliasing/quality/msaa_3d");
    1 << setting.try_to::<i64>().unwrap_or(0).clamp(0, 3)
}

fn cpu_image(doc: &mut Document, scale: f32) -> Option<ruin::Image> {
    let (frame, engine) = doc.current_with_engine()?;
    Some(ruin::paint::cpu::render(&frame.display_list.scaled(scale), engine))
}

/// Puts a CPU image into `texture`, making it the first time or when the size changed.
fn draw_image(texture: &mut Option<Gd<ImageTexture>>, mut image: ruin::Image) {
    for pixel in image.pixels.as_chunks_mut::<4>().0 {
        for c in 0..3 {
            pixel[c] = ((u32::from(pixel[c]) * u32::from(pixel[3]) + 127) / 255) as u8;
        }
    }
    let data = PackedByteArray::from(&image.pixels[..]);
    let (w, h) = (image.width as i32, image.height as i32);
    let Some(img) = Image::create_from_data(w, h, false, Format::RGBA8, &data) else {
        return;
    };
    match texture {
        Some(t) if t.get_width() == w && t.get_height() == h => t.update(&img),
        _ => *texture = ImageTexture::create_from_image(&img),
    }
}
