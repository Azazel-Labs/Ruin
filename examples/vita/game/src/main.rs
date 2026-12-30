//! The voyages on the console: Ruin draws the page and each postcard on the CPU, once, and the graphics chip puts the
//! postcards over the page wherever the row has them. SDL has the screen, the touch panel and the buttons.

use std::time::Instant;

use sdl2::controller::Button;
use sdl2::event::Event;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use sdl2::render::{BlendMode, Canvas, Texture, TextureCreator};
use sdl2::touch::touch_device;
use sdl2::video::{Window, WindowContext};
use voyages::{Area, CARD, PadButton, SIZE, Screen, Touch, Voyages};

/// The console starts a program with little room for its stack, and Ruin takes more.
const STACK: usize = 4 << 20;

fn pad(button: Button) -> Option<PadButton> {
    // SDL names them by where they are: its A is the lower one, cross.
    Some(match button {
        Button::A => PadButton::South,
        Button::DPadLeft => PadButton::Left,
        Button::DPadRight => PadButton::Right,
        _ => return None,
    })
}

/// A texture for pixels as `Screen` has them.
fn texture(from: &TextureCreator<WindowContext>, size: (u32, u32), blend: BlendMode) -> Result<Texture<'_>, String> {
    let mut texture = from
        .create_texture_streaming(PixelFormatEnum::RGBA32, size.0, size.1)
        .map_err(|e| e.to_string())?;
    texture.set_blend_mode(blend);
    Ok(texture)
}

/// Copies what changed of `screen`.
fn load(texture: &mut Texture, screen: &Screen, areas: &[Area]) -> Result<(), String> {
    let row = screen.size().0 as usize * 4;
    for &(x, y, w, h) in areas {
        let first = y as usize * row + x as usize * 4;
        let area = Rect::new(x as i32, y as i32, w, h);
        texture
            .update(area, &screen.pixels()[first..], row)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn play() -> Result<(), String> {
    // The postcards beside the picked one are drawn smaller, which looks rough without this.
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "linear");
    let sdl = sdl2::init()?;
    let window = sdl.video()?.window("Where to?", SIZE.0, SIZE.1).build();
    let window = window.map_err(|e| e.to_string())?;
    let canvas = window.into_canvas().accelerated().present_vsync().build();
    let mut canvas: Canvas<Window> = canvas.map_err(|e| e.to_string())?;
    let textures = canvas.texture_creator();

    let mut voyages = Voyages::new();
    let mut page = texture(&textures, SIZE, BlendMode::None)?;
    let mut cards = Vec::new();
    for _ in &voyages.postcards {
        cards.push(texture(&textures, CARD, BlendMode::Blend)?);
    }

    let controllers = sdl.game_controller()?;
    let _buttons = controllers.open(0).map_err(|e| e.to_string())?;
    let mut events = sdl.event_pump()?;
    let start = Instant::now();
    loop {
        for event in events.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::ControllerButtonDown {
                    button: Button::Start, ..
                } => return Ok(()),
                Event::ControllerButtonDown { button, .. } => {
                    if let Some(button) = pad(button) {
                        voyages.button(button, true);
                    }
                }
                Event::ControllerButtonUp { button, .. } => {
                    if let Some(button) = pad(button) {
                        voyages.button(button, false);
                    }
                }
                Event::FingerDown {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } => touch(&mut voyages, touch_id, finger_id, Touch::Down, (x, y)),
                Event::FingerMotion {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } => touch(&mut voyages, touch_id, finger_id, Touch::Move, (x, y)),
                Event::FingerUp {
                    touch_id,
                    finger_id,
                    x,
                    y,
                    ..
                } => touch(&mut voyages, touch_id, finger_id, Touch::Up, (x, y)),
                _ => {}
            }
        }

        let changed = voyages.update(start.elapsed().as_secs_f64());
        load(&mut page, &voyages.screen, &changed.page)?;
        for (i, areas) in changed.cards.iter().enumerate() {
            load(&mut cards[i], &voyages.postcards[i].1, areas)?;
        }
        canvas.copy(&page, None, None)?;
        for (i, place) in voyages.in_view() {
            canvas.copy_f(
                &cards[i],
                None,
                sdl2::rect::FRect::new(place.x, place.y, place.w, place.h),
            )?;
        }
        canvas.present();
    }
}

/// A finger on the screen. The console has a second touch panel on its back, which does nothing here.
fn touch(voyages: &mut Voyages, panel: i64, finger: i64, what: Touch, (x, y): (f32, f32)) {
    if touch_device(0) == panel {
        voyages.touch(finger as u64, what, x * SIZE.0 as f32, y * SIZE.1 as f32);
    }
}

fn main() {
    let played = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(play)
        .expect("a thread");
    if let Err(problem) = played.join().expect("the program") {
        eprintln!("{problem}");
    }
}
