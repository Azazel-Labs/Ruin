//! What a bar sounds like, worked out in whole numbers as the program starts, so that no recording comes with it.
use alloc::vec::Vec;

/// Samples a second.
pub const RATE: u32 = 16_384;

/// How often each note's bar swings in a second, from the C two above the middle one, in sixteenths.
pub const PITCHES: [u32; 8] = [16744, 18794, 21096, 22351, 25088, 28160, 31609, 33488];

/// A sine that dies away: each sample follows from the two before it.
struct Swing {
    last: i64,
    this: i64,
    /// Twice the cosine of how far it turns in a sample, and how much it keeps of itself, of 65,536.
    turn: i64,
    keeps: i64,
}

/// The sine and cosine of a small part of a turn, `n` of 16 * [`RATE`], of 65,536: a few terms of their series.
fn turned(n: u32) -> (i64, i64) {
    const ONE: i64 = 1 << 16;
    // 2 pi, in the same parts.
    let x = 411_775 * n as i64 / (16 * RATE as i64);
    let power = |p: i64| p * x / ONE;
    let (x2, x3) = (power(x), power(power(x)));
    let (x4, x5) = (power(x3), power(power(x3)));
    let (x6, x7) = (power(x5), power(power(x5)));
    let sin = x - x3 / 6 + x5 / 120 - x7 / 5040;
    let cos = ONE - x2 / 2 + x4 / 24 - x6 / 720 + power(x7) / 40_320;
    (sin, cos)
}

impl Swing {
    fn new(pitch: u32, loud: i64, keeps: i64) -> Swing {
        let (sin, cos) = turned(pitch);
        Swing {
            last: -loud * sin / 256,
            this: 0,
            turn: 2 * cos,
            keeps,
        }
    }

    fn next(&mut self) -> i64 {
        let next = ((self.turn * self.this) >> 16) - self.last;
        let next = (next * self.keeps) >> 16;
        self.last = (self.this * self.keeps) >> 16;
        core::mem::replace(&mut self.this, next) >> 8
    }
}

/// A struck bar, half a second of it: the note, and for its first moments the one two octaves up that a xylophone's has.
pub fn bar(note: usize) -> Vec<i16> {
    let pitch = PITCHES[note];
    let mut low = Swing::new(pitch, 11_000, 65_490);
    let mut high = Swing::new(pitch * 3, 5_000, 65_200);
    let len = RATE as usize / 2;
    (0..len)
        .map(|i| {
            // Fades to nothing at its end, so that it doesn't click.
            let left = (len - 1 - i).min(1024) as i64;
            (((low.next() + high.next()) * left) >> 10) as i16
        })
        .collect()
}
