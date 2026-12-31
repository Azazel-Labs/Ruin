//! The tea timer on a Raspberry Pi Pico, with Pimoroni's Pico Display Pack 2.0 on it: a 320 by 240 ST7789 display on SPI,
//! four buttons and a light.
#![no_std]
#![no_main]
extern crate alloc;

use alloc::string::String;
use core::mem::swap;
use embassy_executor::Spawner;
use embassy_futures::join::join;
use embassy_rp::gpio::{Input, Level, Output, Pull};
use embassy_rp::peripherals::{DMA_CH0, SPI0};
use embassy_rp::spi::{self, Spi};
use embassy_rp::uart::{self, UartTx};
use embassy_rp::{bind_interrupts, dma};
use embassy_time::{Duration, Instant, Ticker, Timer};
use ruin_small::Area;
use tea_timer::app::{App, number};
use tea_timer::paint::{Canvas, Processor, W, draw};

/// The most memory the app may ask for, and the rows drawn at a time.
#[global_allocator]
static HEAP: emballoc::Allocator<{ 32 * 1024 }> = emballoc::Allocator::new();
const ROWS: usize = 16;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}

bind_interrupts!(struct Interrupts {
    DMA_IRQ_0 => dma::InterruptHandler<DMA_CH0>;
});

struct Display {
    spi: Spi<'static, SPI0, spi::Async>,
    select: Output<'static>,
    data: Output<'static>,
}

impl Display {
    fn send(&mut self, bytes: &[u8]) {
        // On this chip it can't fail: the error has no kinds.
        _ = self.spi.blocking_write(bytes);
    }

    fn command(&mut self, command: u8, data: &[u8]) {
        self.data.set_low();
        self.select.set_low();
        self.send(&[command]);
        self.data.set_high();
        self.send(data);
        self.select.set_high();
    }

    async fn start(&mut self) {
        // Reset, then wake.
        self.command(0x01, &[]);
        Timer::after_millis(150).await;
        self.command(0x11, &[]);
        Timer::after_millis(120).await;
        // Two bytes a pixel; on its side, with the buttons A and B on the left; and this kind of panel is inverted.
        self.command(0x3a, &[0x55]);
        self.command(0x36, &[0x70]);
        self.command(0x21, &[]);
    }

    /// Says where the pixels that come next go.
    fn open(&mut self, Area([l, t, r, b]): Area) {
        let range = |a: i32, b: i32| {
            let ([a, b], [c, d]) = ((a as u16).to_be_bytes(), (b as u16 - 1).to_be_bytes());
            [a, b, c, d]
        };
        self.command(0x2a, &range(l, r));
        self.command(0x2b, &range(t, b));
        self.command(0x2c, &[]);
    }

    /// Sends pixels, whose high bytes are first. The chip does that by itself, and the program can go on meanwhile.
    async fn show(&mut self, pixels: &[u16]) {
        if !pixels.is_empty() {
            self.select.set_low();
            // It can't fail either.
            _ = self.spi.write(bytemuck::cast_slice(pixels)).await;
            self.select.set_high();
        }
    }
}

/// Draws what changed since the last time, and sends each strip of it while the next one is drawn. It says how many pixels
/// those were.
async fn show(app: &mut App, display: &mut Display, strips: &mut [[u16; W as usize * ROWS]; 2]) -> usize {
    let [mut drawing, mut sending] = strips.each_mut();
    // How many pixels there are in the strip that's to be sent, and in all.
    let (mut ready, mut all) = (0, 0);
    while let Some((page, area)) = app.next_stale() {
        let mut first = true;
        for strip in area.rows(ROWS as i32) {
            let next = async {
                let mut canvas = Canvas::new(drawing, strip);
                draw(page, &mut canvas, &mut Processor);
                for pixel in &mut *canvas.pixels {
                    *pixel = pixel.to_be();
                }
                canvas.pixels.len()
            };
            (_, ready) = join(display.show(&sending[..ready]), next).await;
            // The strips after an area's first go right below it.
            if core::mem::take(&mut first) {
                display.open(area);
            }
            swap(&mut drawing, &mut sending);
            all += ready;
        }
    }
    display.show(&sending[..ready]).await;
    all
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    // What it says about each frame, on GP0, for a debug probe.
    let mut config = uart::Config::default();
    config.baudrate = 921_600;
    let mut serial = UartTx::new_blocking(p.UART0, p.PIN_0, config);
    let mut config = spi::Config::default();
    config.frequency = 62_500_000;
    let mut display = Display {
        spi: Spi::new_txonly(p.SPI0, p.PIN_18, p.PIN_19, p.DMA_CH0, Interrupts, config),
        select: Output::new(p.PIN_17, Level::High),
        data: Output::new(p.PIN_16, Level::High),
    };
    let mut backlight = Output::new(p.PIN_20, Level::Low);
    let keys = [
        Input::new(p.PIN_12, Pull::Up),
        Input::new(p.PIN_13, Pull::Up),
        Input::new(p.PIN_14, Pull::Up),
        Input::new(p.PIN_15, Pull::Up),
    ];
    // Lit when they're low.
    let mut lights = [
        Output::new(p.PIN_6, Level::High),
        Output::new(p.PIN_7, Level::High),
        Output::new(p.PIN_8, Level::High),
    ];
    display.start().await;

    let mut app = App::new();
    let mut strips = [[0; W as usize * ROWS]; 2];
    let mut frames = 0u32;
    // Fifty times a second: often enough to miss no press, and too seldom to see a button bounce.
    let mut ticks = Ticker::every(Duration::from_millis(20));
    loop {
        let began = Instant::now();
        app.update(began.as_millis() as u32, [0, 1, 2, 3].map(|i| keys[i].is_low()));
        for (light, on) in lights.iter_mut().zip(app.light(began.as_millis() as u32)) {
            light.set_level(if on { Level::Low } else { Level::High });
        }
        if app.is_stale() {
            let updated = Instant::now();
            let pixels = show(&mut app, &mut display, &mut strips).await;
            let showing = updated.elapsed();
            frames += 1;
            if frames == 1 {
                // Nobody sees what was in the display's memory before.
                display.command(0x29, &[]);
                backlight.set_high();
            }
            // `writeln!` would do, but takes 2 KB of the program.
            let mut line = String::new();
            for (words, n) in [
                ("frame ", frames),
                (": update ", (updated - began).as_micros() as u32),
                (" us, draw and send ", showing.as_micros() as u32),
                (" us, ", pixels as u32),
            ] {
                line.push_str(words);
                number(&mut line, n);
            }
            line.push_str(" pixels\n");
            // It can't fail either.
            _ = serial.blocking_write(line.as_bytes());
        }
        // Until then the chip sleeps.
        ticks.next().await;
    }
}
