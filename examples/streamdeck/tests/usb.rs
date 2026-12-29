//! The sample over USB, with a Stream Deck that Linux only believes is plugged in. It needs the rights that the README
//! says how to give, so `cargo test` leaves it out unless it's asked for.
#![cfg(target_os = "linux")]

mod common;
#[path = "common/virtual_deck.rs"]
mod virtual_deck;

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use common::{FPS, Sample, Step, folder, front, steps};
use elgato_streamdeck::info::Kind;
use elgato_streamdeck::{StreamDeck, StreamDeckInput, list_devices, new_hidapi};
use going_live::Usb;
use image::RgbImage;
use virtual_deck::{KEYS, VirtualDeck};

/// How far a JPEG's colors may be from the page's, of 255: on average over a key.
const NEAR: f64 = 4.0;

fn apart(a: &RgbImage, b: &RgbImage) -> f64 {
    let sum: u64 = a.iter().zip(b.iter()).map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
    sum as f64 / a.len() as f64
}

/// Waits up to five seconds for something.
fn until<T>(what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(it) = ready() {
            return it;
        }
        assert!(start.elapsed() < Duration::from_secs(5), "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn connect(serial: &str) -> StreamDeck {
    until("the deck to be plugged in", || {
        let usb = new_hidapi().ok()?;
        let (kind, serial) = list_devices(&usb).into_iter().find(|(_, s)| s == serial)?;
        assert_eq!(kind, Kind::Mk2);
        StreamDeck::connect(&usb, kind, &serial).ok()
    })
}

#[test]
#[ignore = "it needs /dev/uhid"]
fn runs_on_a_stream_deck() {
    every_step();
    the_program();
}

/// The sample's own code goes through the steps a thirtieth of a second at a time, and each key has to show its part of
/// the page after each. With `FILM` set it keeps a picture of the deck at each.
fn every_step() {
    let film = std::env::var_os("FILM").map(|_| folder("film"));
    let mut plugged = VirtualDeck::plug_in("RUIN00000001").expect("a virtual device");
    let mut usb = Usb::new(connect("RUIN00000001"));
    assert_eq!(usb.device().product().expect("its name"), "Stream Deck MK.2");
    assert_eq!(usb.device().serial_number().expect("its number"), "RUIN00000001");
    usb.device().reset().expect("it's reset");
    usb.device().set_brightness(80).expect("it's as bright as asked");

    let mut sample = Sample::new();
    let keys = sample.deck.keys();
    let mut down = vec![false; KEYS];
    let mut steps = steps().into_iter().peekable();
    let mut worst = 0f64;
    for frame in 0.. {
        let time = frame as f64 / FPS;
        let mut end = false;
        while let Some((_, step)) = steps.next_if(|(at, _)| *at <= frame) {
            match step {
                Step::Key(key, is) => {
                    down[key] = is;
                    plugged.press(&down).expect("the key's sent");
                    let input = usb.device().read_input(Some(Duration::from_secs(2)));
                    let Ok(StreamDeckInput::ButtonStateChange(heard)) = input else {
                        panic!("no key at {time:.2} s");
                    };
                    assert_eq!(heard, down);
                    sample.deck.press(&heard);
                }
                Step::Shot(_) => {}
                Step::End => end = true,
            }
        }
        sample.asked.extend(sample.show.step(sample.deck.doc(), time));
        for key in sample.deck.draw(time) {
            usb.show(&sample.deck, [key]).expect("the key's picture is sent");
            // It answers this after what came before it. Without waiting, Linux drops what its queue has no room for.
            usb.device().serial_number().expect("it answers");
        }
        let seen = plugged.seen();
        assert!(seen.wrong.is_empty(), "at {time:.2} s: {:?}", seen.wrong);
        let shown = |key: usize| seen.keys[key].clone().expect("every key has a picture");
        for key in 0..KEYS {
            let apart = apart(&shown(key), &sample.deck.picture(key));
            assert!(apart < NEAR, "key {key} is {apart:.1} from the page at {time:.2} s");
            worst = worst.max(apart);
        }
        if let Some(film) = &film {
            let picture = front(&keys, &down, shown);
            picture
                .save(film.join(format!("{frame:05}.png")))
                .expect("the picture's saved");
        }
        if end {
            break;
        }
    }
    let seen = plugged.seen();
    assert_eq!((seen.brightness, seen.resets), (Some(80), 1));
    assert!(sample.asked.contains(&going_live::Asked::Stop));
    println!(
        "{} pictures in {} reports, each within {worst:.1} of 255 of the page, on average over the key",
        seen.pictures, seen.reports
    );
}

/// The program itself, started as anyone would.
fn the_program() {
    let mut plugged = VirtualDeck::plug_in("RUIN00000002").expect("a virtual device");
    drop(connect("RUIN00000002"));
    let program = Command::new(env!("CARGO_BIN_EXE_going-live"))
        .stdout(Stdio::piped())
        .spawn();
    let mut program = program.expect("it starts");
    let mut said = BufReader::new(program.stdout.take().expect("it's piped")).lines();
    let mut line = || said.next().expect("it goes on").expect("it's text");
    assert_eq!(line(), "Stream Deck MK.2 (RUIN00000002)");
    until("a picture on every key", || {
        plugged.seen().keys.iter().all(Option::is_some).then_some(())
    });
    let mut down = vec![false; KEYS];
    for (key, says) in [(6, "scene wheel"), (10, "microphone off")] {
        for is in [true, false] {
            down[key] = is;
            plugged.press(&down).expect("the key's sent");
        }
        assert_eq!(line(), says);
    }
    program.kill().expect("it stops");
    program.wait().expect("it stopped");
    let seen = plugged.seen();
    assert_eq!(seen.wrong, Vec::<String>::new());
    println!("the program sent {} pictures", seen.pictures);
}
