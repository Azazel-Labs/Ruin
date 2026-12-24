//! A page: a Ruin document opened from Godot's files, updated each frame and drawn on the GPU (with
//! [`Gpu`]) or by Ruin's CPU renderer into an [`ImageTexture`].

use godot::classes::image::Format;
use godot::classes::{FileAccess, Image, ImageTexture, Texture2D};
use godot::prelude::*;
use ruin::{Damage, Document, EventCursor, EventKind, NodeId, ScreenDensity, Viewport};

use crate::gpu::Gpu;
use crate::input::GodotClipboard;
use crate::sync::Synced;

/// How a page is drawn.
enum Renderer {
    Gpu {
        // Boxed: both are much bigger than the CPU variant.
        synced: Box<Synced>,
        gpu: Box<Gpu>,
    },
    Cpu {
        texture: Option<Gd<ImageTexture>>,
        stale: bool,
    },
}

/// What a user did to an element that the game may act on: [`crate::view::RuinView`]'s signals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Happened {
    Activated(NodeId),
    Changed(NodeId),
    Submitted(NodeId),
    Focused(NodeId),
}

pub struct Page {
    pub doc: Document,
    /// Where [`Page::happened`] got to in the document's event log.
    seen: EventCursor,
    #[cfg(feature = "inspector")]
    pub inspector: crate::inspector::Inspector,
    renderer: Renderer,
    /// The size drawn last, in device pixels, and the device pixels per CSS pixel.
    size: (u32, u32),
    scale: f32,
    /// The kind of damage the last frame's update had: "none", "paint", "splice" or "full".
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub damage: &'static str,
}

impl Page {
    /// Opens the HTML file at `path` (`res://` or a file path) with its style sheets, images and animations,
    /// to draw on the GPU when `gpu` is on and the device has a RenderingDevice, else on the CPU.
    pub fn open(path: &str, gpu: bool) -> Result<Page, String> {
        let doc = open_document(path)?;
        Ok(Self::from_document(doc, gpu))
    }

    /// Opens `html` as [`Page::open`] does a file's, with what it links to read from folder `base`.
    pub fn from_markup(html: &str, base: &str, gpu: bool) -> Page {
        let slash = if base.is_empty() || base.ends_with('/') {
            ""
        } else {
            "/"
        };
        let doc = open_markup("markup", html, &format!("{base}{slash}"));
        Self::from_document(doc, gpu)
    }

    pub fn from_document(mut doc: Document, gpu: bool) -> Page {
        doc.set_jobs(crate::jobs::pool());
        let renderer = match gpu.then(Gpu::new) {
            Some(Ok(gpu)) => Renderer::Gpu {
                synced: Box::new(Synced::new(gpu.max_texture())),
                gpu: Box::new(gpu),
            },
            Some(Err(e)) => {
                godot_warn!("Ruin draws on the CPU instead: {e}");
                Renderer::Cpu {
                    texture: None,
                    stale: true,
                }
            }
            None => Renderer::Cpu {
                texture: None,
                stale: true,
            },
        };
        Page {
            #[cfg(feature = "inspector")]
            inspector: Default::default(),
            doc,
            seen: EventCursor::default(),
            renderer,
            size: (0, 0),
            scale: 1.0,
            damage: "none",
        }
    }

