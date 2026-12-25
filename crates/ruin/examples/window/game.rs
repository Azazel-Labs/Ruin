//! A game in a window Ruin owns, as an engine's UI owns its window: the game draws its view into a texture of
//! its own, the page shows it under a HUD and a menu, and the game gets the input the page doesn't take.
//!
//! WASD moves the square, a click on the view locks the mouse to steer it, Escape frees the mouse, F11 fills the
//! screen, and the Quit button (or the window's close button, which asks first) ends it.
//!
//! `cargo run -p ruin --features window --example window_game`

use std::sync::Arc;

use ruin::document::{Document, EventKind};
use ruin::gpu::wgpu;
use ruin::image::Image;
use ruin::window::{AppFrame, AppInput, CursorGrab, FrameFn, Options, run_app};

const PAGE: &str = r#"<html><head><style>
html, body { margin: 0; height: 100%; background: #101418; color: #f2f2f2; font-size: 15px }
#view { position: absolute; left: 0; top: 0; width: 100%; height: 100% }
.hud { position: absolute; left: 16px; top: 12px; pointer-events: none; text-shadow: 0 1px 2px black }
.menu { position: absolute; right: 16px; top: 12px; display: flex; gap: 8px }
button { padding: 6px 12px; border: 1px solid #3a3f4b; border-radius: 6px; background: #232733; color: #f2f2f2 }
.ask { position: absolute; left: 50%; top: 40%; transform: translate(-50%, -50%); padding: 16px 20px;
       border-radius: 10px; background: rgba(20, 22, 28, 0.92); display: none }
.ask.open { display: block }
</style></head><body>
<img id="view" src="game://view" alt="">
<div class="hud">WASD moves, click the view to steer with the mouse, Escape frees it, F11 fills the screen<br>
<span id="at"></span></div>
<div class="menu"><button id="full">Fullscreen</button><button id="quit">Quit</button></div>
<div class="ask" id="ask">Leave the game? <button id="yes">Leave</button> <button id="no">Stay</button></div>
</body></html>"#;

/// The game's view, in its pixels: shown stretched over the window.
const VIEW: (u32, u32) = (320, 180);
/// The view's texture key, shared by the page's image and the texture.
const KEY: u64 = 1;

struct Game {
    /// The view's texture, and the GPU it's on.
    texture: Option<(wgpu::Device, wgpu::Texture)>,
    pixels: Vec<u8>,
    at: (f32, f32),
    last: f64,
    locked: bool,
}

impl Game {
    fn new(doc: &mut Document, frame: &mut AppFrame<'_>) -> Game {
        doc.set_event_log(true);
        let image = Image::external(VIEW.0, VIEW.1, KEY).expect("a view's size");
        doc.set_image("game://view", Arc::new(image));
        if frame.gpu().is_none() {
            eprintln!("drawn on the CPU: the game's view needs the GPU");
        }
        Game {
            texture: None,
            pixels: vec![0; (VIEW.0 * VIEW.1 * 4) as usize],
            at: (VIEW.0 as f32 / 2.0, VIEW.1 as f32 / 2.0),
            last: frame.time(),
            locked: false,
        }
    }

    fn frame(&mut self, doc: &mut Document, frame: &mut AppFrame<'_>) {
        let dt = (frame.time() - self.last).min(0.1) as f32;
        self.last = frame.time();
        let id = |doc: &Document, name: &str| doc.element_by_id(name);
        let (ask, quit, yes, no, full) = (
            id(doc, "ask"),
            id(doc, "quit"),
            id(doc, "yes"),
            id(doc, "no"),
            id(doc, "full"),
        );
        for event in doc.events().to_vec() {
            if !matches!(event.kind, EventKind::Activated) {
                continue;
            }
            let on = Some(event.node);
            if on == quit || on == yes {
                frame.close();
            } else if on == no
                && let Some(ask) = ask
            {
                doc.set_class(ask, "open", false);
            } else if on == full {
                let on = !frame.is_fullscreen();
                frame.set_fullscreen(on);
            }
        }
        for input in frame.input().to_vec() {
            match input {
                AppInput::Button {
                    down: true,
                    taken: false,
                    ..
                } if !self.locked => self.lock(frame, true),
                AppInput::Key {
                    ref key,
                    down: true,
                    taken: false,
                    ..
                } if key == "Escape" => self.lock(frame, false),
                AppInput::Key {
                    ref key,
                    down: true,
                    taken: false,
                    repeat: false,
                    ..
                } if key == "F11" => {
                    let on = !frame.is_fullscreen();
                    frame.set_fullscreen(on);
                }
                AppInput::MouseMotion { dx, dy } if self.locked => {
                    self.at.0 += dx as f32 * 0.25;
                    self.at.1 += dy as f32 * 0.25;
                }
                AppInput::Focused(false) => self.lock(frame, false),
                AppInput::CloseRequested => {
                    self.lock(frame, false);
                    if let Some(ask) = ask {
                        doc.set_class(ask, "open", true);
                    }
                }
                _ => {}
            }
        }
        let speed = 120.0 * dt;
        let axis = |minus: &str, plus: &str| frame.is_down(plus) as i32 as f32 - frame.is_down(minus) as i32 as f32;
        self.at.0 += axis("KeyA", "KeyD") * speed;
        self.at.1 += axis("KeyW", "KeyS") * speed;
        self.at.0 = self.at.0.clamp(0.0, VIEW.0 as f32 - 1.0);
        self.at.1 = self.at.1.clamp(0.0, VIEW.1 as f32 - 1.0);
        if let Some(at) = doc.element_by_id("at") {
            doc.set_text(at, &format!("{:.0}, {:.0}", self.at.0, self.at.1));
        }
        self.draw(frame);
    }

    fn lock(&mut self, frame: &mut AppFrame<'_>, on: bool) {
        self.locked = on && frame.set_cursor_grab(CursorGrab::Locked) != CursorGrab::None;
        if !on {
            frame.set_cursor_grab(CursorGrab::None);
        }
        frame.set_cursor_visible(!self.locked);
    }

    /// Makes the view's texture for the page to show: the first time, and when the window lost its GPU, with the
    /// texture on it, and has another.
    fn make_texture(&mut self, frame: &mut AppFrame<'_>) {
        let Some(gpu) = frame.gpu() else { return };
        if self.texture.as_ref().is_some_and(|(on, _)| *on == gpu.device) {
            return;
        }
        let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("game view"),
            size: wgpu::Extent3d {
                width: VIEW.0,
                height: VIEW.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.texture = Some((gpu.device.clone(), texture.clone()));
        frame.set_texture(KEY, Some(texture)).expect("a texture Ruin binds");
    }

    /// Draws the view on the CPU and uploads it: a grid that scrolls with the clock, and the square.
    fn draw(&mut self, frame: &mut AppFrame<'_>) {
        self.make_texture(frame);
        let (Some((_, texture)), Some(gpu)) = (&self.texture, frame.gpu()) else {
            return;
        };
        let shift = (frame.time() * 20.0) as u32;
        for y in 0..VIEW.1 {
            for x in 0..VIEW.0 {
                let grid = (x + shift).is_multiple_of(16) || (y + shift / 2).is_multiple_of(16);
                let near = (x as f32 - self.at.0).abs() < 6.0 && (y as f32 - self.at.1).abs() < 6.0;
                let rgb = if near {
                    [255, 196, 64]
                } else if grid {
                    [44, 60, 84]
                } else {
                    [18, 24, 34]
                };
                let i = ((y * VIEW.0 + x) * 4) as usize;
                self.pixels[i..i + 4].copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
        }
        gpu.queue.write_texture(
            texture.as_image_copy(),
            &self.pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(VIEW.0 * 4),
                rows_per_image: Some(VIEW.1),
            },
            texture.size(),
        );
    }
}

fn main() -> Result<(), String> {
    let doc = Document::from_html("game.html", PAGE);
    let options = Options {
        title: Some("A game in Ruin".into()),
        size: (960.0, 540.0),
        min_size: Some((480.0, 270.0)),
        confirm_close: true,
        ..Options::default()
    };
    run_app(
        "game",
        doc,
        options,
        Box::new(|doc, frame| -> FrameFn {
            let mut game = Game::new(doc, frame);
            Box::new(move |doc, frame| game.frame(doc, frame))
        }),
    )
}
