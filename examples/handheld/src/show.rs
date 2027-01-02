//! Shows a page and gives it the buttons: straight on the screen where there's no desktop, as on most handhelds, and in
//! a window where there's one.

use ruin::{Document, Input, PadButton, User};

use crate::fb;
use crate::pads::{Press, yes_is_east};

/// What's behind a page.
pub trait App: Send + 'static {
    /// The page is there, and has shown nothing yet.
    fn start(&mut self, doc: &mut Document);
    /// A button went down. South is yes and east is no, wherever the gamepad has them. Returns whether the app took
    /// it: the page gets the others.
    fn press(&mut self, doc: &mut Document, button: PadButton) -> bool;
    /// A button the app took was let go of.
    fn release(&mut self, _button: PadButton) {}
    /// A frame, `seconds` after the last. Returns whether the page is to go on.
    fn frame(&mut self, doc: &mut Document, seconds: f64) -> bool;
    /// Whether it wants a frame even when nothing moves on the page.
    fn is_running(&self) -> bool {
        false
    }
}

/// The page and its app, as either screen drives them.
pub struct Shown<A> {
    pub app: A,
    yes_is_east: bool,
    /// The buttons whose press the app took: the page doesn't hear of their release either.
    taken: u32,
}

impl<A: App> Shown<A> {
    pub fn new(mut app: A, doc: &mut Document) -> Shown<A> {
        doc.set_event_log(true);
        app.start(doc);
        Shown {
            app,
            yes_is_east: false,
            taken: 0,
        }
    }

    pub fn hear(&mut self, doc: &mut Document, press: Press) {
        match press {
            Press::Now(kind) => {
                doc.set_pad(User::FIRST, kind);
                self.yes_is_east = yes_is_east(kind);
                // The pictures name a place on the gamepad.
                let (ok, no, start) = match self.yes_is_east {
                    true => ("pad:east", "pad:south", "pad:blank/key?label=Start"),
                    false => ("pad:south", "pad:east", "pad:start?key=Escape"),
                };
                for (id, picture) in [("ok", ok), ("no", no), ("start", start)] {
                    if let Some(image) = doc.element_by_id(id) {
                        doc.set_attr(image, "src", Some(picture));
                    }
                }
            }
            Press::Button(button, down) => {
                let button = match button {
                    PadButton::South if self.yes_is_east => PadButton::East,
                    PadButton::East if self.yes_is_east => PadButton::South,
                    button => button,
                };
                let bit = 1 << button as u32;
                let took = if down {
                    self.app.press(doc, button)
                } else {
                    self.taken & bit != 0
                };
                self.taken &= !bit;
                if took {
                    self.taken |= if down { bit } else { 0 };
                    if !down {
                        self.app.release(button);
                    }
                } else {
                    doc.input(User::FIRST, Input::Pad { button, down });
                }
            }
            Press::Axis(axis, value) => _ = doc.input(User::FIRST, Input::Axis { axis, value }),
        }
    }
}

/// Shows `doc` until its app is done, and gives the app back, or nothing when its window was closed before.
pub fn show<A: App>(title: &str, doc: Document, app: A) -> Result<Option<A>, String> {
    #[cfg(feature = "window")]
    {
        let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        if !cfg!(target_os = "linux") || set("WAYLAND_DISPLAY") || set("DISPLAY") {
            return window::show(title, doc, app);
        }
    }
    _ = title;
    fb::show(doc, app).map(Some)
}

#[cfg(feature = "window")]
mod window {
    use std::sync::mpsc;
    use std::sync::{Arc, Mutex};

    use ruin::window::{AppFrame, AppInput, FrameFn, Gamepads, Options, RepaintHandle, run_app};

    use super::*;
    use crate::pads;

    pub fn show<A: App>(title: &str, doc: Document, app: A) -> Result<Option<A>, String> {
        let repaint = RepaintHandle::new();
        let (to, heard) = mpsc::channel();
        let wake = repaint.clone();
        pads::start(move |press| to.send(press).is_ok() && wake.request());
        let options = Options {
            size: (640.0, 480.0),
            event_driven: true,
            repaint: Some(repaint.clone()),
            // The launcher reads them itself, as it has to where there's no window.
            gamepads: Gamepads::Off,
            ..Options::default()
        };
        let done = Arc::new(Mutex::new(None));
        let give_back = done.clone();
        let make = move |doc: &mut Document, _: &mut AppFrame<'_>| -> FrameFn {
            let mut shown = Some(Shown::new(app, doc));
            let mut last = doc.time();
            Box::new(move |doc, frame| {
                let Some(on) = &mut shown else { return };
                while let Ok(press) = heard.try_recv() {
                    on.hear(doc, press);
                }
                for input in frame.input() {
                    let AppInput::Key {
                        code,
                        down,
                        repeat: false,
                        ..
                    } = input
                    else {
                        continue;
                    };
                    match button_of(code) {
                        Some(button) if *down => _ = on.app.press(doc, button),
                        Some(button) => on.app.release(button),
                        None => {}
                    }
                }
                let seconds = doc.time() - last;
                last = doc.time();
                if !on.app.frame(doc, seconds) {
                    frame.close();
                    if let Ok(mut done) = give_back.lock() {
                        *done = shown.take().map(|s| s.app);
                    }
                } else if on.app.is_running() {
                    repaint.request();
                }
            })
        };
        run_app(title, doc, options, Box::new(make))?;
        Ok(done.lock().ok().and_then(|mut done| done.take()))
    }

    /// The keys that stand for buttons on a PC. The page has the arrows and Enter by itself.
    fn button_of(code: &str) -> Option<PadButton> {
        Some(match code {
            "ArrowUp" => PadButton::Up,
            "ArrowDown" => PadButton::Down,
            "ArrowLeft" => PadButton::Left,
            "ArrowRight" => PadButton::Right,
            "Enter" | "Space" => PadButton::South,
            "Escape" => PadButton::Start,
            "KeyQ" => PadButton::LeftBumper,
            "KeyE" => PadButton::RightBumper,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests;
