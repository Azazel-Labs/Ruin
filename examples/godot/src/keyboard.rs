//! The system's on-screen keyboard, on a phone, a tablet and wherever else Godot has one, for the text field being
//! typed in: opened and put away as Godot's own LineEdit does it. What's typed on it comes as key events, which
//! [`crate::input`] takes.

use godot::classes::DisplayServer;
use godot::classes::display_server::{Feature, VirtualKeyboardType};
use godot::prelude::*;
use ruin::{Document, InputMode, NodeId, TextInput, TextInputHints, User};

#[derive(Default)]
pub struct Keyboard {
    /// The field it was opened for.
    field: Option<NodeId>,
    /// The mouse or a finger was let go of since the last frame: on the field, it opens the keyboard again if the user
    /// put it away.
    pub tapped: bool,
    /// Enter was pressed in the field, which is done with then.
    pub submitted: bool,
}

impl Keyboard {
    /// Opens the keyboard for the field of `doc` being typed in, or puts it away when there's none. `place` turns a
    /// rectangle of the page into one of the viewport.
    pub fn sync(&mut self, doc: &Document, place: impl Fn(ruin::Rect) -> Rect2) {
        let (tapped, submitted) = (std::mem::take(&mut self.tapped), std::mem::take(&mut self.submitted));
        let field = doc.text_input(User::FIRST).filter(|t| t.hints.mode != InputMode::None);
        match field {
            Some(t) if self.field != Some(t.field) || tapped => {
                self.field = Some(t.field);
                show(doc, &t, place(t.rect));
            }
            Some(_) if submitted => system(|s| s.virtual_keyboard_hide()),
            Some(_) => {}
            None => self.close(),
        }
    }

    /// Puts the keyboard away, if this opened it.
    pub fn close(&mut self) {
        if self.field.take().is_some() {
            system(|s| s.virtual_keyboard_hide());
        }
    }
}

/// Calls the system's keyboard, where there is one.
fn system(f: impl FnOnce(&mut Gd<DisplayServer>)) {
    let mut server = DisplayServer::singleton();
    if server.has_feature(Feature::VIRTUAL_KEYBOARD) {
        f(&mut server);
    }
}

fn show(doc: &Document, t: &TextInput, place: Rect2) {
    let text = doc.value(t.field).unwrap_or_default();
    // Godot counts characters, and wants no end where nothing is selected.
    let chars = |at: usize| text.get(..at).unwrap_or(text).chars().count() as i32;
    let (start, end) = match doc.selection(User::FIRST) {
        Some(s) if s.anchor != s.caret => (chars(s.anchor.min(s.caret)), chars(s.anchor.max(s.caret))),
        Some(s) => (chars(s.caret), -1),
        None => (chars(text.len()), -1),
    };
    let longest = crate::elements::attribute(doc, t.field, "maxlength").and_then(|n| n.trim().parse().ok());
    system(|s| {
        s.virtual_keyboard_show_ex(text)
            .position(place)
            .type_(kind(&t.hints))
            .max_length(longest.unwrap_or(-1))
            .cursor_start(start)
            .cursor_end(end)
            .done();
    });
}

/// Godot's nearest keyboard to the one a field asks for.
fn kind(hints: &TextInputHints) -> VirtualKeyboardType {
    if hints.secret {
        return VirtualKeyboardType::PASSWORD;
    }
    match hints.mode {
        InputMode::Numeric => VirtualKeyboardType::NUMBER,
        InputMode::Decimal | InputMode::Number => VirtualKeyboardType::NUMBER_DECIMAL,
        InputMode::Tel => VirtualKeyboardType::PHONE,
        InputMode::Email => VirtualKeyboardType::EMAIL_ADDRESS,
        InputMode::Url => VirtualKeyboardType::URL,
        _ if hints.multiline => VirtualKeyboardType::MULTILINE,
        _ => VirtualKeyboardType::DEFAULT,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_gets_the_keyboard_it_asks_for() {
        let of = |mode| {
            kind(&TextInputHints {
                mode,
                ..Default::default()
            })
        };
        assert_eq!(of(InputMode::Text), VirtualKeyboardType::DEFAULT);
        assert_eq!(of(InputMode::Email), VirtualKeyboardType::EMAIL_ADDRESS);
        assert_eq!(of(InputMode::Number), VirtualKeyboardType::NUMBER_DECIMAL);
        let secret = TextInputHints {
            mode: InputMode::Numeric,
            secret: true,
            ..Default::default()
        };
        assert_eq!(kind(&secret), VirtualKeyboardType::PASSWORD);
        let lines = TextInputHints {
            multiline: true,
            ..Default::default()
        };
        assert_eq!(kind(&lines), VirtualKeyboardType::MULTILINE);
    }
}
