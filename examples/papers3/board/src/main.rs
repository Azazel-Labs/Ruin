//! The shopping list on the M5Stack PaperS3: an ESP32-S3, whose LCD port works the 960 by 540 panel's wires, and a GT911
//! touch panel on I2C.
//!
//! One core has the panel, and does nothing but push ink. The other looks where the finger is and draws the page.
#![no_std]
#![no_main]
extern crate alloc;

use alloc::boxed::Box;
use core::sync::atomic::{AtomicBool, Ordering};
use esp_hal::Blocking;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::dma::DmaTxBuf;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig, Pull};
use esp_hal::i2c::master::{Config as I2cConfig, I2c};
use esp_hal::lcd_cam::LcdCam;
use esp_hal::lcd_cam::lcd::i8080::{Command, Config as LcdConfig, I8080, I8080Transfer};
use esp_hal::psram::{PsramConfig, PsramMode};
use esp_hal::system::{CpuControl, Stack};
use esp_hal::time::{Instant, Rate};
use esp_hal::{dma_tx_buffer, main, ram};
use esp_println::println;
use shopping::app::App;
use shopping::demo;
use shopping::epd::{Bus, Epd};
use shopping::ink::{BYTES, Wanted};
use shopping::screen::{Did, Screen};

esp_bootloader_esp_idf::esp_app_desc!();

/// What the two cores share.
static WANTED: Wanted = Wanted::new();

/// That the panel shows what it should, for the demo.
static SETTLED: AtomicBool = AtomicBool::new(false);

/// Whether it was built with `PAPERS3_DEMO` set, for a simulator with no panel: the rows go nowhere, and it has a finger of
/// its own.
const IS_DEMO: bool = option_env!("PAPERS3_DEMO").is_some();

/// How often it looks where the finger is, in microseconds.
const LOOK: u64 = 10_000;

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    println!("{info}");
    loop {}
}

fn micros() -> u64 {
    Instant::now().duration_since_epoch().as_micros()
}

