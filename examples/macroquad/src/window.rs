//! What a page asks of the window: the mouse cursor, the system's keyboard and clipboard.

use macroquad::math::vec2;
use macroquad::miniquad::CursorIcon;
use macroquad::miniquad::window::{
    clipboard_get, clipboard_set, set_ime_position, set_mouse_cursor, show_keyboard, show_mouse,
};
use ruin::{Document, User};

use crate::page::Place;

/// What a page changed of the window, to put back.
#[derive(Default)]
pub(crate) struct Asked {
    /// The cursor, while the mouse is on the page.
    cursor: Option<CursorIcon>,
    /// `cursor: none`.
    hidden: bool,
    /// Android's keyboard is up for a field.
    keyboard: bool,
    caret: Option<(i32, i32)>,
    /// The last text put where the browser's copy command finds it.
    selected: String,
}

impl Asked {
    /// Asks for what's wanted now: the CSS cursor `pointed` where the mouse is, unless that's the game's, and what
    /// `doc`, which the player types in, does.
    pub fn sync(&mut self, doc: &Document, place: Place, pointed: Option<&str>) {
        self.point(pointed);

        let field = doc.text_input(User::FIRST);
        if cfg!(target_os = "android") && field.is_some() != self.keyboard {
            self.keyboard = field.is_some();
            show_keyboard(self.keyboard);
        }
        // Where an input method shows its candidates: under the caret. Only Windows' takes it.
        if cfg!(target_os = "windows") {
            let caret = field.map(|f| place.in_window(vec2(f.caret.x, f.caret.y + f.caret.h)));
            let caret = caret.map(|at| (at.x as i32, at.y as i32));
            if let Some((x, y)) = caret
                && self.caret != caret
            {
                set_ime_position(x, y);
            }
            self.caret = caret;
        }
        // A browser copies as Ctrl+C goes down, before the page hears of the key.
        if cfg!(target_family = "wasm")
            && let Some(text) = doc.selected_text(User::FIRST)
            && text != self.selected
        {
            text.clone_into(&mut self.selected);
            SystemClipboard.put(text);
        }
    }

    /// Puts back what the page changed.
    pub fn put_back(&mut self) {
        self.point(None);
        if std::mem::take(&mut self.keyboard) {
            show_keyboard(false);
        }
        self.caret = None;
    }

    /// Shows the cursor for `css`, or the game's for `None`. macroquad doesn't say what that was, so it's the arrow.
    fn point(&mut self, css: Option<&str>) {
        let icon = css.map(cursor);
        if icon != self.cursor {
            set_mouse_cursor(icon.unwrap_or(CursorIcon::Default));
            self.cursor = icon;
        }
        let hide = css == Some("none");
        if hide != self.hidden {
            show_mouse(!hide);
            self.hidden = hide;
        }
    }
}

/// macroquad's cursor for a CSS `cursor` value.
fn cursor(css: &str) -> CursorIcon {
    match css {
        "help" => CursorIcon::Help,
        "pointer" => CursorIcon::Pointer,
        "progress" | "wait" => CursorIcon::Wait,
        "crosshair" | "cell" => CursorIcon::Crosshair,
        "text" | "vertical-text" => CursorIcon::Text,
        "move" | "all-scroll" | "grab" | "grabbing" => CursorIcon::Move,
        "not-allowed" | "no-drop" => CursorIcon::NotAllowed,
        "e-resize" | "w-resize" | "ew-resize" | "col-resize" => CursorIcon::EWResize,
        "n-resize" | "s-resize" | "ns-resize" | "row-resize" => CursorIcon::NSResize,
        "ne-resize" | "sw-resize" | "nesw-resize" => CursorIcon::NESWResize,
        "nw-resize" | "se-resize" | "nwse-resize" => CursorIcon::NWSEResize,
        _ => CursorIcon::Default,
    }
}

/// The system's clipboard, by macroquad.
pub(crate) struct SystemClipboard;

impl SystemClipboard {
    fn put(&self, text: &str) {
        // Some of macroquad's platforms take a C string, which ends at a zero.
        match text.contains('\0') {
            true => clipboard_set(&text.replace('\0', "")),
            false => clipboard_set(text),
        }
    }
}

impl ruin::Clipboard for SystemClipboard {
    fn get_text(&mut self) -> Option<String> {
        clipboard_get()
    }

    fn set_text(&mut self, text: &str) {
        self.put(text);
    }
}
