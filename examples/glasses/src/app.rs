//! What the guide does: swipe to another constellation, and look at a star of it and back.
use crate::page::*;
use crate::paint::{H, SCREEN, W, strips};
use crate::sky::{Moment, SKY, Screen, draw, places};
use ruin_small::{Area, Page};

const DOTS: [usize; 5] = [DOT1, DOT2, DOT3, DOT4, DOT5];
/// How long the lines take to be drawn, and the ring to close in, in milliseconds.
const LINES: f64 = 1100.0;
const RING: f64 = 350.0;

const HINTS: [&str; 2] = if cfg!(feature = "g2") {
    ["Swipe for the next one. Tap to look at a star.", "Tap to go back."]
} else {
    ["Swipe for the next one. Pinch to look at a star.", "Pinch to go back."]
};

/// What someone does with their hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    Next,
    Before,
    /// Looks at the star.
    Look,
    Back,
}

pub struct App {
    page: Page<Ui>,
    which: usize,
    looking: bool,
    /// When the lines, and the ring, began. `None` until the first frame after.
    since: [Option<f64>; 2],
    now: Moment,
    screen: Screen,
    /// The parts of the screen to draw again.
    stale: Vec<Area>,
    pub layouts: u32,
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.layout();
        let mut app = App {
            page,
            which: 0,
            looking: false,
            since: [None; 2],
            now: Moment { drawn: 0.0, ring: 0.0 },
            screen: Screen {
                width: W,
                pixels: [0, 0, 0, 255].repeat((W * H) as usize),
            },
            stale: vec![SCREEN],
            layouts: 1,
        };
        app.show();
        app
    }

    /// Whether anything came of it. Going back from a constellation is the glasses' to do: it leaves the guide.
    pub fn hand(&mut self, hand: Hand) -> bool {
        match hand {
            Hand::Look if !self.looking => self.looking = true,
            Hand::Back if self.looking => self.looking = false,
            Hand::Look | Hand::Back => return false,
            Hand::Next | Hand::Before => {
                let step = if hand == Hand::Next { 1 } else { SKY.len() - 1 };
                self.which = (self.which + step) % SKY.len();
                self.looking = false;
                self.since[0] = None;
                self.redraw(self.page.area(SKY_BOX));
            }
        }
        self.since[1] = None;
        self.show();
        true
    }

    pub fn is_looking(&self) -> bool {
        self.looking
    }

    /// What the words on the screen are, for a screen reader.
    pub fn says(&self) -> String {
        let [name, text, hint] = [NAME, TEXT, HINT].map(|n| self.page.text(NODES[n].first as usize));
        format!("{name}. {text} {hint}")
    }

    /// Whether it moves by itself. When it doesn't there's nothing to draw until a hand does something.
    pub fn is_moving(&self) -> bool {
        !self.stale.is_empty() || self.now.drawn < 1.0 || self.now.ring != if self.looking { 1.0 } else { 0.0 }
    }

    /// Draws what changed, `now` milliseconds in, and says which parts of the screen those were.
    pub fn frame(&mut self, now: f64) -> Vec<Area> {
        let part =
            |since: &mut Option<f64>, long: f64| ((now - *since.get_or_insert(now)) / long).clamp(0.0, 1.0) as f32;
        let moment = Moment {
            drawn: part(&mut self.since[0], LINES),
            ring: if self.looking {
                let t = 1.0 - part(&mut self.since[1], RING);
                1.0 - t * t * t
            } else {
                0.0
            },
        };
        if moment != self.now {
            self.now = moment;
            self.redraw(self.page.area(SKY_BOX));
        }
        let drawn = std::mem::take(&mut self.stale);
        for &area in &drawn {
            self.paint(area);
        }
        drawn
    }

    /// Red, green, blue and alpha, row by row.
    pub fn pixels(&self) -> &[u8] {
        &self.screen.pixels
    }

    /// Draws all of it again, for a test to compare.
    pub fn draw_all(&mut self) {
        self.paint(SCREEN);
    }

    /// Whether the page has every letter of what it says now: one it lacks is left out.
    pub fn has_its_letters(&self) -> bool {
        [NAME, TEXT, HINT].into_iter().all(|n| {
            let face = &FACES[self.page.style(n).expect("an element").face as usize];
            let text = self.page.text(NODES[n].first as usize);
            text.chars().all(|c| face.index(c).is_some())
        })
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    fn paint(&mut self, area: Area) {
        let mut strip = vec![0; W as usize * 32];
        let pixels = &mut self.screen.pixels;
        strips(&self.page, area, &mut strip, &mut |Area([l, t, r, b]), from| {
            let wide = (r - l) as usize;
            for (y, from) in (t..b).zip(from.chunks(wide)) {
                let to = &mut pixels[(y * W + l) as usize * 4..][..wide * 4];
                for (to, p) in to.as_chunks_mut::<4>().0.iter_mut().zip(from) {
                    let (r, g, b) = (p >> 11, p >> 5 & 63, p & 31);
                    *to = [
                        (r << 3 | r >> 2) as u8,
                        (g << 2 | g >> 4) as u8,
                        (b << 3 | b >> 2) as u8,
                        255,
                    ];
                }
            }
        });
        let sky = self.page.area(SKY_BOX);
        let clip = area.and(sky);
        if !clip.is_empty() {
            let of = &SKY[self.which];
            let edge = if W < H * 2 { 40.0 } else { 26.0 };
            draw(&mut self.screen, clip, of, &places(of, sky, edge), self.now);
        }
    }

    fn redraw(&mut self, mut area: Area) {
        area = area.and(SCREEN);
        // Areas that touch become one, so nothing is drawn twice.
        while let Some(i) = self.stale.iter().position(|s| !s.and(area).is_empty()) {
            area = area.with(self.stale.swap_remove(i));
        }
        if !area.is_empty() {
            self.stale.push(area);
        }
    }

    fn set_text(&mut self, node: usize, text: &str) {
        let child = NODES[node].first as usize;
        if self.page.text(child) != text {
            // It's in a box with a size of its own, so nothing else moves. Letters may reach a little past it.
            let Area([l, t, r, b]) = self.page.area(node);
            self.redraw(Area([l - 4, t - 4, r + 4, b + 4]));
            self.page.set_text(node, text.into());
            self.page.layout();
            self.layouts += 1;
        }
    }

    /// Makes the page say how things are.
    fn show(&mut self) {
        let of = &SKY[self.which];
        let (name, text) = match self.looking {
            true => (of.star_name, of.star_text),
            false => (of.name, of.text),
        };
        self.set_text(NAME, name);
        self.set_text(TEXT, text);
        self.set_text(HINT, HINTS[usize::from(self.looking)]);
        for (i, dot) in DOTS.into_iter().enumerate() {
            if std::mem::replace(&mut self.page.alt[dot], i == self.which) != (i == self.which) {
                self.redraw(self.page.area(dot));
            }
        }
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
