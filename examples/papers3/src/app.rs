//! What the list does: it follows a finger and glides on when it's let go, a tap ticks something off, and the button below
//! unticks everything, one after another.
use crate::ink::Wanted;
use crate::page::*;
use crate::paint::{self, SCREEN, Sheet};
use alloc::format;
use ruin_small::{Area, Page};

/// What there is to buy.
pub const COUNT: usize = 18;
const ITEMS: [usize; COUNT] = [
    I0, I1, I2, I3, I4, I5, I6, I7, I8, I9, I10, I11, I12, I13, I14, I15, I16, I17,
];
/// The square in each one's box, and the line through its name.
const TICKS: [usize; COUNT] = [
    K0, K1, K2, K3, K4, K5, K6, K7, K8, K9, K10, K11, K12, K13, K14, K15, K16, K17,
];
const STRIKES: [usize; COUNT] = [
    S0, S1, S2, S3, S4, S5, S6, S7, S8, S9, S10, S11, S12, S13, S14, S15, S16, S17,
];

/// How long a tick takes, and the bar above to follow, in milliseconds.
const TICK: f32 = 220.0;
const BAR: f32 = 350.0;
/// How far a finger goes before it's not a tap but a drag, in dots: 1.3 mm.
const SLIP: i32 = 12;

/// Something on its way from 0 to 1, or back.
#[derive(Clone, Copy, Default)]
struct Glide {
    at: f32,
    to: f32,
    /// How long until it sets off, in milliseconds.
    wait: f32,
}

impl Glide {
    /// Goes on for `ms` milliseconds, of the `all` that the whole way takes. Says whether it moved.
    fn pass(&mut self, ms: f32, all: f32) -> bool {
        if self.wait > 0.0 {
            self.wait -= ms;
            return false;
        }
        let was = self.at;
        let step = ms / all;
        self.at += (self.to - self.at).clamp(-step, step);
        self.at != was
    }

    fn is_resting(self) -> bool {
        self.at == self.to
    }

    /// Quick to set off, and slow to arrive.
    fn eased(self) -> f32 {
        let left = 1.0 - self.at;
        1.0 - left * left * left
    }
}

#[derive(Clone, Copy)]
struct Finger {
    /// Where it came down, and where the list was then.
    from: [i32; 2],
    scroll: f32,
    last: i32,
    is_dragging: bool,
}

