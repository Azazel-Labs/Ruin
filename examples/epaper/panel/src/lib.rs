//! A pretend 7.5 inch panel, to run a driver against with nothing plugged in. It takes the UC8179's commands from its
//! wires, as the datasheet has them, and moves each dot of ink as a refresh would: a full one flashes for 3.5 seconds, and
//! a quick one takes 0.43, moves only the dots that differ between the two pictures it was sent, and leaves a ghost.
//!
//! It's as strict as the datasheet, and panics where a real panel would do nothing, or something odd: a command while it's
//! busy, asleep or without power, a window that doesn't start on a byte, or a picture that isn't all there.
//!
//! How long things take is from the maker, and from what others measured. How the ink moves on its way, and how much of a
//! ghost it leaves, is a guess that looks about right.
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{ErrorType as PinError, InputPin, OutputPin};
use embedded_hal::spi::{ErrorType as SpiError, SpiBus};
use std::cell::RefCell;
use std::convert::Infallible;
use std::rc::Rc;

pub const W: usize = 800;
pub const H: usize = 480;
const ROW: usize = W / 8;

/// How long each kind of refresh takes, in microseconds.
const FULL: u64 = 3_500_000;
const QUICK: u64 = 430_000;
/// How long it's still not busy after it's told to refresh.
const LATE: u64 = 200;
/// How much of what a dot was is left after a quick refresh moved it.
const GHOST: f32 = 0.08;
/// Black and white, as the ink really looks.
const DARK: [f32; 3] = [44.0, 44.0, 47.0];
const LIGHT: [f32; 3] = [229.0, 228.0, 221.0];

/// A refresh the panel has done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Done {
    pub is_quick: bool,
    /// Left, top, right and bottom of its window, in dots.
    pub window: [usize; 4],
    /// How many dots it moved.
    pub moved: usize,
}

struct Refresh {
    from: u64,
    is_quick: bool,
    /// The ink as it was.
    ink: Vec<f32>,
}

struct Model {
    /// Microseconds since it was plugged in.
    now: u64,
    busy: Option<[u64; 2]>,
    /// Each dot, from 0 for black to 1 for white.
    ink: Vec<f32>,
    /// The two pictures it's sent, 1 for white: what it shows, and what it's to show. And how much of each has come.
    pictures: [Vec<u8>; 2],
    come: [usize; 2],
    refresh: Option<Refresh>,
    done: Vec<Done>,
    is_reset: bool,
    is_asleep: bool,
    is_on: bool,
    is_set_up: bool,
    is_quick: [bool; 2],
    window: Option<[usize; 4]>,
    /// The command it's taking data for, and that data.
    command: u8,
    data: Vec<u8>,
    selected: bool,
    data_wire: bool,
    /// Pictures of the panel, so many microseconds apart while it refreshes, if asked for.
    film: Option<(u64, Vec<Vec<u8>>)>,
}

impl Model {
    fn command(&mut self, command: u8) {
        assert!(!self.is_reset, "command {command:#04x} while it's held in reset");
        assert!(
            !self.is_asleep,
            "command {command:#04x} in deep sleep, which only a reset ends"
        );
        assert!(self.busy.is_none(), "command {command:#04x} while it's busy");
        assert!(
            self.command != 0x90 || self.data.len() == 9,
            "a window of {} bytes, not 9",
            self.data.len()
        );
        self.command = command;
        self.data.clear();
        match command {
            // What it's set up with, checked as it comes.
            0x00 | 0x01 | 0x06 | 0x50 | 0x60 | 0x61 | 0xe0 | 0xe5 | 0x07 | 0x90 => {}
            0x02 => {
                self.is_on = false;
                self.wait(40_000);
            }
            0x04 => {
                self.is_on = true;
                self.wait(130_000);
            }
            0x10 => self.come[0] = 0,
            0x13 => self.come[1] = 0,
            0x12 => self.start(),
            0x91 => self.window = Some([0, 0, W, H]),
            0x92 => self.window = None,
            _ => panic!("command {command:#04x}, which this panel doesn't know"),
        }
    }

    fn wait(&mut self, time: u64) {
        self.busy = Some([self.now, self.now + time]);
    }

