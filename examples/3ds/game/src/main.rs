//! The satchel on the console: Ruin draws each page on the CPU, and the graphics chip puts the pages on the screens, the
//! top one's two layers once for each eye.

use std::time::Instant;

use citro3d::macros::include_shader;
use citro3d::math::FVec4;
use citro3d::render::effect::CullMode;
use citro3d::render::{ClearFlags, DepthFormat, Frame, ScreenTarget, Target};
use citro3d::texture::{ColorFormat, Face, Filter, Index, TextureParameters};
use citro3d::{attrib, buffer, shader, texenv, texture};
use ctru::prelude::*;
use ctru::services::gfx::TopScreen3D;
use satchel::{HEIGHT, PadButton, Satchel, TOP, WIDTH};

/// How many pixels each eye sees the harbor moved, behind the screen, and what's in front of it, with the 3D slider all
/// the way up.
const BEHIND: f32 = 7.0;
const BEFORE: f32 = 3.0;

const BUTTONS: [(KeyPad, PadButton); 8] = [
    (KeyPad::A, PadButton::East),
    (KeyPad::B, PadButton::South),
    (KeyPad::X, PadButton::North),
    (KeyPad::Y, PadButton::West),
    (KeyPad::UP, PadButton::Up),
    (KeyPad::DOWN, PadButton::Down),
    (KeyPad::LEFT, PadButton::Left),
    (KeyPad::RIGHT, PadButton::Right),
];

/// A corner of a page: where it is on the screen as the chip counts, and in the texture.
#[repr(C)]
#[derive(Clone, Copy)]
struct Corner {
    place: [f32; 3],
    texel: [f32; 2],
}

/// A page's texture on the chip, and the rectangle it's drawn in.
struct Layer {
    texture: texture::Texture,
    corners: buffer::Info,
}

impl Layer {
    /// For a page `size` big in the middle of a screen `width` wide. A greater `near` is drawn over a smaller one.
    fn new(size: (u32, u32), width: u32, near: f32, attributes: &attrib::Info) -> Layer {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let left = (width as f32 - w) / 2.0;
        // The screens are on their side: up on them is to the right for the chip, and right is down.
        let corner = |x: f32, y: f32| Corner {
            place: [1.0 - 2.0 * y / h, 1.0 - 2.0 * (left + x) / width as f32, -near],
            texel: [x / WIDTH as f32, 1.0 - y / HEIGHT as f32],
        };
        let strip = [corner(0.0, 0.0), corner(0.0, h), corner(w, 0.0), corner(w, h)];
        let mut corners = buffer::Info::new();
        corners
            .add(buffer::Buffer::new(&strip), attributes.permutation())
            .expect("the corners' buffer");
        let size = TextureParameters::new_2d(WIDTH as u16, HEIGHT as u16, ColorFormat::Rgba8);
        let mut texture = texture::Texture::new(size).expect("a page's texture");
        texture.set_filter(Filter::Nearest, Filter::Nearest);
        Layer { texture, corners }
    }

    fn load(&mut self, page: &satchel::Page) {
        self.texture
            .load_image(&page.texture.pixels, Face::default())
            .expect("a page's pixels");
    }
}

/// Clears `target` and draws `layers` on it from the back, each moved `shift` pixels to the right of `width`.
fn draw<'f>(
    frame: &mut Frame<'f>,
    target: &'f mut ScreenTarget<'_>,
    shift: citro3d::uniform::Index,
    layers: &[(&'f Layer, f32)],
) {
    target.clear(ClearFlags::ALL, 0, 0);
    frame.select_render_target(target).expect("a screen to draw on");
    for (layer, pixels) in layers {
        let moved = FVec4::new(0.0, -2.0 * pixels / TOP.0 as f32, 0.0, 0.0);
        frame.bind_vertex_uniform(shift, moved);
        frame.bind_texture(Index::Texture0, &layer.texture);
        frame
            .draw_arrays(buffer::Primitive::TriangleStrip, &layer.corners, None)
            .expect("a page to draw");
    }
}

fn main() {
    let gfx = Gfx::new().expect("the screens");
    ctru::set_panic_hook(true);
    let mut hid = Hid::new().expect("the buttons");
    let apt = Apt::new().expect("the system's menu");
    let mut chip = citro3d::Instance::new().expect("the graphics chip");

    let top = TopScreen3D::from(&gfx.top_screen);
    let (left, right) = top.split_mut();
    let depth = Some(DepthFormat::Depth16);
    let mut left = chip
        .render_target(240, 400, left, depth)
        .expect("the left eye's screen");
    let mut right = chip
        .render_target(240, 400, right, depth)
        .expect("the right eye's screen");
    let bottom = gfx.bottom_screen.borrow_mut();
    let mut bottom = chip.render_target(240, 320, bottom, depth).expect("the bottom screen");

    let library = shader::Library::from_bytes(include_shader!("layer.pica")).expect("the shader");
    let program = shader::Program::new(library.get(0).expect("its one part")).expect("the shader");
    let shift = program.get_vertex_uniform("shift").expect("the shader's shift");
    let mut attributes = attrib::Info::new();
    for (register, count) in [(attrib::Register::V0, 3), (attrib::Register::V1, 2)] {
        attributes
            .add_loader(register, attrib::Format::Float, count)
            .expect("a corner's parts");
    }
    let stage = texenv::TexEnv::new()
        .src(texenv::Mode::BOTH, texenv::Source::Texture0, None, None)
        .func(texenv::Mode::BOTH, texenv::CombineFunc::Replace);

    let mut satchel = Satchel::new();
    let mut back = Layer::new(satchel.back.texture.size(), 400, 0.25, &attributes);
    let mut front = Layer::new(satchel.front.texture.size(), 400, 0.5, &attributes);
    let mut touch = Layer::new(satchel.touch.texture.size(), 320, 0.5, &attributes);

    let start = Instant::now();
    while apt.main_loop() {
        hid.scan_input();
        if hid.keys_down().contains(KeyPad::START) {
            break;
        }
        for (key, button) in BUTTONS {
            if hid.keys_down().intersects(key) {
                satchel.button(button, true);
            }
            if hid.keys_up().intersects(key) {
                satchel.button(button, false);
            }
        }
        let (x, y) = hid.touch_position();
        let touching = hid.keys_held().contains(KeyPad::TOUCH);
        satchel.stylus(touching.then_some((f32::from(x), f32::from(y))));

        let changed = satchel.update(start.elapsed().as_secs_f64());
        for (layer, page, changed) in [
            (&mut back, &satchel.back, changed.back),
            (&mut front, &satchel.front, changed.front),
            (&mut touch, &satchel.touch, changed.touch),
        ] {
            if changed {
                layer.load(page);
            }
        }

        // Whole pixels, so that text stays sharp.
        let slider = ctru::os::current_3d_slider_state();
        let (behind, before) = ((BEHIND * slider).round(), (BEFORE * slider).round());
        chip.render_frame_with(|mut frame| {
            frame.bind_program(&program);
            frame.set_attr_info(&attributes);
            frame.set_texenvs(&[stage]);
            frame.set_cull_face(CullMode::None);
            draw(&mut frame, &mut left, shift, &[(&back, -behind), (&front, before)]);
            draw(&mut frame, &mut right, shift, &[(&back, behind), (&front, -before)]);
            draw(&mut frame, &mut bottom, shift, &[(&touch, 0.0)]);
            frame
        });
    }
}
