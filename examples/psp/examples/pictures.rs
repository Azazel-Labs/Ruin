//! What the screen should show, for ../play.sh to compare the emulator's with: does the steps in a file like
//! tests/steps.txt with no console, and saves the screen before the first one and after each.
//!
//! `cargo run --example pictures -- tests/steps.txt FOLDER`

use std::fs::File;

use market::{Market, PadButton, SIZE};

fn main() {
    let mut args = std::env::args().skip(1);
    let steps = args.next().expect("a file of steps");
    let folder = args.next().expect("a folder for the pictures");
    let (mut market, mut time) = (Market::new(), 0.0);
    let steps = std::fs::read_to_string(&steps).expect("the steps");
    let pressed = steps.lines().filter_map(|line| {
        let words = line.split('#').next().unwrap_or_default();
        Some(match words.split_whitespace().nth(1)? {
            "cross" => PadButton::South,
            "up" => PadButton::Up,
            "down" => PadButton::Down,
            "l" => PadButton::LeftBumper,
            "r" => PadButton::RightBumper,
            _ => panic!("no such step: {line}"),
        })
    });
    for (i, button) in std::iter::once(None).chain(pressed.map(Some)).enumerate() {
        // Let go before it repeats, and then everything that moves comes to rest.
        for (down, frames) in [(true, 6), (false, 90)] {
            if let Some(button) = button {
                market.button(button, down);
            }
            for _ in 0..frames {
                time += 1.0 / 60.0;
                market.update(time);
            }
        }
        let file = File::create(format!("{folder}/{i}.png")).expect("a picture to write");
        let mut png = png::Encoder::new(file, SIZE.0, SIZE.1);
        png.set_color(png::ColorType::Rgba);
        let mut png = png.write_header().expect("a picture to write");
        png.write_image_data(market.screen.pixels())
            .expect("a picture to write");
    }
}
