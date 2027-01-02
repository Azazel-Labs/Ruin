//! Input from any host, in one form: a window system, a browser, or a game engine maps its own events to
//! [`Input`]s and hands them to [`Document::input`], one user at a time, and the [`Response`] says whether the
//! page took each one (what it didn't, the host passes on, to its game say) and what it did that's the host's
//! to act on. Positions are the page's CSS pixels: the host takes away its own offset and scale (and its own
//! scroll of the page, when it scrolls the page itself).
//!
//! - Pointers: a mouse, touches, a pen and its eraser, each with an id and what the device knows (pressure,
//!   tilt, twist, contact size). A mouse or pen hovers, presses and clicks; a touch taps, drags to scroll (and
//!   flings), and two touches pan and pinch. `touch-action` keeps a drag for the page instead, as a game's
//!   on-screen stick wants. [`Document::pointer`] has the last state, for drawing.
//! - Keys, as a browser names them ([`KeyEvent`]): the layout's `key` and the physical `code`, so shortcuts
//!   work on any layout (Ctrl+C on a Cyrillic one too), AltGr types rather than shortcuts, and dead keys and
//!   an input method's keys wait for their text. Hosts that have their own idea of keys send [`Input::Nav`].
//! - Text: [`Input::Text`] for what keys type, a paste, or an input method's commit; [`Input::Compose`] for
//!   an input method's composition, shown in the field until it's committed.
//! - Gamepads: buttons and sticks of the standard layout, navigating the focus (with repeat while held),
//!   activating, going back, and scrolling with the right stick.
//! - Swipes on a touch surface that isn't the screen, such as an Apple TV's remote: they move the focus, scroll, and
//!   move sliders.
//! - Gestures a host recognizes itself (a touchpad's pinch, rotate and two-finger pan).
//!
//! Typing comes in three ways, chosen per user with [`Document::set_keyboard_mode`]:
//! - a keyboard the host has: keys come in as [`Input::Key`] and what they type as [`Input::Text`]. While a
//!   user edits a field, [`Document::text_input`] says where it is, where the caret is, and what it takes, for
//!   the host to show its system keyboard there, place an input method's candidates, or bring up the field a
//!   browser types into;
//! - a text prompt of the system's own, as a console has: the host shows it while [`Document::text_input`] is
//!   `Some`, with the field's value, and puts what was typed back with [`Document::commit_text`];
//! - Ruin's own on-screen keyboard ([`crate::document::KeyboardMode::OnScreen`]), driven by the same pointer, keys and
//!   gamepad, which needs nothing of the host.
//!
//! What goes on while nothing comes in (a held direction's repeat, a fling, the right stick's scroll) moves
//! with [`Document::set_time`], and [`Document::is_animating`] is true meanwhile.

mod access_key;
mod adjust;
mod context;
mod keys;
mod pad;
mod pointer;
mod swipe;
#[cfg(test)]
mod swipe_tests;
mod takes;
#[cfg(test)]
mod tests;
mod touch_controls;
mod trigger;

use crate::Change;
pub(crate) use access_key::ATTRIBUTE as ACCESS_KEY;
pub use adjust::TapArea;
pub use swipe::Swipe;
pub use takes::Takes;
pub(crate) use touch_controls::{CHECKED as TOUCH_CHECKED, TOUCH_SHEET, TouchControls};
pub use touch_controls::{TOUCH_STYLE, TouchEvent, TouchEventKind, TouchPad, TouchPadChange, TouchPlace};

use crate::dom::USERS;
use crate::hash::SlimMap;
use crate::layout::Rect;

use crate::document::focus::{FocusFrom, Key, KeyOutcome, User};
use crate::document::{Document, KeyboardMode, NodeId};

/// Commands follow the same keyboard layouts as the built-in editing shortcuts.
pub(super) fn command_letter(key: &str, code: &str) -> Option<char> {
    keys::shortcut_letter(key, code)
}

/// A pointer's button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Button {
    /// The main button: the left mouse button, a touch, a pen's tip.
    Primary,
    /// The right mouse button, a pen's barrel button.
    Secondary,
    /// The wheel's button.
    Middle,
    /// A mouse's back and forward buttons.
    Back,
    Forward,
}

/// What a pointer is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PointerKind {
    Mouse,
    /// A finger on a touch screen.
    Touch,
    /// A pen's tip, hovering over a tablet or touching it.
    Pen,
    /// A pen's eraser end.
    Eraser,
    /// Something else that points.
    Other,
}

impl PointerKind {
    /// Pointers of a kind that share ids: a pen and its eraser are one.
    fn family(self) -> u8 {
        match self {
            PointerKind::Mouse => 0,
            PointerKind::Touch => 1,
            PointerKind::Pen | PointerKind::Eraser => 2,
            PointerKind::Other => 3,
        }
    }
}

/// A pointer's state as an event has it. Made with [`Pointer::mouse`], [`Pointer::touch`], [`Pointer::pen`]
/// or [`Pointer::new`], with what the device knows added.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Pointer {
    /// The host's id for it, unique among its kind's pointers that are down at once (a touch's id; 0 for the
    /// mouse).
    pub id: u64,
    pub kind: PointerKind,
    /// Where it is on the page.
    pub x: f32,
    pub y: f32,
    /// How hard it presses, from 0 to 1; a mouse presses 0.5 while a button is down, as a browser has it.
    pub pressure: f32,
    /// A pen's tilt from upright, in degrees: toward the right (`x`) and toward the user (`y`).
    pub tilt: (f32, f32),
    /// A pen's turn about its own axis, in degrees.
    pub twist: f32,
    /// A touch's contact size, in CSS pixels.
    pub size: (f32, f32),
    /// When the event happened, in seconds on the host's clock; `NaN` when it doesn't say, and the document's
    /// clock ([`Document::set_time`]) stands in. It times double clicks and a fling's speed.
    pub time: f64,
}

impl Pointer {
    /// A pointer of `kind` with id `id` at `(x, y)`, knowing nothing more.
    pub fn new(kind: PointerKind, id: u64, x: f32, y: f32) -> Pointer {
        Pointer {
            id,
            kind,
            x,
            y,
            pressure: 0.0,
            tilt: (0.0, 0.0),
            twist: 0.0,
            size: (1.0, 1.0),
            time: f64::NAN,
        }
    }

    /// The mouse, at `(x, y)`.
    pub fn mouse(x: f32, y: f32) -> Pointer {
        Pointer::new(PointerKind::Mouse, 0, x, y)
    }

