//! A pretend PaperS3 screen, to run a driver against with nothing plugged in: an ED047TC1, which is two shift registers
//! and a layer of ink. It takes what's on its wires, and each dot of ink moves for as long as it's pushed, and stops where
//! it's left. So a picture shows only if every row got the right pushes at the right time.
//!
//! It panics where a real one would show something odd, or wear out: a row let out before all of it has come, a push that
//! goes on because no frame came after it, power that goes while a dot is pushed, or a dot that has been pushed one way far
//! more than the other.
//!
//! What the wires do is from M5Stack's own library. How the ink moves is a guess: towards where it's pushed, fast at first
//! and then ever slower, so that 72 ms gets it 95% of the way. That, and turning round halfway, is what leaves ghosts.
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{ErrorType, OutputPin};
use std::cell::RefCell;
use std::convert::Infallible;
use std::rc::Rc;

/// The panel on its side, and the bytes a row takes, with those that fall off its end.
pub const W: usize = 960;
pub const H: usize = 540;
const ROW: usize = W / 4 + 8;

/// The time in which the ink goes 63% of the way that's left, in microseconds.
const SLOWNESS: f32 = 24_000.0;
/// The bus's speed, in bytes a microsecond.
const SPEED: u64 = 16;
/// How many rows it has above the first one that can be seen.
const ABOVE: isize = 3;
/// The longest that a dot may be pushed after its frame, and how much more one way than the other, in microseconds.
const LONGEST: u64 = 20_000;
const ONE_WAY: f32 = 450_000.0;
/// Black and white, as the ink really looks.
const DARK: [f32; 3] = [52.0, 52.0, 54.0];
const LIGHT: [f32; 3] = [216.0, 216.0, 208.0];

struct Row {
    /// Each dot, from 0 for black to 1 for white.
    ink: Vec<f32>,
    /// How long each has been pushed towards white, less how long towards black.
    pushed: Vec<f32>,
    /// The pushes its dots hold since a time: what the row was last given.
    held: Vec<u8>,
    is_held: bool,
    since: u64,
}

struct Model {
    /// Microseconds, in thousandths.
    now: u64,
    rows: Vec<Row>,
    /// What's in the shift register, when all of it will have come, and what's been let out of it.
    sent: Vec<u8>,
    come: u64,
    out: Vec<u8>,
    /// The row that's picked, if any. The one after `ABOVE` is the first.
    row: Option<isize>,
    spv: bool,
    ckv: bool,
    le: bool,
    oe: bool,
    power: bool,
    frames: usize,
}

impl Row {
    /// Moves its ink up to a time.
    fn pass(&mut self, now: u64) {
        let us = (now - self.since) as f32 / 1000.0;
        self.since = now;
        if !self.is_held {
            return;
        }
        assert!(
            us < LONGEST as f32,
            "dots that were pushed for {us} us, with no frame to stop them"
        );
        let left = (-us / SLOWNESS).exp();
        for (four, held) in self.held[..W / 4].iter().enumerate() {
            if *held == 0 {
                continue;
            }
            for i in 0..4 {
                let to = match held >> (6 - 2 * i) & 3 {
                    0 => continue,
                    1 => 0.0,
                    2 => 1.0,
                    _ => panic!("a push both ways"),
                };
                let at = four * 4 + i;
                self.ink[at] = to + (self.ink[at] - to) * left;
                self.pushed[at] += if to == 1.0 { us } else { -us };
                assert!(self.pushed[at].abs() < ONE_WAY, "a dot pushed one way too often");
            }
        }
    }
}

impl Model {
    fn us(&self) -> u64 {
        self.now / 1000
    }

    /// The clock that picks the rows rises.
    fn step(&mut self) {
        if !self.spv {
            self.row = Some(0);
            self.frames += 1;
            return;
        }
        let Some(row) = &mut self.row else {
            return;
        };
        *row += 1;
        let y = *row - ABOVE - 1;
        if let Some(row) = usize::try_from(y).ok().and_then(|y| self.rows.get_mut(y)) {
            assert!(self.oe && self.power, "a row with no power");
            assert!(!self.le, "a row that's picked while it's still being let out");
            row.pass(self.now);
            row.held.copy_from_slice(&self.out);
            row.is_held = self.out.iter().any(|b| *b != 0);
        }
    }

    fn set(&mut self, wire: Kind, high: bool) {
        match wire {
            Kind::Spv => self.spv = high,
            Kind::Ckv => {
                if high && !self.ckv && self.power {
                    self.step();
                }
                self.ckv = high;
            }
            Kind::Le => {
                if high && !self.le {
                    assert!(self.now >= self.come, "a row that's let out before all of it has come");
                    assert!(!self.ckv, "a row that's let out onto the one before it");
                    self.out.copy_from_slice(&self.sent);
                }
                self.le = high;
            }
            Kind::Oe => {
                assert!(high || !self.power, "the outputs go off before the power");
                self.oe = high;
            }
            Kind::Power => {
                assert!(!high || self.oe, "the power comes on before the outputs");
                let is_held = self.rows.iter().any(|r| r.is_held);
                assert!(high || !is_held, "the power goes while dots are pushed");
                self.power = high;
            }
            Kind::Bus | Kind::Delay => panic!("not a wire to set"),
        }
    }
}