pub struct App {
    page: Page<Ui>,
    sheet: Sheet,
    ticks: [Glide; COUNT],
    /// How much of the bar is full, from one number of things bought to the next.
    bar: [f32; 2],
    bar_way: Glide,
    finger: Option<Finger>,
    /// Where the list is, and how fast it goes, in dots a millisecond.
    scroll: f32,
    speed: f32,
    now: u32,
    /// The part of the screen to draw again.
    stale: Area,
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.layout();
        App {
            page,
            sheet: Sheet::new(),
            ticks: [Glide::default(); COUNT],
            bar: [0.0; 2],
            bar_way: Glide::default(),
            finger: None,
            scroll: 0.0,
            speed: 0.0,
            now: 0,
            stale: SCREEN,
        }
    }

    /// Whether anything goes on without a finger there.
    pub fn is_resting(&self) -> bool {
        self.finger.is_none()
            && self.speed == 0.0
            && self.ticks.iter().all(|t| t.is_resting())
            && self.bar_way.is_resting()
    }

    pub fn bought(&self) -> usize {
        self.ticks.iter().filter(|t| t.to == 1.0).count()
    }

    pub fn scroll(&self) -> i32 {
        self.page.scroll
    }

    /// The middle of an item on the screen, or of the button below: for tests.
    pub fn middle(&self, item: Option<usize>) -> [i32; 2] {
        let node = item.map_or(AGAIN, |i| ITEMS[i]);
        let [l, t, r, b] = self.page.shown(node, SCREEN).0.0;
        [(l + r) / 2, (t + b) / 2]
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    pub fn sheet(&self) -> &Sheet {
        &self.sheet
    }

    fn redraw(&mut self, node: usize) {
        let (area, clip) = self.page.shown(node, SCREEN);
        self.stale = self.stale.with(area.and(clip));
    }

    fn is_on(&self, node: usize, [x, y]: [i32; 2]) -> bool {
        let (area, clip) = self.page.shown(node, SCREEN);
        area.and(clip).holds(Area([x, y, x + 1, y + 1]))
    }

    fn set_pressed(&mut self, on: bool) {
        if core::mem::replace(&mut self.page.alt[AGAIN], on) != on {
            self.redraw(AGAIN);
        }
    }

    fn count(&mut self) {
        let bought = self.bought();
        self.page.set_text(BOUGHT, format!("{bought} of {COUNT}"));
        self.page.layout();
        self.redraw(BOUGHT);
        self.bar = [self.bar_now(), bought as f32 / COUNT as f32];
        self.bar_way = Glide {
            at: 0.0,
            to: 1.0,
            wait: 0.0,
        };
    }

    fn bar_now(&self) -> f32 {
        self.bar[0] + (self.bar[1] - self.bar[0]) * self.bar_way.eased()
    }

    fn tap(&mut self, at: [i32; 2]) {
        if self.is_on(AGAIN, at) {
            // From the top down, one after another.
            let mut wait = 0.0;
            for t in self.ticks.iter_mut().filter(|t| t.to == 1.0) {
                (t.to, t.wait) = (0.0, wait);
                wait += 40.0;
            }
        } else if let Some(i) = (0..COUNT).find(|&i| self.is_on(ITEMS[i], at)) {
            let to = 1.0 - self.ticks[i].to;
            (self.ticks[i].to, self.ticks[i].wait) = (to, 0.0);
        } else {
            return;
        }
        self.count();
    }

    /// Goes on to a time, in milliseconds, with a finger somewhere, or not.
    pub fn update(&mut self, now: u32, finger: Option<[i32; 2]>) {
        let ms = (now.wrapping_sub(self.now)).min(100) as f32;
        self.now = now;
        match (self.finger, finger) {
            (None, Some(from)) => {
                self.finger = Some(Finger {
                    from,
                    scroll: self.scroll,
                    last: from[1],
                    // One that stops the list from gliding is no tap.
                    is_dragging: self.speed != 0.0,
                });
                self.speed = 0.0;
                self.set_pressed(self.is_on(AGAIN, from));
            }
            (Some(mut f), Some([_, y])) => {
                if !f.is_dragging && (y - f.from[1]).abs() > SLIP {
                    f.is_dragging = true;
                    // It goes on from here, with no jump.
                    f.from[1] = y;
                    f.last = y;
                    self.set_pressed(false);
                }
                if f.is_dragging && self.is_on(LIST, [SCREEN.0[2] / 2, f.from[1]]) {
                    self.scroll = f.scroll + (f.from[1] - y) as f32;
                    if ms > 0.0 {
                        // Smoothed, as the touch panel says where a finger is only now and then.
                        let speed = (f.last - y) as f32 / ms;
                        self.speed += (speed - self.speed) * (ms / 40.0).min(1.0);
                    }
                }
                f.last = y;
                self.finger = Some(f);
            }
            (Some(f), None) => {
                self.finger = None;
                self.set_pressed(false);
                if !f.is_dragging {
                    self.tap(f.from);
                }
            }
            (None, None) => {
                self.scroll += self.speed * ms;
                self.speed -= self.speed * (ms / 325.0).min(1.0);
                if self.speed.abs() < 0.03 {
                    self.speed = 0.0;
                }
            }
        }
        let most = self.page.most as f32;
        if self.scroll < 0.0 || self.scroll > most {
            self.scroll = self.scroll.clamp(0.0, most);
            self.speed = 0.0;
        }
        let scroll = (self.scroll + 0.5) as i32;
        if self.page.scroll != scroll {
            self.page.scroll = scroll;
            self.redraw(LIST);
        }
        for i in 0..COUNT {
            if self.ticks[i].pass(ms, TICK) {
                self.page.alt[ITEMS[i]] = self.ticks[i].at > 0.0;
                self.redraw(ITEMS[i]);
            }
        }
        if self.bar_way.pass(ms, BAR) {
            self.redraw(FILL);
        }
    }

    /// Draws what changed since the last time, and has the panel show it. Says whether anything did.
    pub fn draw(&mut self, wanted: &Wanted) -> bool {
        let part = core::mem::replace(&mut self.stale, Area::EMPTY);
        if part.is_empty() {
            return false;
        }
        let bar = self.bar_now();
        let ticks = &self.ticks;
        // The bar's length, how much of each square is there, and how far each line has got.
        let shaped = |node: usize, area: Area| {
            let [l, t, r, b] = area.0;
            let part = |of: i32, by: f32| (of as f32 * by + 0.5) as i32;
            if node == FILL {
                return Area([l, t, l + part(r - l, bar), b]);
            }
            if let Some(i) = TICKS.iter().position(|&n| n == node) {
                let less = part(r - l, 1.0 - ticks[i].eased()) / 2;
                return Area([l + less, t + less, r - less, b - less]);
            }
            if let Some(i) = STRIKES.iter().position(|&n| n == node) {
                return Area([l, t, l + part(r - l, ticks[i].eased()), b]);
            }
            area
        };
        paint::draw(&self.page, &mut self.sheet, part, shaped);
        if let Some(thumb) = self.page.thumb() {
            paint::thumb(&mut self.sheet, thumb, part);
        }
        paint::show(&self.sheet, part, wanted);
        true
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
