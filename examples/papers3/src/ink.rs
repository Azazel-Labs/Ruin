//! Which way to push each dot of ink.
//!
//! The panel moves a dot for as long as it's told to, towards black or towards white, and it takes about 70 ms to get all
//! the way. So the picture is sent over and over, 12 ms apart, with a push for each dot that isn't there yet. How far
//! along each one is, its level, is kept apart from the others', so a dot can turn round halfway while its neighbor is
//! just setting off: that's what lets a page move while the last frame of it is still settling.
//!
//! A level goes up by one with a push towards white and down by one with a push towards black, and stops at either end.
//! So however the page moves, a dot is pushed one way as much as the other, as it has to be: a panel wears out where it's
//! mostly pushed one way.
//!
//! But ink that turned round halfway doesn't end up quite where it began, which shows as a smear. So once the page rests,
//! the dots that moved get a few pushes more, towards where they are already ([`Ink::polish`]). What each has had too much
//! of is counted, and paid back in the next flash ([`Ink::flash`]).
//!
//! All of these counts are kept as planes of bits, so 32 dots are worked out at once.
use alloc::boxed::Box;
use alloc::vec;
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The panel, on its side: this many dots in a row, and this many rows.
pub const WIDTH: usize = 960;
pub const ROWS: usize = 540;
/// A row in words of 32 dots, the leftmost in the highest bit.
pub const WORDS: usize = WIDTH / 32;
/// A row as it's sent: four dots a byte, and 8 bytes more that fall off the panel's end.
pub const BYTES: usize = WIDTH / 4 + 8;

/// How many pushes take a dot all the way.
pub const PUSHES: u32 = 6;
/// The most pushes a dot may have had one way more than the other, besides those that took it where it is.
pub const DEBT: u32 = 28;
/// The count that stands for no debt: above it is too many towards white.
const EVEN: u32 = 32;

/// The picture to show, 1 for white. One core draws it while the other reads it: a dot that's read too early is put right
/// 12 ms later.
pub struct Wanted {
    rows: [[AtomicU32; WORDS]; ROWS],
    /// The rows that were written to since they were last read.
    fresh: [AtomicBool; ROWS],
}

impl Wanted {
    /// All black.
    pub const fn new() -> Wanted {
        Wanted {
            rows: [const { [const { AtomicU32::new(0) }; WORDS] }; ROWS],
            fresh: [const { AtomicBool::new(false) }; ROWS],
        }
    }

    /// Changes some of a row, from its word `from`.
    pub fn set(&self, y: usize, from: usize, words: &[u32]) {
        let mut changed = false;
        for (at, &word) in self.rows[y][from..].iter().zip(words) {
            if at.load(Ordering::Relaxed) != word {
                at.store(word, Ordering::Relaxed);
                changed = true;
            }
        }
        if changed {
            self.fresh[y].store(true, Ordering::Release);
        }
    }

    pub fn is_fresh(&self) -> bool {
        self.fresh.iter().any(|f| f.load(Ordering::Relaxed))
    }

    /// Whether a row changed since the last time this was asked.
    fn take(&self, y: usize) -> bool {
        self.fresh[y].load(Ordering::Relaxed) && self.fresh[y].swap(false, Ordering::Acquire)
    }
}

impl Default for Wanted {
    fn default() -> Wanted {
        Wanted::new()
    }
}

/// A byte's bits with a 0 before each.
static SPREAD: [u16; 256] = {
    let mut table = [0; 256];
    let mut byte = 0;
    while byte < 256 {
        let mut bit = 0;
        while bit < 8 {
            table[byte] |= ((byte >> bit & 1) << (2 * bit)) as u16;
            bit += 1;
        }
        byte += 1;
    }
    table
};

/// 32 dots as they're sent: 10 is a push towards white, 01 towards black, and 00 none.
fn pack(out: &mut [u8; 8], white: u32, black: u32) {
    let (white, black) = (white.to_be_bytes(), black.to_be_bytes());
    for (i, two) in out.as_chunks_mut::<2>().0.iter_mut().enumerate() {
        *two = (SPREAD[white[i] as usize] << 1 | SPREAD[black[i] as usize]).to_be_bytes();
    }
}

/// A count for each of 32 dots, from its lowest bit to its highest.
#[derive(Clone, Copy)]
struct Counts<const N: usize>([u32; N]);

impl<const N: usize> Counts<N> {
    /// The same for all of them.
    fn all(count: u32) -> Self {
        Counts(core::array::from_fn(|i| (count >> i & 1).wrapping_neg()))
    }

    /// One more for some of them, and one less for others.
    fn add(&mut self, up: u32, down: u32) {
        // What's carried to the next bit, or borrowed from it.
        let (mut up, mut down) = (up, down);
        for bit in &mut self.0 {
            let was = *bit;
            *bit ^= up | down;
            up &= was;
            down &= !was;
        }
    }