/// The LCD port, and the memory it sends a row from: one or the other.
enum Port {
    Idle(I8080<'static, Blocking>, DmaTxBuf),
    Busy(I8080Transfer<'static, DmaTxBuf, Blocking>),
}

struct Lcd(Option<Port>);

impl Bus for Lcd {
    fn send(&mut self, row: &[u8; BYTES]) {
        if IS_DEMO {
            return;
        }
        self.wait();
        let Some(Port::Idle(port, mut memory)) = self.0.take() else {
            unreachable!("it has just been waited for");
        };
        memory.fill(row);
        match port.send(Command::<u8>::None, 0, memory) {
            Ok(transfer) => self.0 = Some(Port::Busy(transfer)),
            Err((error, ..)) => panic!("the panel's bus: {error:?}"),
        }
    }

    fn wait(&mut self) {
        if IS_DEMO {
            return;
        }
        self.0 = match self.0.take() {
            Some(Port::Busy(transfer)) => {
                let (sent, port, memory) = transfer.wait();
                sent.expect("the panel's bus");
                Some(Port::Idle(port, memory))
            }
            port => port,
        };
    }
}

/// The touch panel, which answers to one address or the other.
struct Touch {
    i2c: I2c<'static, Blocking>,
    address: u8,
    finger: Option<[i32; 2]>,
}

impl Touch {
    /// Where it has what it saw: a byte that says how many fingers, and 8 for each of them.
    const SEEN: [u8; 2] = [0x81, 0x4e];

    fn new(i2c: I2c<'static, Blocking>) -> Touch {
        let mut touch = Touch {
            i2c,
            address: 0x14,
            finger: None,
        };
        if touch.i2c.write(touch.address, &Self::SEEN).is_err() {
            touch.address = 0x5d;
        }
        touch
    }

    /// Where the finger is on the page, or was, when there's nothing new.
    fn finger(&mut self) -> Option<[i32; 2]> {
        let mut b = [0; 6];
        let read = self.i2c.write_read(self.address, &Self::SEEN, &mut b);
        if read.is_err() || b[0] & 0x80 == 0 {
            return self.finger;
        }
        let at = |low: u8, high: u8| i32::from(u16::from_le_bytes([low, high]));
        self.finger = (b[0] & 15 > 0).then(|| [at(b[2], b[3]).min(539), at(b[4], b[5]).min(959)]);
        // So that it goes on.
        let [high, low] = Self::SEEN;
        let _ = self.i2c.write(self.address, &[high, low, 0]);
        self.finger
    }
}

#[main]
fn main() -> ! {
    let mut p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    println!("a shopping list");
    // The quickest memory first, for how far along each dot is, then what's left of it, and 8 MB beside the chip.
    esp_alloc::heap_allocator!(size: 208 * 1024);
    esp_alloc::heap_allocator!(#[ram(reclaimed)] size: 64 * 1024);
    let config = PsramConfig {
        mode: PsramMode::OctalSpi,
        ..Default::default()
    };
    esp_alloc::psram_allocator!(p.PSRAM, esp_hal::psram, config);
    println!("{} bytes of memory", esp_alloc::HEAP.free());

    let output = |pin: esp_hal::gpio::AnyPin<'static>| Output::new(pin, Level::Low, OutputConfig::default());
    let lcd = I8080::new(
        LcdCam::new(p.LCD_CAM).lcd,
        p.DMA_CH0,
        LcdConfig::default().with_frequency(Rate::from_mhz(16)),
    )
    .expect("the LCD port")
    .with_cs(p.GPIO13)
    .with_wrx(p.GPIO16)
    .with_data0(p.GPIO6)
    .with_data1(p.GPIO14)
    .with_data2(p.GPIO7)
    .with_data3(p.GPIO12)
    .with_data4(p.GPIO9)
    .with_data5(p.GPIO11)
    .with_data6(p.GPIO8)
    .with_data7(p.GPIO10);
    let memory = dma_tx_buffer!(BYTES).expect("memory for a row");
    let epd = Epd {
        bus: Lcd(Some(Port::Idle(lcd, memory))),
        spv: output(p.GPIO17.into()),
        ckv: output(p.GPIO18.into()),
        le: output(p.GPIO15.into()),
        oe: output(p.GPIO45.into()),
        power: output(p.GPIO46.into()),
        delay: Delay::new(),
    };

    let stack = Box::leak(Box::new(Stack::<8192>::new()));
    let _core = CpuControl::new(p.CPU_CTRL)
        .start_app_core(stack, move || {
            let mut screen = Screen::new(epd, micros, if IS_DEMO { 0 } else { 2 });
            let (mut frames, mut longest) = (0, 0);
            loop {
                let began = micros();
                match screen.update(&WANTED) {
                    Did::Nothing if frames > 0 => {
                        println!("{frames} frames, the longest {longest} us");
                        (frames, longest) = (0, 0);
                    }
                    // Not until the time after, so that what's above has been said.
                    Did::Nothing => SETTLED.store(true, Ordering::Release),
                    Did::Flash => println!("a flash"),
                    Did::Frame(_) => {
                        frames += 1;
                        longest = longest.max(micros() - began);
                    }
                }
            }
        })
        .expect("the other core");

    // The touch panel wakes when this pin has been low for a while.
    let mut wake = Output::new(p.GPIO48.reborrow(), Level::Low, OutputConfig::default());
    Delay::new().delay_millis(58);
    wake.set_high();
    Delay::new().delay_millis(2);
    let _seen = Input::new(p.GPIO48, InputConfig::default().with_pull(Pull::Up));
    let i2c = I2c::new(p.I2C0, I2cConfig::default().with_frequency(Rate::from_khz(400)))
        .expect("I2C")
        .with_sda(p.GPIO41)
        .with_scl(p.GPIO42);

    let mut app = App::new();
    if IS_DEMO {
        for step in 0..demo::STEPS {
            let finger = demo::finger(&app, step);
            app.update(step * demo::STEP, finger);
            app.draw(&WANTED);
        }
        println!("heap {} bytes", esp_alloc::HEAP.used());
        SETTLED.store(false, Ordering::Release);
        while !SETTLED.load(Ordering::Acquire) {
            core::hint::spin_loop();
        }
        println!("the demo ends with {:08x}", demo::sum(&app));
        loop {
            Delay::new().delay_millis(1000);
        }
    }
    // After the demo, as nothing would answer it there, and QEMU's I2C port never says so.
    let mut touch = Touch::new(i2c);
    let (mut drawn, mut longest) = (0, 0);
    loop {
        let began = micros();
        app.update((began / 1000) as u32, touch.finger());
        let updated = micros();
        if app.draw(&WANTED) {
            drawn += 1;
            longest = longest.max(micros() - updated);
        } else if drawn > 0 {
            println!(
                "drawn {drawn} times, the longest {longest} us; heap {} bytes",
                esp_alloc::HEAP.used()
            );
            (drawn, longest) = (0, 0);
        }
        while micros() < began + LOOK {}
    }
}
