//! macroquad's input, given to a page, and what's left of it for the game.

mod feed;
mod names;
mod share;
#[cfg(test)]
mod tests;

use macroquad::math::Vec2;
use macroquad::miniquad::{KeyCode, KeyMods, MouseButton, TouchPhase};
use ruin::{
    Button, Document, Input, KeyEvent, KeyboardMode, MediaInput, Modifiers, Pointer, PointerAccuracy, Response, User,
};

pub(crate) use feed::{Event, Feed};
pub(crate) use share::{Left, forget};

use crate::inspect::{Elsewhere, Inspector};
use crate::page::Place;

/// Which of the player's input a page takes: all of it, unless said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageInput {
    /// The mouse, its wheel and touches.
    pub pointer: bool,
    /// Keys. A page always gets them while the player types in one of its fields. For a HUD over a game played with
    /// the keyboard turn it off, or Tab and the arrow keys move the focus among the page's buttons. Those with an
    /// `accesskey` hear their key either way.
    pub keyboard: bool,
}

impl PageInput {
    /// All of it: a menu's.
    pub const ALL: PageInput = PageInput {
        pointer: true,
        keyboard: true,
    };
    /// A HUD's: the mouse and touches, with the keyboard left to the game.
    pub const POINTER: PageInput = PageInput {
        pointer: true,
        keyboard: false,
    };
    /// Nothing: a page that's only looked at.
    pub const NONE: PageInput = PageInput {
        pointer: false,
        keyboard: false,
    };
}

impl Default for PageInput {
    fn default() -> PageInput {
        PageInput::ALL
    }
}

/// Whether touching a field opens Ruin's own keyboard: macroquad only opens the system's on Android.
const OWN_KEYBOARD: bool = cfg!(any(target_family = "wasm", target_os = "ios"));

const WEB: bool = cfg!(target_family = "wasm");

/// Who has a pointer that's down: whoever took its press, until it's let go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Owner {
    Page,
    Game,
}

/// What lasts from one frame's input to the next's, and what the page took of this frame's.
pub(crate) struct Router {
    /// Where the mouse is, in the window's physical pixels.
    mouse: Option<Vec2>,
    /// The mouse buttons down, and whose they are.
    buttons: Vec<MouseButton>,
    press: Option<Owner>,
    touches: Vec<(u64, Owner)>,
    /// The modifier keys held, as the last key said, and which key last went down.
    mods: Modifiers,
    last: Option<KeyCode>,
    /// The keys whose presses the page took, until they come up.
    taken: Vec<KeyCode>,
    /// Whether the page heard that the mouse is on it, and whether it's on one of its elements.
    pointed: bool,
    over: bool,
    /// Whether a touch on a field opens Ruin's keyboard.
    own_keyboard: bool,

    pointer_taken: bool,
    /// A press of the game's ended this frame.
    game_released: bool,
    keys_taken: bool,
}

/// The page input goes to.
struct Page<'a> {
    doc: &'a mut Document,
    place: Place,
    takes: PageInput,
    /// Another page's inspector has the keyboard.
    typed_elsewhere: bool,
    now: f64,
    /// It has all input first.
    inspector: &'a mut Inspector,
}

impl Page<'_> {
    /// Offers input at `at` in the window to the inspector. Returns whether it took it.
    fn inspect(&mut self, at: Vec2, make: impl FnOnce(Vec2) -> Input<'static>) -> bool {
        self.inspector.at((self.doc, self.place), at, make)
    }

    fn takes_pointer(&self) -> bool {
        self.takes.pointer || self.inspector.is_open()
    }

    fn send(&mut self, input: Input<'_>) -> Response {
        self.doc.input(User::FIRST, input)
    }

    fn mouse(&self, at: Vec2) -> Pointer {
        let at = self.place.on_page(at);
        Pointer::mouse(at.x, at.y).at_time(self.now)
    }

    fn touch(&self, id: u64, at: Vec2) -> Pointer {
        let at = self.place.on_page(at);
        Pointer::touch(id, at.x, at.y).at_time(self.now)
    }

    /// Whether its elements with an `accesskey` hear their keys.
    fn hears_keys(&self) -> bool {
        !self.typed_elsewhere && self.takes != PageInput::NONE
    }

    fn takes_keys(&self) -> bool {
        !self.typed_elsewhere && (self.takes.keyboard || typing(self.doc))
    }
}

/// Whether the player is typing in one of `doc`'s fields.
pub(crate) fn typing(doc: &Document) -> bool {
    doc.text_input(User::FIRST).is_some() || doc.keyboard_open(User::FIRST)
}

