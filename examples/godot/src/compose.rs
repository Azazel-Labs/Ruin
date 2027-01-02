//! An input method, such as those that Chinese, Japanese and Korean are typed with: turned on while a text field has the
//! caret, told where that is, and what it's composing shown in the field as Godot's own LineEdit shows it. What it
//! commits comes as key events, which [`crate::input`] takes.

use godot::classes::DisplayServer;
use godot::classes::display_server::Feature;
use godot::prelude::*;
use ruin::{Document, Input, User};

use crate::page::Page;

#[derive(Default)]
pub struct Composer {
    /// The window whose input method this turned on, and where in it the list of candidates was last put.
    on: Option<(i32, Vector2i)>,
}

impl Composer {
    /// Turns `window`'s input method on for the field of `doc` being typed in, or off when there's none, and for a
    /// password. `place` turns a rectangle of the page into one of the window.
    pub fn sync(&mut self, doc: &Document, window: i32, place: impl Fn(ruin::Rect) -> Rect2) {
        let Some(field) = doc.text_input(User::FIRST).filter(|t| !t.hints.secret) else {
            self.close();
            return;
        };
        let mut server = DisplayServer::singleton();
        if !server.has_feature(Feature::IME) {
            return;
        }
        let caret = place(field.caret);
        // Under the caret, so that the candidates don't cover what's composed.
        let at = Vector2::new(caret.position.x, caret.end().y).to_vector2i();
        if self.on.is_some_and(|(on, _)| on != window) {
            self.close();
        }
        if self.on.is_none() {
            server.window_set_ime_active_ex(true).window_id(window).done();
        }
        if self.on != Some((window, at)) {
            server.window_set_ime_position_ex(at).window_id(window).done();
            self.on = Some((window, at));
        }
    }

    /// Turns the input method off, if this turned it on.
    pub fn close(&mut self) {
        if let Some((window, _)) = self.on.take() {
            let mut server = DisplayServer::singleton();
            server.window_set_ime_active_ex(false).window_id(window).done();
        }
    }
}

/// What the input method is composing, and the character of it that its caret is before.
pub fn composing() -> (GString, i32) {
    let server = DisplayServer::singleton();
    (server.ime_get_text(), server.ime_get_selection().x)
}

/// Shows `text` at the caret of the field being typed in, not typed yet, with its own caret before character `caret`.
/// None of it takes it back.
pub fn compose(page: &mut Page, text: &str, caret: i32) {
    let at = byte_of(text, caret);
    page.input(Input::Compose {
        text,
        cursor: Some((at, at)),
    });
}

/// The byte that character `at` of `text` starts at: its end, for one past it.
fn byte_of(text: &str, at: i32) -> usize {
    let at = usize::try_from(at).unwrap_or(0);
    text.char_indices().nth(at).map_or(text.len(), |(byte, _)| byte)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_caret_in_characters_is_one_in_bytes() {
        assert_eq!(byte_of("にほん", 1), 3);
        assert_eq!(byte_of("にほん", 3), 9);
        assert_eq!(byte_of("にほん", 9), 9);
        assert_eq!(byte_of("にほん", -1), 0);
        assert_eq!(byte_of("", 0), 0);
    }
}
