//! The thermostat on an ESP32-2432S028R, the "cheap yellow display": an ESP32 with a 320 by 240 ILI9341 display and an
//! XPT2046 touch panel, each on an SPI port of its own.
#![no_std]
#![no_main]
extern crate alloc;

use embedded_hal::spi::SpiBus;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pin, Pull};
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::{Instant, Rate};
use esp_hal::{Blocking, main};
use esp_println::println;
use ruin_small::Area;
use thermostat::app::App;
use thermostat::paint::{H, W};

esp_bootloader_esp_idf::esp_app_desc!();

/// The most memory the app may ask for, and the rows drawn at a time.
const HEAP_SIZE: usize = 24 * 1024;
const ROWS: usize = 16;
/// What the touch panel measures at the page's left and right edges, and at its top and bottom ones: from pressing the
/// buttons on a real one. The serial port says what each touch was measured as.
const EDGES: [[i32; 2]; 2] = [[130, 4000], [250, 4000]];

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    println!("{info}");
    loop {}
}

const NOTHING: [[u8; 0]; 0] = [];

/// Some bytes, and how many of them count.
struct Piece([u8; 64], usize);

impl AsRef<[u8]> for Piece {
    fn as_ref(&self) -> &[u8] {
        &self.0[..self.1]
    }
}

struct Display {
    spi: Spi<'static, Blocking>,
    select: Output<'static>,
    data: Output<'static>,
}

impl Display {
    /// A command, then its data, a piece at a time.
    fn send<T: AsRef<[u8]>>(&mut self, command: u8, data: impl IntoIterator<Item = T>) {
        self.select.set_low();
        self.data.set_low();
        let mut sent = self.spi.write(&[command]).and_then(|()| self.spi.flush());
        self.data.set_high();
        for part in data {
            sent = sent.and_then(|()| self.spi.write(part.as_ref()));
        }
        sent = sent.and_then(|()| self.spi.flush());
        self.select.set_high();
        sent.expect("the display's bus");
    }

    fn start(&mut self) {
        // Reset, then wake.
        self.send(0x01, NOTHING);
        wait(120_000);
        self.send(0x11, NOTHING);
        wait(120_000);
        // Two bytes a pixel; then on.
        self.send(0x3a, [[0x55]]);
        self.look(0);
        self.send(0x29, NOTHING);
    }

    /// One of four ways to show the page, as these boards don't all have the same display: turned halfway round, and with
    /// each color as its opposite. The ILI9341 and the ST7789 count their rows from different ends.
    fn look(&mut self, way: u8) {
        let ili = self.is_ili9341();
        let turned = way & 2 != 0;
        // On its side, blue first in the panel.
        self.send(
            0x36,
            [[match (ili, turned) {
                (true, false) => 0x28,
                (true, true) => 0xe8,
                (false, false) => 0x68,
                (false, true) => 0xa8,
            }]],
        );
        self.send(if ili == (way & 1 != 0) { 0x21 } else { 0x20 }, NOTHING);
        println!(
            "way {way}: ILI9341 {ili}, turned {turned}, opposite colors {}",
            ili == (way & 1 != 0)
        );
    }

    /// Asks the display which it is, slowly, as it answers slower than it listens.
    fn is_ili9341(&mut self) -> bool {
        let mut id = [0; 4];
        self.spi.apply_config(&bus(4)).expect("SPI");
        self.select.set_low();
        self.data.set_low();
        let mut asked = self.spi.write(&[0xd3]).and_then(|()| self.spi.flush());
        self.data.set_high();
        asked = asked.and_then(|()| self.spi.read(&mut id));
        self.select.set_high();
        asked.expect("the display's bus");
        self.spi.apply_config(&bus(40)).expect("SPI");
        println!("the display says it's {id:02x?}");
        id[2..] == [0x93, 0x41]
    }

    fn show(&mut self, Area([l, t, r, b]): Area, pixels: &[u16]) {
        let range = |a: i32, b: i32| {
            let ([a, b], [c, d]) = ((a as u16).to_be_bytes(), (b as u16 - 1).to_be_bytes());
            [a, b, c, d]
        };
        self.send(0x2a, [range(l, r)]);
        self.send(0x2b, [range(t, b)]);
        // High byte first, in pieces as long as what the chip's SPI port holds.
        let parts = pixels.chunks(32).map(|part| {
            let mut bytes = [0; 64];
            for (to, pixel) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(part) {
                *to = pixel.to_be_bytes();
            }
            Piece(bytes, part.len() * 2)
        });
        self.send(0x2c, parts);
    }
}