/// What a page's `@media (pointer)` and `(hover)` see.
pub(crate) fn media(touch: bool) -> MediaInput {
    let mut input = MediaInput::default();
    if touch {
        input.pointer = PointerAccuracy::Coarse;
        input.any_coarse = true;
    } else {
        input.pointer = PointerAccuracy::Fine;
        input.hover = true;
        input.any_fine = true;
        input.any_hover = true;
    }
    input
}

impl Router {
    pub fn new() -> Router {
        Router {
            mouse: None,
            buttons: Vec::new(),
            press: None,
            touches: Vec::new(),
            mods: Modifiers::NONE,
            last: None,
            taken: Vec::new(),
            pointed: false,
            over: false,
            own_keyboard: OWN_KEYBOARD,
            pointer_taken: false,
            game_released: false,
            keys_taken: false,
        }
    }

    /// Whether the page has the mouse or a touch: one is on an element of it, or is dragging one. A drag that began in
    /// the game stays the game's over the page, and so does letting it go there.
    pub fn has_pointer(&self) -> bool {
        self.pointer_taken
            || self.touches.iter().any(|t| t.1 == Owner::Page)
            || match self.press {
                Some(owner) => owner == Owner::Page,
                None => self.over && !self.game_released,
            }
    }

    /// Whether the page took a key this frame, or has one that's still down.
    pub fn has_keys(&self) -> bool {
        self.keys_taken || !self.taken.is_empty()
    }

    /// Whether the mouse is on one of the page's elements: the page chooses its cursor then.
    pub fn over(&self) -> bool {
        self.over && self.press != Some(Owner::Game)
    }

    /// Gives `doc`, which is at `place`, a frame's input, its inspector first. `held` says whether macroquad has a mouse button down.
    pub fn route(
        &mut self,
        (doc, place, inspector): (&mut Document, Place, &mut Inspector),
        (mut takes, elsewhere): (PageInput, Elsewhere),
        now: f64,
        (events, left): (&[Event], &mut Left),
        held: impl Fn(MouseButton) -> bool,
    ) {
        self.pointer_taken = false;
        self.game_released = false;
        self.keys_taken = false;
        takes.pointer &= !elsewhere.pointer;
        let page = &mut Page {
            doc,
            place,
            takes,
            typed_elsewhere: elsewhere.keyboard || left.typed_elsewhere,
            now,
            inspector,
        };
        if !takes.pointer {
            self.drop_pointers(page);
        }
        for (i, &event) in events.iter().enumerate() {
            // What a page over this one took. What this one has pressed is its own.
            if left.is_taken(i) {
                match event {
                    Event::Move(at) if self.press != Some(Owner::Page) => {
                        self.mouse = Some(at);
                        self.leave(page);
                        continue;
                    }
                    Event::Down(..) if self.press == Some(Owner::Page) => {}
                    Event::Down(..) | Event::Wheel { .. } | Event::Touch(TouchPhase::Started, ..) => continue,
                    Event::Key {
                        key, mods, down: true, ..
                    } => {
                        self.mods = names::modifiers(self.mods, key, mods, true);
                        continue;
                    }
                    Event::Char(_) => continue,
                    _ => {}
                }
            }
            let before = (self.pointer_taken, self.keys_taken);
            (self.pointer_taken, self.keys_taken) = (false, false);
            match event {
                Event::Move(at) if page.takes_pointer() => self.move_mouse(page, at),
                Event::Down(button, at) if page.takes_pointer() => self.press(page, button, at),
                Event::Up(button, at) if page.takes_pointer() => self.release(page, button, at),
                Event::Wheel { by, notches } if page.takes_pointer() => self.wheel(page, by, notches),
                Event::Touch(phase, id, at) if page.takes_pointer() => self.touch(page, phase, id, at),
                // Where the shortcut that opens an inspector is pressed.
                Event::Move(at) => self.mouse = Some(at),
                Event::Down(..) | Event::Up(..) | Event::Wheel { .. } | Event::Touch(..) => {}
                Event::Key {
                    key,
                    mods,
                    down,
                    repeat,
                } => self.key(page, key, mods, (down, repeat)),
                Event::Char(c) => self.text(page, c),
                Event::Blur => {
                    self.blur(page.doc);
                    page.inspector.blur(page.doc);
                }
            }
            let moved = matches!(event, Event::Move(_)) && self.over();
            if self.pointer_taken || self.keys_taken || moved {
                left.take(i);
            }
            self.pointer_taken |= before.0;
            self.keys_taken |= before.1;
        }
        // macroquad lets go of the mouse's buttons when it leaves the window, and says so nowhere else.
        if !self.buttons.is_empty() {
            self.buttons.retain(|b| held(*b));
            if self.buttons.is_empty() {
                self.drop_mouse(page);
            }
        }
    }