    /// Touch `id` at `(x, y)`.
    pub fn touch(id: u64, x: f32, y: f32) -> Pointer {
        Pointer {
            pressure: 0.5,
            ..Pointer::new(PointerKind::Touch, id, x, y)
        }
    }

    /// The pen at `(x, y)`, pressing as hard as `pressure`.
    pub fn pen(x: f32, y: f32, pressure: f32) -> Pointer {
        Pointer {
            pressure,
            ..Pointer::new(PointerKind::Pen, 0, x, y)
        }
    }

    pub fn with_pressure(self, pressure: f32) -> Pointer {
        Pointer { pressure, ..self }
    }

    pub fn with_tilt(self, x: f32, y: f32) -> Pointer {
        Pointer { tilt: (x, y), ..self }
    }

    pub fn with_twist(self, twist: f32) -> Pointer {
        Pointer { twist, ..self }
    }

    pub fn with_size(self, width: f32, height: f32) -> Pointer {
        Pointer {
            size: (width, height),
            ..self
        }
    }

    /// At `seconds` on the host's clock.
    pub fn at_time(self, seconds: f64) -> Pointer {
        Pointer { time: seconds, ..self }
    }

    /// Whether this is the same pointer as `other`: the same id among the same kind.
    fn same(&self, other: &Pointer) -> bool {
        self.id == other.id && self.kind.family() == other.kind.family()
    }
}

/// The modifier keys held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// The Windows key, or Command on a Mac.
    pub meta: bool,
    /// AltGr, which types a layout's third character; a host that can't tell it from Ctrl+Alt leaves it off,
    /// and Ctrl+Alt counts as AltGr.
    pub alt_graph: bool,
}

impl Modifiers {
    pub const NONE: Modifiers = Modifiers {
        shift: false,
        ctrl: false,
        alt: false,
        meta: false,
        alt_graph: false,
    };

    pub const SHIFT: Modifiers = Modifiers::NONE.with_shift(true);
    pub const CTRL: Modifiers = Modifiers::NONE.with_ctrl(true);
    pub const ALT: Modifiers = Modifiers::NONE.with_alt(true);
    /// The Windows key, or Command on a Mac.
    pub const META: Modifiers = Modifiers::NONE.with_meta(true);
    pub const ALT_GRAPH: Modifiers = Modifiers::NONE.with_alt_graph(true);

    pub const fn with_shift(self, shift: bool) -> Modifiers {
        Modifiers { shift, ..self }
    }

    pub const fn with_ctrl(self, ctrl: bool) -> Modifiers {
        Modifiers { ctrl, ..self }
    }

    pub const fn with_alt(self, alt: bool) -> Modifiers {
        Modifiers { alt, ..self }
    }

    pub const fn with_meta(self, meta: bool) -> Modifiers {
        Modifiers { meta, ..self }
    }

    pub const fn with_alt_graph(self, alt_graph: bool) -> Modifiers {
        Modifiers { alt_graph, ..self }
    }

    /// Whether these make a key a shortcut (Ctrl or Command, without Alt or AltGr, which type).
    pub fn shortcut(self) -> bool {
        (self.ctrl || self.meta) && !self.alt && !self.alt_graph
    }

    /// Whether a key held with them is a shortcut of anyone's: as [`Modifiers::shortcut`], or Alt's, for a menu.
    pub(crate) fn chord(self) -> bool {
        self.shortcut() || (self.alt && !self.ctrl && !self.alt_graph)
    }
}

/// The keys held in either: `Modifiers::CTRL | Modifiers::SHIFT`.
impl std::ops::BitOr for Modifiers {
    type Output = Modifiers;

    fn bitor(self, other: Modifiers) -> Modifiers {
        Modifiers {
            shift: self.shift || other.shift,
            ctrl: self.ctrl || other.ctrl,
            alt: self.alt || other.alt,
            meta: self.meta || other.meta,
            alt_graph: self.alt_graph || other.alt_graph,
        }
    }
}

/// Whether [`Document::commit_text`] submits the field once its text is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Submit {
    /// The text goes in, and the user is still editing.
    No,
    /// Then the field is submitted, as Enter would.
    Yes,
}

ruin_css::when!(Submit: Yes else No);

/// A key going down or up, as a browser's keyboard event has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct KeyEvent<'a> {
    /// What the key means on the user's layout, as the UI Events spec names it: `"a"`, `"A"`, `"ф"`, `"Enter"`,
    /// `"ArrowLeft"`, `" "`, `"Dead"` (an accent waiting for its letter), `"Process"` (an input method took
    /// it), or `"Unidentified"`.
    pub key: &'a str,
    /// Which key it is on the keyboard, whatever the layout: `"KeyA"`, `"Enter"`, `"Space"`, `"Numpad4"`; empty
    /// when the host can't say.
    pub code: &'a str,
    pub down: bool,
    /// Whether it's the key repeating while held.
    pub repeat: bool,
    pub mods: Modifiers,
}

impl<'a> KeyEvent<'a> {
    /// Key `key` (with `code`) going down.
    pub fn down(key: &'a str, code: &'a str) -> KeyEvent<'a> {
        KeyEvent {
            key,
            code,
            down: true,
            repeat: false,
            mods: Modifiers::NONE,
        }
    }

    /// Key `key` (with `code`) coming up.
    pub fn up(key: &'a str, code: &'a str) -> KeyEvent<'a> {
        KeyEvent {
            down: false,
            ..KeyEvent::down(key, code)
        }
    }

    pub fn with_mods(self, mods: Modifiers) -> KeyEvent<'a> {
        KeyEvent { mods, ..self }
    }

    pub fn repeated(self, repeat: bool) -> KeyEvent<'a> {
        KeyEvent { repeat, ..self }
    }
}

/// A gamepad's button, by where it is on the standard layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PadButton {
    /// The face buttons: bottom (A, Cross), right (B, Circle), left (X, Square) and top (Y, Triangle).
    South,
    East,
    West,
    North,
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    /// The smaller middle buttons: Back, View, Share or Select; and Start, Menu or Options.
    Select,
    Start,
    /// The sticks, pressed in.
    LeftStick,
    RightStick,
    /// The d-pad.
    Up,
    Down,
    Left,
    Right,
    /// The logo button.
    Home,
}

