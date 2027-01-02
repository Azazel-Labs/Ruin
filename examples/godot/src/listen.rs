//! What a page hears that isn't sent to its control: what the player does anywhere, for one that only watches; a click
//! beside a page, which closes what's open on it; and its elements' own keys (`accesskey`), which are pressed wherever
//! Godot's focus is.

use std::cell::Cell;

use godot::classes::control::{FocusMode, MouseFilter};
use godot::classes::{INode, InputEvent, InputEventMouse, InputEventMouseButton, InputEventScreenTouch, Node};
use godot::global::MouseButton;
use godot::prelude::*;
use ruin::{KeyOutcome, Takes};

use crate::input;
use crate::view::RuinView;

thread_local! {
    /// The last event that a page which takes everything had: the pages behind it don't hear their keys in it.
    static KEPT: Cell<Option<InstanceId>> = const { Cell::new(None) };
}

/// A node inside a view that has Godot's callbacks for input: the view's own are for a script on it.
#[derive(GodotClass)]
#[class(base = Node, no_init, internal)]
pub struct RuinEars {
    view: Gd<RuinView>,
    base: Base<Node>,
}

impl RuinEars {
    pub fn of(view: Gd<RuinView>) -> Gd<RuinEars> {
        Gd::from_init_fn(|base| RuinEars { view, base })
    }

    /// Runs `f` on the view with this let go of, as a signal's handler may do anything.
    fn tell(&mut self, f: impl FnOnce(&mut RuinView)) {
        let mut view = self.view.clone();
        let _let_go = self.base_mut();
        if view.is_instance_valid() {
            f(&mut view.bind_mut());
        }
    }
}

#[godot_api]
impl INode for RuinEars {
    /// Before any control has the event.
    fn input(&mut self, event: Gd<InputEvent>) {
        self.tell(|view| view.watch(&event));
    }

    /// After the control that has the focus, if it had no use for the event, and before the game's `_unhandled_input`. Godot
    /// asks the nodes that are last in the tree first.
    fn shortcut_input(&mut self, event: Gd<InputEvent>) {
        self.tell(|view| view.hear(&event));
    }
}

impl RuinView {
    /// Gives the page `takes_input`, and its control the settings that go with it.
    pub(crate) fn follow_takes(&mut self) {
        let takes = self.takes();
        if let Some(page) = self.open.as_mut() {
            page.doc.set_takes(takes);
        }
        if !self.connected || self.panel.is_some() {
            return;
        }
        if takes == Takes::Nothing {
            if self.was.is_none() {
                self.was = Some(self.with_host(|host| {
                    let was = (host.get_mouse_filter(), host.get_focus_mode());
                    host.set_mouse_filter(MouseFilter::IGNORE);
                    host.set_focus_mode(FocusMode::NONE);
                    was
                }));
            }
        } else if let Some((mouse, focus)) = self.was.take() {
            self.with_host(|host| {
                host.set_mouse_filter(mouse);
                host.set_focus_mode(focus);
            });
        }
    }

    /// `takes_input` as Ruin has it.
    pub(crate) fn takes(&self) -> Takes {
        match self.takes_input {
            RuinView::TAKES_EVERYWHERE => Takes::Everywhere,
            RuinView::TAKES_NOTHING => Takes::Nothing,
            _ => Takes::Shown,
        }
    }

    /// Whether the page is on the screen, where the player's input can be for it.
    fn listens(&self) -> bool {
        self.panel.is_none() && self.open.is_some() && self.host().is_visible_in_tree()
    }

    /// All of the input in the page's viewport, before any control has it.
    fn watch(&mut self, event: &Gd<InputEvent>) {
        if !self.listens() || input::is_emulated(event) {
            return;
        }
        let Some(event) = self.host().make_input_local(event) else {
            return;
        };
        let scale = self.scale();
        if self.takes() == Takes::Nothing {
            if let Ok(m) = event.clone().try_cast::<InputEventMouse>() {
                self.mouse_at(m.get_position() / scale);
            }
        } else {
            // A click beside what the page shows is for what's behind it, but closes a menu that's open on the page and ends
            // typing in its fields.
            let button = event.clone().try_cast::<InputEventMouseButton>().ok();
            let finger = event.clone().try_cast::<InputEventScreenTouch>().ok();
            let click = match (&button, &finger) {
                (Some(b), _) if is_wheel(b.get_button_index()) => None,
                (Some(b), _) => Some((b.get_position(), b.is_pressed())),
                (_, Some(f)) => Some((f.get_position(), f.is_pressed())),
                _ => None,
            };
            let Some((at, down)) = click else { return };
            let beside = if down { !self.covers(at) } else { self.pressed_beside };
            self.pressed_beside = down && beside;
            if !beside {
                return;
            }
        }
        let Some(page) = self.open.as_mut() else { return };
        input::forward(page, &event, scale);
        let happened = page.happened();
        self.tell(happened);
        self.play_touch();
    }

    /// What no control had a use for: a key that an element of the page has as its `accesskey`.
    fn hear(&mut self, event: &Gd<InputEvent>) {
        // One that only watches has had it.
        if !self.listens() || self.takes() == Takes::Nothing || KEPT.get() == Some(event.instance_id()) {
            return;
        }
        if self.opens_inspector(event) {
            return;
        }
        let takes = self.takes();
        let Some(page) = self.open.as_mut() else { return };
        let Some(pressed) = input::press_access_key(page, event) else {
            return;
        };
        if takes == Takes::Everywhere {
            KEPT.set(Some(event.instance_id()));
        }
        if !pressed.taken {
            return;
        }
        let happened = page.happened();
        let types = matches!(pressed.outcome, KeyOutcome::Focused(_));
        self.with_host(|host| {
            if types && host.get_focus_mode() != FocusMode::NONE {
                host.grab_focus();
            }
            if let Some(mut viewport) = host.get_viewport() {
                viewport.set_input_as_handled();
            }
        });
        self.tell(happened);
    }
}

#[cfg(feature = "inspector")]
impl RuinView {
    /// Opens the inspector for Ctrl+Shift+W that no control had: nobody has to click the page first.
    fn opens_inspector(&mut self, event: &Gd<InputEvent>) -> bool {
        let Ok(k) = event.clone().try_cast::<godot::classes::InputEventKey>() else {
            return false;
        };
        let chord = k.get_keycode() == godot::global::Key::W && k.is_ctrl_pressed() && k.is_shift_pressed();
        if !chord || !k.is_pressed() || k.is_echo() || !crate::page::is_for_developers() {
            return false;
        }
        self.show_inspector(true);
        self.with_host(|host| {
            host.grab_focus();
            if let Some(mut viewport) = host.get_viewport() {
                viewport.set_input_as_handled();
            }
        });
        true
    }
}

#[cfg(not(feature = "inspector"))]
impl RuinView {
    #[allow(clippy::unused_self)]
    fn opens_inspector(&self, _: &Gd<InputEvent>) -> bool {
        false
    }
}

fn is_wheel(button: MouseButton) -> bool {
    matches!(
        button,
        MouseButton::WHEEL_UP | MouseButton::WHEEL_DOWN | MouseButton::WHEEL_LEFT | MouseButton::WHEEL_RIGHT
    )
}
