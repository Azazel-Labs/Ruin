//! Works the panel's wires. An ED047TC1 has two long shift registers and nothing else: one picks a row, and the other
//! takes that row's pushes. There's no chip in it that knows what a picture is.
//!
//! The order of things, and how long they take, are what M5Stack's own library does (`Bus_EPD` in M5GFX).
use crate::ink::{BYTES, ROWS};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

/// The eight wires that take a row, with their clock.
pub trait Bus {
    /// Starts sending a row, and doesn't wait for it.
    fn send(&mut self, row: &[u8; BYTES]);
    /// Waits until the last row is sent.
    fn wait(&mut self);
}

/// The panel's wires, by their names in its datasheet.
pub struct Epd<B, O, D> {
    pub bus: B,
    /// Starts at the top row, when it's low.
    pub spv: O,
    /// Goes to the next row, as it rises.
    pub ckv: O,
    /// Lets the row that was sent out onto the dots.
    pub le: O,
    /// Turns the panel's outputs on, and then the power that moves the ink.
    pub oe: O,
    pub power: O,
    pub delay: D,
}

impl<B: Bus, O: OutputPin, D: DelayNs> Epd<B, O, D> {
    /// Sets a wire. The chip's own pins can't fail.
    fn set(pin: &mut O, high: bool) {
        let _ = if high { pin.set_high() } else { pin.set_low() };
    }

    pub fn on(&mut self) {
        Self::set(&mut self.le, false);
        Self::set(&mut self.oe, true);
        self.delay.delay_us(100);
        Self::set(&mut self.power, true);
        self.delay.delay_us(100);
        Self::set(&mut self.spv, true);
        Self::set(&mut self.ckv, true);
        self.delay.delay_ms(1);
    }

    /// Every dot has to be at rest: the last frame must have been one with no pushes.
    pub fn off(&mut self) {
        self.delay.delay_ms(1);
        Self::set(&mut self.power, false);
        self.delay.delay_us(10);
        Self::set(&mut self.oe, false);
        self.delay.delay_us(100);
        Self::set(&mut self.spv, false);
        Self::set(&mut self.ckv, false);
    }

    /// Goes through all the rows once, asking for each one's pushes. A dot is pushed until the next time.
    pub fn frame(&mut self, mut row: impl FnMut(usize, &mut [u8; BYTES])) {
        let mut pushes = [0; BYTES];
        Self::set(&mut self.spv, false);
        self.delay.delay_us(1);
        self.step(3);
        self.delay.delay_us(1);
        Self::set(&mut self.spv, true);
        // The rows it has above the first one that can be seen.
        for _ in 0..3 {
            self.delay.delay_us(3);
            self.step(3);
        }
        row(0, &mut pushes);
        self.bus.send(&pushes);
        for y in 1..ROWS {
            // While the row before it is still on its way.
            row(y, &mut pushes);
            self.show();
            self.bus.send(&pushes);
        }
        self.show();
        // As long as the others had.
        self.delay.delay_us(16);
        Self::set(&mut self.ckv, false);
        self.delay.delay_us(1);
        Self::set(&mut self.ckv, true);
    }

    fn step(&mut self, us: u32) {
        Self::set(&mut self.ckv, false);
        self.delay.delay_us(us);
        Self::set(&mut self.ckv, true);
    }

    /// Goes to the next row, and gives its dots the pushes that were sent.
    fn show(&mut self) {
        self.bus.wait();
        Self::set(&mut self.ckv, false);
        Self::set(&mut self.le, true);
        self.delay.delay_us(1);
        Self::set(&mut self.le, false);
        Self::set(&mut self.ckv, true);
    }
}
