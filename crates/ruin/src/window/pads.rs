//! Gamepads. The window reads them itself, through gilrs, on a thread of its own that sleeps until one is touched,
//! plugged in or unplugged, so a page at rest stays at rest. (Windows has no such news to wait for: gilrs looks at its
//! gamepads 125 times a second there, on a thread of its own, and wakes this one when something changed.)
//!
//! Only this window does: an engine reads its gamepads and gives them to the document itself
//! ([`Input::Pad`](crate::document::Input::Pad)), and has no such thread.

use crate::document::{Input as PageInput, Key, KeyboardMode, PadAxis, PadButton, PadKind, User};
use crate::window::Page;
use crate::window::app::AppInput;

#[cfg(all(
    feature = "gamepads",
    any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu"))
))]
mod read;
#[cfg(all(
    feature = "gamepads",
    any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu"))
))]
mod steam;

#[cfg(all(
    feature = "gamepads",
    any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu"))
))]
pub(crate) use read::start;

/// There's nothing here to read gamepads with.
#[cfg(not(all(
    feature = "gamepads",
    any(windows, target_os = "macos", all(target_os = "linux", target_env = "gnu"))
)))]
pub(crate) fn start(_: Gamepads, _: winit::event_loop::EventLoopProxy<crate::window::pipeline::HostEvent>) {}

/// Whose the gamepads plugged in are: see [`Options::gamepads`](crate::window::Options::gamepads).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamepads {
    /// The first is player 1's, along with the keyboard and mouse, the next player 2's and so on, up to 8. One
    /// unplugged leaves its place free, and gets it back when it's plugged in again.
    #[default]
    Players,
    /// All of them are player 1's: whichever is picked up plays, as a game for one wants.
    OnePlayer,
    /// The window reads none: the app does it, or wants none.
    Off,
}

/// News of a player's gamepad.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code, reason = "a build that reads no gamepads makes none")]
pub(crate) enum PadEvent {
    /// The player has another gamepad than before, or none.
    Now(Option<PadKind>),
    Button {
        button: PadButton,
        down: bool,
    },
    Axis {
        axis: PadAxis,
        value: f32,
    },
}

/// What a player holds on their gamepad that the page didn't take, for the app.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Held {
    pub(crate) kind: Option<PadKind>,
    pub(crate) buttons: u32,
    pub(crate) axes: [f32; 4],
    /// Whether the player types on Ruin's on-screen keyboard because they play with a gamepad, and not because the app
    /// says so.
    typing: bool,
}

impl Page {
    /// News of `user`'s gamepad: the page takes what it does with it, and the app hears of all of it. While the window
    /// doesn't have the keyboard, the buttons and sticks are another program's.
    pub(crate) fn pad(&mut self, user: User, event: PadEvent) {
        let input = match event {
            PadEvent::Now(kind) => {
                // What was held on the last one is let go of, unclicked.
                self.let_go_of_pad(user);
                self.doc.set_pad(user, kind);
                self.app.pads[user.index()].kind = kind;
                self.app.push(AppInput::PadChanged { user, kind });
                return;
            }
            _ if !self.app.focused => return,
            PadEvent::Button { button, down } => PageInput::Pad { button, down },
            PadEvent::Axis { axis, value } => PageInput::Axis { axis, value },
        };
        let scroll = self.scroll;
        if matches!(event, PadEvent::Button { down: true, .. }) && self.doc.keyboard_mode(user) == KeyboardMode::Host {
            // Nobody types with a gamepad on the keyboard across the room.
            self.doc.set_keyboard_mode(user, KeyboardMode::OnScreen);
            self.app.pads[user.index()].typing = true;
        }
        let mut r = self.doc.input(user, input);
        // A page nothing on has the focus yet is entered by the first direction, as Tab enters it. An app's, the app
        // focuses: the d-pad may be its game's.
        if let PageInput::Pad { button, down: true } = input
            && matches!(
                button,
                PadButton::Up | PadButton::Down | PadButton::Left | PadButton::Right
            )
            && !r.taken
            && !self.app.on
            && self.doc.focused(user).is_none()
        {
            let (key, shift) = (Key::Tab, false);
            r = self.doc.input(user, PageInput::Nav { key, down: true, shift });
        }
        self.respond(r);
        let taken = r.taken || self.scroll != scroll;
        self.app.pad(user, event, taken);
    }

    /// Lets go, unclicked, of what `user` holds on their gamepad.
    fn let_go_of_pad(&mut self, user: User) {
        let held = &mut self.app.pads[user.index()];
        if held.kind.is_some() {
            (held.buttons, held.axes) = (0, [0.0; 4]);
            let r = self.doc.input(user, PageInput::Blur);
            self.respond(r);
        }
    }

    /// After other input: a player back at the keyboard types on it, once the on-screen one they opened is closed.
    pub(crate) fn back_to_keys(&mut self) {
        for user in User::ALL {
            if self.app.pads[user.index()].typing
                && self.doc.playing_with(user).is_none()
                && !self.doc.keyboard_open(user)
            {
                self.app.pads[user.index()].typing = false;
                self.doc.set_keyboard_mode(user, KeyboardMode::Host);
            }
        }
    }

    /// The window lost the keyboard: every player lets go of their gamepad.
    pub(crate) fn blur_pads(&mut self) {
        for user in User::ALL {
            self.let_go_of_pad(user);
        }
    }
}