impl PadButton {
    /// The button at `index` of the W3C standard gamepad layout, as a browser's `Gamepad.buttons` has them.
    pub fn standard(index: usize) -> Option<PadButton> {
        use PadButton::*;
        const ORDER: [PadButton; 17] = [
            South,
            East,
            West,
            North,
            LeftBumper,
            RightBumper,
            LeftTrigger,
            RightTrigger,
            Select,
            Start,
            LeftStick,
            RightStick,
            Up,
            Down,
            Left,
            Right,
            Home,
        ];
        ORDER.get(index).copied()
    }
}

/// A gamepad's stick, as [`Behavior::stick`](crate::document::Behavior::stick) has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Stick {
    Left,
    Right,
}

/// A gamepad's stick axis. Each goes from -1 to 1: right is positive `x`, down is positive `y`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PadAxis {
    LeftX,
    LeftY,
    RightX,
    RightY,
}

impl PadAxis {
    /// The axis at `index` of the W3C standard gamepad layout, as a browser's `Gamepad.axes` has them.
    pub fn standard(index: usize) -> Option<PadAxis> {
        [PadAxis::LeftX, PadAxis::LeftY, PadAxis::RightX, PadAxis::RightY]
            .get(index)
            .copied()
    }
}

/// A two-finger gesture's change since its last event: how far it panned, how much it scaled and turned,
/// about its center. A touchpad's pinch, rotate and two-finger pan come from the host this way, and two touches
/// on the page make them too.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Gesture {
    /// Its center, on the page.
    pub x: f32,
    pub y: f32,
    /// How far the fingers moved, in CSS pixels: the content follows them, so a pan up scrolls down.
    pub pan: (f32, f32),
    /// The scale it made, as a factor: above 1 spreads the fingers (zooms in).
    pub scale: f32,
    /// How far it turned, in degrees clockwise.
    pub rotation: f32,
}

impl Gesture {
    /// A gesture at `(x, y)` that does nothing yet.
    pub fn at(x: f32, y: f32) -> Gesture {
        Gesture {
            x,
            y,
            pan: (0.0, 0.0),
            scale: 1.0,
            rotation: 0.0,
        }
    }

    /// What a finger going from `last` to `now` makes with another at `other`.
    fn between(last: &Pointer, now: &Pointer, other: &Pointer) -> Gesture {
        let mid = |a: &Pointer| ((a.x + other.x) / 2.0, (a.y + other.y) / 2.0);
        let apart = |a: &Pointer| (a.x - other.x).hypot(a.y - other.y);
        let angle = |a: &Pointer| (a.y - other.y).atan2(a.x - other.x);
        let (c0, c1) = (mid(last), mid(now));
        let (d0, d1) = (apart(last), apart(now));
        let mut turn = (angle(now) - angle(last)).to_degrees();
        if turn > 180.0 {
            turn -= 360.0;
        } else if turn < -180.0 {
            turn += 360.0;
        }
        Gesture {
            x: c1.0,
            y: c1.1,
            pan: (c1.0 - c0.0, c1.1 - c0.1),
            scale: if d0 > 0.0 { d1 / d0 } else { 1.0 },
            rotation: turn,
        }
    }

    pub fn with_pan(self, dx: f32, dy: f32) -> Gesture {
        Gesture { pan: (dx, dy), ..self }
    }

    pub fn with_scale(self, scale: f32) -> Gesture {
        Gesture { scale, ..self }
    }

    pub fn with_rotation(self, degrees: f32) -> Gesture {
        Gesture {
            rotation: degrees,
            ..self
        }
    }

    /// Whether it scales or turns.
    fn transforms(&self) -> bool {
        self.scale != 1.0 || self.rotation != 0.0
    }
}

/// CSS pixels a mouse wheel's line (a notch) scrolls, for a host turning lines into [`Input::Wheel`]'s pixels: what
/// browsers scroll.
pub const WHEEL_LINE: f32 = 40.0;

/// One input event for a user, as [`Document::input`] takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Input<'a> {
    /// A pointer moved (a mouse or pen hovering, or anything dragging).
    PointerMove(Pointer),
    /// A pointer's button went down: a mouse button, a touch's contact, a pen's tip.
    PointerDown { pointer: Pointer, button: Button },
    /// A pointer's button came up.
    PointerUp { pointer: Pointer, button: Button },
    /// A pointer left the page: the mouse out of the window, a pen out of range.
    PointerLeave(Pointer),
    /// The system took a pointer away mid-press (a touch turned into its own gesture): nothing it pressed is
    /// clicked.
    PointerCancel(Pointer),
    /// A wheel or a touchpad scrolled, in CSS pixels: positive `dy` scrolls down (the content moves up), as a
    /// browser's wheel event's `deltaY` does. A host turns lines ([`WHEEL_LINE`]) and pages into pixels, and
    /// Shift+wheel into `dx`, as its platform does.
    Wheel { dx: f32, dy: f32 },
    /// A gesture the host recognized: its pan scrolls like a wheel, and its scale and turn come back in
    /// [`Response::gesture`].
    Gesture(Gesture),
    /// A key went down or up.
    Key(KeyEvent<'a>),
    /// A key that moves the focus or acts on it, for hosts that map keys (or anything else) to actions
    /// themselves.
    Nav { key: Key, down: bool, shift: bool },
    /// Text typed into the field the user is editing: what a key typed (send it after its [`Input::Key`],
    /// whether that was taken or not: a browser's input event, a window system's text event), a paste, or what
    /// an input method committed (which replaces its composition). Control characters are left out.
    Text(&'a str),
    /// An input method's composition: `text` shown in the field at the caret, not yet typed, with its selected
    /// part `cursor` (bytes of `text`; `None`: the caret at its end). Each replaces the last; empty `text` takes
    /// it back.
    Compose {
        text: &'a str,
        cursor: Option<(usize, usize)>,
    },
    /// A gamepad's button went down or up.
    Pad { button: PadButton, down: bool },
    /// A gamepad's stick moved, to `value` from -1 to 1.
    Axis { axis: PadAxis, value: f32 },
    /// A finger moved on a touch surface that isn't the screen, came down on it or left it: an Apple TV's remote, a
    /// gamepad's touchpad. It moves the focus as arrows do, a step at a time and on for a while when it's flicked,
    /// scrolls where they would, and moves a slider in proportion, or by circling. What's pressed on the surface comes
    /// as [`Input::Key`]s. A laptop's touchpad moves the mouse: that's a pointer.
    Swipe(Swipe),
    /// The host lost the user's input (its window lost the focus): what they pressed is let go unclicked, held
    /// directions stop, and a composition is taken back.
    Blur,
    /// The system's drag came over the page at (`x`, `y`), carrying `data`: what it knows of it then (a browser
    /// tells files' types, not their names, until the drop). [`Response`]'s `taken` says whether a drop target
    /// there takes it, for the host's cursor. See [`crate::document::Drag`].
    DragEnter {
        data: &'a crate::document::DragData,
        x: f32,
        y: f32,
    },
    /// The system's drag moved over the page.
    DragOver { x: f32, y: f32 },
    /// The system's drag left the page, or was called off.
    DragLeave,
    /// The system's drag was dropped at (`x`, `y`), with all it carries when the host has more now than it had
    /// at [`Input::DragEnter`] (a browser's file names). A drop with no enter before it is taken as both.
    /// [`Response::outcome`] is [`KeyOutcome::Dropped`] when a target took it.
    Drop {
        data: Option<&'a crate::document::DragData>,
        x: f32,
        y: f32,
    },
}

/// What an [`Input`] did.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Response {
    /// Whether the page took it: the pointer is over one of its elements (the root element and the body, which
    /// only fill the page, count when they have a background), a button went down on one, a key or text did
    /// something. A host that shares input with a game passes on what wasn't taken. [`Document::set_takes`] has a
    /// page take the pointer all over, or nothing.
    pub taken: bool,
    /// What it did that's the host's to act on: a button or link activated, a field edited or submitted, the
    /// focus moved, text copied.
    pub outcome: KeyOutcome,
    /// Of a scroll (a wheel, a touch's drag, a gesture's pan), what no scroll container on the page took: the
    /// host scrolls its view of the page by it, or passes it on.
    pub unscrolled: (f32, f32),
    /// A gesture's scale and turn (from the host, or two touches), for the host to zoom or turn by. `taken` says
    /// whether the page kept it: what's under it has a `touch-action` without `pinch-zoom`.
    pub gesture: Option<Gesture>,
}

