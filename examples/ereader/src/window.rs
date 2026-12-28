//! The app in a window, to look at it on a computer.

use ruin::Document;
use ruin::document::Button as Mouse;
use ruin::window::{AppFrame, AppInput, FrameFn, Gamepads, Options, RepaintHandle, run_app};

use crate::keep;
use crate::reader::{Button, Reader, Touch};

pub fn run(doc: Document, mut reader: Reader) -> Result<(), String> {
    let repaint = RepaintHandle::new();
    let options = Options {
        size: (702.0, 936.0),
        event_driven: true,
        repaint: Some(repaint.clone()),
        gamepads: Gamepads::Off,
        ..Options::default()
    };
    let make = move |_: &mut Document, _: &mut AppFrame<'_>| -> FrameFn {
        let mut kept = reader.kept();
        Box::new(move |doc, frame| {
            // The page hears of the mouse by itself, and it has nothing to press where the book's own page is.
            for input in frame.input() {
                match input {
                    AppInput::Button {
                        button: Mouse::Primary,
                        down,
                        x,
                        y,
                        ..
                    } => {
                        let touch = if *down { Touch::Down(*x, *y) } else { Touch::Up(*x, *y) };
                        reader.touch(doc, touch, 702.0);
                    }
                    AppInput::Key { code, down: true, .. } => match code.as_str() {
                        "ArrowLeft" | "PageUp" => reader.button(doc, Button::Back),
                        "ArrowRight" | "PageDown" | "Space" => reader.button(doc, Button::Forward),
                        "Escape" => reader.button(doc, Button::Home),
                        _ => {}
                    },
                    _ => {}
                }
            }
            if reader.frame(doc) {
                repaint.request();
            }
            let now = reader.kept();
            if now != kept {
                keep(&now);
                kept = now;
            }
            if reader.is_done() {
                frame.close();
            }
        })
    };
    run_app("Books", doc, options, Box::new(make))
}
