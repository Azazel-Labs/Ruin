//! A thermostat on a 320 by 240 screen, in Ruin's layout, with its page compiled ahead of time.
#![no_std]
#![no_main]
#![allow(dead_code, unused_imports, unused_macros, unexpected_cfgs)]
extern crate alloc;
#[macro_use]
extern crate shim as std;
#[cfg(target_os = "linux")]
extern crate mem;

mod flow;
/// Written by `bake`.
mod page;
mod paint;
mod sys;
mod tree;

use alloc::string::String;
use tree::Page;

fn number(mut n: usize) -> String {
    let mut b = [0u8; 10];
    let mut i = b.len();
    loop {
        i -= 1;
        b[i] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let mut s = String::new();
    for &c in &b[i..] {
        s.push(c as char);
    }
    s
}

fn show(page: &mut Page) {
    page.layout();
    sys::write(1, b"P6 320 240 255\n");
    // A band at a time: a small device has no room for the whole screen.
    let mut band = [[0u8; 3]; page::W * paint::BAND];
    let mut y = 0;
    while y < page::H {
        paint::draw(page, y, &mut band);
        sys::write(1, band.as_flattened());
        y += paint::BAND;
    }
}

/// What the app does with a tap.
fn tap(page: &mut Page, half_degrees: &mut usize, x: f32, y: f32) {
    let Some(node) = page.hit(x, y) else { return };
    match node {
        page::PLUS => *half_degrees += 1,
        page::MINUS => *half_degrees -= 1,
        _ => return,
    }
    page.alt[node] = true;
    let mut text = number(*half_degrees / 2);
    text.push_str(if *half_degrees % 2 == 1 { ".5°" } else { ".0°" });
    page.set_text(page::TEMP, text);
}

pub extern "C" fn main() -> ! {
    let mut page = Page::new();
    let mut half_degrees = 43;
    show(&mut page);
    tap(&mut page, &mut half_degrees, 270.0, 110.0);
    show(&mut page);
    sys::write(2, number(sys::heap_used()).as_bytes());
    sys::write(2, b" bytes of heap\n");
    sys::exit()
}
