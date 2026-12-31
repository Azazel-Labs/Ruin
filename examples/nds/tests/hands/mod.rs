//! Reads `tests/steps.txt`: what's done to the console, frame by frame.
// The tests and `examples/pictures.rs` each use a part of it.
#![allow(dead_code)]
use xylophone::app::{A, App, DOWN, LEFT, RIGHT, START, UP};
use xylophone::top::screen::Screen as Top;
use xylophone::touch::screen::Screen as Touch;
use xylophone::{HIGH, WIDE};

pub enum Do {
    /// For a frame, the buttons that are down and where the stylus is.
    Frame(u32, Option<[i32; 2]>),
    Shot(String),
    /// A note should be sounding.
    Hear(usize),
}

const BUTTONS: [(&str, u32); 6] = [
    ("a", A),
    ("start", START),
    ("up", UP),
    ("down", DOWN),
    ("left", LEFT),
    ("right", RIGHT),
];

/// Every step of a file, with its line.
pub fn steps(file: &str, app: &App) -> Vec<(String, Vec<Do>)> {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| panic!("{file}: {e}"));
    let step = |line: &str| {
        let words: Vec<&str> = line.split_whitespace().collect();
        let n = |i: usize| {
            words[i]
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("{line}: {} isn't a number", words[i]))
        };
        let hold = |held, stylus| (0..n(1)).map(|_| Do::Frame(held, stylus)).collect();
        match words[0] {
            "shot" => vec![Do::Shot(words[1].into())],
            "hear" => vec![Do::Hear(n(1))],
            "wait" => hold(0, None),
            "hold" if words[2] == "cell" => hold(0, Some(app.middle(n(3), n(4)))),
            "hold" if words[2] == "key" => hold(0, Some(app.middle(n(3), 8))),
            "hold" => {
                let button = BUTTONS.iter().find(|b| b.0 == words[2]);
                hold(button.unwrap_or_else(|| panic!("{line}: what button?")).1, None)
            }
            _ => panic!("{line}: what's that?"),
        }
    };
    let lines = text.lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| (l.into(), step(l))).collect()
}

/// Both screens as the console shows them, drawn again only where something changed.
pub struct Pictures {
    pub top: Vec<u16>,
    pub touch: Vec<u16>,
    strip: Vec<u16>,
}

fn put(to: &mut [u16], area: ruin_small::Area, strip: &[u16]) {
    let [l, t, r, _] = area.0.map(|v| v as usize);
    for (row, from) in to[t * WIDE..].chunks_mut(WIDE).zip(strip.chunks(r - l)) {
        row[l..r].copy_from_slice(from);
    }
}

impl Pictures {
    pub fn new() -> Pictures {
        Pictures {
            top: vec![0; WIDE * HIGH],
            touch: vec![0; WIDE * HIGH],
            strip: vec![0; WIDE * 8],
        }
    }

    pub fn draw(&mut self, app: &mut App) {
        app.top.draw(&mut self.strip, |a, p| put(&mut self.top, a, p));
        app.touch.draw(&mut self.strip, |a, p| put(&mut self.touch, a, p));
    }

    /// All of both, whatever changed.
    pub fn draw_all(&mut self, top: &Top, touch: &Touch) {
        top.draw_all(&mut self.strip, |a, p| put(&mut self.top, a, p));
        touch.draw_all(&mut self.strip, |a, p| put(&mut self.touch, a, p));
    }

    pub fn save(&self, to: &str) {
        let mut out = format!("P6 {WIDE} {} 255\n", 2 * HIGH).into_bytes();
        for c in self.top.iter().chain(&self.touch) {
            out.extend([0, 5, 10].map(|at| (u32::from(c >> at & 31) * 255 / 31) as u8));
        }
        std::fs::write(to, out).unwrap_or_else(|e| panic!("{to}: {e}"));
    }
}
