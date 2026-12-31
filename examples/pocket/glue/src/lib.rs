//! What the Pocket's C code calls. `os/ruin.h` is written from this: see the test below.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;

use alloc::boxed::Box;
use lantern::app::App;
use lantern::script::Script;
use safer_ffi::prelude::*;

#[cfg(target_os = "none")]
mod device {
    use panic_halt as _;

    #[global_allocator]
    static HEAP: libc_alloc::LibcAlloc = libc_alloc::LibcAlloc;
}

/// The menu.
#[derive_ReprC]
#[repr(opaque)]
pub struct Ruin(App, Script<'static>);

#[ffi_export]
pub fn ruin_new() -> repr_c::Box<Ruin> {
    Box::new(Ruin(App::new(), Script::new(""))).into()
}

/// Presses the buttons of `script`, a letter for each, when `ruin_play` asks for the next frame.
#[ffi_export]
pub fn ruin_script(ruin: &mut Ruin, script: char_p::Ref<'static>) {
    ruin.1 = Script::new(script.to_str());
}

/// Does a frame of the script. Says whether there was one.
#[ffi_export]
pub fn ruin_play(ruin: &mut Ruin) -> bool {
    let next = ruin.1.next();
    if let Some([held, pushed]) = next {
        ruin.0.frame(held, pushed);
    }
    next.is_some()
}

/// Moves the menu by a 60th of a second, given openfpgaOS's masks of the buttons that are down and those that just went
/// down.
#[ffi_export]
pub fn ruin_frame(ruin: &mut Ruin, held: u32, pushed: u32) {
    ruin.0.frame(held, pushed);
}

/// Draws what's old in one of the pictures in memory, by its number from 0 to 2.
#[ffi_export]
pub fn ruin_draw(ruin: &mut Ruin, mut picture: c_slice::Mut<'_, u16>, which: u32) {
    ruin.0.draw(&mut picture, which as usize);
}

/// The last frame took this many microseconds.
#[ffi_export]
pub fn ruin_took(ruin: &mut Ruin, us: u32) {
    ruin.0.took(us);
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
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../os/ruin.h");
    if std::env::var_os("RUIN_HEADER").is_some() {
        std::fs::write(path, &made).unwrap();
    }
    let there = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        there == made,
        "ruin.h is old: run `RUIN_HEADER=write cargo test -p lantern-glue --features headers`"
    );
}