/// The screen. Its wires are given to a driver, and it stays here to be looked at.
#[derive(Clone)]
pub struct Panel(Rc<RefCell<Model>>);

/// An end of one of its wires, or the bus's eight, or a clock.
pub struct Wire(Rc<RefCell<Model>>, Kind);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Bus,
    Spv,
    Ckv,
    Le,
    Oe,
    Power,
    Delay,
}

/// Its wires, by the names a driver has for them.
pub struct Wires {
    pub bus: Wire,
    pub spv: Wire,
    pub ckv: Wire,
    pub le: Wire,
    pub oe: Wire,
    pub power: Wire,
    pub delay: Wire,
}

impl Default for Panel {
    fn default() -> Panel {
        Panel::new()
    }
}

impl Panel {
    /// Fresh from its box, with whatever it showed last still on it: here, stripes.
    pub fn new() -> Panel {
        let row = |y: usize| Row {
            ink: (0..W)
                .map(|x| if ((x + y) / 40).is_multiple_of(2) { 0.2 } else { 0.8 })
                .collect(),
            pushed: vec![0.0; W],
            held: vec![0; ROW],
            is_held: false,
            since: 0,
        };
        Panel(Rc::new(RefCell::new(Model {
            now: 0,
            rows: (0..H).map(row).collect(),
            sent: vec![0; ROW],
            come: 0,
            out: vec![0; ROW],
            row: None,
            spv: false,
            ckv: false,
            le: false,
            oe: false,
            power: false,
            frames: 0,
        })))
    }

    pub fn wires(&self) -> Wires {
        let wire = |kind| Wire(self.0.clone(), kind);
        Wires {
            bus: wire(Kind::Bus),
            spv: wire(Kind::Spv),
            ckv: wire(Kind::Ckv),
            le: wire(Kind::Le),
            oe: wire(Kind::Oe),
            power: wire(Kind::Power),
            delay: wire(Kind::Delay),
        }
    }

    /// The time, in microseconds.
    pub fn now(&self) -> u64 {
        self.0.borrow().us()
    }

    pub fn is_on(&self) -> bool {
        self.0.borrow().power
    }

    /// The frames since the last time it was asked.
    pub fn frames(&self) -> usize {
        std::mem::take(&mut self.0.borrow_mut().frames)
    }

    /// Each dot from 0 for black to 1 for white, with the page upright, 540 by 960.
    pub fn ink(&self) -> Vec<f32> {
        let model = self.0.borrow();
        let line = |y: usize| model.rows.iter().rev().map(move |r| r.ink[y]);
        (0..W).flat_map(line).collect()
    }

    /// The most that any dot has been pushed towards white more than towards black since it was new, and the most the
    /// other way, in microseconds.
    pub fn one_way(&self) -> [f32; 2] {
        let model = self.0.borrow();
        let all = || model.rows.iter().flat_map(|r| &r.pushed);
        [all().copied().fold(0.0, f32::max), all().copied().fold(0.0, f32::min)]
    }
}

/// Ink as red, green and blue.
pub fn picture(ink: &[f32]) -> Vec<u8> {
    let color = |v: f32| [0, 1, 2].map(|i| (DARK[i] + (LIGHT[i] - DARK[i]) * v).round() as u8);
    ink.iter().flat_map(|&v| color(v)).collect()
}

impl Wire {
    /// The bus starts to send a row.
    pub fn send(&mut self, row: &[u8]) {
        assert!(self.1 == Kind::Bus);
        let mut model = self.0.borrow_mut();
        assert_eq!(row.len(), ROW, "a row of the wrong length");
        assert!(
            model.now >= model.come,
            "a row that's sent before the last one has come"
        );
        assert!(!model.le, "a row that's sent while the last one is let out");
        model.sent.copy_from_slice(row);
        model.come = model.now + row.len() as u64 * 1000 / SPEED;
    }

    /// Time goes on until the row has come.
    pub fn wait(&mut self) {
        let mut model = self.0.borrow_mut();
        model.now = model.now.max(model.come);
    }
}

impl ErrorType for Wire {
    type Error = Infallible;
}

impl OutputPin for Wire {
    fn set_low(&mut self) -> Result<(), Infallible> {
        self.0.borrow_mut().set(self.1, false);
        Ok(())
    }
    fn set_high(&mut self) -> Result<(), Infallible> {
        self.0.borrow_mut().set(self.1, true);
        Ok(())
    }
}

impl DelayNs for Wire {
    fn delay_ns(&mut self, ns: u32) {
        assert!(self.1 == Kind::Delay);
        self.0.borrow_mut().now += u64::from(ns);
    }
}
