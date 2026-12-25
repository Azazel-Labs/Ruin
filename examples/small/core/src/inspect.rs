//! Tells a computer what the page is doing, for `ruin-small-inspect`: where each box is, what was drawn again and how long
//! it took, and the screen's pixels.
//!
//! Text goes both ways, a line at a time, as that's what a serial console carries, next to whatever else the program
//! prints there. The device says nothing until it's asked, and sends numbers alone: the names, styles and markup stay on
//! the computer, which has the page.
use crate::{Area, Compiled, NONE, Page};
use alloc::string::String;
use alloc::vec::Vec;

/// The version of what's sent.
pub const VERSION: u8 = 1;
/// How each line starts. Any other is the program's own.
pub const MARK: char = '~';
/// The most bytes of an answer in a line.
pub const PIECE: usize = 96;

/// What a frame did, as the program measured it.
#[derive(Clone, Copy)]
pub struct Did {
    /// What was drawn, or `Area::EMPTY`.
    pub drawn: Area,
    pub laid_out: bool,
    /// How long its input (with the layout), its drawing and all of it took, in microseconds. 0 where there's no clock.
    pub took: [u32; 3],
}

/// The screen's pixels, in the page's `Format`.
pub struct Screen<'a> {
    pub bytes: &'a [u8],
    /// Whether the screen swaps black and white as it shows them.
    pub inverted: bool,
}

/// The device's end: the program gives it the lines that come in, each frame, and sends the lines it has.
pub struct Inspect {
    sum: u32,
    asked: bool,
    asked_screen: bool,
    frame: u32,
    /// Since the last answer: how many frames there were, how many laid something out, what they drew, and the longest
    /// each part took.
    frames: u16,
    layouts: u16,
    drawn: Area,
    took: [u32; 3],
    /// The answer on its way, which it is, and how many of its pieces were sent.
    answer: Vec<u8>,
    number: u8,
    sent: usize,
    line: String,
}

impl Inspect {
    /// `sum` is the compiled page's `SUM`, by which the computer knows that it has the same page.
    pub fn new(sum: u32) -> Inspect {
        Inspect {
            sum,
            asked: false,
            asked_screen: false,
            frame: 0,
            frames: 0,
            layouts: 0,
            drawn: Area::EMPTY,
            took: [0; 3],
            answer: Vec::new(),
            number: 0,
            sent: 0,
            line: String::new(),
        }
    }

    /// Takes in a line from the computer: `state`, or `screen` for that and the pixels. Anything else isn't for it.
    pub fn hear(&mut self, line: &str) {
        let screen = match line.trim() {
            "state" => false,
            "screen" => true,
            _ => return,
        };
        // Asked again, what was on its way didn't come.
        self.answer.clear();
        self.sent = 0;
        self.asked = true;
        self.asked_screen = screen;
    }

    /// Takes in what a frame did, and answers if it's been asked: once a frame, after drawing. `screen` is only called for
    /// when the pixels are wanted.
    pub fn frame<'a, P: Compiled>(&mut self, page: &Page<P>, did: Did, screen: impl FnOnce() -> Screen<'a>) {
        self.frame = self.frame.wrapping_add(1);
        self.frames = self.frames.saturating_add(1);
        self.layouts = self.layouts.saturating_add(u16::from(did.laid_out));
        self.drawn = self.drawn.with(did.drawn);
        for (most, took) in self.took.iter_mut().zip(did.took) {
            *most = took.max(*most);
        }
        if !self.asked {
            return;
        }
        self.asked = false;
        let screen = self.asked_screen.then(screen);
        self.write(page, screen);
        self.number = self.number.wrapping_add(1);
        (self.frames, self.layouts, self.drawn, self.took) = (0, 0, Area::EMPTY, [0; 3]);
    }

    fn write<P: Compiled>(&mut self, page: &Page<P>, screen: Option<Screen<'_>>) {
        let out = &mut self.answer;
        out.push(VERSION);
        let inverted = screen.as_ref().is_some_and(|s| s.inverted);
        out.push(u8::from(screen.is_some()) | u8::from(inverted) << 1);
        for v in [self.sum, self.frame] {
            out.extend(v.to_le_bytes());
        }
        let short = |out: &mut Vec<u8>, v: i32| {
            out.extend((v.clamp(i16::MIN as i32, i16::MAX as i32) as i16).to_le_bytes());
        };
        for v in [self.frames, self.layouts] {
            out.extend(v.to_le_bytes());
        }
        for v in self.drawn.0 {
            short(out, v);
        }
        for v in self.took {
            out.extend(v.to_le_bytes());
        }
        out.push(u8::try_from(page.focus).unwrap_or(NONE));
        short(out, page.scroll);
        out.push(P::NODES.len() as u8);
        for some in page.alt.chunks(8) {
            out.push(some.iter().rev().fold(0, |bits, &on| bits << 1 | u8::from(on)));
        }
        out.extend(&page.pictures);
        let changed = || page.changed_texts();
        out.push(changed().count() as u8);
        for (i, text) in changed() {
            out.push(i as u8);
            // A letter cut in two at the end is left to the computer to drop.
            let text = &text.as_bytes()[..text.len().min(u16::MAX as usize)];
            out.extend((text.len() as u16).to_le_bytes());
            out.extend(text);
        }
        for i in 0..P::NODES.len() {
            for v in page.shown(i, Area::EMPTY).0.0 {
                short(out, v);
            }
        }
        if let Some(screen) = screen {
            out.extend(screen.bytes);
        }
    }

    /// The next line to send, without its end, while there's one: a few each frame, as many as the link takes.
    pub fn next_line(&mut self) -> Option<&str> {
        let count = self.answer.len().div_ceil(PIECE);
        if self.sent == count {
            // Its room is given back: with the screen it's the biggest thing there is.
            self.answer = Vec::new();
            self.sent = 0;
            return None;
        }
        let data = self.answer.chunks(PIECE).nth(self.sent)?;
        let mut piece = Vec::with_capacity(PIECE + 7);
        piece.push(self.number);
        piece.extend((self.sent as u16).to_le_bytes());
        piece.extend((count as u16).to_le_bytes());
        piece.extend(data);
        let sum = crc(&piece);
        piece.extend(sum.to_le_bytes());
        self.sent += 1;
        self.line.clear();
        self.line.push(MARK);
        for three in piece.chunks(3) {
            let bits = three
                .iter()
                .enumerate()
                .fold(0u32, |bits, (i, b)| bits | (*b as u32) << (16 - 8 * i));
            for i in 0..=three.len() {
                self.line.push(LETTERS[(bits >> (18 - 6 * i) & 63) as usize] as char);
            }
        }
        Some(&self.line)
    }
}

/// Base64's, with nothing after the end.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// CRC-16/CCITT-FALSE, a bit at a time, as a table of it is bigger than all of this.
fn crc(bytes: &[u8]) -> u16 {
    bytes.iter().fold(0xffff, |sum, b| {
        (0..8).fold(sum ^ (*b as u16) << 8, |sum, _| {
            sum << 1 ^ if sum & 0x8000 != 0 { 0x1021 } else { 0 }
        })
    })
}
