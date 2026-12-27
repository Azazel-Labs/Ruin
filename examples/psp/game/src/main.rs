//! The night market on the console: Ruin draws the page on the CPU, and what changed of it goes to the screen.

#![no_main]

use std::time::Instant;

use embedded_graphics_core::Pixel;
use embedded_graphics_core::draw_target::DrawTarget;
use embedded_graphics_core::pixelcolor::Rgb888;
use embedded_graphics_core::prelude::Point;
use market::{Market, PadButton, SIZE};
use psp::embedded_graphics::Framebuffer;
use psp::input::Controller;
use psp::sys::CtrlButtons;

psp::module!("night_market", 1, 0);

/// The console starts a program with little room for its stack, and Ruin takes more.
const STACK: usize = 1 << 20;

const BUTTONS: [(CtrlButtons, PadButton); 5] = [
    (CtrlButtons::CROSS, PadButton::South),
    (CtrlButtons::UP, PadButton::Up),
    (CtrlButtons::DOWN, PadButton::Down),
    (CtrlButtons::LTRIGGER, PadButton::LeftBumper),
    (CtrlButtons::RTRIGGER, PadButton::RightBumper),
];

fn play() {
    let mut screen = Framebuffer::new();
    let mut buttons = Controller::new();
    let mut market = Market::new();
    let start = Instant::now();
    loop {
        buttons.update();
        if buttons.is_pressed(CtrlButtons::START) {
            return;
        }
        for (key, button) in BUTTONS {
            if buttons.is_pressed(key) {
                market.button(button, true);
            }
            if buttons.is_released(key) {
                market.button(button, false);
            }
        }
        let changed = market.update(start.elapsed().as_secs_f64());
        psp::display::wait_vblank_start();
        let pixels = market.screen.pixels();
        for (x, y, w, h) in changed {
            let places = (y..y + h).flat_map(|y| (x..x + w).map(move |x| (x, y)));
            let drawn = places.map(|(x, y)| {
                let at = (y * SIZE.0 + x) as usize * 4;
                let color = Rgb888::new(pixels[at], pixels[at + 1], pixels[at + 2]);
                Pixel(Point::new(x as i32, y as i32), color)
            });
            let Ok(()) = screen.draw_iter(drawn);
        }
    }
}

fn psp_main() {
    // The Home button's menu ends the program.
    let _ = psp::callback::setup_exit_callback();
    // As fast as the console goes; it starts at two thirds of that.
    let _ = psp::power::set_clock(333, 166);
    let game = std::thread::Builder::new().stack_size(STACK).spawn(play);
    let _ = game.expect("a thread").join();
    std::process::exit(0);
}
