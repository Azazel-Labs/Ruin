//! The thermostat on an ESP32-2432S028R, the "cheap yellow display": an ESP32 with a 320 by 240 ILI9341 display and an
//! XPT2046 touch panel, each on an SPI port of its own.
#![no_std]
#![no_main]
extern crate alloc;

mod display;

use display::{BYTES, Display, bus};
use embedded_hal::spi::SpiBus;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pin, Pull};
use esp_hal::spi::master::Spi;
use esp_hal::time::Instant;
use esp_hal::{Blocking, dma_tx_buffer, main};
use esp_println::println;
use thermostat::app::App;
use thermostat::paint::{H, W};

esp_bootloader_esp_idf::esp_app_desc!();

/// The most memory the app may ask for, and the rows drawn at a time.
const HEAP_SIZE: usize = 24 * 1024;
const ROWS: usize = 8;
/// What the touch panel measures at the page's left and right edges, and at its top and bottom ones: from pressing the
/// buttons on a real one. The serial port says what each touch was measured as.
const EDGES: [[i32; 2]; 2] = [[130, 4000], [250, 4000]];

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    println!("{info}");
    loop {}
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
    let mut display = Display::new(
        Spi::new(p.SPI2, bus(4))
            .expect("SPI")
            .with_sck(p.GPIO14)
            .with_mosi(p.GPIO13)
            .with_miso(p.GPIO12)
            .with_dma(p.DMA_SPI2),
        dma_tx_buffer!(BYTES).expect("memory for a strip"),
        Output::new(p.GPIO15, Level::High, output),
        Output::new(p.GPIO2, Level::High, output),
    );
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
            let at = micros();
            display.finish();
            sending += micros() - at;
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
