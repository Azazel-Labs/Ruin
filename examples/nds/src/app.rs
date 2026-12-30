//! What the xylophone does: a grid of notes to tap in with the stylus or go through with the D-pad, and a tune that plays
//! round and round, on both screens.
use crate::{top, touch};
use alloc::string::String;
use ruin_small::NONE;
use touch::page::{FASTER, PLAY, PLAY_SAYS, SLOWER, TEMPO, WIPE};

// As the console numbers its buttons.
pub const A: u32 = 1;
pub const B: u32 = 2;
pub const START: u32 = 8;
pub const RIGHT: u32 = 16;
pub const LEFT: u32 = 32;
pub const UP: u32 = 64;
pub const DOWN: u32 = 128;
const PAD: u32 = RIGHT | LEFT | UP | DOWN;

/// How many notes there are, the lowest first, and how many beats a tune has.
pub const NOTES: usize = 8;
pub const BEATS: usize = 8;

/// The buttons beside the grid, from the top.
const KEYS: [usize; 4] = [PLAY, FASTER, SLOWER, WIPE];

/// The tune it starts with: the notes of each beat, the lowest in the lowest bit.
const TUNE: [u8; BEATS] = [
    0b0000_0001,
    0b0000_0100,
    0b0001_0000,
    0b1000_0000,
    0b0010_0001,
    0b0001_0000,
    0b0000_0100,
    0b0000_0010,
];

/// What an element that's touched or has the focus is.
#[derive(Clone, Copy, PartialEq)]
enum Spot {
    Cell { row: usize, beat: usize },
    Key(usize),
}

pub struct App {
    pub top: top::screen::Screen,
    pub touch: touch::screen::Screen,
    tune: [u8; BEATS],
    /// The beat that plays, if the tune does.
    beat: Option<usize>,
    /// How far that beat is, and how fast the tune goes, in beats a minute. A frame moves it on by the tempo.
    phase: u32,
    tempo: u32,
    /// For each note, how many more frames its bar is lit.
    lit: [u8; NOTES],
    /// Where the D-pad is, whether or not it shows.
    at: Spot,
    /// What the stylus went down on, and whether it's putting notes in or taking them out as it moves.
    pen: Option<(Spot, bool)>,
    held: u32,
    /// How many frames the D-pad or a tempo button has been held.
    waited: u32,
    /// How many times a page has been laid out again.
    pub layouts: u32,
}

/// Frames in a minute, and two notes to a beat of the tempo.
const WHOLE: u32 = 60 * 60 / 2;
/// How many frames a struck bar is lit.
const LIT: u8 = 9;

/// Which way a held button repeats: after a wait, and then every so often.
fn repeats(waited: u32) -> bool {
    waited >= 20 && waited.is_multiple_of(6)
}

/// The element of a spot, or of what's in it with a second set of classes.
fn cell(row: usize, beat: usize) -> usize {
    touch::page::ROWS[row * BEATS + beat] as usize
}

fn pip(row: usize, beat: usize) -> usize {
    touch::page::NODES[cell(row, beat)].first as usize
}

/// The `n`th element in one.
fn nth(nodes: &[ruin_small::Node], within: usize, n: usize) -> usize {
    (0..n).fold(nodes[within].first as usize, |i, _| nodes[i].next as usize)
}

impl App {
    pub fn new() -> App {
        let mut app = App {
            top: top::screen::Screen::new(),
            touch: touch::screen::Screen::new(),
            tune: [0; BEATS],
            beat: None,
            phase: 0,
            tempo: 108,
            lit: [0; NOTES],
            at: Spot::Cell { row: 0, beat: 0 },
            pen: None,
            held: 0,
            waited: 0,
            layouts: 0,
        };
        for (beat, notes) in TUNE.into_iter().enumerate() {
            (0..NOTES).for_each(|note| app.put(NOTES - 1 - note, beat, notes >> note & 1 == 1));
        }
        app
    }

    pub fn is_playing(&self) -> bool {
        self.beat.is_some()
    }

    pub fn has(&self, note: usize, beat: usize) -> bool {
        self.tune[beat] >> note & 1 == 1
    }