impl From<KeyOutcome> for Response {
    /// What something other than an [`Input`] did ([`Document::access_action`]), as an input's: taken, unless it's
    /// [`KeyOutcome::Ignored`].
    fn from(outcome: KeyOutcome) -> Response {
        Response {
            taken: outcome != KeyOutcome::Ignored,
            outcome,
            ..Response::IGNORED
        }
    }
}

impl Response {
    pub(crate) const IGNORED: Response = Response {
        taken: false,
        outcome: KeyOutcome::Ignored,
        unscrolled: (0.0, 0.0),
        gesture: None,
    };

    pub(crate) fn taken(outcome: KeyOutcome) -> Response {
        Response {
            taken: true,
            outcome,
            ..Response::IGNORED
        }
    }

    pub(crate) fn over(taken: bool) -> Response {
        Response {
            taken,
            ..Response::IGNORED
        }
    }

    /// A key's outcome (or [`Document::commit_text`]'s): taken unless it's [`KeyOutcome::Ignored`].
    pub fn key(outcome: KeyOutcome) -> Response {
        Response {
            taken: outcome.taken(),
            outcome,
            ..Response::IGNORED
        }
    }
}

/// A user typing into a field on the host's keyboard: see [`Document::text_input`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TextInput {
    /// The `input` element: [`Document::value`] has what's in it.
    pub field: NodeId,
    /// Its border box on the page, scrolled where its scroll containers are: what a system keyboard keeps
    /// clear of.
    pub rect: Rect,
    /// The user's caret on the page, as the last update drew it: where an input method's candidates go.
    pub caret: Rect,
    /// What keyboard it wants: see [`Document::input_hints`].
    pub hints: crate::document::TextInputHints,
}

/// The system's clipboard, as a host reaches it: plugged into a document with [`Document::set_clipboard`], it
/// takes what Ctrl+C and Ctrl+X copy (from a field, or text selected on the page) and gives Ctrl+V its text, so
/// the host has nothing more to do for them. Wrap whatever the platform offers: a clipboard library, a game
/// engine's, an app framework's. Its text is shared by every user.
pub trait Clipboard: Send {
    /// The text on the clipboard; `None` when it holds none (or something else, such as an image).
    fn get_text(&mut self) -> Option<String>;
    /// Puts `text` on the clipboard.
    fn set_text(&mut self, text: &str);
}

/// Every user's input state beyond hover, press and focus.
#[derive(Debug, Default)]
pub(crate) struct InputState {
    /// Only pages that register application commands need a registry.
    pub(super) commands: Option<Box<super::commands::Registry>>,
    pointers: pointer::Pointers,
    /// How many times any user's primary button, or finger, went down or came up.
    pub(crate) turns: u64,
    /// What `turns` was when each 3D view was last drawn: see [`Document::gizmo_input`].
    pub(crate) turns_drawn: SlimMap<NodeId, u64>,
    /// Whether the page was laid out or scrolled in this update: see [`Document::point_resting_pointers`].
    pub(crate) page_moved: bool,
    /// What event triggers were last told of where users are.
    triggers: trigger::Seen,
    pads: [pad::Pad; USERS as usize],
    swipes: [swipe::Swiper; USERS as usize],
    /// The text last copied or cut: see [`Document::copied`].
    pub(crate) copied: String,
    /// Each user's modifier keys: see [`Document::modifiers`].
    mods: [Modifiers; USERS as usize],
    /// Whether touch adjustment is off: see [`Document::set_touch_adjustment`].
    touch_adjustment_off: bool,
    /// The scroll containers on their way to a snap position.
    pub(crate) snapping: crate::document::snap::Snapping,
    /// The players' UI, and who each user's input acts as: see [`Document::set_player_input`].
    pub(crate) players: crate::document::players::Players,
    /// The element the pointer input going in is aimed at: see [`Document::point_on`].
    pub(crate) aiming: Option<crate::document::looks::Aim>,
    /// What each plays with: see [`Document::playing_with`].
    pub(crate) playing: [crate::document::pads::PlayingWith; USERS as usize],
    /// The touch game controls: see [`Document::touch_pad`].
    pub(crate) touch: TouchControls,
    /// What the page keeps from what's behind it: see [`Document::set_takes`].
    takes: Takes,
}

impl InputState {
    /// Whether anything moves while no input comes in.
    pub(crate) fn moving(&self) -> bool {
        self.pointers.moving()
            || self.pads.iter().any(pad::Pad::moving)
            || self.swipes.iter().any(swipe::Swiper::moving)
            || self.snapping.moving()
            || self.touch.moving()
    }
}

