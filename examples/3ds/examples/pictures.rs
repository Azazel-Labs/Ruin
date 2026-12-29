//! What the two screens should show, for ../play.sh to compare the emulator's with: does the steps in a file like
//! tests/steps.txt with no console, and saves the screens before the first one and after each.
//!
//! `cargo run --example pictures -- tests/steps.txt FOLDER`

use std::fs::File;

use satchel::{PadButton, Satchel, TOP};

/// Lets everything that moves come to rest.
fn rest(satchel: &mut Satchel, time: &mut f64) {
    for _ in 0..40 {
        *time += 1.0 / 60.0;
        satchel.update(*time);
    }
}

/// The top screen with the 3D slider down, and the bottom one below it, in the middle, as the emulator shows them.
fn screens(satchel: &Satchel) -> Vec<u8> {
    let (back, front) = (satchel.back.texture.picture(), satchel.front.texture.picture());
    let (width, height) = (TOP.0 as usize, TOP.1 as usize);
    let wide = satchel.back.texture.size().0 as usize;
    let mut both = vec![0; width * height * 2 * 3];
    for y in 0..height {
        for x in 0..width {
            let over = &front[(y * width + x) * 4..][..4];
            let under = &back[(y * wide + (wide - width) / 2 + x) * 4..][..3];
            let a = u32::from(over[3]);
            for c in 0..3 {
                let mixed = u32::from(over[c]) * a + u32::from(under[c]) * (255 - a);
                both[(y * width + x) * 3 + c] = (mixed / 255) as u8;
            }
        }
    }
    let touch = satchel.touch.texture.picture();
    let narrow = satchel.touch.texture.size().0 as usize;
    for (i, pixel) in touch.as_chunks::<4>().0.iter().enumerate() {
        let at = ((height + i / narrow) * width + (width - narrow) / 2 + i % narrow) * 3;
        both[at..at + 3].copy_from_slice(&pixel[..3]);
    }
    both
}

fn main() {
    let mut args = std::env::args().skip(1);
    let steps = args.next().expect("a file of steps");
    let folder = args.next().expect("a folder for the pictures");
    let (mut satchel, mut time) = (Satchel::new(), 0.0);
    let mut count = 0;
    let mut save = |satchel: &Satchel| {
        let file = File::create(format!("{folder}/{count}.png")).expect("a picture to write");
        let mut png = png::Encoder::new(file, TOP.0, TOP.1 * 2);
        png.set_color(png::ColorType::Rgb);
        let mut png = png.write_header().expect("a picture to write");
        png.write_image_data(&screens(satchel)).expect("a picture to write");
        count += 1;
    };
    rest(&mut satchel, &mut time);
    save(&satchel);
    for line in std::fs::read_to_string(&steps).expect("the steps").lines() {
        let line = line.split('#').next().unwrap_or_default();
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(&what) = words.get(1) else { continue };
        let button = match what {
            "touch" => None,
            "a" => Some(PadButton::East),
            "b" => Some(PadButton::South),
            "x" => Some(PadButton::North),
            "y" => Some(PadButton::West),
            "up" => Some(PadButton::Up),
            "down" => Some(PadButton::Down),
            "left" => Some(PadButton::Left),
            "right" => Some(PadButton::Right),
            _ => panic!("no such step: {line}"),
        };
        let at = |i: usize| words[i].parse::<f32>().expect("a place on the screen");
        for down in [true, false] {
            match button {
                Some(button) => satchel.button(button, down),
                None => satchel.stylus(down.then(|| (at(2), at(3)))),
            }
            time += 1.0 / 60.0;
            satchel.update(time);
        }
        rest(&mut satchel, &mut time);
        save(&satchel);
    }
}