    /// Puts a note in or takes it out. The grid's first row is the highest note.
    fn put(&mut self, row: usize, beat: usize, on: bool) {
        let bit = 1 << (NOTES - 1 - row);
        self.tune[beat] = if on {
            self.tune[beat] | bit
        } else {
            self.tune[beat] & !bit
        };
        self.touch.set_alt(pip(row, beat), on);
    }

    /// Strikes a note's bar, and says so.
    fn strike(&mut self, note: usize, struck: &mut [bool; NOTES]) {
        self.lit[note] = LIT;
        struck[note] = true;
        self.top.set_alt(nth(&top::page::NODES, top::page::BARS, note), true);
    }

    /// Changes one note. Without a tune playing, a new one sounds.
    fn change(&mut self, row: usize, beat: usize, on: bool, struck: &mut [bool; NOTES]) {
        self.put(row, beat, on);
        if on && self.beat.is_none() {
            self.strike(NOTES - 1 - row, struck);
        }
    }

    /// Marks a beat as the one playing on both screens, or not.
    fn mark(&mut self, beat: usize, now: bool) {
        self.top.set_alt(nth(&top::page::NODES, top::page::BEATS, beat), now);
        (0..NOTES).for_each(|row| self.touch.set_alt(cell(row, beat), now));
    }

    fn start(&mut self, beat: usize, struck: &mut [bool; NOTES]) {
        self.beat = Some(beat);
        self.mark(beat, true);
        for note in 0..NOTES {
            if self.has(note, beat) {
                self.strike(note, struck);
            }
        }
    }

    /// Does what one of the buttons beside the grid does.
    fn press(&mut self, key: usize, struck: &mut [bool; NOTES]) {
        match KEYS[key] {
            PLAY => {
                if let Some(beat) = self.beat.take() {
                    self.mark(beat, false);
                } else {
                    self.phase = 0;
                    self.start(0, struck);
                }
                let says = if self.is_playing() { "Stop" } else { "Play" };
                self.touch.set_text(PLAY_SAYS, String::from(says));
                self.layouts += 1;
            }
            WIPE => (0..NOTES * BEATS).for_each(|i| self.put(i / BEATS, i % BEATS, false)),
            key => {
                let by = if key == FASTER { 4 } else { -4 };
                self.tempo = self.tempo.saturating_add_signed(by).clamp(40, 200);
                let n = self.tempo;
                let mut text = String::new();
                for digit in [n / 100, n / 10 % 10, n % 10] {
                    if digit > 0 || !text.is_empty() {
                        text.push((b'0' + digit as u8) as char);
                    }
                }
                self.touch.set_text(TEMPO, text);
                self.layouts += 1;
            }
        }
    }

    /// What's at a point of the touch screen. The gaps between the cells belong to them.
    fn spot([x, y]: [i32; 2], areas: &[ruin_small::Area]) -> Option<Spot> {
        let holds = |node: usize, more: i32| {
            let [l, t, r, b] = areas[node].0;
            x >= l - more && y >= t - more && x < r + more && y < b + more
        };
        if let Some(i) = KEYS.iter().position(|&k| holds(k, 0)) {
            return Some(Spot::Key(i));
        }
        (0..NOTES * BEATS)
            .map(|i| (i / BEATS, i % BEATS))
            .find(|&(row, beat)| holds(cell(row, beat), 2))
            .map(|(row, beat)| Spot::Cell { row, beat })
    }

    /// The middle of a cell or, past the last beat, of a button: for tests.
    pub fn middle(&self, row: usize, beat: usize) -> [i32; 2] {
        let node = if beat < BEATS { cell(row, beat) } else { KEYS[row] };
        let [l, t, r, b] = self.touch.page.area(node).0;
        [(l + r) / 2, (t + b) / 2]
    }