impl Document {
    /// Takes an input event of `user`'s: see [`Input`] for each. The live frame (from the last
    /// [`Document::update`]) is what's hit; update again to see what changed.
    pub fn input(&mut self, user: User, input: Input<'_>) -> Response {
        // Before it does anything: a click can close the dialog that keeps it.
        let kept = self.keeps(user, &input);
        if self.types_access_key(user, &input) {
            return self.as_taken(kept, Response::taken(KeyOutcome::Ignored));
        }
        let mut r = self.take_input(user, input);
        if !r.taken
            && r.outcome == KeyOutcome::Ignored
            && let Some(pressed) = self.press_access_key(user, &input)
        {
            r = pressed;
        }
        self.as_taken(kept, r)
    }

    fn take_input(&mut self, user: User, input: Input<'_>) -> Response {
        self.sync_focus_domain();
        // A finger on a game's control is the control's alone.
        if let Some(r) = self.touch_control_input(user, &input) {
            return r;
        }
        // Input that reaches into another player's UI may act as them, or not reach it at all.
        let user = match self.route_player(user, &input) {
            crate::document::players::Routed::As(user) => user,
            crate::document::players::Routed::Refused(r) => return r,
        };
        if matches!(
            input,
            Input::PointerMove(_)
                | Input::PointerDown { .. }
                | Input::PointerUp { .. }
                | Input::PointerLeave(_)
                | Input::PointerCancel(_)
        ) {
            self.users[user.index()].aim = self.input.aiming.take();
        }
        self.track_modifiers(user, &input);
        // Any key shows where the focus is, but one of a shortcut.
        let key = match input {
            Input::Key(k) => k.down && !self.modifiers(user).chord(),
            Input::Nav { down, .. } => down,
            _ => false,
        };
        if key {
            self.show_focus(user);
        }
        self.track_playing(user, &input);
        if self.input.commands.is_some() && self.command_input(user, &input) {
            return Response::taken(KeyOutcome::Pressed);
        }
        if matches!(input, Input::PointerDown { .. } | Input::Blur) {
            self.reset_select_search(user);
        }
        let selects = self.cue_selects();
        let before = self.before_triggers(user);
        if !self.events.enabled() {
            let r = self.dispatch(user, input);
            self.after_triggers(user, before, &input, r.outcome);
            self.user_changed(r.outcome);
            self.cue_input(user, &input, r.outcome, selects);
            return r;
        }
        let pressed = self.users[user.index()].press_target;
        let moved = matches!(input, Input::PointerMove(_));
        // A navigation key going down is the focused element's, logged before what it does.
        let key = match input {
            Input::Key(k) if k.down => keys::action(k.key, k.code, k.mods),
            Input::Nav { key, down: true, shift } => Some((key, shift)),
            _ => None,
        };
        if let Input::Key(k) = input
            && let Some(node) = self.focused(user).or_else(|| self.unfocused_target())
        {
            let kind = crate::document::EventKind::Keyboard {
                key: k.key.into(),
                code: k.code.into(),
                down: k.down,
                repeat: k.repeat,
                nav: key.map(|(key, _)| key),
            };
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
        if let Some((key, shift)) = key
            && let Some(node) = self.focused(user)
        {
            let kind = crate::document::EventKind::Key { key, shift };
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
        let r = self.dispatch(user, input);
        let adjusted = self.input.pointers.adjusted.take();
        if let Input::PointerDown {
            pointer,
            button: Button::Secondary,
        } = input
            && let Some(node) = self.under(user, pointer.x, pointer.y)
        {
            let kind = crate::document::EventKind::ContextMenu {
                x: pointer.x,
                y: pointer.y,
                keyboard: false,
            };
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
        self.log_input(user, pressed, moved, adjusted.map(|a| (a.target, a.from)), &r);
        self.after_triggers(user, before, &input, r.outcome);
        self.user_changed(r.outcome);
        self.cue_input(user, &input, r.outcome, selects);
        r
    }

    /// The modifier keys `user` holds, as their keyboard's last key said: for a click that a held Ctrl or Shift
    /// changes (adding to a selection, or extending it). [`Modifiers::NONE`] for a host that sends only
    /// [`Input::Nav`].
    pub fn modifiers(&self, user: User) -> Modifiers {
        self.input.mods[user.index()]
    }

    /// Keeps what [`Document::modifiers`] says: a key's modifiers, with the key itself when it's one of them.
    fn track_modifiers(&mut self, user: User, input: &Input<'_>) {
        let mods = &mut self.input.mods[user.index()];
        match input {
            Input::Key(k) => {
                *mods = k.mods;
                match k.key {
                    "Shift" => mods.shift = k.down,
                    "Control" => mods.ctrl = k.down,
                    "Alt" => mods.alt = k.down,
                    "Meta" | "OS" | "Super" => mods.meta = k.down,
                    "AltGraph" => mods.alt_graph = k.down,
                    _ => {}
                }
            }
            Input::Blur => *mods = Modifiers::NONE,
            _ => {}
        }
    }

    pub(crate) fn dispatch(&mut self, user: User, input: Input<'_>) -> Response {
        // Escape calls off a drag on the page.
        let escape = match input {
            Input::Key(k) => k.down && k.key == "Escape",
            Input::Nav { key, down, .. } => down && key == Key::Escape,
            _ => false,
        };
        if escape
            && self
                .drag(user)
                .is_some_and(|d| d.source != crate::document::DragSource::External)
        {
            self.cancel_drag(user);
            return Response::taken(KeyOutcome::Ignored);
        }
        if escape && (self.cancel_pointer_lists(user) || self.end_touch_selection(user)) {
            return Response::taken(KeyOutcome::Pressed);
        }
        let presses = match input {
            Input::Key(k) => k.down,
            Input::Nav { down, .. } | Input::Pad { down, .. } => down,
            Input::PointerDown { .. } => true,
            _ => false,
        };
        if presses {
            self.input.swipes[user.index()].interrupt();
        }
        match input {
            Input::PointerMove(p) => self.pointer_move(user, p),
            Input::PointerDown { pointer, button } => self.pointer_down(user, pointer, button),
            Input::PointerUp { pointer, button } => self.pointer_up(user, pointer, button),
            Input::PointerLeave(p) => self.pointer_gone(user, p, false),
            Input::PointerCancel(p) => self.pointer_gone(user, p, true),
            Input::Wheel { dx, dy } => {
                self.close_edit_menu(user);
                let at = self.users[user.index()].pointer;
                // An element the app defined takes the wheel before what it's in scrolls.
                if let Some((x, y)) = at
                    && let Some((node, b)) = self.under(user, x, y).and_then(|n| self.behavior_at(n))
                {
                    let pointed = self.pointed(user, node, x, y);
                    match b.wheel(self, &pointed, dx, dy) {
                        crate::document::Handled::No => {}
                        crate::document::Handled::Taken => return Response::taken(KeyOutcome::Pressed),
                        crate::document::Handled::Edited => return Response::taken(KeyOutcome::Edited(node)),
                    }
                }
                let hit = at.map(|(x, y)| self.under(user, x, y));
                let r = self.scroll_at(hit, (dx, dy));
                // What nothing scrolled is the app's: a map zooms, a 3D view moves its camera.
                if r.unscrolled != (0.0, 0.0)
                    && self.events.enabled()
                    && let Some((x, y)) = at
                    && let Some(node) = self.under(user, x, y)
                {
                    let (dx, dy) = r.unscrolled;
                    self.emit_event(crate::document::Event::new(
                        user,
                        node,
                        crate::document::EventKind::Wheel { x, y, dx, dy },
                    ));
                }
                // The content moved under the pointer.
                self.hover_pointer(user);
                r
            }
            Input::Gesture(g) => self.gesture(user, g, (0.0, 0.0)),
            Input::Key(k) => {
                self.edit_menu_space(user, "");
                self.key_event(user, k)
            }
            Input::Text(text) if self.edit_menu_space(user, text) => Response::taken(KeyOutcome::Pressed),
            Input::Nav { key, down, shift } => self.nav(user, key, down, shift, false),
            Input::Text(text) => match self.committed_text(user, text) {
                KeyOutcome::Ignored => Response::IGNORED,
                out => Response::taken(out),
            },
            Input::Compose { text, cursor } => Response::key(self.compose(user, text, cursor)),
            Input::Pad { button, down } => self.pad_button(user, button, down),
            Input::Axis { axis, value } => self.pad_axis(user, axis, value),
            Input::Swipe(swipe) => self.swipe(user, swipe),
            Input::Blur => {
                self.close_edit_menu(user);
                self.blur(user);
                self.cancel_drag(user);
                Response::IGNORED
            }
            Input::DragEnter { .. } | Input::DragOver { .. } | Input::DragLeave | Input::Drop { .. } => {
                self.drag_input(user, input)
            }
        }
    }

    /// A navigation key of `user`'s going down or up. Escape that nothing else takes leaves the field being
    /// edited.
    /// A held key's or direction's `repeat` against a wall is still blocked, but cues and logs nothing new.
    fn nav(&mut self, user: User, key: Key, down: bool, shift: bool, repeat: bool) -> Response {
        let outcome = if down {
            self.key_down_from(user, key, shift, repeat)
        } else {
            let out = self.key_up(user, key);
            self.cue_outcome(user, out);
            out
        };
        if outcome != KeyOutcome::Ignored {
            return Response::key(outcome);
        }
        if down && key == Key::Escape && self.editing(user).is_some() {
            self.focus(user, None, FocusFrom::Keyboard);
            return Response::taken(KeyOutcome::Ignored);
        }
        Response::IGNORED
    }

    /// Scrolls the innermost scroll container from `hit` up (what's at the point; `None` for no point) that can move by `delta`, as a wheel there does; the rest
    /// is [`Response::unscrolled`], but for what a scroll container keeps (`overscroll-behavior`).
    fn scroll_at(&mut self, hit: Option<Option<NodeId>>, delta: (f32, f32)) -> Response {
        let (scroller, reach) = match hit {
            Some(hit) => self.scroller_from(hit, delta),
            None => (None, delta),
        };
        let rest = match scroller {
            Some(n) => {
                let rest = self.scroll_taking(n, reach, true);
                self.past_scrollers(n, rest)
            }
            None => reach,
        };
        Response {
            taken: rest != delta,
            unscrolled: rest,
            ..Response::IGNORED
        }
    }

    /// Scrolls `node` by `delta` as far as it goes, past its snap positions; returns the rest. With `settle`,
    /// it snaps once it's been still a moment (as after a wheel); without, it's held where it is (by a touch).
    fn scroll_taking(&mut self, node: NodeId, delta: (f32, f32), settle: bool) -> (f32, f32) {
        let (x0, y0) = self.scroll_offset(node);
        if settle {
            self.settle_later(node, (x0, y0));
        } else {
            self.stop_snapping(node);
        }
        self.scroll_set(node, (x0 + delta.0, y0 + delta.1));
        self.note_scrolled(node, (x0, y0));
        let (x1, y1) = self.scroll_offset(node);
        let rest = |d: f32, moved: f32| if (d - moved).abs() < 0.01 { 0.0 } else { d - moved };
        (rest(delta.0, x1 - x0), rest(delta.1, y1 - y0))
    }

    /// A gesture of `user`'s: its pan scrolls what's under its center; its scale and turn are the host's,
    /// unless what's under it keeps a pinch for the page (`touch-action` without `pinch-zoom`).
    /// `kept` is how far it panned where the page keeps pans to itself. What's left after scrolling is logged.
    fn gesture(&mut self, user: User, g: Gesture, kept: (f32, f32)) -> Response {
        let mut r = Response::IGNORED;
        if g.pan != (0.0, 0.0) {
            r = self.scroll_at(Some(self.hit_test(g.x, g.y)), (-g.pan.0, -g.pan.1));
        }
        let pan = (kept.0 - r.unscrolled.0, kept.1 - r.unscrolled.1);
        if g.transforms() || pan != (0.0, 0.0) {
            self.log_gesture(user, Gesture { pan, ..g });
        }
        if g.transforms() {
            let kept = !self.touch_action_at(g.x, g.y).pinch_zoom;
            r.taken |= kept;
            r.gesture = Some(Gesture { pan: (0.0, 0.0), ..g });
        }
        r
    }

    /// Logs `g` on the element under its center.
    fn log_gesture(&mut self, user: User, g: Gesture) {
        if self.events.enabled()
            && let Some(node) = self.hit_test(g.x, g.y)
        {
            let kind = crate::document::EventKind::Gesture(g);
            self.emit_event(crate::document::Event::new(user, node, kind));
        }
    }

    /// `user`'s input is lost: presses let go unclicked, held directions and drags stop, a composition is taken
    /// back.
    fn blur(&mut self, user: User) {
        self.release_pointers(user);
        self.release_touch_controls(user);
        self.input.pads[user.index()] = pad::Pad::default();
        self.input.swipes[user.index()] = swipe::Swiper::default();
        self.release_space(user);
        self.end_compose(user);
    }

    /// Moves `user`'s `:hover` to what's under their pointer now (and their press, while their button is down).
    fn hover_pointer(&mut self, user: User) -> Response {
        let u = &self.users[user.index()];
        let target = u.pointer.and_then(|(x, y)| self.under(user, x, y));
        if target != self.hovered(user) {
            self.set_hovered(user, target);
            if self.users[user.index()].button_down {
                self.set_pressed(user, target);
            }
        }
        Response::over(self.on_element(target))
    }

    /// Whether `hit`, what the pointer's on, is an element that sits on the page.
    fn on_element(&self, hit: Option<NodeId>) -> bool {
        hit.is_some_and(|n| !self.fills_page(n))
    }

    /// Whether `node` is the root element or the body, which fill the page rather than sit on it.
    fn fills_page(&self, node: NodeId) -> bool {
        let tag = self.tree.element(node).map(|e| e.tag);
        tag.is_some() && (tag == self.atoms.get("html") || tag == self.atoms.get("body"))
    }

    /// The field `user` is typing into on the host's keyboard, where it is, where their caret is and what it
    /// keyboard it wants; `None` when they aren't editing one, or type on Ruin's on-screen keyboard. While it's
    /// `Some`, a host shows its system keyboard of the kind the hints say (or a browser's field to type into, or a
    /// console's text prompt; none for [`crate::document::InputMode::None`]), and turns its input method on unless it's a
    /// password.
    pub fn text_input(&self, user: User) -> Option<TextInput> {
        if self.keyboard_mode(user) != KeyboardMode::Host {
            return None;
        }
        self.text_input_of(user, self.editing(user)?)
    }

    /// The field `user` would be typing into on the host's keyboard if they lifted their finger now, as
    /// [`Document::text_input`] says it: the one under a touch that's down and is a tap so far. `None` when there's no
    /// such touch, or it's on anything else; one that lay there long enough to select text (see
    /// [`Document::set_touch_selection`]) still has its field. For a host that must open its keyboard as the finger lifts, before it
    /// hears what the tap did: an iPhone's browser shows its keyboard only for a field focused in the tap's own event,
    /// which a page that runs Ruin in a worker can't wait for.
    pub fn text_input_under_tap(&self, user: User) -> Option<TextInput> {
        if self.keyboard_mode(user) != KeyboardMode::Host {
            return None;
        }
        if self.selecting_words(user) {
            return self.text_input_of(user, self.editing(user)?);
        }
        if !self.tapping(user) {
            return None;
        }
        // Where the touch pressed: beside its own place, if it was adjusted.
        let (x, y) = self.users[user.index()].pointer?;
        let field = self.focusable_at(user, x, y).filter(|&n| self.is_text_field(n))?;
        self.text_input_of(user, field)
    }

    /// [`Document::text_input`] for `field`.
    fn text_input_of(&self, user: User, field: NodeId) -> Option<TextInput> {
        let rect = self.drawn_rect(field)?;
        Some(TextInput {
            field,
            rect,
            caret: self
                .caret_rect(user, field)
                .unwrap_or(Rect::new(rect.x, rect.y, 1.0, rect.h)),
            hints: self.input_hints_of(field)?,
        })
    }

    /// Puts `value` in the field `user` is editing, all of it, as a system's text prompt returns it; with
    /// [`Submit::Yes`], then submits the field as Enter would. Returns what it did: [`KeyOutcome::Submitted`],
    /// [`KeyOutcome::Edited`], or [`KeyOutcome::Ignored`] when they aren't editing a field. [`Document::events`] has
    /// the edit, and then the submit, as it does when they're typed.
    pub fn commit_text(&mut self, user: User, value: &str, submit: Submit) -> KeyOutcome {
        let Some(field) = self.editing(user) else {
            return KeyOutcome::Ignored;
        };
        let out = self.as_typed(user, |doc| {
            if doc.write_value(field, value, Some(user)).changed() {
                KeyOutcome::Edited(field)
            } else {
                KeyOutcome::Caret(field)
            }
        });
        if submit == Submit::Yes {
            return self.as_typed(user, |doc| doc.key_down(user, Key::Enter, Modifiers::NONE));
        }
        out
    }

    /// Does what `act` does, and tells all that hear of `user`'s typing what came of it, as [`Document::input`] would:
    /// the event log, event triggers and the control.
    pub(super) fn as_typed(&mut self, user: User, act: impl FnOnce(&mut Document) -> KeyOutcome) -> KeyOutcome {
        let before = self.before_triggers(user);
        let pressed = self.users[user.index()].press_target;
        let out = act(self);
        if self.events.enabled() {
            self.log_input(user, pressed, false, None, &Response::key(out));
        }
        self.after_triggers(user, before, &Input::Text(""), out);
        self.user_changed(out);
        out
    }

    /// The text last copied or cut, from a field or the page ([`KeyOutcome::Copied`], [`KeyOutcome::Cut`]), for
    /// the host to put on its clipboard when it hasn't plugged one in with [`Document::set_clipboard`].
    pub fn copied(&self) -> &str {
        &self.input.copied
    }

    /// Plugs in the system's clipboard (or takes it out, with `None`). With one, copying and cutting put their
    /// text on it as well as in [`Document::copied`], and pasting types its text into the field being edited: the
    /// outcome is then [`KeyOutcome::Edited`] (or [`KeyOutcome::Caret`] when nothing changed) rather than
    /// [`KeyOutcome::Paste`]. Without one, the host acts on those outcomes itself, as a browser does with its
    /// clipboard events.
    pub fn set_clipboard(&mut self, clipboard: Option<Box<dyn Clipboard>>) -> Change {
        let change = Change::when(self.clipboard.is_some() || clipboard.is_some());
        self.clipboard = clipboard;
        change
    }

    /// Copies what `user` has selected, in the field they're editing or on the page, as Ctrl+C does: for an app's
    /// Edit menu or a context menu. [`KeyOutcome::Copied`], or [`KeyOutcome::Ignored`] with nothing selected.
    pub fn copy(&mut self, user: User) -> KeyOutcome {
        self.key_down(user, Key::Copy, Modifiers::NONE)
    }

    /// Cuts what `user` has selected in the field they're editing, as Ctrl+X does. [`KeyOutcome::Cut`], or
    /// [`KeyOutcome::Caret`] with nothing selected; text selected on the page is copied, as it can't be cut.
    pub fn cut(&mut self, user: User) -> KeyOutcome {
        match self.key_down(user, Key::Cut, Modifiers::NONE) {
            KeyOutcome::Ignored => self.key_down(user, Key::Copy, Modifiers::NONE),
            out => out,
        }
    }

    fn committed_text(&mut self, user: User, text: &str) -> KeyOutcome {
        if let Some(out) = self.select_text(user, text) {
            return out;
        }
        // Native controls retain ownership even when they decline empty/control-only text.
        if let Some(field) = self.editing(user) {
            if self.insert_text(user, text) {
                return KeyOutcome::Edited(field);
            }
            self.end_compose(user);
            return KeyOutcome::Caret(field);
        }
        if self.select_takes_text(user) || text.is_empty() || text.chars().any(char::is_control) {
            return KeyOutcome::Ignored;
        }
        let Some(node) = self.focused(user).filter(|&n| self.app_keys(n)) else {
            return KeyOutcome::Ignored;
        };
        if self.is_text_field(node) {
            return KeyOutcome::Ignored;
        }
        if self.events.enabled() {
            self.emit_event(crate::document::Event::new(
                user,
                node,
                crate::document::EventKind::Text {
                    text: text.into(),
                    time: self.time(),
                },
            ));
        }
        KeyOutcome::Pressed
    }

    /// Types `text` into the field `user` is editing, over their selection, as a paste: for a paste that came
    /// from somewhere else (a browser's paste event, an app's own clipboard). [`KeyOutcome::Edited`],
    /// [`KeyOutcome::Caret`] when nothing changed, or [`KeyOutcome::Ignored`] when they aren't editing a field.
    /// [`Document::events`] has the edit too.
    pub fn paste(&mut self, user: User, text: &str) -> KeyOutcome {
        self.as_typed(user, |doc| doc.insert_pasted(user, text))
    }

    /// [`Document::paste`], within an input that tells what came of it.
    fn insert_pasted(&mut self, user: User, text: &str) -> KeyOutcome {
        let Some(selection) = self.selection(user) else {
            return KeyOutcome::Ignored;
        };
        self.end_compose(user);
        if self.replace(user, selection.range(), text) {
            KeyOutcome::Edited(selection.field)
        } else {
            KeyOutcome::Caret(selection.field)
        }
    }

    /// Selects everything in the field `user` is editing, or else all the text on the page they can select, as
    /// Ctrl+A does.
    pub fn select_all(&mut self, user: User) -> KeyOutcome {
        self.key_down(user, Key::SelectAll, Modifiers::NONE)
    }

    /// Copies `text`, as if it had been selected: a widget's own Copy.
    #[cfg(feature = "im")]
    pub(crate) fn copy_text(&mut self, text: &str) {
        self.input.copied.clear();
        self.input.copied.push_str(text);
        self.send_copied();
    }

    /// The text a paste would type: the clipboard's, or without one plugged in, what was last copied.
    #[cfg(feature = "im")]
    pub(crate) fn paste_text(&mut self) -> Option<String> {
        match &mut self.clipboard {
            Some(c) => c.get_text(),
            None => Some(self.input.copied.clone()).filter(|t| !t.is_empty()),
        }
    }

    /// Puts what was just copied on the clipboard, if one is plugged in.
    pub(crate) fn send_copied(&mut self) {
        if let Some(c) = &mut self.clipboard {
            c.set_text(&self.input.copied);
        }
    }

    /// Ctrl+V in `field`, which `user` is editing: the clipboard's text typed in, or with no clipboard plugged
    /// in, [`KeyOutcome::Paste`] for the host.
    pub(crate) fn paste_from_clipboard(&mut self, user: User, field: NodeId) -> KeyOutcome {
        let Some(c) = &mut self.clipboard else {
            return KeyOutcome::Paste(field);
        };
        match c.get_text() {
            Some(text) => self.insert_pasted(user, &text),
            None => KeyOutcome::Caret(field),
        }
    }

    /// The pointer `user`'s pointer shows, as CSS names it: the `cursor` of the element under it, with `auto`
    /// as a browser takes it (`text` over a text field, `pointer` over a link, `text` over text they can select,
    /// `default` elsewhere).
    pub fn cursor(&self, user: User) -> &str {
        let Some(node) = self.hovered(user) else {
            return "default";
        };
        let styles = self.current.as_ref().map(|(f, _)| &f.styles);
        let set = styles.and_then(|s| s.get(node)).map(|s| &*s.cursor);
        match set {
            Some(c) if c != "auto" => c,
            _ => {
                let chain = || std::iter::once(node).chain(self.tree.ancestors(node));
                let link = self.atoms.get("a");
                if chain().any(|n| self.is_text_field(n)) {
                    "text"
                } else if chain().any(|n| {
                    self.tree.element(n).is_some_and(|e| Some(e.tag) == link) && self.attr(n, "href").is_some()
                }) {
                    "pointer"
                } else if self.over_selectable_text(user, node) {
                    "text"
                } else {
                    "default"
                }
            }
        }
    }

    /// Moves what goes on while no input comes in by `dt` seconds, to `now`: held directions repeat, flings
    /// and swipes glide, the right stick scrolls. Called by [`Document::set_time`].
    pub(crate) fn advance_input(&mut self, now: f64, dt: f64) {
        if !self.input.moving() || dt <= 0.0 {
            return;
        }
        self.advance_pads(now, dt as f32);
        self.advance_swipes(dt as f32);
        self.advance_flings(dt as f32);
        self.advance_list_drags(dt as f32);
        self.advance_holds(dt as f32);
        self.advance_snaps(dt as f32);
        self.advance_touch_controls(now);
    }

    /// What flings and the right stick scrolled that no scroll container took, since this was last asked: the
    /// host scrolls its view of the page by it, and hands what it couldn't to [`Document::page_stopped`]. A fling
    /// whose scrolling nobody asks for ends by itself, a quarter of a second in.
    pub fn take_unscrolled(&mut self) -> (f32, f32) {
        self.input.pointers.untaken = 0.0;
        std::mem::take(&mut self.input.pointers.unscrolled)
    }
}
