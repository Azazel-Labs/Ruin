//! Drives a 7.5 inch, 800 by 480 panel with a UC8179 controller, such as the one in Seeed's XIAO 7.5" ePaper Panel. The
//! commands are the datasheet's, and the values those that Good Display's and Waveshare's own examples use.
//!
//! The controller remembers two pictures, the one that's shown and the one to show, and moves the ink where they differ. In
//! deep sleep it forgets both, so each refresh starts by waking it and sending them again.
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::spi::SpiBus;
use ruin_small::epaper::{Area, Refresh, Sheet};

/// What went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// A pin or the bus.
    Wire,
    /// The panel has been busy for longer than any refresh takes: it isn't connected, say.
    Stuck,
}

/// The panel, on a bus of its own.
pub struct Uc8179<S, O, I, D> {
    pub spi: S,
    pub select: O,
    /// Low while a command is sent, and high for its data.
    pub data: O,
    /// Low resets it.
    pub reset: O,
    /// Low while it's busy.
    pub ready: I,
    pub delay: D,
}

/// The most milliseconds to wait for it. A full refresh takes 4 seconds, and up to 8 in the cold.
const MOST_MS: u32 = 12_000;

mod command {
    pub const PANEL_SETTING: u8 = 0x00;
    pub const POWER_SETTING: u8 = 0x01;
    pub const POWER_OFF: u8 = 0x02;
    pub const POWER_ON: u8 = 0x04;
    pub const BOOSTER: u8 = 0x06;
    pub const DEEP_SLEEP: u8 = 0x07;
    pub const SHOWN: u8 = 0x10;
    pub const REFRESH: u8 = 0x12;
    pub const WANTED: u8 = 0x13;
    pub const INTERVAL: u8 = 0x50;
    pub const TIMING: u8 = 0x60;
    pub const RESOLUTION: u8 = 0x61;
    pub const WINDOW: u8 = 0x90;
    pub const WINDOW_IN: u8 = 0x91;
    pub const TEMPERATURE_FROM: u8 = 0xe0;
    pub const TEMPERATURE: u8 = 0xe5;
}
use command::*;

impl<S: SpiBus, O: OutputPin, I: InputPin, D: DelayNs> Uc8179<S, O, I, D> {
    /// Has the panel show `wanted` instead of `shown`, as a [`Planner`](ruin_small::epaper::Planner) says to, and go back
    /// to deep sleep, where it keeps its picture and uses next to nothing.
    pub fn refresh(&mut self, how: Refresh, shown: &Sheet, wanted: &Sheet) -> Result<(), Error> {
        match how {
            Refresh::None | Refresh::Later(_) => return Ok(()),
            Refresh::Full => {
                self.wake(false)?;
                self.picture(SHOWN, shown, shown.area())?;
                self.picture(WANTED, wanted, wanted.area())?;
            }
            Refresh::Part(area) => {
                self.wake(true)?;
                // Only what's in the window is sent and moved.
                self.window(area)?;
                self.picture(SHOWN, shown, area)?;
                self.picture(WANTED, wanted, area)?;
            }
        }
        self.run(REFRESH)?;
        self.run(POWER_OFF)?;
        // With a word that keeps it from happening by accident.
        self.send(DEEP_SLEEP, &[0xa5])
    }

    /// Resets it, which is the only way out of deep sleep, and turns its power on.
    fn wake(&mut self, quick: bool) -> Result<(), Error> {
        self.reset.set_low().map_err(|_| Error::Wire)?;
        self.delay.delay_ms(10);
        self.reset.set_high().map_err(|_| Error::Wire)?;
        self.delay.delay_ms(10);
        self.wait()?;
        // 20, -20, 15 and -15 volts, which it makes itself, and how gently it starts to.
        self.send(POWER_SETTING, &[0x07, 0x07, 0x3f, 0x3f, 0x09])?;
        self.send(BOOSTER, &[0x17, 0x17, 0x28, 0x17])?;
        // Black and white, with the panel's own waveforms: how to move the ink, by what it was and will be.
        self.send(PANEL_SETTING, &[0x1f])?;
        self.send(
            RESOLUTION,
            &[(800 >> 8) as u8, 800_u16 as u8, (480 >> 8) as u8, 480_u16 as u8],
        )?;
        // 1 is white in both pictures. A full refresh makes the border white, and a quick one leaves it alone.
        self.send(INTERVAL, &[if quick { 0xa9 } else { 0x29 }, 0x07])?;
        self.send(TIMING, &[0x22])?;
        if quick {
            // The quick waveform is stored as the one for 110 degrees, which the panel is told it is.
            self.send(TEMPERATURE_FROM, &[0x02])?;
            self.send(TEMPERATURE, &[110])?;
        }
        self.run(POWER_ON)
    }

    /// Sends a command that takes a while, and waits until it's done.
    fn run(&mut self, command: u8) -> Result<(), Error> {
        self.send(command, &[])?;
        // It says it's busy a moment later.
        self.delay.delay_ms(1);
        self.wait()
    }

    /// Keeps what comes to an area, which starts and ends on whole bytes.
    fn window(&mut self, a: Area) -> Result<(), Error> {
        let [left, right] = [a.x, a.x + a.width - 1].map(|v| (v as u16).to_be_bytes());
        let [top, bottom] = [a.y, a.y + a.height - 1].map(|v| (v as u16).to_be_bytes());
        self.send(WINDOW_IN, &[])?;
        self.send(
            WINDOW,
            &[
                left[0], left[1], right[0], right[1], top[0], top[1], bottom[0], bottom[1], 0x01,
            ],
        )
    }

    fn picture(&mut self, command: u8, sheet: &Sheet, area: Area) -> Result<(), Error> {
        self.send(command, &[])?;
        self.data(sheet.rows(area))
    }

    fn send(&mut self, command: u8, data: &[u8]) -> Result<(), Error> {
        self.data.set_low().map_err(|_| Error::Wire)?;
        self.select.set_low().map_err(|_| Error::Wire)?;
        let sent = self.spi.write(&[command]).and_then(|()| self.spi.flush());
        self.select.set_high().map_err(|_| Error::Wire)?;
        sent.map_err(|_| Error::Wire)?;
        self.data([data])
    }

    fn data<'a>(&mut self, parts: impl IntoIterator<Item = &'a [u8]>) -> Result<(), Error> {
        self.data.set_high().map_err(|_| Error::Wire)?;
        self.select.set_low().map_err(|_| Error::Wire)?;
        let mut sent = Ok(());
        for part in parts.into_iter().filter(|p| !p.is_empty()) {
            sent = sent.and_then(|()| self.spi.write(part));
        }
        let sent = sent.and_then(|()| self.spi.flush());
        self.select.set_high().map_err(|_| Error::Wire)?;
        sent.map_err(|_| Error::Wire)
    }

    fn wait(&mut self) -> Result<(), Error> {
        for _ in 0..MOST_MS / 5 {
            if self.ready.is_high().map_err(|_| Error::Wire)? {
                return Ok(());
            }
            self.delay.delay_ms(5);
        }
        Err(Error::Stuck)
    }
}
