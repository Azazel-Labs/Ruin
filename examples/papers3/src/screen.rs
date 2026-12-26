//! Keeps the panel showing what's wanted: frames while something moves, a few more that clear the smear it left, and no
//! power while nothing does. Now and then, when nobody is using it, it flashes.
use crate::epd::{Bus, Epd};
use crate::ink::{DEBT, Ink, Wanted};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// From one frame to the next, in microseconds. Each push lasts as long.
pub const FRAME: u64 = 12_000;
/// How many pushes the dots that moved get once they're there.
const POLISH: u32 = 4;
/// How many pushes each way a flash has, besides what it pays back: twice what it takes.
const FLASH: u32 = 12;
/// A flash that's due waits until nothing has moved for so long.
const REST: u64 = 4_000_000;

/// What [`Screen::update`] did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    /// Nothing: it shows what's wanted, and has no power.
    Nothing,
    /// A frame, which moved the ink in so many rows.
    Frame(usize),
    Flash,
}

pub struct Screen<B, O, D, C> {
    epd: Epd<B, O, D>,
    /// The time, in microseconds.
    clock: C,
    ink: Ink,
    is_on: bool,
    /// Whether the last frame had a push in it, which only the next one ends.
    is_pushed: bool,
    /// When the last frame began, and when something last moved.
    began: u64,
    moved: u64,
    /// How much polish is still to come.
    polish: u32,
    is_flash_due: bool,
}

impl<B: Bus, O: OutputPin, D: DelayNs, C: Fn() -> u64> Screen<B, O, D, C> {
    /// Clears whatever the panel shows with so many flashes: 2 take about half a second.
    pub fn new(epd: Epd<B, O, D>, clock: C, flashes: u32) -> Self {
        let mut screen = Screen {
            epd,
            clock,
            ink: Ink::new(),
            is_on: false,
            is_pushed: false,
            began: 0,
            moved: 0,
            polish: 0,
            is_flash_due: false,
        };
        // With no debts yet, one is as long as it has to be.
        for _ in 0..flashes {
            screen.flash(FLASH);
        }
        screen
    }

    /// Waits until it's time for a frame, and has the power on for it.
    fn next(&mut self) {
        if !self.is_on {
            self.epd.on();
            self.is_on = true;
        }
        while (self.clock)() < self.began + FRAME {
            self.epd.delay.delay_us(5);
        }
        self.began = (self.clock)();
    }

    /// Does what there is to do now, one frame at most, unless it's a flash.
    pub fn update(&mut self, wanted: &Wanted) -> Did {
        if self.ink.is_moving() || wanted.is_fresh() {
            self.next();
            let (mut rows, ink) = (0, &mut self.ink);
            self.epd.frame(|y, out| rows += usize::from(ink.push(y, wanted, out)));
            self.moved = self.began;
            self.is_pushed = rows > 0;
            self.polish = POLISH;
            return Did::Frame(rows);
        }
        if self.polish > 0 {
            self.next();
            self.polish -= 1;
            let (is_last, ink) = (self.polish == 0, &mut self.ink);
            let mut is_due = false;
            self.epd.frame(|y, out| is_due |= ink.polish(y, is_last, out));
            self.is_flash_due |= is_due;
            self.is_pushed = true;
            return Did::Frame(0);
        }
        self.rest();
        if self.is_flash_due && (self.clock)() > self.moved + REST {
            self.flash(FLASH + DEBT);
            return Did::Flash;
        }
        Did::Nothing
    }

    /// Lets go of all the dots, and turns the power off.
    fn rest(&mut self) {
        if self.is_pushed {
            self.next();
            self.epd.frame(|_, out| out.fill(0));
            self.is_pushed = false;
        }
        if self.is_on {
            self.epd.off();
            self.is_on = false;
        }
    }

    /// Turns everything to its negative and back, with so many frames each way.
    fn flash(&mut self, half: u32) {
        for is_away in [true, false] {
            for push in 0..half {
                self.next();
                let ink = &self.ink;
                self.epd.frame(|y, out| ink.flash(y, is_away, push, [FLASH, half], out));
            }
        }
        self.is_pushed = true;
        self.rest();
        self.ink.forgive();
        self.is_flash_due = false;
        self.moved = self.began;
    }
}