    /// Lets go of everything: the page is hidden, or the window lost the keyboard.
    pub fn blur(&mut self, doc: &mut Document) {
        let idle = self.press.is_none()
            && self.touches.is_empty()
            && self.taken.is_empty()
            && !self.pointed
            && self.mods == Modifiers::NONE;
        if !idle {
            doc.input(User::FIRST, Input::Blur);
            doc.input(User::FIRST, Input::PointerLeave(Pointer::mouse(0.0, 0.0)));
        }
        *self = Router {
            own_keyboard: self.own_keyboard,
            ..Router::new()
        };
    }

    /// The player pressed with a finger, or with the mouse: what the page's media queries see follows, and which
    /// keyboard a field gets.
    fn device(&mut self, page: &mut Page<'_>, touch: bool) {
        // What the game set itself stays.
        if page.doc.media_input() == media(!touch) {
            page.doc.set_media_input(media(touch));
        }
        self.keyboard(page, touch);
    }

    /// Fields get Ruin's keyboard, if they ever do, once the player touches, until they use the mouse or a key.
    fn keyboard(&self, page: &mut Page<'_>, touch: bool) {
        let mode = if touch {
            KeyboardMode::OnScreen
        } else {
            KeyboardMode::Host
        };
        if self.own_keyboard && page.doc.keyboard_mode(User::FIRST) != mode {
            page.doc.set_keyboard_mode(User::FIRST, mode);
        }
    }

    fn move_mouse(&mut self, page: &mut Page<'_>, at: Vec2) {
        self.mouse = Some(at);
        let pointer = page.mouse(at);
        if page.inspect(at, |_| Input::PointerMove(pointer)) || !page.takes.pointer {
            self.leave(page);
        } else if self.press == Some(Owner::Page) || page.place.contains(at) {
            let pointer = page.mouse(at);
            self.over = page.send(Input::PointerMove(pointer)).taken;
            self.pointed = true;
        } else {
            self.leave(page);
        }
    }

    fn leave(&mut self, page: &mut Page<'_>) {
        self.over = false;
        if std::mem::take(&mut self.pointed) {
            let away = Pointer::mouse(0.0, 0.0).at_time(page.now);
            page.send(Input::PointerLeave(away));
        }
    }

    fn press(&mut self, page: &mut Page<'_>, button: MouseButton, at: Vec2) {
        let Some(name) = names::button(button) else { return };
        let down = Input::PointerDown {
            pointer: page.mouse(at),
            button: name,
        };
        if page.inspect(at, |_| down) {
            self.mouse = Some(at);
            self.pointer_taken = true;
            return;
        }
        if !page.takes.pointer {
            return;
        }
        self.device(page, false);
        if self.mouse != Some(at) || !self.pointed {
            self.move_mouse(page, at);
        }
        if !self.buttons.contains(&button) {
            self.buttons.push(button);
        }
        let owner = match self.press {
            Some(Owner::Game) => Owner::Game,
            // Another button of a mouse the page has is the page's too.
            Some(Owner::Page) => {
                page.send(down);
                Owner::Page
            }
            None if page.place.contains(at) && page.send(down).taken => Owner::Page,
            None => Owner::Game,
        };
        self.press = Some(owner);
        self.pointer_taken |= owner == Owner::Page;
    }

    fn release(&mut self, page: &mut Page<'_>, button: MouseButton, at: Vec2) {
        let Some(name) = names::button(button) else { return };
        let pointer = page.mouse(at);
        if page.inspect(at, |_| Input::PointerUp { pointer, button: name }) {
            self.pointer_taken = true;
            // One pressed on the page before the inspector opened.
            self.buttons.retain(|b| *b != button);
            if self.buttons.is_empty() {
                self.press = None;
            }
            return;
        }
        // macroquad also says a button came up when the mouse comes back to the window.
        let Some(owner) = self.press else { return };
        if !self.buttons.contains(&button) {
            return;
        }
        if owner == Owner::Page || page.place.contains(at) {
            page.send(Input::PointerUp { pointer, button: name });
        }
        match owner {
            Owner::Page => self.pointer_taken = true,
            Owner::Game => self.game_released = true,
        }
        self.buttons.retain(|b| *b != button);
        if self.buttons.is_empty() {
            self.press = None;
            // What's under the mouse now, after a drag held it.
            self.move_mouse(page, at);
        }
    }

