//! What both tests share: the list of what happens, and the sample's own code going through it.

use std::path::{Path, PathBuf};

use elgato_streamdeck::info::Kind;
use going_live::{Asked, Deck, Keys, PAGE, Show};
use image::{Rgb, RgbImage};
use ruin::Document;

pub const FPS: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Key(usize, bool),
    Shot(String),
    End,
}

/// The steps by the frame each is before.
pub fn steps() -> Vec<(u64, Step)> {
    let lines = include_str!("../steps.txt").lines().filter(|l| !l.starts_with('#'));
    let step = |line: &str| {
        let mut words = line.split(' ');
        let at: f64 = words.next()?.parse().ok()?;
        let what = words.next()?;
        let step = match (what, words.next()) {
            ("down" | "up", Some(key)) => Step::Key(key.parse().ok()?, what == "down"),
            ("shot", Some(name)) => Step::Shot(name.into()),
            ("end", None) => Step::End,
            _ => return None,
        };
        Some(((at * FPS).round() as u64, step))
    };
    lines
        .map(|l| step(l).unwrap_or_else(|| panic!("what's {l:?}?")))
        .collect()
}

pub struct Sample {
    pub deck: Deck,
    pub show: Show,
    pub asked: Vec<Asked>,
}

impl Sample {
    pub fn new() -> Sample {
        let doc = Document::from_html("page.html", PAGE);
        let problems: Vec<_> = doc.diagnostics().iter().map(|d| (d.code, d.message.clone())).collect();
        assert!(problems.is_empty(), "{problems:?}");
        let mut deck = Deck::new(Keys::of(Kind::Mk2), doc);
        let show = Show::new(deck.doc());
        Sample {
            deck,
            show,
            asked: Vec::new(),
        }
    }
}

/// A Stream Deck's front with these pictures on its keys, and a light ring around the ones that are down.
pub fn front(keys: &Keys, down: &[bool], picture: impl Fn(usize) -> RgbImage) -> RgbImage {
    const EDGE: usize = 34;
    let (w, h) = keys.picture();
    let edge = 2 * EDGE as u32;
    let mut front = RgbImage::from_pixel(w + edge, h + edge, Rgb([24, 24, 27]));
    // A key's corners are round, and its plastic hides the picture's.
    let radius = 11.0;
    for (key, held) in down.iter().enumerate() {
        let (left, top) = keys.at(key);
        let shown = picture(key);
        let ring = if *held { 5 } else { 0 };
        let size = keys.size as i32;
        for (x, y) in (-ring..size + ring).flat_map(|y| (-ring..size + ring).map(move |x| (x, y))) {
            let out = |at: i32| {
                (radius - (at as f32 + 0.5))
                    .max(at as f32 + 0.5 - (size as f32 - radius))
                    .max(0.0)
            };
            let far = out(x).hypot(out(y)) - radius;
            let at = ((left + EDGE) as i32 + x, (top + EDGE) as i32 + y);
            let to = front.get_pixel_mut(at.0 as u32, at.1 as u32);
            let mut over = |color: [u8; 3], cover: f32| {
                for (to, from) in to.0.iter_mut().zip(color) {
                    *to = (f32::from(*to) + (f32::from(from) - f32::from(*to)) * cover).round() as u8;
                }
            };
            if ring > 0 {
                over(
                    [235, 235, 240],
                    (4.0 - far).clamp(0.0, 1.0) * (far - 1.5).clamp(0.0, 1.0),
                );
            }
            if (0..size).contains(&x) && (0..size).contains(&y) {
                over(shown.get_pixel(x as u32, y as u32).0, (0.5 - far).clamp(0.0, 1.0));
            }
        }
    }
    front
}

/// `target/tmp/NAME`, emptied.
pub fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("a folder for the pictures");
    path
}
