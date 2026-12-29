//! What the thermostat does: + and - change the temperature, and repeat when held, the buttons below pick one, and the
//! room warms and cools towards it. There's no sensor: the room is made up.
use crate::page::*;
use crate::paint::{SCREEN, strips};
use alloc::string::String;
use alloc::vec::Vec;
use ruin_small::{Area, Page};

/// Each mode's button and temperature, in half degrees.
const MODES: [(usize, i32); 3] = [(HOME, 43), (AWAY, 32), (NIGHT, 37)];

pub struct App {
    page: Page<Ui>,
    /// The temperature asked for, in half degrees, and the room's, in tenths.
    wanted: i32,
    room: i32,
    /// The button a finger is on, and when it next repeats.
    held: Option<(usize, u32)>,
    touched: bool,
    /// When the room's temperature next changes, in milliseconds.
    next: u32,
    /// The parts of the screen to draw again.
    stale: Vec<Area>,
    /// How many times the page has been laid out.
    pub layouts: u32,
}

/// `tenths` as a temperature.
fn degrees(before: &str, tenths: i32) -> String {
    let mut s = String::from(before);
    for (n, after) in [(tenths / 100, ""), (tenths / 10 % 10, "."), (tenths % 10, "°")] {
        s.push((b'0' + n as u8) as char);
        s.push_str(after);
    }
    s
}

impl App {
    pub fn new() -> App {
        let mut page = Page::new();
        page.alt[HOME] = true;
        page.layout();
        let mut stale = Vec::with_capacity(8);
        stale.push(SCREEN);
        App {
            page,
            wanted: 43,
            room: 208,
            held: None,
            touched: false,
            next: 3000,
            stale,
            layouts: 1,
        }
    }

    /// The middle of an element, by its id: for tests.
    pub fn middle(&self, id: &str) -> [i32; 2] {
        let node = match id {
            "minus" => MINUS,
            "plus" => PLUS,
            "home" => HOME,
            "away" => AWAY,
            _ => NIGHT,
        };
        let [l, t, r, b] = self.page.area(node).0;
        [(l + r) / 2, (t + b) / 2]
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    /// The front element at a point that has a second set of classes: the buttons, and the chip, which does nothing.
    fn hit(&self, [x, y]: [i32; 2]) -> Option<usize> {
        (0..NODES.len()).rev().find(|&i| {
            let [l, t, r, b] = self.page.area(i).0;
            NODES[i].flag as usize == i && x >= l && y >= t && x < r && y < b
        })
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

    /// Gives an element its second set of classes, or takes them away.
    fn set_alt(&mut self, node: usize, on: bool) {
        if core::mem::replace(&mut self.page.alt[node], on) != on {
            self.redraw(self.page.area(node));
        }
    }

    fn set_text(&mut self, node: usize, text: String) {
        let child = NODES[node].first as usize;
        if self.page.text(child) == text {
            return;
        }
        let before = self.page.areas.clone();
        self.redraw(self.page.area(child));
        self.page.set_text(node, text);
        self.page.layout();
        self.layouts += 1;
        self.redraw(self.page.area(child));
        // And whatever moved to make room.
        for (i, was) in before.iter().enumerate() {
            if *was != self.page.area(i) {
                self.redraw(*was);
                self.redraw(self.page.area(i));
            }
        }
    }

    fn want(&mut self, half_degrees: i32, mode: Option<usize>) {
        self.wanted = half_degrees.clamp(20, 60);
        for (node, _) in MODES {
            self.set_alt(node, Some(node) == mode);
        }
        self.set_text(TEMP, degrees("", self.wanted * 5));
        self.heat();
    }

    fn heat(&mut self) {
        let heating = self.room < self.wanted * 5;
        self.set_alt(CHIP, !heating);
        self.set_text(STATE, String::from(if heating { "Heating" } else { "Idle" }));
        self.set_text(NOW, degrees("Now ", self.room));
    }

    /// What's happened since the last time: where a finger is, and the time in milliseconds.
    pub fn update(&mut self, now: u32, touch: Option<[i32; 2]>) {
        let fresh = touch.is_some() && !self.touched;
        self.touched = touch.is_some();
        let on = touch.and_then(|p| self.hit(p));
        if fresh && let Some(node) = on {
            if let Some((_, wanted)) = MODES.iter().find(|m| m.0 == node) {
                self.want(*wanted, Some(node));
            } else if node == PLUS || node == MINUS {
                self.set_alt(node, true);
                self.step(node);
                self.held = Some((node, now + 500));
            }
        } else if let Some((node, at)) = self.held {
            if on != Some(node) {
                self.set_alt(node, false);
                self.held = None;
            } else if now >= at {
                self.step(node);
                self.held = Some((node, now + 150));
            }
        }
        if now >= self.next {
            self.next = now + 3000;
            let to = self.wanted * 5;
            self.room += (to - self.room).signum();
            self.heat();
        }
    }

    fn step(&mut self, node: usize) {
        self.want(self.wanted + if node == PLUS { 1 } else { -1 }, None);
    }

    /// Draws what changed since the last time, giving each strip of it to the display. `pixels` holds one strip.
    pub fn draw(&mut self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        self.each_stale(|page, area| strips(page, area, pixels, &mut show));
    }

    /// Gives each area that changed since the last time, and the page to draw it from, for a display that takes its strips
    /// some other way than [`App::draw`]'s.
    pub fn each_stale(&mut self, mut draw: impl FnMut(&Page<Ui>, Area)) {
        while let Some(area) = self.stale.pop() {
            draw(&self.page, area);
        }
    }

    pub fn draw_all(&self, pixels: &mut [u16], mut show: impl FnMut(Area, &[u16])) {
        strips(&self.page, SCREEN, pixels, &mut show);
    }

    /// Has the next [`App::draw`] draw all of the page.
    pub fn redraw_all(&mut self) {
        self.redraw(SCREEN);
    }

    pub fn is_stale(&self) -> bool {
        !self.stale.is_empty()
    }
}

impl Default for App {
    fn default() -> App {
        App::new()
    }
}
