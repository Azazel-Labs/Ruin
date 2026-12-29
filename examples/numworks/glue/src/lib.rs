//! What the calculator's C code calls. `app/grade.h` is written from this: see the test below.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;

use alloc::boxed::Box;
use final_grade::app::{App, Key};
use ruin_small::Area;
use safer_ffi::prelude::*;

#[cfg(target_os = "none")]
mod device {
    use panic_halt as _;

    #[global_allocator]
    static HEAP: emballoc::Allocator<{ 48 * 1024 }> = emballoc::Allocator::new();
}

/// The app.
#[derive_ReprC]
#[repr(opaque)]
pub struct Grade(App);

/// A part of the screen, and nothing when it's 0 wide.
#[derive_ReprC]
#[repr(C)]
pub struct Part {
    x: u16,
    y: u16,
    width: u16,
    height: u16,
}

#[ffi_export]
pub fn grade_new() -> repr_c::Box<Grade> {
    Box::new(Grade(App::new())).into()
}

#[ffi_export]
pub fn grade_free(grade: repr_c::Box<Grade>) {
    drop(grade);
}

/// 0 to 9 are the digits, then up, down, left, right, plus, minus and delete.
#[ffi_export]
pub fn grade_press(grade: &mut Grade, key: u8) {
    grade.0.press(match key {
        0..=9 => Key::Digit(key),
        10 => Key::Up,
        11 => Key::Down,
        12 => Key::Left,
        13 => Key::Right,
        14 => Key::Plus,
        15 => Key::Minus,
        _ => Key::Delete,
    });
}

/// Draws some of what changed, as much as there's room for, and says where it goes. Call it until there's nothing.
#[ffi_export]
pub fn grade_draw(grade: &mut Grade, mut pixels: c_slice::Mut<'_, u16>) -> Part {
    let Area([l, t, r, b]) = grade.0.draw(&mut pixels).unwrap_or(Area([0; 4]));
    let [x, y, width, height] = [l, t, r - l, b - t].map(|n| n as u16);
    Part { x, y, width, height }
}

/// Checks that the C header is what these functions are. `RUIN_HEADER=write` writes it.
#[cfg(all(test, feature = "headers"))]
#[test]
fn the_header_is_up_to_date() {
    let mut made = Vec::new();
    safer_ffi::headers::builder()
        .with_guard("GRADE_H")
        .to_writer(&mut made)
        .generate()
        .unwrap();
    let made = String::from_utf8(made).unwrap().replace("\r\n", "\n");
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../app/grade.h");
    if std::env::var_os("RUIN_HEADER").is_some() {
        std::fs::write(path, &made).unwrap();
    }
    let there = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        there == made,
        "grade.h is old: run `RUIN_HEADER=write cargo test -p final-grade-glue --features headers`"
    );
}
