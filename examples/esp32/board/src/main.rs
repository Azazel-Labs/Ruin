//! The thermostat on an ESP32-C3, with a 320 by 240 ILI9341 display on SPI and its FT6206 touch panel on I2C.
#![no_std]
#![no_main]
extern crate alloc;

use embedded_hal::spi::SpiBus;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Level, Output, OutputConfig};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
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
        // On its side, blue first in the panel; two bytes a pixel; then on.
        self.send(0x36, [[0x28]]);
        self.send(0x3a, [[0x55]]);
        self.send(0x29, NOTHING);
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

/// Where a finger is. The panel counts from the display's bottom right when it's upright, and the page is on its side.
fn finger(i2c: &mut I2c<'static, Blocking>) -> Option<[i32; 2]> {
    let mut b = [0u8; 5];
    i2c.write_read(0x38u8, &[0x02], &mut b).ok()?;
    if !(1..=2).contains(&(b[0] & 15)) {
        return None;
    }
    let [x, y] = [[b[1], b[2]], [b[3], b[4]]].map(|[h, l]| i32::from(h & 15) << 8 | i32::from(l));
    Some([W - 1 - y, x.min(H - 1)])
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
    let config = SpiConfig::default()
        .with_frequency(Rate::from_mhz(40))
        .with_mode(Mode::_0);
    let mut display = Display {
        spi: Spi::new(p.SPI2, config)
            .expect("SPI")
            .with_sck(p.GPIO6)
            .with_mosi(p.GPIO7),
        select: Output::new(p.GPIO10, Level::High, OutputConfig::default()),
        data: Output::new(p.GPIO3, Level::High, OutputConfig::default()),
    };
    let mut i2c = I2c::new(p.I2C0, I2cConfig::default().with_frequency(Rate::from_khz(400)))
        .expect("I2C")
        .with_sda(p.GPIO4)
        .with_scl(p.GPIO5);
    display.start();

    let began = micros();
    let mut app = App::new();
    println!("page laid out in {} us", micros() - began);
    let mut strip = [0u16; W as usize * ROWS];
    let mut frames = 0u32;
    loop {
        let began = micros();
        let touch = finger(&mut i2c);
        let read = micros();
        app.update((read / 1000) as u32, touch);
        let updated = micros();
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
