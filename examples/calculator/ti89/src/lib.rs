//! What the TI-89's start-up code calls.
#![no_std]
extern crate alloc;

use alloc::boxed::Box;
use elements::app::{App, Key};
use elements::paint::{H, STRIDE, Screen, W};
use panic_halt as _;
use safer_ffi::prelude::*;

#[global_allocator]
static HEAP: emballoc::Allocator<{ 28 * 1024 }> = emballoc::Allocator::new();

include!(concat!(env!("OUT_DIR"), "/places.rs"));

/// The program.
#[derive_ReprC]
#[repr(opaque)]
pub struct Table {
    app: App,
    screen: Box<Screen>,
}

#[ffi_export]
pub fn table_new() -> repr_c::Box<Table> {
    Box::new(Table {
        app: App::starting_from(&PLACES),
        screen: Box::new([0xff; STRIDE * H as usize]),
    })
    .into()
}

/// 0 to 9 are the digits, then up, down, left and right.
#[ffi_export]
pub fn table_press(table: &mut Table, key: u32) {
    table.app.press(match key {
        0..=9 => Key::Digit(key as u8),
        10 => Key::Up,
        11 => Key::Down,
        12 => Key::Left,
        _ => Key::Right,
    });
}

/// Draws into the calculator's screen: 30 bytes a row, where a 1 is black.
#[ffi_export]
pub fn table_draw(table: &mut Table, mut screen: c_slice::Mut<'_, u8>) {
    if table.app.draw(&mut table.screen) {
        for (to, from) in screen.chunks_mut(30).zip(table.screen.chunks(STRIDE)) {
            for (to, from) in to.iter_mut().zip(&from[..W as usize / 8]) {
                *to = !from;
            }
        }
    }
}