    pub fn input(&mut self, input: ruin::Input<'_>) -> crate::input::InputResult {
        #[cfg(feature = "inspector")]
        {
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

    /// Whether it draws on the GPU rather than the CPU. Both uploaded textures are premultiplied.
    pub fn on_gpu(&self) -> bool {
        matches!(self.renderer, Renderer::Gpu { .. })
    }

    /// The GPU backend, when it draws on the GPU.
    pub fn gpu(&mut self) -> Option<&mut Gpu> {
        match &mut self.renderer {
            Renderer::Gpu { gpu, .. } => Some(gpu),
            Renderer::Cpu { .. } => None,
        }
    }

    /// Brings the page up to `time` seconds on its clock, lays it out `size` device pixels big at `scale`
    /// device pixels per CSS pixel, and draws it.
    pub fn frame(&mut self, size: (u32, u32), scale: f32, time: f64) {
        let size = (size.0.max(1), size.1.max(1));
        let animation_tick = self.doc.time() != time && self.doc.is_animating();
        self.doc.set_time(time);
        let damage = self.doc.update(Viewport {
            width: size.0 as f32 / scale,
            height: size.1 as f32 / scale,
            auto_height: false,
        });
        match &mut self.renderer {
            Renderer::Gpu { synced, gpu } => {
                synced.sync(&mut self.doc, &damage, scale, size);
                gpu.render(&mut synced.core, size);
            }
            Renderer::Cpu { texture, stale } => {
                let resized = self.size != size || self.scale != scale;
                if *stale || resized || damage != Damage::None || animation_tick {
                    *stale = false;
                    if let Some(image) = cpu_image(&mut self.doc, scale) {
                        draw_image(texture, image);
                    }
                }
            }
        }
        self.damage = match damage {
            Damage::None => "none",
            Damage::Paint(_) => "paint",
            Damage::Splice(_) => "splice",
            Damage::Full => "full",
        };
        #[cfg(feature = "inspector")]
        self.inspector
            .frame(&self.doc, size, scale, time, damage != Damage::None);
        self.doc.give_back_damage(damage);
        self.size = size;
        self.scale = scale;
    }

    /// The page drawn by Ruin's CPU renderer at `scale`: straight-alpha RGBA, the size of its display list.
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub fn cpu_image(&mut self, scale: f32) -> Option<ruin::Image> {
        cpu_image(&mut self.doc, scale)
    }

    /// The texture that shows the page.
    pub fn texture(&self) -> Option<Gd<Texture2D>> {
        match &self.renderer {
            Renderer::Gpu { gpu, .. } => Some(gpu.texture.clone().upcast()),
            Renderer::Cpu { texture, .. } => texture.clone().map(Gd::upcast),
        }
    }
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

/// The document of the HTML file at `path`, with what it links to read from beside it.
pub fn open_document(path: &str) -> Result<Document, String> {
    let html = read_text(path)?;
    Ok(open_markup(path, &html, path.rfind('/').map_or("", |i| &path[..=i])))
}

/// The document of `html`, which diagnostics call `name`, with what it links to read from folder `dir` (with its
/// slash).
fn open_markup(name: &str, html: &str, dir: &str) -> Document {
    let mut doc = Document::from_html(name, html);
    let near = |href: &str| {
        if href.contains("://") || href.starts_with('/') {
            href.to_owned()
        } else {
            format!("{dir}{href}")
        }
    };
    doc.load_links_with(|href| {
        let at = near(href);
        read_text(&at).map(|css| (at, css))
    });
    doc.load_images_with(|src| read_bytes(&near(src)));
    doc.load_fonts_with(|src| read_bytes(&near(src)));
    doc.load_animations_with(|src| read_text(&near(src)));
    doc.set_clipboard(Some(Box::new(GodotClipboard)));
    doc.set_event_log(true);
    // Godot's DPI is the system's guess, as Ruin's density API calls it.
    let dpi = godot::classes::DisplayServer::singleton().screen_get_dpi();
    if dpi > 0 {
        doc.set_screen_density(ScreenDensity::guessed(dpi as f32));
    }
    doc
}

fn read_bytes(path: &str) -> Result<Vec<u8>, String> {
    if !FileAccess::file_exists(path) {
        return Err(format!("no file at {path}"));
    }
    Ok(FileAccess::get_file_as_bytes(path).to_vec())
}

fn read_text(path: &str) -> Result<String, String> {
    String::from_utf8(read_bytes(path)?).map_err(|_| format!("{path} isn't UTF-8"))
}