/// The touch panel: two layers that a finger presses together, and a chip that measures where.
struct Touch {
    spi: Spi<'static, Blocking>,
    select: Output<'static>,
}

impl Touch {
    /// What the chip measures, of 4095.
    fn measure(&mut self, what: u8) -> i32 {
        let mut b = [what, 0, 0];
        self.spi.transfer_in_place(&mut b).expect("the touch panel's bus");
        i32::from(u16::from_be_bytes([b[1], b[2]]) >> 3)
    }

    /// The middle one of three, as a layer takes a moment to settle.
    fn middle(&mut self, what: u8) -> i32 {
        self.measure(what);
        let mut all = [what; 3].map(|what| self.measure(what));
        all.sort_unstable();
        all[1]
    }

    /// Where a finger is: what was measured, and that on the page.
    fn finger(&mut self, turned: bool) -> Option<([i32; 2], [i32; 2])> {
        self.select.set_low();
        let pressed = |t: &mut Touch| t.measure(0xb1) + 4095 - t.measure(0xc1) > 400;
        let before = pressed(self);
        let raw = [self.middle(0x91), self.middle(0xd1)];
        // A finger that's leaving is measured wrong, so it has to be there after, too.
        let after = pressed(self);
        // And off, until the next time.
        self.measure(0xd0);
        self.select.set_high();
        let on = |n: usize, size: i32| ((raw[n] - EDGES[n][0]) * size / (EDGES[n][1] - EDGES[n][0])).clamp(0, size - 1);
        let at = [on(0, W), on(1, H)];
        let at = if turned { [W - 1 - at[0], H - 1 - at[1]] } else { at };
        (before && after).then_some((raw, at))
    }
}

fn bus(mhz: u32) -> SpiConfig {
    SpiConfig::default()
        .with_frequency(Rate::from_mhz(mhz))
        .with_mode(Mode::_0)
}

fn micros() -> u64 {
    Instant::now().duration_since_epoch().as_micros()
}

fn wait(us: u64) {
    let began = micros();
    while micros() - began < us {}
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    esp_alloc::heap_allocator!(size: HEAP_SIZE);
    let output = OutputConfig::default();
    // The light on the back, which would shine in three colors.
    let _light =
        [p.GPIO4.degrade(), p.GPIO16.degrade(), p.GPIO17.degrade()].map(|pin| Output::new(pin, Level::High, output));
    let mut backlight = Output::new(p.GPIO21, Level::Low, output);
    let mut display = Display {
        spi: Spi::new(p.SPI2, bus(40))
            .expect("SPI")
            .with_sck(p.GPIO14)
            .with_mosi(p.GPIO13)
            .with_miso(p.GPIO12),
        select: Output::new(p.GPIO15, Level::High, output),
        data: Output::new(p.GPIO2, Level::High, output),
    };
    let mut touch = Touch {
        spi: Spi::new(p.SPI3, bus(2))
            .expect("SPI")
            .with_sck(p.GPIO25)
            .with_mosi(p.GPIO32)
            .with_miso(p.GPIO39),
        select: Output::new(p.GPIO33, Level::High, output),
    };
    let boot = Input::new(p.GPIO0, InputConfig::default().with_pull(Pull::Up));
    display.start();

    let began = micros();
    let mut app = App::new();
    println!("page laid out in {} us", micros() - began);
    let mut strip = [0u16; W as usize * ROWS];
    let (mut frames, mut touched) = (0u32, false);
    let (mut way, mut was_down) = (0u8, false);
    loop {
        // The button named BOOT goes on to the next way.
        let down = boot.is_low();
        if down && !was_down {
            way = (way + 1) % 4;
            display.look(way);
            app.draw_all(&mut strip, |area, part| display.show(area, part));
        }
        was_down = down;
        let began = micros();
        let finger = touch.finger(way & 2 != 0);
        let read = micros();
        app.update((read / 1000) as u32, finger.map(|f| f.1));
        let updated = micros();
        if let Some((raw, at)) = finger.filter(|_| !touched) {
            println!("finger at {at:?}, measured as {raw:?}");
        }
        touched = finger.is_some();
        if app.is_stale() {
            let (mut sending, mut pixels) = (0, 0);
            app.draw(&mut strip, |area, part| {
                let at = micros();
                pixels += part.len();
                display.show(area, part);
                sending += micros() - at;
            });
            let all = micros() - updated;
            frames += 1;
            backlight.set_high();
            println!(
                "frame {frames}: update {} us, draw {} us, send {sending} us, {pixels} pixels; heap {} bytes",
                updated - read,
                all - sending,
                esp_alloc::HEAP.used(),
            );
        }
        // Fifty times a second.
        while micros() - began < 20_000 {}
    }
}
