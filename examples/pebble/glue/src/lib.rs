//! What the watch's C code calls. `watch/src/c/ruin.h` is written from this: see the test below.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;

use alloc::boxed::Box;
use safer_ffi::prelude::*;
use today::app::{App, Button, Touch};

#[cfg(target_os = "none")]
mod device {
    use panic_halt as _;
    use psm as _;

    #[global_allocator]
    static HEAP: libc_alloc::LibcAlloc = libc_alloc::LibcAlloc;
}

/// The app.
#[derive_ReprC]
#[repr(opaque)]
pub struct Ruin(App);

/// Starts with this many glasses of water. Nothing is laid out until `ruin_settle`.
#[ffi_export]
pub fn ruin_new(glasses: u32) -> repr_c::Box<Ruin> {
    Box::new(Ruin(App::new(glasses as usize))).into()
}

/// `wide` gives the hour two digits.
#[ffi_export]
pub fn ruin_time(ruin: &mut Ruin, hour: u32, minute: u32, wide: bool, day: char_p::Ref<'_>, date: char_p::Ref<'_>) {
    ruin.0.time(hour, minute, wide, day.to_str(), date.to_str());
}

/// Today's steps, and the heart's beats a minute, or 0 when they aren't known.
#[ffi_export]
pub fn ruin_health(ruin: &mut Ruin, steps: u32, bpm: u32) {
    ruin.0.health(steps, bpm);
}

/// This many seconds have gone by. Says whether the tea is ready.
#[ffi_export]
pub fn ruin_seconds(ruin: &mut Ruin, passed: u32) -> bool {
    ruin.0.seconds(passed)
}

/// 0 is up, 1 select and 2 down.
#[ffi_export]
pub fn ruin_button(ruin: &mut Ruin, which: u32) {
    ruin.0
        .button([Button::Up, Button::Select, Button::Down][which.min(2) as usize]);
}

/// 0 is a finger touching the screen, 1 moving and 2 lifting.
#[ffi_export]
pub fn ruin_touch(ruin: &mut Ruin, what: u32, x: i32, y: i32) {
    ruin.0
        .touch([Touch::Down, Touch::Move, Touch::Up][what.min(2) as usize], x, y);
}

/// Lays the page out, if what's on it has changed. Call it after any of the above, with 12 KB of stack.
#[ffi_export]
pub fn ruin_settle(ruin: &mut Ruin) {
    ruin.0.settle();
}

/// Moves what's moving by a 30th of a second. Says whether there's more to come.
#[ffi_export]
pub fn ruin_frame(ruin: &mut Ruin) -> bool {
    ruin.0.frame()
}

/// Whether the tea is brewing, and `ruin_seconds` has something to do.
#[ffi_export]
pub fn ruin_brewing(ruin: &Ruin) -> bool {
    ruin.0.brewing()
}

#[ffi_export]
pub fn ruin_glasses(ruin: &Ruin) -> u32 {
    ruin.0.glasses as u32
}

/// Whether the screen shows something old.
#[ffi_export]
pub fn ruin_stale(ruin: &Ruin) -> bool {
    ruin.0.stale()
}

/// Draws the whole screen: a byte a pixel, `stride` bytes a row.
#[ffi_export]
pub fn ruin_draw(ruin: &mut Ruin, mut screen: c_slice::Mut<'_, u8>, stride: u32) {
    ruin.0.draw(&mut screen, stride as usize);
}

/// Checks that the C header is what these functions are. `RUIN_HEADER=write` writes it.
#[cfg(all(test, feature = "headers"))]
#[test]
fn the_header_is_up_to_date() {
    let mut made = Vec::new();
    safer_ffi::headers::builder()
        .with_guard("RUIN_H")
        .to_writer(&mut made)
        .generate()
        .unwrap();
    let made = String::from_utf8(made).unwrap().replace("\r\n", "\n");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../watch/src/c/ruin.h");
    if std::env::var_os("RUIN_HEADER").is_some() {
        std::fs::write(path, &made).unwrap();
    }
    let there = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        there == made,
        "ruin.h is old: run `RUIN_HEADER=write cargo test -p today-glue --features headers`"
    );
}
