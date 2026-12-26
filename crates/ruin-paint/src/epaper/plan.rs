//! Which refresh a panel gets, and when.
use super::{Area, Sheet};

/// What a panel can take. Its maker's datasheet says, or the notes of a driver for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Panel {
    /// How many times a part may be refreshed quickly before its ghosts need a full refresh. Makers mostly say to do
    /// one every 5 to 10. 0 for a panel with no quick refresh, as most with red or yellow are.
    pub partials: u8,
    /// How many seconds to leave the panel alone between refreshes. 180 is what makers ask for.
    pub rest: u32,
    /// The most seconds between full refreshes, even with nothing new to show, so that the picture doesn't stick.
    /// Makers ask for one a day.
    pub longest: u32,
}

/// What to do with a panel now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// Nothing: it shows what it should, and can sleep.
    None,
    /// Nothing yet: it needs a rest for this many more seconds.
    Later(u32),
    /// Refresh this area quickly. It starts and ends on whole bytes of the sheet, which is what panels take.
    Part(Area),
    /// Refresh all of it, with the flashes that clear ghosts away.
    Full,
}

/// The panel is counted in parts, this many across and down.
const PARTS: usize = 8;
/// As a byte, whether there's been a refresh, before the other fields.
const LENGTH: usize = PARTS * PARTS + 9;

/// Decides how to refresh a panel, by what changed and what it's been through.
///
/// It's small, and [`Planner::to_bytes`] keeps it through a deep sleep that memory doesn't survive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Planner {
    panel: Panel,
    /// Quick refreshes that changed something in each part since the last full one.
    ghosts: [u8; PARTS * PARTS],
    /// When the last refresh was, and the last full one.
    last: u32,
    full: u32,
    started: bool,
}

impl Planner {
    /// For a panel that shows anything at all: its first refresh is a full one.
    pub fn new(panel: Panel) -> Planner {
        Planner {
            panel,
            ghosts: [0; PARTS * PARTS],
            last: 0,
            full: 0,
            started: false,
        }
    }

    /// What to do for a panel that shows `shown` to show `wanted`, with `now` in seconds from any moment that stays the
    /// same. It counts on it being done: after [`Refresh::Part`] or [`Refresh::Full`], the panel shows `wanted`.
    ///
    /// # Panics
    /// Panics if the two sheets aren't of the same size and inks.
    pub fn next(&mut self, now: u32, shown: &Sheet, wanted: &Sheet) -> Refresh {
        assert!(
            (shown.width, shown.height, shown.bits) == (wanted.width, wanted.height, wanted.bits),
            "sheets of two sizes"
        );
        let mut changed = [false; PARTS * PARTS];
        // Left, top, right and bottom, across in bytes.
        let mut span = [usize::MAX, usize::MAX, 0, 0];
        let (wide, tall) = (shown.stride.max(1), (shown.height as usize).max(1));
        let rows = shown.bytes.chunks_exact(wide).zip(wanted.bytes.chunks_exact(wide));
        for (y, (a, b)) in rows.enumerate() {
            if a == b {
                continue;
            }
            for x in (0..wide).filter(|&x| a[x] != b[x]) {
                changed[y * PARTS / tall * PARTS + x * PARTS / wide] = true;
                span = [span[0].min(x), span[1].min(y), span[2].max(x + 1), span[3].max(y + 1)];
            }
        }
        let count = changed.iter().filter(|c| **c).count();
        let is_due = now.wrapping_sub(self.full) >= self.panel.longest;
        if self.started && count == 0 && !is_due {
            return Refresh::None;
        }
        let rested = now.wrapping_sub(self.last);
        if self.started && rested < self.panel.rest {
            return Refresh::Later(self.panel.rest - rested);
        }
        let worn = |(ghosts, changed): (&u8, &bool)| *changed && *ghosts >= self.panel.partials;
        // With most of the panel changing, there's little left to spare from a flash.
        let is_full =
            !self.started || is_due || count * 2 > changed.len() || self.ghosts.iter().zip(&changed).any(worn);
        self.started = true;
        self.last = now;
        if is_full {
            self.full = now;
            self.ghosts = [0; PARTS * PARTS];
            return Refresh::Full;
        }
        for (ghosts, _) in self.ghosts.iter_mut().zip(&changed).filter(|(_, c)| **c) {
            *ghosts += 1;
        }
        let per = 8 / shown.bits;
        let [left, top, right, bottom] = span.map(|v| v as u32);
        let right = (right * per).min(shown.width);
        Refresh::Part(Area {
            x: left * per,
            y: top,
            width: right - left * per,
            height: bottom - top,
        })
    }

    /// How many bytes [`Planner::to_bytes`] gives.
    pub const BYTES: usize = LENGTH;

    /// What it knows of the panel, to keep where a deep sleep doesn't lose it.
    pub fn to_bytes(&self) -> [u8; Planner::BYTES] {
        let mut out = [0; LENGTH];
        out[0] = u8::from(self.started);
        out[1..5].copy_from_slice(&self.last.to_le_bytes());
        out[5..9].copy_from_slice(&self.full.to_le_bytes());
        out[9..].copy_from_slice(&self.ghosts);
        out
    }

    /// One that goes on from [`Planner::to_bytes`]. All zeros is one that knows nothing yet, as [`Planner::new`]'s.
    pub fn from_bytes(panel: Panel, bytes: &[u8; Planner::BYTES]) -> Planner {
        let word = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let mut ghosts = [0; PARTS * PARTS];
        ghosts.copy_from_slice(&bytes[9..]);
        Planner {
            panel,
            ghosts,
            last: word(1),
            full: word(5),
            started: bytes[0] != 0,
        }
    }
}
