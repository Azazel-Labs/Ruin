//! The page on a terminal's grid: its document, what the keys and the mouse do to it, and how far it's scrolled.

use std::sync::{Arc, Mutex};
use std::time::Instant;

use super::parse::{How, Mouse, Press};
use super::{KeyPress, Options};
use crate::document::{
    Clipboard, ColorScheme, Damage, Document, Input, KeyEvent, KeyOutcome, MediaInput, MediaResolution, MediaScreen,
    Modifiers, Pointer, Response, User, Viewport,
};
use crate::style::cells::CELL;

/// The rows a notch of the wheel goes.
const NOTCH: f32 = 3.0;

/// How the page's CSS pixels are on the terminal's screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The view, in CSS pixels.
    pub size: (f32, f32),
    /// CSS pixels to what the mouse is told in (a cell or a pixel), across and down.
    pub unit: (f32, f32),
    /// Device pixels to a CSS pixel; 1 on a grid.
    pub scale: f32,
    /// It's drawn in characters.
    pub grid: bool,
}

/// What was copied, on its way to the terminal, and what's pasted when the page asks for it.
#[derive(Clone, Default)]
pub(crate) struct Copied(Arc<Mutex<(Option<String>, String)>>);

impl Copied {
    /// What's been copied since the last time.
    pub(crate) fn take(&self) -> Option<String> {
        self.0.lock().ok()?.0.take()
    }
}

impl Clipboard for Copied {
    fn get_text(&mut self) -> Option<String> {
        let kept = self.0.lock().ok()?.1.clone();
        (!kept.is_empty()).then_some(kept)
    }

    fn set_text(&mut self, text: &str) {
        if let Ok(mut copied) = self.0.lock() {
            *copied = (Some(text.to_owned()), text.to_owned());
        }
    }
}

pub(crate) struct Page {
    pub doc: Document,
    pub copied: Copied,
    /// The keys the page didn't take since the last frame.
    pub keys: Vec<KeyPress>,
    /// Something happened that needs a frame.
    pub redraw: bool,
    pub exit: bool,
    place: Place,
    scroll: f32,
    height: f32,
    /// Where the mouse is, in what it's told in.
    mouse: Option<(u32, u32)>,
    started: Instant,
    escape_closes: bool,
    ctrl_c_closes: bool,
}

impl Page {
    pub(crate) fn new(doc: Document, options: &Options, place: Place) -> Page {
        let mut page = Page {
            doc,
            copied: Copied::default(),
            keys: Vec::new(),
            redraw: true,
            exit: false,
            place,
            scroll: 0.0,
            height: 0.0,
            mouse: None,
            started: Instant::now(),
            escape_closes: options.escape_closes,
            ctrl_c_closes: options.ctrl_c_closes,
        };
        page.prepare();
        page
    }

    /// Shows another version of the page, as much as it was as it can be.
    pub(crate) fn replace(&mut self, mut doc: Document) {
        doc.keep_state_from(&self.doc);
        doc.set_media_preferences(self.doc.media_preferences());
        doc.set_contrast_theme(self.doc.contrast_theme());
        self.doc = doc;
        self.started = Instant::now();
        self.prepare();
    }

    fn prepare(&mut self) {
        self.doc.set_clipboard(Some(Box::new(self.copied.clone())));
        self.doc.set_event_log(true);
        self.doc.set_on_canvas(true);
        self.doc.set_media_input(MediaInput::default());
        self.set_place(self.place);
    }

    pub(crate) fn set_place(&mut self, place: Place) {
        self.place = place;
        self.redraw = true;
        self.doc.set_media_screen(MediaScreen {
            grid: place.grid,
            ..self.doc.media_screen()
        });
        if let Some(resolution) = MediaResolution::dppx(place.scale) {
            self.doc.set_media_resolution(resolution);
        }
    }

    pub(crate) fn set_dark(&mut self, dark: bool) {
        let mut preferences = self.doc.media_preferences();
        preferences.color_scheme = if dark { ColorScheme::Dark } else { ColorScheme::Light };
        self.doc.set_media_preferences(preferences);
        self.redraw = true;
    }

    /// Seconds since the page opened.
    pub(crate) fn now(&self) -> f64 {
        self.started.elapsed().as_secs_f64()
    }

    /// How far it's drawn scrolled, in CSS pixels: whole rows, or whole pixels.
    pub(crate) fn shown_scroll(&self) -> f32 {
        let step = if self.place.grid {
            CELL.1
        } else {
            1.0 / self.place.scale
        };
        (self.scroll / step).round() * step
    }

    /// Lays the page out as it is now.
    pub(crate) fn update(&mut self) -> Damage {
        let (_, dy) = self.doc.take_unscrolled();
        self.scroll += dy;
        let wanted = self.scroll;
        self.clamp();
        self.doc.set_page_scroll(0.0, self.shown_scroll());
        let damage = self.doc.update(Viewport {
            width: self.place.size.0,
            height: self.place.size.1,
            auto_height: true,
        });
        self.height = self.doc.current().map_or(0.0, |f| f.layout.size.1);
        // It may be shorter now, or longer than when it was asked to scroll, or what's above the view another size.
        let wanted = wanted + self.doc.take_page_shift();
        self.scroll = wanted;
        self.clamp();
        self.redraw = self.doc.page_scroll().1 != self.shown_scroll();
        let past = if dy == 0.0 { 0.0 } else { wanted - self.scroll };
        self.doc.page_stopped((0.0, past));
        damage
    }

