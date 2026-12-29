//! The display. One of the chip's cores does nothing but turn the page's strips and send them, so that there's no gap between
//! them while the other core lays out and draws the next ones.
//!
//! The display shows its lines anew 61 times a second, and they run from the page's top to its bottom, one after another from
//! left to right. So the page goes to it in that order too, in strips that stand upright, and at a moment when the new
//! pixels and the line that's being shown don't pass each other: else half of the old page and half of the new one would
//! be seen for a moment, with a tear between them.
use crate::{COLUMNS, micros, wait};
use alloc::boxed::Box;
use alloc::collections::VecDeque;
use alloc::vec::Vec;
use embedded_hal::spi::SpiBus;
use esp_hal::Blocking;
use esp_hal::dma::DmaTxBuf;
use esp_hal::gpio::Output;
use esp_hal::peripherals::CPU_CTRL;
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config, SpiDma, SpiDmaTransfer};
use esp_hal::system::{CpuControl, Stack};
use esp_hal::time::Rate;
use esp_println::println;
use esp_sync::NonReentrantMutex;
use ruin_small::Area;
use thermostat::app::App;
use thermostat::paint::{Canvas, H, W, draw};

/// The most pixels sent at a time, and their bytes.
const PIXELS: usize = COLUMNS * H as usize;
pub const BYTES: usize = PIXELS * 2;
/// The strips that can be drawn ahead: for as long as the slowest layout takes.
const STRIPS: usize = 5;
/// The memory that those take.
pub const DRAWN_AHEAD: usize = STRIPS * BYTES;

/// What the core that sends is to do next.
enum Job {
    /// Pixels, where they go, and the right side of what they're part of.
    Strip(Area, i32, Vec<u16>),
    /// Another of [`Display::look`]'s ways.
    Look(u8),
    /// The frame that began at this time has no more strips.
    End(u64),
}

struct Shared {
    jobs: VecDeque<Job>,
    /// Memory that nothing waits in.
    free: Vec<Vec<u16>>,
    /// The frames that were sent, and the longest that one took until its last pixel was, in microseconds.
    frames: u32,
    longest: u64,
}

static SHARED: NonReentrantMutex<Shared> = NonReentrantMutex::new(Shared {
    jobs: VecDeque::new(),
    free: Vec::new(),
    frames: 0,
    longest: 0,
});

/// The display, for the core that draws.
pub struct Screen(());

impl Screen {
    /// Gives the display to the other core.
    pub fn start(cores: CPU_CTRL<'static>, mut display: Display) -> Screen {
        SHARED.with(|s| {
            s.jobs.reserve(STRIPS + 8);
            s.free.extend((0..STRIPS).map(|_| Vec::with_capacity(PIXELS)));
        });
        let stack = Box::leak(Box::new(Stack::<4096>::new()));
        let core = CpuControl::new(cores).start_app_core(stack, move || {
            display.start();
            loop {
                match SHARED.with(|s| s.jobs.pop_front()) {
                    Some(Job::Strip(area, to, pixels)) => {
                        display.show(area, to, &pixels);
                        SHARED.with(|s| s.free.push(pixels));
                    }
                    Some(Job::Look(way)) => display.look(way),
                    Some(Job::End(began)) => {
                        display.finish();
                        display.is_new = true;
                        let took = micros() - began;
                        SHARED.with(|s| {
                            s.frames += 1;
                            s.longest = s.longest.max(took);
                        });
                    }
                    None => {}
                }
            }
        });
        // It stops when this is dropped.
        core::mem::forget(core.expect("the other core"));
        Screen(())
    }

    fn give(&mut self, job: Job) {
        SHARED.with(|s| s.jobs.push_back(job));
    }

    /// Draws what changed in the page, and has it sent.
    pub fn draw(&mut self, app: &mut App) {
        app.each_stale(|page, Area([l, t, r, b])| {
            let mut x = l;
            while x < r {
                let area = Area([x, t, (x + COLUMNS as i32).min(r), b]);
                let wide = (area.0[2] - x) as usize;
                let mut pixels = loop {
                    if let Some(pixels) = SHARED.with(|s| s.free.pop()) {
                        break pixels;
                    }
                };
                pixels.resize(wide * (b - t) as usize, 0);
                let mut canvas = Canvas {
                    pixels: &mut pixels,
                    wide,
                    area,
                };
                draw(page, &mut canvas);
                self.give(Job::Strip(area, r, pixels));
                x = area.0[2];
            }
        });
    }