    fn take(&mut self, byte: u8) {
        assert!(!self.is_asleep && !self.is_reset, "data while it's asleep");
        if let 0x10 | 0x13 = self.command {
            let which = usize::from(self.command == 0x13);
            let [l, t, r, b] = self.window.unwrap_or([0, 0, W, H]);
            let (wide, at) = ((r - l) / 8, self.come[which]);
            assert!(at < wide * (b - t), "more of a picture than its window has room for");
            self.pictures[which][(t + at / wide) * ROW + l / 8 + at % wide] = byte;
            self.come[which] += 1;
            return;
        }
        self.data.push(byte);
        match (self.command, self.data.as_slice()) {
            (0x00, [setting]) => assert_eq!(*setting, 0x1f, "black and white, with its own waveforms"),
            (0x61, all @ [_, _, _, _]) => {
                assert_eq!(all, [0x03, 0x20, 0x01, 0xe0], "its size");
                self.is_set_up = true;
            }
            (0x50, [first]) => assert_eq!(first & 0x33, 0x21, "1 as white, in both pictures"),
            (0xe0, [from]) => self.is_quick[0] = *from == 0x02,
            (0xe5, [degrees]) => self.is_quick[1] = *degrees == 110,
            (0x07, [word]) => {
                assert_eq!(*word, 0xa5, "the word that goes with deep sleep");
                assert!(!self.is_on, "deep sleep before its power is off");
                self.is_asleep = true;
            }
            (0x90, d @ [_, _, _, _, _, _, _, _, _]) => {
                assert!(self.window.is_some(), "a window without telling it to use one");
                let [l, r, t, b] = [0, 2, 4, 6].map(|i| usize::from(d[i]) << 8 | usize::from(d[i + 1]));
                assert!(l % 8 == 0 && r % 8 == 7, "a window from {l} to {r}, not whole bytes");
                assert!(l < r && t <= b && r < W && b < H, "a window off the panel");
                self.window = Some([l, t, r + 1, b + 1]);
            }
            _ => assert!(self.data.len() < 10, "too much data for {:#04x}", self.command),
        }
    }

    fn start(&mut self) {
        assert!(
            self.is_on && self.is_set_up,
            "a refresh before it's set up and its power on"
        );
        let window @ [l, t, r, b] = self.window.unwrap_or([0, 0, W, H]);
        let whole = (r - l) / 8 * (b - t);
        assert_eq!(self.come, [whole; 2], "a refresh with part of a picture missing");
        let is_quick = self.is_quick == [true; 2];
        assert!(is_quick || self.window.is_none(), "a full refresh of only a part");
        self.wait(if is_quick { QUICK } else { FULL });
        self.refresh = Some(Refresh {
            from: self.now,
            is_quick,
            ink: self.ink.clone(),
        });
        let moved = (0..W * H).filter(|&i| {
            let inside = (l..r).contains(&(i % W)) && (t..b).contains(&(i / W));
            !is_quick || inside && self.dot(0, i) != self.dot(1, i)
        });
        self.done.push(Done {
            is_quick,
            window,
            moved: moved.count(),
        });
    }

    fn dot(&self, picture: usize, i: usize) -> bool {
        self.pictures[picture][i / 8] & 0x80 >> (i % 8) != 0
    }

    /// The ink some of the way, from 0 to 1, through the refresh.
    fn moved(&self, part: f32) -> Vec<f32> {
        let r = self.refresh.as_ref().expect("a refresh");
        let [left, top, right, bottom] = self.done.last().expect("a refresh").window;
        // Slow at first, and slow to get all the way.
        let ease = |t: f32| t * t * (3.0 - 2.0 * t);
        let mut ink = r.ink.clone();
        for (i, dot) in ink.iter_mut().enumerate() {
            let to = f32::from(u8::from(self.dot(1, i)));
            if r.is_quick {
                let inside = (left..right).contains(&(i % W)) && (top..bottom).contains(&(i / W));
                if inside && self.dot(0, i) != self.dot(1, i) {
                    *dot += (to + (*dot - to) * GHOST - *dot) * ease(part);
                }
                continue;
            }
            // The other way round, then black, white, black, and what it's to be.
            let steps = [1.0 - to, 0.0, 1.0, 0.0, to];
            let at = (part * 5.0).min(4.999);
            let step = at as usize;
            let before = if step == 0 { *dot } else { steps[step - 1] };
            *dot = before + (steps[step] - before) * ease((at.fract() * 1.6).min(1.0));
        }
        ink
    }

    fn pass(&mut self, time: u64) {
        let to = self.now + time;
        while let Some([from, until]) = self.busy {
            if let Some((every, _)) = &self.film
                && let Some(r) = &self.refresh
            {
                let every = *every;
                let mut at = r.from + (self.now - r.from) / every * every + every;
                while at <= to.min(until) {
                    let ink = self.moved((at - from) as f32 / (until - from) as f32);
                    self.film.as_mut().expect("a film").1.push(picture(&ink));
                    at += every;
                }
            }
            if to < until {
                break;
            }
            self.now = until;
            self.busy = None;
            if self.refresh.is_some() {
                self.ink = self.moved(1.0);
                self.refresh = None;
            }
        }
        self.now = to;
    }
}

/// Ink as red, green and blue.
fn picture(ink: &[f32]) -> Vec<u8> {
    let color = |v: f32| [0, 1, 2].map(|i| (DARK[i] + (LIGHT[i] - DARK[i]) * v).round() as u8);
    ink.iter().flat_map(|&v| color(v)).collect()
}

/// The panel. Its wires are given to a driver, and it stays here to be looked at.
pub struct Panel(Rc<RefCell<Model>>);

/// An end of one of its wires.
pub struct Wire(Rc<RefCell<Model>>, Kind);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Spi,
    Select,
    Data,
    Reset,
    Ready,
    Delay,
}