    fn stylus(&mut self, touch: Option<[i32; 2]>, struck: &mut [bool; NOTES]) {
        let on = touch.and_then(|p| App::spot(p, &self.touch.page.areas));
        match (self.pen, on) {
            (None, Some(spot)) => {
                // The stylus shows where it is by itself.
                self.touch.focus(NONE as usize);
                self.at = spot;
                self.waited = 0;
                let mut puts = false;
                match spot {
                    Spot::Cell { row, beat } => {
                        puts = !self.has(NOTES - 1 - row, beat);
                        self.change(row, beat, puts, struck);
                    }
                    Spot::Key(key) => {
                        self.touch.set_alt(KEYS[key], true);
                        self.press(key, struck);
                    }
                }
                self.pen = Some((spot, puts));
            }
            // Drawn across the grid, it does the same to each cell it comes to.
            (Some((Spot::Cell { .. }, puts)), Some(Spot::Cell { row, beat })) => {
                self.at = Spot::Cell { row, beat };
                if self.has(NOTES - 1 - row, beat) != puts {
                    self.change(row, beat, puts, struck);
                }
            }
            (Some((Spot::Key(key), _)), _) if touch.is_none() => {
                self.touch.set_alt(KEYS[key], false);
                self.pen = None;
            }
            (Some((Spot::Key(key), _)), Some(Spot::Key(on))) if key == on => {
                self.waited += 1;
                if (1..3).contains(&key) && repeats(self.waited) {
                    self.press(key, struck);
                }
            }
            _ if touch.is_none() => self.pen = None,
            _ => {}
        }
    }

    /// Where the D-pad goes from a spot.
    fn go(from: Spot, pad: u32) -> Spot {
        match from {
            Spot::Cell { row, beat } => {
                if pad & RIGHT != 0 && beat + 1 == BEATS {
                    return Spot::Key(row / 2);
                }
                let beat = if pad & RIGHT != 0 {
                    beat + 1
                } else {
                    beat - usize::from(pad & LEFT != 0 && beat > 0)
                };
                let row = if pad & DOWN != 0 {
                    (row + 1).min(NOTES - 1)
                } else {
                    row - usize::from(pad & UP != 0 && row > 0)
                };
                Spot::Cell { row, beat }
            }
            Spot::Key(key) if pad & LEFT != 0 => Spot::Cell {
                row: key * 2,
                beat: BEATS - 1,
            },
            Spot::Key(key) if pad & UP != 0 => Spot::Key(key.saturating_sub(1)),
            Spot::Key(key) => Spot::Key((key + usize::from(pad & DOWN != 0)).min(KEYS.len() - 1)),
        }
    }

    fn buttons(&mut self, held: u32, struck: &mut [bool; NOTES]) {
        let mut pushed = held & !self.held;
        let released = self.held & !held;
        self.held = held;
        // The stylus goes first.
        if self.pen.is_some() {
            return;
        }
        if held & PAD == 0 || pushed != 0 {
            self.waited = 0;
        } else {
            self.waited += 1;
            pushed |= if repeats(self.waited) { held & PAD } else { 0 };
        }
        let node = |spot| match spot {
            Spot::Cell { row, beat } => cell(row, beat),
            Spot::Key(key) => KEYS[key],
        };
        if pushed & (PAD | A) != 0 {
            // The first press after the stylus shows where the focus is.
            if pushed & PAD != 0 && self.touch.page.focus != NONE as usize {
                self.at = App::go(self.at, pushed);
            }
            self.touch.focus(node(self.at));
        }
        if pushed & A != 0 {
            match self.at {
                Spot::Cell { row, beat } => self.change(row, beat, !self.has(NOTES - 1 - row, beat), struck),
                Spot::Key(key) => {
                    self.touch.set_alt(KEYS[key], true);
                    self.press(key, struck);
                }
            }
        }
        if released & A != 0 {
            KEYS.into_iter().for_each(|k| self.touch.set_alt(k, false));
        }
        if pushed & START != 0 {
            self.press(0, struck);
        }
    }

    /// One frame: the buttons that are down and where the stylus is. Gives the notes that are struck.
    pub fn frame(&mut self, held: u32, touch: Option<[i32; 2]>) -> [bool; NOTES] {
        let mut struck = [false; NOTES];
        for note in 0..NOTES {
            if self.lit[note] > 0 {
                self.lit[note] -= 1;
                if self.lit[note] == 0 {
                    self.top.set_alt(nth(&top::page::NODES, top::page::BARS, note), false);
                }
            }
        }
        if let Some(beat) = self.beat {
            self.phase += self.tempo;
            if self.phase >= WHOLE {
                self.phase -= WHOLE;
                self.mark(beat, false);
                self.start((beat + 1) % BEATS, &mut struck);
            }
        }
        self.stylus(touch, &mut struck);
        self.buttons(held, &mut struck);
        struck
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
