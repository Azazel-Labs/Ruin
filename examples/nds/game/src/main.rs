//! The xylophone on the console: a picture for each screen, the stylus, the buttons and the sound.
#![no_std]
#![no_main]
extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use nds::background::{Background, BgFormat, BitmapSize};
use nds::calico::{pm, thread};
use nds::dma::{self, Channel};
use nds::input;
use nds::sound::{Samples, SoundFmt, play_sample};
use nds::timer::Stopwatch;
use nds::video::{DisplayControl, Engine, VideoMode};
use nds::vram::{Banks, VramCell};
use ruin_small::Area;
use xylophone::app::{App, NOTES};
use xylophone::sound::{RATE, bar};
use xylophone::{HIGH, WIDE};

nds::entry!(main);

/// How much is drawn at a time, in pixels: small enough for the chip's 4 KB of quick memory for data.
const STRIP: usize = WIDE * 8;

/// How long the screens take from one picture to the next, in the clock's ticks: 263 lines of 355 dots of 6.
const TURN: u32 = 263 * 355 * 6;

/// A screen's next picture, and which parts of it the screen doesn't have yet.
struct Next {
    pixels: Vec<u16>,
    drawn: Vec<Area>,
}

impl Next {
    fn new() -> Next {
        Next {
            pixels: vec![0; WIDE * HIGH],
            drawn: Vec::with_capacity(64),
        }
    }

    fn put(&mut self, area: Area, strip: &[u16]) {
        let [l, t, r, _] = area.0.map(|v| v as usize);
        for (row, from) in self.pixels[t * WIDE..]
            .as_chunks_mut::<WIDE>()
            .0
            .iter_mut()
            .zip(strip.chunks_exact(r - l))
        {
            row[l..r].copy_from_slice(from);
        }
        self.drawn.push(area);
    }

    /// Copies what's new to the screen, which is quick enough for the time between two pictures.
    fn show(&mut self, screen: &[VramCell<u16>]) {
        for area in self.drawn.drain(..) {
            let [l, t, r, b] = area.0.map(|v| v as usize);
            for y in t..b {
                let at = y * WIDE + l..y * WIDE + r;
                dma::copy(Channel::Dma3, &self.pixels[at.clone()], &screen[at]);
            }
        }
    }
}

/// A note's sound, which the other chip reads from memory by itself.
fn sound(note: usize) -> Samples {
    let words: Vec<u32> = bar(note)
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[a, b]| u32::from(a as u16) | u32::from(b as u16) << 16)
        .collect();
    Samples::new(words.leak())
}

fn main() {
    let mut app = App::new();
    let sounds: [Samples; NOTES] = core::array::from_fn(sound);
    let mut strip = vec![0; STRIP];
    let (mut top, mut touch) = (Next::new(), Next::new());

    let banks = Banks::take().expect("nothing else has the screens' memory");
    let picture = BgFormat::Bitmap16(BitmapSize::S256x256);
    Engine::Main.set_mode(VideoMode::Mode5, DisplayControl::empty());
    Engine::Sub.set_mode(VideoMode::Mode5, DisplayControl::empty());
    let upper = Background::new(banks.a.main_background(0).leak(), 3, picture, 0, 0);
    let lower = Background::new(banks.c.sub_background().leak(), 3, picture, 0, 0);

    #[cfg(feature = "times")]
    nds::console::set_debug_device(nds::console::DebugDevice::Emulator);
    let mut since = Stopwatch::start();
    while pm::main_loop() {
        #[cfg(feature = "times")]
        let watch = Stopwatch::start();
        app.top.draw(&mut strip, |area, pixels| top.put(area, pixels));
        app.touch.draw(&mut strip, |area, pixels| touch.put(area, pixels));
        #[cfg(feature = "times")]
        let drew = watch.elapsed();
        thread::wait_vblank();
        #[cfg(feature = "times")]
        let watch = Stopwatch::start();
        top.show(upper.map());
        touch.show(lower.map());
        #[cfg(feature = "times")]
        let showed = watch.elapsed();

        let stylus = input::touch().map(|at| [i32::from(at.px), i32::from(at.py)]);
        // One, or more if drawing took so long that the screens kept a picture for another turn: the tune goes on.
        let turns = (since.elapsed() + TURN / 2) / TURN;
        since = Stopwatch::start();
        for _ in 0..turns.clamp(1, 4) {
            let struck = app.frame(input::current(), stylus);
            for (note, _) in struck.iter().enumerate().filter(|(_, struck)| **struck) {
                // Low notes are a little to the left, as on the instrument.
                play_sample(sounds[note], SoundFmt::Pcm16, RATE, 100, 36 + 8 * note as u8, None);
            }
        }
        #[cfg(feature = "times")]
        {
            let us = nds::timer::clocks_to_us;
            nds::eprintln!("times {} {} {}", us(drew), us(showed), us(watch.elapsed() - showed));
        }
    }
}