    fn clamp(&mut self) {
        self.scroll = self.scroll.clamp(0.0, (self.height - self.place.size.1).max(0.0));
    }

    /// Where the text cursor is in the view, in CSS pixels: the middle of the caret's line.
    pub(crate) fn caret(&self) -> Option<(f32, f32)> {
        let caret = self.doc.text_input(User::FIRST)?.caret;
        let y = caret.y + caret.h / 2.0 - self.shown_scroll();
        (caret.x >= 0.0 && y >= 0.0).then_some((caret.x, y))
    }

    fn input(&mut self, input: Input<'_>) -> Response {
        self.redraw = true;
        self.doc.set_time(self.now());
        self.doc.input(User::FIRST, input)
    }

    fn pointer(&self) -> Option<Pointer> {
        let (x, y) = self.mouse?;
        let unit = self.place.unit;
        // The middle of the cell.
        let x = (x as f32 + 0.5) * unit.0;
        let y = (y as f32 + 0.5) * unit.1 + self.shown_scroll();
        Some(Pointer::mouse(x, y).at_time(self.now()))
    }

    pub(crate) fn mouse(&mut self, at: (u32, u32), mods: Modifiers, did: Mouse) {
        let moved = self.mouse.replace(at) != Some(at);
        let Some(pointer) = self.pointer() else { return };
        if moved {
            let r = self.input(Input::PointerMove(pointer));
            self.respond(r);
        }
        let r = match did {
            Mouse::Moved => return,
            Mouse::Down(button) => self.input(Input::PointerDown { pointer, button }),
            Mouse::Up(button) => self.input(Input::PointerUp { pointer, button }),
            Mouse::Wheel(x, y) => {
                let (x, y) = if mods.shift { (x + y, 0.0) } else { (x, y) };
                let step = NOTCH * CELL.1;
                self.input(Input::Wheel {
                    dx: x * step,
                    dy: y * step,
                })
            }
        };
        self.respond(r);
    }

    /// The terminal isn't the one typed into any more.
    pub(crate) fn blur(&mut self) {
        if let Some(pointer) = self.pointer() {
            self.input(Input::PointerLeave(pointer));
        }
        self.mouse = None;
        let r = self.input(Input::Blur);
        self.respond(r);
    }

    pub(crate) fn paste(&mut self, text: &str) {
        let r = self.input(Input::Text(text));
        self.respond(r);
    }

    pub(crate) fn key(&mut self, press: &Press) {
        if press.how != How::Up {
            self.key_down(press);
        }
        if matches!(press.how, How::Up | How::Tapped) {
            let event = KeyEvent::up(&press.key, &press.code).with_mods(press.mods);
            let r = self.input(Input::Key(event));
            self.respond(r);
        }
    }

    fn key_down(&mut self, press: &Press) {
        let repeat = press.how == How::Repeated;
        let event = KeyEvent::down(&press.key, &press.code)
            .with_mods(press.mods)
            .repeated(repeat);
        let r = self.input(Input::Key(event));
        let mut taken = r.taken || r.outcome.taken();
        if let Some(text) = &press.text {
            let typed = self.input(Input::Text(text));
            taken |= typed.taken || typed.outcome.taken();
            self.respond(typed);
        }
        self.respond(r);
        if !taken {
            taken = self.host_key(press);
        }
        if !taken {
            self.keys.push(KeyPress {
                key: press.key.clone(),
                code: press.code.clone(),
                mods: press.mods,
                repeat,
            });
        }
    }

    /// What a key does that the page didn't take: it closes the page, or scrolls it.
    fn host_key(&mut self, press: &Press) -> bool {
        let closes = match press.key.as_str() {
            "Escape" => self.escape_closes,
            "c" => press.mods.ctrl && self.ctrl_c_closes,
            _ => false,
        };
        if closes {
            self.exit = true;
            return true;
        }
        let was = self.scroll;
        let view = self.place.size.1;
        // A page on, two rows are still there to read on from.
        let page = (view - 2.0 * CELL.1).max(CELL.1);
        self.scroll += match press.key.as_str() {
            "ArrowUp" => -CELL.1,
            "ArrowDown" => CELL.1,
            "PageUp" => -page,
            "PageDown" => page,
            " " if press.mods.shift => -page,
            " " => page,
            "Home" => -self.scroll,
            "End" => self.height,
            _ => return false,
        };
        self.scrolled();
        self.scroll != was
    }

    fn scrolled(&mut self) {
        self.clamp();
        self.redraw = true;
        self.doc.set_page_scroll(0.0, self.shown_scroll());
        // What's under the mouse is something else.
        if let Some(pointer) = self.pointer() {
            self.doc.input(User::FIRST, Input::PointerMove(pointer));
        }
    }

    fn respond(&mut self, r: Response) {
        if let KeyOutcome::Focused(n) = r.outcome {
            // The page scrolls as little as shows it.
            let view = self.place.size.1;
            if let Some(r) = self.doc.element_rect(n) {
                if r.y < self.scroll {
                    self.scroll = r.y;
                } else if r.bottom() > self.scroll + view {
                    self.scroll = (r.bottom() - view).min(r.y);
                }
                self.scrolled();
            }
        }
        if r.unscrolled.1 != 0.0 {
            self.scroll += r.unscrolled.1;
            self.scrolled();
        }
    }
}
