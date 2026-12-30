//! Buttons from a line of text, to use the menu with no hands: how the checks do it, on a computer and in the emulator.
use crate::app::*;

/// How many frames a letter holds its button for, and how many it lasts: a capital is a button held down.
const PRESS: (u32, u32) = (3, 12);
const HOLD: (u32, u32) = (60, 72);

/// `u`, `d`, `l` and `r` are the D-pad, `a` is A, `s` is Select, `<` and `>` are L and R, and anything else is a wait.
pub struct Script<'a> {
    letters: core::str::Bytes<'a>,
    /// The button of the letter it's at, how long it's held for, how long the letter lasts, and how far in it is.
    now: (u32, u32, u32, u32),
}

impl<'a> Script<'a> {
    pub fn new(text: &'a str) -> Script<'a> {
        Script {
            letters: text.bytes(),
            now: (0, 0, 0, 0),
        }
    }
}

impl Iterator for Script<'_> {
    type Item = [u32; 2];

    /// The buttons that are down in the next frame, and those that just went down.
    fn next(&mut self) -> Option<[u32; 2]> {
        if self.now.3 == self.now.2 {
            let letter = self.letters.next()?;
            let button = match letter.to_ascii_lowercase() {
                b'u' => UP,
                b'd' => DOWN,
                b'l' => LEFT,
                b'r' => RIGHT,
                b'a' => A,
                b's' => SELECT,
                b'<' => L,
                b'>' => R,
                _ => 0,
            };
            let (held, lasts) = if letter.is_ascii_uppercase() { HOLD } else { PRESS };
            self.now = (button, held, lasts, 0);
        }
        let (button, held, _, at) = self.now;
        self.now.3 += 1;
        Some([if at < held { button } else { 0 }, if at == 0 { button } else { 0 }])
    }
}