    pub fn look(&mut self, way: u8) {
        self.give(Job::Look(way));
    }

    /// Ends a frame that began at a time.
    pub fn end(&mut self, began: u64) {
        self.give(Job::End(began));
    }

    /// How many frames were sent since the last time, and how long the longest took.
    pub fn frames(&mut self) -> (u32, u64) {
        SHARED.with(|s| (core::mem::take(&mut s.frames), core::mem::take(&mut s.longest)))
    }
}

/// What the display says, where the chip's DMA can write it.
#[repr(align(4))]
struct Answer([u8; 4]);

/// How many lines the ST7789 counts each time, of which it shows 320, and how long each takes, in microseconds.
const LINES: i32 = 333;
const LINE: i32 = 49;
/// How fast each display is sent to, in MHz: 80 divided by a whole number. Both are more than their makers promise. A real
/// board's ST7789 got every pixel right at 80, read back from it, but with specks in the picture, try 40.
const ILI9341: u32 = 40;
const ST7789: u32 = 80;

pub fn bus(mhz: u32) -> Config {
    Config::default()
        .with_frequency(Rate::from_mhz(mhz))
        .with_mode(Mode::_0)
}

/// The port that the display is on, and what it sends from.
enum Port {
    Idle(SpiDma<'static, Blocking>, DmaTxBuf),
    Busy(SpiDmaTransfer<'static, Blocking, DmaTxBuf>),
}

pub struct Display {
    /// Where a strip is turned while the one before is sent.
    spare: Option<DmaTxBuf>,
    /// Always there, but while it goes from one to the other.
    port: Option<Port>,
    select: Output<'static>,
    data: Output<'static>,
    /// Where the pixels sent next would go: the top and bottom of the columns, and the left one.
    next: Option<[i32; 3]>,
    is_ili: bool,
    /// Whether the strip sent next is a frame's first, and when the frame before begins to be shown.
    is_new: bool,
    seen: u64,
}

impl Display {
    pub fn new(
        spi: SpiDma<'static, Blocking>,
        [first, second]: [DmaTxBuf; 2],
        select: Output<'static>,
        data: Output<'static>,
    ) -> Display {
        Display {
            spare: Some(second),
            port: Some(Port::Idle(spi, first)),
            select,
            data,
            next: None,
            is_ili: false,
            is_new: true,
            seen: 0,
        }
    }

    /// The port and its memory, once all that was given to it is sent.
    fn idle(&mut self) -> (SpiDma<'static, Blocking>, DmaTxBuf) {
        match self.port.take().expect("the display's port") {
            Port::Idle(spi, memory) => (spi, memory),
            Port::Busy(sending) => sending.wait(),
        }
    }

    /// Waits until the display has all of its pixels.
    fn finish(&mut self) {
        let (spi, memory) = self.idle();
        self.port = Some(Port::Idle(spi, memory));
    }

    /// A command and its data, then what's done with the port while the display still listens.
    fn send(&mut self, command: u8, data: &[u8], then: impl FnOnce(&mut SpiDma<'static, Blocking>)) {
        let (mut spi, memory) = self.idle();
        self.next = None;
        self.select.set_low();
        self.data.set_low();
        SpiBus::write(&mut spi, &[command]).expect("the display's bus");
        self.data.set_high();
        if !data.is_empty() {
            SpiBus::write(&mut spi, data).expect("the display's bus");
        }
        then(&mut spi);
        self.select.set_high();
        self.port = Some(Port::Idle(spi, memory));
    }

    fn command(&mut self, command: u8, data: &[u8]) {
        self.send(command, data, |_| {});
    }

    fn start(&mut self) {
        // Reset, then wake.
        self.command(0x01, &[]);
        wait(120_000);
        self.command(0x11, &[]);
        wait(120_000);
        // Two bytes a pixel; then on.
        self.command(0x3a, &[0x55]);
        self.look(0);
        self.command(0x29, &[]);
    }

    /// One of four ways to show the page, as these boards don't all have the same display: turned halfway round, and with
    /// each color as its opposite. The ILI9341 and the ST7789 count their rows from different ends.
    fn look(&mut self, way: u8) {
        let ili = self.is_ili9341();
        self.is_ili = ili;
        let turned = way & 2 != 0;
        // Blue first in the panel. Turned, its lines are shown from the other end.
        let rows = match (ili, turned) {
            (true, false) => 0x08,
            (true, true) => 0xd8,
            (false, false) => 0x48,
            (false, true) => 0x98,
        };
        self.command(0x36, &[rows]);
        let opposite = ili == (way & 1 != 0);
        self.command(if opposite { 0x21 } else { 0x20 }, &[]);
        println!("way {way}: ILI9341 {ili}, turned {turned}, opposite colors {opposite}");
    }

    /// Asks the display which it is, slowly, as it answers slower than it listens.
    fn is_ili9341(&mut self) -> bool {
        let mut id = Answer([0; 4]);
        self.send(0xd3, &[], |spi| {
            spi.apply_config(&bus(4)).expect("SPI");
            SpiBus::read(spi, &mut id.0).expect("the display's bus");
        });
        let ili = id.0[2..] == [0x93, 0x41];
        let mhz = if ili { ILI9341 } else { ST7789 };
        self.send(0x00, &[], |spi| spi.apply_config(&bus(mhz)).expect("SPI"));
        ili
    }

    /// The line that the display is showing now, of [`LINES`].
    fn line(&mut self) -> i32 {
        let mut said = Answer([0; 4]);
        self.send(0x45, &[], |spi| {
            spi.apply_config(&bus(4)).expect("SPI");
            SpiBus::read(spi, &mut said.0).expect("the display's bus");
            spi.apply_config(&bus(ST7789)).expect("SPI");
        });
        // After one bit that says nothing.
        ((u32::from_be_bytes(said.0) << 1) >> 16) as i32
    }

    /// Waits until an area can be sent without meeting the line that's shown, which goes over the display again and again.
    fn wait_for_line(&mut self, Area([l, t, r, b]): Area) {
        // How many lines are shown while it's sent.
        let shown = (r - l) * (b - t) * 16 / ST7789 as i32 / LINE;
        // Whether a line is before the column that's sent, or after it, at the first and still at the last.
        let before = |line: i32| line + 3 < l && line + shown + 3 < r;
        let after = |line: i32| line > l + 3 && line + shown > r + 3;
        // Never longer than it takes to show everything twice.
        let began = micros();
        while micros() - began < 35_000 {
            let line = self.line();
            // The next time over, it comes from as far back as there are lines.
            let clear = (before(line) || after(line)) && before(line - LINES);
            // A frame that nobody saw yet is left alone until it has begun to be shown.
            if clear && (!self.is_new || micros() > self.seen) {
                if self.is_new {
                    self.seen = micros() + ((LINES - line) * LINE) as u64;
                    self.is_new = false;
                }
                break;
            }
        }
    }

    /// Starts to send a strip, once the one before is sent. The area it's part of ends at `to`.
    fn show(&mut self, Area([l, t, r, b]): Area, to: i32, pixels: &[u16]) {
        let mut memory = self.spare.take().expect("memory for a strip");
        memory.set_length(pixels.len() * 2);
        // From the top down, a column after another, and of each pixel the high byte first.
        let (wide, tall) = ((r - l) as usize, (b - t) as usize);
        let columns = memory.as_mut_slice().chunks_exact_mut(tall * 2);
        for (x, column) in columns.take(wide).enumerate() {
            let column = column.as_chunks_mut::<2>().0;
            for (to, pixel) in column.iter_mut().zip(pixels[x..].iter().step_by(wide)) {
                *to = pixel.to_be_bytes();
            }
        }
        if self.next != Some([t, b, l]) {
            self.finish();
            if !self.is_ili {
                self.wait_for_line(Area([l, t, to, b]));
            }
            let range = |a: i32, b: i32| {
                let ([a, b], [c, d]) = ((a as u16).to_be_bytes(), (b as u16 - 1).to_be_bytes());
                [a, b, c, d]
            };
            self.command(0x2a, &range(t, b));
            // Up to the last column, so that the pixels right of these can follow them without being announced.
            self.command(0x2b, &range(l, W));
            self.command(0x2c, &[]);
            self.select.set_low();
        }
        let (spi, sent) = self.idle();
        self.spare = Some(sent);
        match spi.write_buffer(memory.len(), memory) {
            Ok(sending) => self.port = Some(Port::Busy(sending)),
            Err((e, ..)) => panic!("the display's bus: {e:?}"),
        }
        self.next = Some([t, b, r]);
    }
}