    /// The wheel turned. The page has it when something in it scrolls, or the mouse is on one of its elements: a list
    /// at its end doesn't zoom the game's camera.
    fn wheel(&mut self, page: &mut Page<'_>, by: Vec2, notches: bool) {
        let zoom = page.place.scale / page.place.dpi;
        let by = if notches { by } else { by / zoom };
        let (dx, dy) = if self.mods.shift && by.x == 0.0 {
            (by.y, 0.0)
        } else {
            (by.x, by.y)
        };
        let turned = Input::Wheel { dx, dy };
        if self.mouse.is_some_and(|at| page.inspect(at, |_| turned)) {
            self.pointer_taken = true;
            return;
        }
        if !self.pointed {
            return;
        }
        let taken = page.send(turned).taken;
        self.pointer_taken |= taken || self.over();
    }

    fn touch(&mut self, page: &mut Page<'_>, phase: TouchPhase, id: u64, at: Vec2) {
        let inside = page.place.contains(at);
        let pointer = page.touch(id, at);
        let button = Button::Primary;
        let touched = match phase {
            TouchPhase::Started => Input::PointerDown { pointer, button },
            TouchPhase::Moved => Input::PointerMove(pointer),
            TouchPhase::Ended => Input::PointerUp { pointer, button },
            TouchPhase::Cancelled => Input::PointerCancel(pointer),
        };
        if page.inspect(at, |_| touched) {
            self.pointer_taken = true;
            if matches!(phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                self.touches.retain(|t| t.0 != id);
            }
            return;
        }
        if !page.takes.pointer {
            return;
        }
        if phase == TouchPhase::Started {
            self.device(page, true);
            // The mouse isn't where the player is any more.
            self.leave(page);
            let took = inside && page.send(touched).taken;
            let owner = if took { Owner::Page } else { Owner::Game };
            self.touches.retain(|t| t.0 != id);
            self.touches.push((id, owner));
            self.pointer_taken |= took;
            return;
        }
        let Some(&(_, owner)) = self.touches.iter().find(|t| t.0 == id) else {
            return;
        };
        if inside || owner == Owner::Page {
            page.send(touched);
        }
        self.pointer_taken |= owner == Owner::Page;
        if phase != TouchPhase::Moved {
            self.touches.retain(|t| t.0 != id);
        }
    }

    /// Takes the mouse from the page: nothing it pressed is clicked.
    fn drop_mouse(&mut self, page: &mut Page<'_>) {
        match self.press.take() {
            Some(Owner::Page) => {
                let pointer = page.mouse(self.mouse.unwrap_or_default());
                page.send(Input::PointerCancel(pointer));
            }
            Some(Owner::Game) => self.game_released = true,
            None => {}
        }
        self.buttons.clear();
        self.leave(page);
    }

    /// Takes the mouse and every touch: the game turned the page's pointer input off.
    fn drop_pointers(&mut self, page: &mut Page<'_>) {
        for (id, owner) in std::mem::take(&mut self.touches) {
            if owner == Owner::Page {
                let pointer = Pointer::touch(id, 0.0, 0.0).at_time(page.now);
                page.send(Input::PointerCancel(pointer));
            }
        }
        self.drop_mouse(page);
    }

    fn key(&mut self, page: &mut Page<'_>, key: KeyCode, mods: KeyMods, (down, repeat): (bool, bool)) {
        self.mods = names::modifiers(self.mods, key, mods, down);
        self.last = down.then_some(key).or(self.last);
        let had = self.taken.contains(&key);
        let (name, code) = names::key(key, self.mods.shift);
        let event = if down {
            KeyEvent::down(name, code)
        } else {
            KeyEvent::up(name, code)
        };
        let event = Input::Key(event.with_mods(self.mods).repeated(repeat));
        let mut took = page.inspector.typed(page.doc, event, page.place, self.mouse);
        // The page hears a key it took come up, whatever it takes now, so it doesn't keep it held.
        if !took && (page.takes_keys() || had) {
            if down {
                self.keyboard(page, false);
            }
            took = page.send(event).taken;
        } else if !took && down && page.hears_keys() {
            took = page.doc.access_key(User::FIRST, event).taken;
        }
        self.taken.retain(|k| *k != key);
        if down && (took || had) {
            self.taken.push(key);
        }
        self.keys_taken |= took || had;
    }

    /// What a key typed, or an input method committed. A key's comes after it.
    fn text(&mut self, page: &mut Page<'_>, c: char) {
        // macOS has characters of its own for the arrow and function keys.
        let types = !c.is_control() && !('\u{f700}'..='\u{f8ff}').contains(&c);
        let c = if WEB {
            names::web_char(c, self.last, self.mods.shift)
        } else {
            c
        };
        if !types || self.mods.shortcut() {
            return;
        }
        let mut bytes = [0; 4];
        let text = Input::Text(c.encode_utf8(&mut bytes));
        self.keys_taken |= page.inspector.typed(page.doc, text, page.place, self.mouse)
            || (page.takes_keys() && page.send(text).taken);
    }
}