/// Its wires, by the names a driver has for them.
pub struct Wires {
    pub spi: Wire,
    pub select: Wire,
    pub data: Wire,
    pub reset: Wire,
    pub ready: Wire,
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
        let stripe = |i: usize| {
            if ((i % W + i / W) / 40).is_multiple_of(2) {
                0.2
            } else {
                0.8
            }
        };
        Panel(Rc::new(RefCell::new(Model {
            now: 0,
            busy: None,
            ink: (0..W * H).map(stripe).collect(),
            pictures: [vec![0; ROW * H], vec![0; ROW * H]],
            come: [0; 2],
            refresh: None,
            done: Vec::new(),
            is_reset: false,
            is_asleep: false,
            is_on: false,
            is_set_up: false,
            is_quick: [false; 2],
            window: None,
            command: 0x92,
            data: Vec::new(),
            selected: false,
            data_wire: false,
            film: None,
        })))
    }

    pub fn wires(&self) -> Wires {
        let wire = |kind| Wire(self.0.clone(), kind);
        Wires {
            spi: wire(Kind::Spi),
            select: wire(Kind::Select),
            data: wire(Kind::Data),
            reset: wire(Kind::Reset),
            ready: wire(Kind::Ready),
            delay: wire(Kind::Delay),
        }
    }

    /// What's on it, as red, green and blue, 800 by 480.
    pub fn picture(&self) -> Vec<u8> {
        picture(&self.0.borrow().ink)
    }

    /// Whether each dot is nearer white than black, packed as a picture sent to it is.
    pub fn reads(&self) -> Vec<u8> {
        let model = self.0.borrow();
        let byte = |dots: &[f32]| dots.iter().fold(0, |b, v| b << 1 | u8::from(*v > 0.5));
        model.ink.chunks(8).map(byte).collect()
    }

    /// How far the dot that's furthest from all black or all white is from it, of 1.
    pub fn worst_ghost(&self) -> f32 {
        let model = self.0.borrow();
        model.ink.iter().map(|v| v.min(1.0 - v)).fold(0.0, f32::max)
    }

    /// The refreshes since the last time it was asked.
    pub fn done(&self) -> Vec<Done> {
        std::mem::take(&mut self.0.borrow_mut().done)
    }

    pub fn is_asleep(&self) -> bool {
        self.0.borrow().is_asleep
    }

    /// Pictures of it, one each `every` microseconds while it refreshes, since the last time this was called.
    pub fn film(&self, every: u64) -> Vec<Vec<u8>> {
        let mut model = self.0.borrow_mut();
        model.film.replace((every, Vec::new())).map_or(Vec::new(), |f| f.1)
    }
}

impl SpiError for Wire {
    type Error = Infallible;
}
impl PinError for Wire {
    type Error = Infallible;
}

impl SpiBus for Wire {
    fn write(&mut self, words: &[u8]) -> Result<(), Infallible> {
        assert!(self.1 == Kind::Spi);
        let mut model = self.0.borrow_mut();
        assert!(model.selected, "bytes to a panel that isn't selected");
        for byte in words {
            if model.data_wire {
                model.take(*byte);
            } else {
                model.command(*byte);
            }
        }
        // At 10 million bits a second.
        model.pass(words.len() as u64 * 8 / 10);
        Ok(())
    }
    fn flush(&mut self) -> Result<(), Infallible> {
        Ok(())
    }
    fn read(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
        panic!("nothing is read from it")
    }
    fn transfer(&mut self, _: &mut [u8], _: &[u8]) -> Result<(), Infallible> {
        panic!("nothing is read from it")
    }
    fn transfer_in_place(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
        panic!("nothing is read from it")
    }
}

impl OutputPin for Wire {
    fn set_low(&mut self) -> Result<(), Infallible> {
        let mut model = self.0.borrow_mut();
        match self.1 {
            Kind::Select => model.selected = true,
            Kind::Data => model.data_wire = false,
            Kind::Reset => model.is_reset = true,
            _ => panic!("not a wire to set"),
        }
        Ok(())
    }
    fn set_high(&mut self) -> Result<(), Infallible> {
        let mut model = self.0.borrow_mut();
        match self.1 {
            Kind::Select => model.selected = false,
            Kind::Data => model.data_wire = true,
            Kind::Reset => {
                // It wakes knowing nothing, but the ink is where it was.
                model.is_reset = false;
                model.is_asleep = false;
                model.is_on = false;
                model.is_set_up = false;
                model.is_quick = [false; 2];
                model.window = None;
                model.come = [0; 2];
                model.pictures.iter_mut().for_each(|p| p.fill(0));
                model.command = 0x92;
            }
            _ => panic!("not a wire to set"),
        }
        Ok(())
    }
}

impl InputPin for Wire {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        assert!(self.1 == Kind::Ready);
        let model = self.0.borrow();
        Ok(model.busy.is_none_or(|[from, _]| model.now < from + LATE))
    }
    fn is_low(&mut self) -> Result<bool, Infallible> {
        self.is_high().map(|high| !high)
    }
}

impl DelayNs for Wire {
    fn delay_ns(&mut self, ns: u32) {
        self.0.borrow_mut().pass(u64::from(ns).div_ceil(1000));
    }
}
