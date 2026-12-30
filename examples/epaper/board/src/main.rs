//! The dashboard on Seeed's XIAO 7.5 inch ePaper Panel: an ESP32-C3, and an 800 by 480 panel with a UC8179.
//!
//! It wakes, works out what the panel shows and what it should, has it move the ink that differs, and goes back to a deep
//! sleep that memory doesn't survive.
#![no_std]
#![no_main]
extern crate alloc;

use dashboard::dashboard::{Dashboard, PANEL};
use dashboard::home;
use dashboard::paint;
use dashboard::uc8179::Uc8179;
use esp_hal::clock::CpuClock;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::rtc_cntl::Rtc;
use esp_hal::rtc_cntl::sleep::{LowPower, RtcSleepConfig};
use esp_hal::spi::Mode;
use esp_hal::spi::master::{Config as SpiConfig, Spi};
use esp_hal::time::{Duration, Instant, Rate};
use esp_hal::{main, ram};
use esp_println::println;
use portable_atomic::{AtomicU8, AtomicU32, Ordering::Relaxed};
use ruin_small::epaper::{Planner, Refresh};

esp_bootloader_esp_idf::esp_app_desc!();

/// The most memory it may ask for: two sheets of 48,000 bytes, and what the page needs to be laid out.
const HEAP_SIZE: usize = 176 * 1024;

/// The time when it's plugged in, in minutes from midnight. It asks nobody, so it's always 8:20.
const START: u32 = 8 * 60 + 20;

/// Built with DASHBOARD_FAST set, each wake is the next one's time, a second after the last: to watch a day go by. The
/// panel is meant to be left alone for three minutes between refreshes, so don't leave a real one like this.
const IS_FAST: bool = option_env!("DASHBOARD_FAST").is_some();

/// The little that's kept through a deep sleep, in the clock's own memory, which is all zeros when it's plugged in: what's
/// known of the panel, and the minute it shows.
#[ram(unstable(rtc_fast, persistent))]
static PLANNER: [AtomicU8; Planner::BYTES] = [const { AtomicU8::new(0) }; Planner::BYTES];
#[ram(unstable(rtc_fast, persistent))]
static SHOWN: AtomicU32 = AtomicU32::new(0);

fn keep(planner: &Planner, minute: u32) {
    for (to, byte) in PLANNER.iter().zip(planner.to_bytes()) {
        to.store(byte, Relaxed);
    }
    SHOWN.store(minute, Relaxed);
}

#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    println!("{info}");
    loop {}
}

#[main]
fn main() -> ! {
    let p = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    let began = Instant::now();
    esp_alloc::heap_allocator!(size: HEAP_SIZE);

    let shown = SHOWN.load(Relaxed);
    let bytes = core::array::from_fn(|i| PLANNER[i].load(Relaxed));
    let mut planner = Planner::from_bytes(PANEL, &bytes);
    // The clock goes on through a deep sleep, though a few minutes a day too fast or slow: a dashboard with something to
    // say would ask the network for the time too.
    let seconds = if IS_FAST {
        60 * if shown == 0 { START } else { home::next(shown) }
    } else {
        60 * START + (Rtc::new(p.RTC_TIMER).current_time_us() / 1_000_000) as u32
    };
    let minute = seconds / 60;

    // The sheets come first, while there's still memory for them in one piece.
    let [mut before, mut wanted] = [paint::blank(), paint::blank()];
    let mut page = Dashboard::new();
    // The first time, nobody knows what it shows. It gets a full refresh, which works from anything.
    page.draw(if shown == 0 { minute } else { shown }, &mut before);
    let first = Instant::now();
    page.draw(minute, &mut wanted);
    let drawn = Instant::now();
    let how = planner.next(seconds, &before, &wanted);

    let output = |pin: esp_hal::gpio::AnyPin<'static>| Output::new(pin, Level::High, OutputConfig::default());
    let config = SpiConfig::default()
        .with_frequency(Rate::from_mhz(10))
        .with_mode(Mode::_0);
    let mut panel = Uc8179 {
        spi: Spi::new(p.SPI2, config)
            .expect("SPI")
            .with_sck(p.GPIO8)
            .with_mosi(p.GPIO10),
        select: output(p.GPIO3.into()),
        data: output(p.GPIO5.into()),
        reset: output(p.GPIO2.into()),
        ready: Input::new(p.GPIO4, InputConfig::default()),
        delay: Delay::new(),
    };
    let mut again = home::next(minute) * 60 - seconds;
    match (how, panel.refresh(how, &before, &wanted)) {
        (_, Err(error)) => {
            // Whatever it shows now, the next refresh is a full one.
            println!("{error:?}: is the panel's cable in?");
            keep(&Planner::new(PANEL), 0);
        }
        (Refresh::None, _) => {}
        (Refresh::Later(rest), _) => again = again.min(rest),
        (Refresh::Part(_) | Refresh::Full, _) => keep(&planner, minute),
    }
    println!(
        "{}:{:02} {how:?}; first page after {} ms, both after {} ms, done after {} ms; heap {} bytes",
        minute / 60 % 24,
        minute % 60,
        (first - began).as_millis(),
        (drawn - began).as_millis(),
        began.elapsed().as_millis(),
        esp_alloc::HEAP.used(),
    );

    let mut power = LowPower::new(p.LPWR);
    let again = if IS_FAST { 1 } else { again };
    power.set_wakeup_deadline(Instant::now() + Duration::from_secs(again.into()));
    power.sleep_deep(RtcSleepConfig::deep())
}
