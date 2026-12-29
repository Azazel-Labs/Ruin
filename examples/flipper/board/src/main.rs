//! Five dice on the Flipper Zero: the firmware gives the app its buttons and asks for its screen, and this passes them on.
#![no_std]
#![no_main]

extern crate alloc;
extern crate flipperzero_alloc;

use alloc::boxed::Box;
use core::ffi::CStr;
use core::num::NonZeroUsize;

use five_dice::app::{App, Key};
use five_dice::paint::{H, STRIDE, Screen, W};
use flipper_platform::canvas::Canvas;
use flipper_platform::input::{InputEvent, Key as Button, Press};
use flipper_platform::view_port::ViewPort;
use flipperzero::furi::stream_buffer::StreamBuffer;
use flipperzero::furi::sync::Mutex;
use flipperzero::furi::time::{FuriDuration, FuriInstant};
use flipperzero::notification::{NotificationApp, feedback};
use flipperzero_rt::{entry, manifest};

// Laying out the page takes more than half of this stack.
manifest!(name = "Five dice", app_version = 1, stack_size = 16384);
entry!(main);

/// The buttons, in the order that their numbers go from one thread to the other.
const BUTTONS: [(Button, Option<Key>); 6] = [
    (Button::Up, Some(Key::Up)),
    (Button::Down, Some(Key::Down)),
    (Button::Left, Some(Key::Left)),
    (Button::Right, Some(Key::Right)),
    (Button::Ok, Some(Key::Ok)),
    // It leaves.
    (Button::Back, None),
];

fn main(arguments: Option<&CStr>) -> i32 {
    // The firmware's own thread asks for the picture and brings the buttons.
    let picture = Mutex::new(Box::new([0u8; STRIDE * H as usize]));
    let (sender, buttons) = StreamBuffer::new(NonZeroUsize::new(16).unwrap(), 1).into_stream();
    let sender = Mutex::new(sender);
    let start = FuriInstant::now();
    let now = || start.elapsed().as_millis() as u32;

    let on_draw = |canvas: &mut Canvas<'_>| canvas.draw_xbm(0, 0, W as usize, H as usize, &picture.lock()[..]);
    let on_input = |event: InputEvent| {
        if event.press == Press::Pressed
            && let Some(number) = BUTTONS.iter().position(|b| b.0 == event.key)
        {
            sender.lock().send(&[number as u8]);
        }
    };
    ViewPort::scoped(&on_draw, &on_input, |view_port| {
        let mut feels = NotificationApp::open();
        let mut screen: Box<Screen> = Box::new([0xff; STRIDE * H as usize]);
        // With a number to start from, the dice fall the same each time: for the checks.
        let asked = arguments.and_then(|a| a.to_str().ok()?.trim().parse().ok());
        let mut app = App::new(asked.unwrap_or(1));
        loop {
            if app.tick(now()).is_some_and(|worth| worth >= 30) {
                feels.notify(&feedback::SUCCESS);
            }
            if app.draw(&mut screen) {
                // Here a black pixel is the 1, and a byte's first is its lowest bit.
                for (to, from) in picture.lock().iter_mut().zip(screen.iter()) {
                    *to = !from.reverse_bits();
                }
                view_port.request_redraw();
            }
            // The chip sleeps until a button's pressed, or the dice turn.
            let wait = match app.is_moving() {
                true => FuriDuration::from_millis(20),
                false => FuriDuration::WAIT_FOREVER,
            };
            let mut number = [0];
            if buttons.recv_with_timeout(&mut number, wait) == 0 {
                continue;
            }
            let Some(key) = BUTTONS[number[0] as usize].1 else {
                return;
            };
            // Otherwise they fall by when each button is pressed.
            if asked.is_none() {
                app.stir(now());
            }
            app.press(now(), key);
        }
    });
    0
}
