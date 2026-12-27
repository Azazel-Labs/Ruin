//! What the screen should show, for ../play.sh to compare the emulator's with: does the steps in a file like
//! tests/steps.txt with no console, and saves the screen before the first one and after each.
//!
//! `cargo run --example pictures -- tests/steps.txt FOLDER`

use std::fs::File;

use voyages::{CARD, PadButton, SIZE, Touch, Voyages};

/// Lets everything that moves come to rest.
fn rest(voyages: &mut Voyages, time: &mut f64) {
    for _ in 0..90 {
        *time += 1.0 / 60.0;
        voyages.update(*time);
    }
}

/// The page with the postcards over it, as the console's graphics chip puts them there.
fn picture(voyages: &Voyages) -> Vec<u8> {
    let page = voyages.screen.pixels().as_chunks::<4>().0;
    let mut picture: Vec<u8> = page.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
    for (card, place) in voyages.in_view() {
        let pixels = voyages.postcards[card].1.pixels().as_chunks::<4>().0;
        let texel = |x: i32, y: i32| {
            let (w, h) = (CARD.0 as i32, CARD.1 as i32);
            pixels[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize].map(f32::from)
        };
        let inside = |at: f32, size: f32, most: u32| at.round().max(0.0) as u32..((at + size).round() as u32).min(most);
        for y in inside(place.y, place.h, SIZE.1) {
            for x in inside(place.x, place.w, SIZE.0) {
                // Between the four texels around it, as a texture's filter does.
                let u = (x as f32 + 0.5 - place.x) * CARD.0 as f32 / place.w - 0.5;
                let v = (y as f32 + 0.5 - place.y) * CARD.1 as f32 / place.h - 0.5;
                let (left, top) = (u.floor(), v.floor());
                let mut mixed = [0.0; 4];
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let near = |d: i32, part: f32| if d == 0 { 1.0 - part } else { part };
                    let weight = near(dx, u - left) * near(dy, v - top);
                    for (sum, value) in mixed.iter_mut().zip(texel(left as i32 + dx, top as i32 + dy)) {
                        *sum += weight * value;
                    }
                }
                let to = &mut picture[(y * SIZE.0 + x) as usize * 3..][..3];
                for (under, over) in to.iter_mut().zip(mixed) {
                    let alpha = mixed[3] / 255.0;
                    *under = (over * alpha + f32::from(*under) * (1.0 - alpha)).round() as u8;
                }
            }
        }
    }
    picture
}

fn main() {
    let mut args = std::env::args().skip(1);
    let steps = args.next().expect("a file of steps");
    let folder = args.next().expect("a folder for the pictures");
    let (mut voyages, mut time) = (Voyages::new(), 0.0);
    let mut count = 0;
    let mut save = |voyages: &Voyages| {
        let file = File::create(format!("{folder}/{count}.png")).expect("a picture to write");
        let mut png = png::Encoder::new(file, SIZE.0, SIZE.1);
        png.set_color(png::ColorType::Rgb);
        let mut png = png.write_header().expect("a picture to write");
        png.write_image_data(&picture(voyages)).expect("a picture to write");
        count += 1;
    };
    rest(&mut voyages, &mut time);
    save(&voyages);
    for line in std::fs::read_to_string(&steps).expect("the steps").lines() {
        let line = line.split('#').next().unwrap_or_default();
        let words: Vec<&str> = line.split_whitespace().collect();
        let Some(&what) = words.get(1) else { continue };
        let at = |i: usize| words[i].parse::<f32>().expect("a place on the screen");
        let mut frame = |voyages: &mut Voyages| {
            time += 1.0 / 60.0;
            voyages.update(time);
        };
        let button = match what {
            "cross" => PadButton::South,
            "left" => PadButton::Left,
            "right" => PadButton::Right,
            "tap" => {
                for what in [Touch::Down, Touch::Up] {
                    voyages.touch(1, what, at(2), at(3));
                    frame(&mut voyages);
                }
                rest(&mut voyages, &mut time);
                save(&voyages);
                continue;
            }
            "swipe" => {
                let (from, to) = ((at(2), at(3)), (at(4), at(5)));
                let frames = (at(6) * 60.0).round();
                voyages.touch(1, Touch::Down, from.0, from.1);
                for i in 0..=frames as u32 {
                    let part = i as f32 / frames;
                    let (x, y) = (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part);
                    voyages.touch(1, Touch::Move, x, y);
                    frame(&mut voyages);
                }
                // A finger that rests before it lifts throws nothing.
                (0..12).for_each(|_| frame(&mut voyages));
                voyages.touch(1, Touch::Up, to.0, to.1);
                rest(&mut voyages, &mut time);
                save(&voyages);
                continue;
            }
            _ => panic!("no such step: {line}"),
        };
        for down in [true, false] {
            voyages.button(button, down);
            frame(&mut voyages);
        }
        rest(&mut voyages, &mut time);
        save(&voyages);
    }
}