    /// Those with no less than a count.
    fn at_least(&self, count: u32) -> u32 {
        let mut all = !0;
        for (i, bit) in self.0.iter().enumerate() {
            all = if count >> i & 1 != 0 { all & bit } else { all | bit };
        }
        all
    }
}

/// Where the ink is.
pub struct Ink {
    /// Each dot's level, from 0 for black to [`PUSHES`] for white. They're read and written all the time, so on the chip
    /// they come first, in its own memory, and the rest go in the slower one beside it.
    levels: Box<[[Counts<3>; WORDS]]>,
    moving: Box<[bool]>,
    /// The dots that moved since they were last polished, and the pushes each has had too many of.
    moved: Box<[[u32; WORDS]]>,
    debts: Box<[[Counts<6>; WORDS]]>,
}

impl Ink {
    /// All white. That isn't so until [`Ink::flash`] has been all the way there and back, as nobody knows what the panel
    /// showed when it was last unplugged.
    pub fn new() -> Ink {
        Ink {
            levels: vec![[Counts::all(PUSHES); WORDS]; ROWS].into_boxed_slice(),
            moving: vec![false; ROWS].into_boxed_slice(),
            moved: vec![[0; WORDS]; ROWS].into_boxed_slice(),
            debts: vec![[Counts::all(EVEN); WORDS]; ROWS].into_boxed_slice(),
        }
    }

    pub fn is_moving(&self) -> bool {
        self.moving.contains(&true)
    }

    /// The next push for a row's dots, towards what's wanted. Says whether there's any.
    pub fn push(&mut self, y: usize, wanted: &Wanted, out: &mut [u8; BYTES]) -> bool {
        out.fill(0);
        if !wanted.take(y) && !self.moving[y] {
            return false;
        }
        let mut any = 0;
        let dots = out.as_chunks_mut::<8>().0.iter_mut();
        let dots = dots.zip(&mut self.levels[y]).zip(&mut self.moved[y]);
        for (((out, level), moved), wanted) in dots.zip(&wanted.rows[y]) {
            let wanted = wanted.load(Ordering::Relaxed);
            let up = wanted & !level.at_least(PUSHES);
            let down = !wanted & level.at_least(1);
            level.add(up, down);
            *moved |= up | down;
            any |= up | down;
            pack(out, up, down);
        }
        self.moving[y] = any != 0;
        any != 0
    }

    /// One more push for the dots of a row that moved, all at rest now, towards where they are already. `is_last` says it's
    /// the last one, until they move again. Says whether some dot has had all it may, and a flash is due.
    pub fn polish(&mut self, y: usize, is_last: bool, out: &mut [u8; BYTES]) -> bool {
        out.fill(0);
        let mut full = 0;
        let dots = out.as_chunks_mut::<8>().0.iter_mut();
        let dots = dots.zip(&self.levels[y]).zip(&mut self.moved[y]);
        for (((out, level), moved), debt) in dots.zip(&mut self.debts[y]) {
            if *moved == 0 {
                continue;
            }
            let white = level.at_least(1);
            let up = *moved & white & !debt.at_least(EVEN + DEBT);
            let down = *moved & !white & debt.at_least(EVEN - DEBT + 1);
            debt.add(up, down);
            full |= *moved & (debt.at_least(EVEN + DEBT) | !debt.at_least(EVEN - DEBT + 1));
            pack(out, up, down);
            if is_last {
                *moved = 0;
            }
        }
        full != 0
    }

    /// A push for a row that's at rest, in a flash: `push` of `half` pushes that take each dot away from what it shows, and
    /// then of as many that take it back. A dot gets `all` of them each way, which leaves nothing of the ghosts there were,
    /// and more one way to pay back its debt: at the end of the way there, or the start of the way back, so that they all
    /// turn at once. `half` is as many as `all` and the largest debt.
    pub fn flash(&self, y: usize, is_away: bool, push: u32, [all, half]: [u32; 2], out: &mut [u8; BYTES]) {
        out.fill(0);
        // How large a debt has to be to get this push.
        let least = if is_away {
            (half - all).saturating_sub(push)
        } else {
            (push + 1).saturating_sub(all)
        };
        let dots = out.as_chunks_mut::<8>().0.iter_mut();
        for ((out, level), debt) in dots.zip(&self.levels[y]).zip(&self.debts[y]) {
            let white = level.at_least(1);
            let [mut up, mut down] = [!white, white];
            if !is_away {
                [up, down] = [down, up];
            }
            if least > 0 {
                up &= !debt.at_least(EVEN - least + 1);
                down &= debt.at_least(EVEN + least);
            }
            pack(out, up, down);
        }
    }

    /// After a flash, nothing is owed and there are no ghosts.
    pub fn forgive(&mut self) {
        self.debts.fill([Counts::all(EVEN); WORDS]);
        self.moved.fill([0; WORDS]);
    }
}

impl Default for Ink {
    fn default() -> Ink {
        Ink::new()
    }
}
