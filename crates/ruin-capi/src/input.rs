//! Input: the pointer, the wheel, keys, text and gamepads, sent to a document as they come, each answered with
//! a [`RuinResponse`] that says what it did.
//!
//! Positions are in target pixels, as given to [`ruin_document_update`](crate::document::ruin_document_update).

#![cfg_attr(abi, values(RuinButton = RUIN_BUTTON_*, RuinPointerKind = RUIN_POINTER_*, RuinPhase = RUIN_PHASE_*))]
#![cfg_attr(abi, values(RuinPadButton = RUIN_PAD_BUTTON_*, RuinPadAxis = RUIN_PAD_AXIS_*))]
#![cfg_attr(abi, flags(RuinMods = RUIN_MOD_*))]

use ruin::Change;

use ruin::{Button, Input, KeyEvent, Modifiers, PadAxis, PadButton, Pointer, PointerKind, Swipe, Takes, User};

use crate::document::{FAILED, RuinDocument, RuinResponse};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, put, second, utf8, with, with_change, with_status};

/// A pointer's button: the main one (the left mouse button, a touch, a pen's tip).
pub const RUIN_BUTTON_PRIMARY: u32 = 0;
/// The right mouse button, a pen's barrel button.
pub const RUIN_BUTTON_SECONDARY: u32 = 1;
/// The wheel's button.
pub const RUIN_BUTTON_MIDDLE: u32 = 2;
/// A mouse's back button.
pub const RUIN_BUTTON_BACK: u32 = 3;
/// A mouse's forward button.
pub const RUIN_BUTTON_FORWARD: u32 = 4;

/// What a pointer is: the mouse (id 0).
pub const RUIN_POINTER_MOUSE: u32 = 0;
/// A finger on a touch screen.
pub const RUIN_POINTER_TOUCH: u32 = 1;
/// A pen's tip.
pub const RUIN_POINTER_PEN: u32 = 2;
/// A pen's eraser end.
pub const RUIN_POINTER_ERASER: u32 = 3;
/// Something else that points.
pub const RUIN_POINTER_OTHER: u32 = 4;

/// What happened to a pointer: it moved.
pub const RUIN_PHASE_MOVE: u32 = 0;
/// Its button went down.
pub const RUIN_PHASE_DOWN: u32 = 1;
/// Its button came up.
pub const RUIN_PHASE_UP: u32 = 2;
/// It left the page.
pub const RUIN_PHASE_LEAVE: u32 = 3;
/// The system took it away mid-press: nothing it pressed is clicked.
pub const RUIN_PHASE_CANCEL: u32 = 4;

/// A key's modifier: Shift.
pub const RUIN_MOD_SHIFT: u32 = 1;
/// Control.
pub const RUIN_MOD_CTRL: u32 = 2;
/// Alt (Option on a Mac).
pub const RUIN_MOD_ALT: u32 = 4;
/// The Windows key, or Command on a Mac.
pub const RUIN_MOD_META: u32 = 8;
/// AltGr, which types a layout's third character.
pub const RUIN_MOD_ALT_GRAPH: u32 = 16;

/// A gamepad's button, by where it is on the standard layout, as [`ruin_document_pad_button`] takes it: the bottom face
/// button (A, Cross). It presses what's focused.
pub const RUIN_PAD_BUTTON_SOUTH: u32 = 0;
/// The right face button (B, Circle). It goes back.
pub const RUIN_PAD_BUTTON_EAST: u32 = 1;
/// The left face button (X, Square).
pub const RUIN_PAD_BUTTON_WEST: u32 = 2;
/// The top face button (Y, Triangle).
pub const RUIN_PAD_BUTTON_NORTH: u32 = 3;
/// The left bumper (LB, L1).
pub const RUIN_PAD_BUTTON_LEFT_BUMPER: u32 = 4;
/// The right bumper (RB, R1).
pub const RUIN_PAD_BUTTON_RIGHT_BUMPER: u32 = 5;
/// The left trigger (LT, L2).
pub const RUIN_PAD_BUTTON_LEFT_TRIGGER: u32 = 6;
/// The right trigger (RT, R2).
pub const RUIN_PAD_BUTTON_RIGHT_TRIGGER: u32 = 7;
/// The smaller middle button on the left: Back, View, Share or Select.
pub const RUIN_PAD_BUTTON_SELECT: u32 = 8;
/// The smaller middle button on the right: Start, Menu or Options.
pub const RUIN_PAD_BUTTON_START: u32 = 9;
/// The left stick, pressed in.
pub const RUIN_PAD_BUTTON_LEFT_STICK: u32 = 10;
/// The right stick, pressed in.
pub const RUIN_PAD_BUTTON_RIGHT_STICK: u32 = 11;
/// The d-pad, up.
pub const RUIN_PAD_BUTTON_UP: u32 = 12;
/// The d-pad, down.
pub const RUIN_PAD_BUTTON_DOWN: u32 = 13;
/// The d-pad, left.
pub const RUIN_PAD_BUTTON_LEFT: u32 = 14;
/// The d-pad, right.
pub const RUIN_PAD_BUTTON_RIGHT: u32 = 15;
/// The logo button.
pub const RUIN_PAD_BUTTON_HOME: u32 = 16;

/// A gamepad's stick axis, as [`ruin_document_pad_axis`] takes it: the left stick's, positive to the right.
pub const RUIN_PAD_AXIS_LEFT_X: u32 = 0;
/// The left stick's, positive **down**: Unity, Unreal and Bevy have up positive, so send the negation of theirs.
pub const RUIN_PAD_AXIS_LEFT_Y: u32 = 1;
/// The right stick's, positive to the right.
pub const RUIN_PAD_AXIS_RIGHT_X: u32 = 2;
/// The right stick's, positive **down**.
pub const RUIN_PAD_AXIS_RIGHT_Y: u32 = 3;

/// A pointer event of any kind, for [`ruin_document_pointer_event`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinPointerEvent {
    /// [`RUIN_PHASE_MOVE`] and the rest.
    #[cfg_attr(abi, values(RuinPhase))]
    pub phase: u32,
    /// [`RUIN_POINTER_MOUSE`] and the rest.
    #[cfg_attr(abi, values(RuinPointerKind))]
    pub kind: u32,
    /// For [`RUIN_PHASE_DOWN`] and [`RUIN_PHASE_UP`], [`RUIN_BUTTON_PRIMARY`] and the rest.
    #[cfg_attr(abi, values(RuinButton))]
    pub button: u32,
    /// The host's id for it, unique among its kind's pointers that are down at once (0 for the mouse).
    pub id: u64,
    /// Where it is, in target pixels.
    pub x: f32,
    pub y: f32,
    /// How hard it presses, from 0 to 1.
    pub pressure: f32,
    /// When it happened, in seconds on the host's clock; negative when the host doesn't say, and the document's
    /// clock stands in.
    pub time: f64,
}

pub(crate) fn button_of(b: u32) -> Result<Button, Fail> {
    Ok(match b {
        RUIN_BUTTON_PRIMARY => Button::Primary,
        RUIN_BUTTON_SECONDARY => Button::Secondary,
        RUIN_BUTTON_MIDDLE => Button::Middle,
        RUIN_BUTTON_BACK => Button::Back,
        RUIN_BUTTON_FORWARD => Button::Forward,
        _ => return Err(Fail::range(format!("{b} isn't a button"))),
    })
}

fn pointer_kind_of(k: u32) -> Result<PointerKind, Fail> {
    Ok(match k {
        RUIN_POINTER_MOUSE => PointerKind::Mouse,
        RUIN_POINTER_TOUCH => PointerKind::Touch,
        RUIN_POINTER_PEN => PointerKind::Pen,
        RUIN_POINTER_ERASER => PointerKind::Eraser,
        RUIN_POINTER_OTHER => PointerKind::Other,
        _ => return Err(Fail::range(format!("{k} isn't a pointer kind"))),
    })
}

/// Sets who the input sent from now on comes from: user 1 (the default) to 8, each with their own pointer, focus
/// and hover (`:hover-by(n)` in CSS).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_input_user(doc: *mut RuinDocument, user: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let user = u8::try_from(user)
                .ok()
                .and_then(User::new)
                .ok_or_else(|| Fail::range(format!("user {user} isn't from 1 to 8")))?;
            Ok(Change::set(&mut d.user, user))
        })
    }
}

/// The mouse moved to (`x`, `y`), in target pixels.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_pointer_move(doc: *mut RuinDocument, x: f32, y: f32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let (x, y) = d.css(x, y);
            Ok(d.send(Input::PointerMove(Pointer::mouse(x, y))))
        })
    }
}

/// A mouse button ([`RUIN_BUTTON_PRIMARY`] and the rest) went down at (`x`, `y`), in target pixels.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(button = RuinButton))]
pub unsafe extern "C" fn ruin_document_pointer_down(
    doc: *mut RuinDocument,
    x: f32,
    y: f32,
    button: u32,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let (x, y) = d.css(x, y);
            let pointer = Pointer::mouse(x, y).with_pressure(0.5);
            Ok(d.send(Input::PointerDown {
                pointer,
                button: button_of(button)?,
            }))
        })
    }
}

/// A mouse button came up at (`x`, `y`), in target pixels.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(button = RuinButton))]
pub unsafe extern "C" fn ruin_document_pointer_up(doc: *mut RuinDocument, x: f32, y: f32, button: u32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let (x, y) = d.css(x, y);
            Ok(d.send(Input::PointerUp {
                pointer: Pointer::mouse(x, y),
                button: button_of(button)?,
            }))
        })
    }
}

/// The mouse left the page (out of the window).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_pointer_leave(doc: *mut RuinDocument) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            Ok(d.send(Input::PointerLeave(Pointer::mouse(0.0, 0.0))))
        })
    }
}

/// A pointer event of any kind: a touch, a pen, a mouse with more to say.
///
/// # Safety
///
/// `doc` is null or a live document; `event` is null or readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_pointer_event(
    doc: *mut RuinDocument,
    event: *const RuinPointerEvent,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and `event` null or readable; `as_ref` turns null into
    // `None`.
    unsafe {
        with(doc, FAILED, |d| {
            let e = *event.as_ref().ok_or_else(|| Fail::null("event"))?;
            let (x, y) = d.css(e.x, e.y);
            let mut pointer = Pointer::new(pointer_kind_of(e.kind)?, e.id, x, y).with_pressure(e.pressure);
            if e.time >= 0.0 {
                pointer = pointer.at_time(e.time);
            }
            let input = match e.phase {
                RUIN_PHASE_MOVE => Input::PointerMove(pointer),
                RUIN_PHASE_DOWN => Input::PointerDown {
                    pointer,
                    button: button_of(e.button)?,
                },
                RUIN_PHASE_UP => Input::PointerUp {
                    pointer,
                    button: button_of(e.button)?,
                },
                RUIN_PHASE_LEAVE => Input::PointerLeave(pointer),
                RUIN_PHASE_CANCEL => Input::PointerCancel(pointer),
                p => return Err(Fail::range(format!("{p} isn't a pointer phase"))),
            };
            Ok(d.send(input))
        })
    }
}

/// A wheel or touchpad scrolled by `dx`, `dy` CSS pixels at the mouse: positive `dy` scrolls down (the content
/// moves up), as a browser's wheel event's `deltaY` does.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_wheel(doc: *mut RuinDocument, dx: f32, dy: f32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, FAILED, |d| Ok(d.send(Input::Wheel { dx, dy }))) }
}

/// CSS pixels a wheel's line scrolls, as [`ruin_document_wheel_lines`] takes them: what `ruin::window`'s window and
/// browsers scroll for a notch of a mouse wheel.
pub const RUIN_WHEEL_LINE: f32 = 40.0;
const _: () = assert!(RUIN_WHEEL_LINE == ruin::WHEEL_LINE);

/// A wheel scrolled by `dx`, `dy` lines (notches) at the mouse, [`RUIN_WHEEL_LINE`] CSS pixels each: positive
/// `dy` scrolls down, as [`ruin_document_wheel`]'s does. A system that counts a notch up as positive (GLFW, SDL,
/// Win32's `WHEEL_DELTA` units divided by 120) sends its negation.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_wheel_lines(doc: *mut RuinDocument, dx: f32, dy: f32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { ruin_document_wheel(doc, dx * RUIN_WHEEL_LINE, dy * RUIN_WHEEL_LINE) }
}

/// `m` as [`RUIN_MOD_SHIFT`] and the rest, or'd.
pub(crate) fn mod_bits(m: Modifiers) -> u32 {
    [
        (m.shift, RUIN_MOD_SHIFT),
        (m.ctrl, RUIN_MOD_CTRL),
        (m.alt, RUIN_MOD_ALT),
        (m.meta, RUIN_MOD_META),
        (m.alt_graph, RUIN_MOD_ALT_GRAPH),
    ]
    .into_iter()
    .fold(0, |bits, (held, bit)| if held { bits | bit } else { bits })
}

/// The modifiers in `mods`, [`RUIN_MOD_SHIFT`] and the rest.
fn modifiers(mods: u32) -> Modifiers {
    Modifiers::NONE
        .with_shift(mods & RUIN_MOD_SHIFT != 0)
        .with_ctrl(mods & RUIN_MOD_CTRL != 0)
        .with_alt(mods & RUIN_MOD_ALT != 0)
        .with_meta(mods & RUIN_MOD_META != 0)
        .with_alt_graph(mods & RUIN_MOD_ALT_GRAPH != 0)
}

/// What a key or a button did.
pub type RuinPress = u32;
/// It was let go.
pub const RUIN_PRESS_UP: RuinPress = 0;
/// It was pressed.
pub const RUIN_PRESS_DOWN: RuinPress = 1;
/// It's a key still held, sent again by the system's key repeat.
pub const RUIN_PRESS_HELD: RuinPress = 2;

/// A key went down or up, as `press` says. `key` is what it means on the user's layout, as the UI Events spec names it (`"a"`,
/// `"Enter"`, `"ArrowLeft"`); `code` is which key it is whatever the layout (`"KeyA"`), or empty. `mods` is
/// [`RUIN_MOD_SHIFT`] and the rest, or'd. Send what it types after it, with [`ruin_document_text`]. A name spelled another
/// way (`"enter"`, `"Return"`) does nothing, and is one of the document's problems (`unknown-key`).
///
/// # Safety
///
/// `doc` is null or a live document; `key` and `code` are readable.
#[allow(
    clippy::too_many_arguments,
    reason = "a C function takes each part of a key event on its own"
)]
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(mods = RuinMods))]
pub unsafe extern "C" fn ruin_document_key(
    doc: *mut RuinDocument,
    key: RuinStr,
    code: RuinStr,
    press: RuinPress,
    mods: u32,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with(doc, FAILED, |d| {
            let key = utf8(key, "key")?;
            let code = utf8(code, "code")?;
            let event = match press {
                RUIN_PRESS_UP => KeyEvent::up(key, code),
                RUIN_PRESS_DOWN => KeyEvent::down(key, code),
                RUIN_PRESS_HELD => KeyEvent::down(key, code).repeated(true),
                _ => return Err(Fail::range(format!("{press} isn't a RuinPress"))),
            };
            Ok(d.send(Input::Key(event.with_mods(modifiers(mods)))))
        })
    }
}

/// Text typed into the field the user is editing: what a key typed, a paste, or what an input method committed.
///
/// # Safety
///
/// `doc` is null or a live document; `text` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_text(doc: *mut RuinDocument, text: RuinStr) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and the string readable.
    unsafe {
        with(doc, FAILED, |d| {
            let t = utf8(text, "text")?;
            Ok(d.send(Input::Text(t)))
        })
    }
}

/// The host lost the user's input (its window lost the focus): what they pressed is let go unclicked.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_blur(doc: *mut RuinDocument) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, FAILED, |d| Ok(d.send(Input::Blur))) }
}

/// A gamepad's button went down or up (`press`, never [`RUIN_PRESS_HELD`]: Ruin repeats a held one itself): `index` is [`RUIN_PAD_BUTTON_SOUTH`] and the rest, the standard layout's order
/// (a browser's `Gamepad.buttons`).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(index = RuinPadButton))]
pub unsafe extern "C" fn ruin_document_pad_button(
    doc: *mut RuinDocument,
    index: u32,
    press: RuinPress,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let button = PadButton::standard(index as usize)
                .ok_or_else(|| Fail::range(format!("{index} isn't a standard gamepad button")))?;
            let down = second(press, "button's press")?;
            Ok(d.send(Input::Pad { button, down }))
        })
    }
}

/// Presses the element whose `accesskey` this key is, wherever the focus is, as a click on it would: a page's
/// `<button accesskey="m pad:select">Map</button>` is pressed with M and a gamepad's Select.
///
/// [`ruin_document_key`] does this with a key that nothing else on the page had a use for. A host with several pages on the
/// screen, a HUD made of three say, sends a key to the one that has the keyboard, and what that one doesn't take here, to
/// each of the others until one takes it: so they hear their keys as one page would. A HUD that leaves the keyboard to the
/// game has its keys this way too. `key`, `code` and `mods` are [`ruin_document_key`]'s, for a key that went down.
///
/// # Safety
///
/// `doc` is null or a live document; `key` and `code` are readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(mods = RuinMods))]
pub unsafe extern "C" fn ruin_document_access_key(
    doc: *mut RuinDocument,
    key: RuinStr,
    code: RuinStr,
    mods: u32,
) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live, and the strings readable.
    unsafe {
        with(doc, FAILED, |d| {
            let event = KeyEvent::down(utf8(key, "key")?, utf8(code, "code")?).with_mods(modifiers(mods));
            let r = d.doc.access_key(d.user, Input::Key(event));
            Ok(d.response(r))
        })
    }
}

/// [`ruin_document_access_key`] for a gamepad's button that went down: `index` is [`RUIN_PAD_BUTTON_SOUTH`] and the rest.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(index = RuinPadButton))]
pub unsafe extern "C" fn ruin_document_access_pad_button(doc: *mut RuinDocument, index: u32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let button = PadButton::standard(index as usize)
                .ok_or_else(|| Fail::range(format!("{index} isn't a standard gamepad button")))?;
            let r = d.doc.access_key(d.user, Input::Pad { button, down: true });
            Ok(d.response(r))
        })
    }
}

/// What a page keeps of the input that comes to it, when there's a game or another page behind it.
pub type RuinTakes = u32;
/// The pointer where the page shows something, and what it used of the rest: on its elements, and all over it when its
/// `html` or `body` has a background. The default, and what a HUD wants.
pub const RUIN_TAKES_SHOWN: RuinTakes = 0;
/// The pointer all over the page, see-through or not, as a window does: a menu, or a dialog. Keys and gamepad buttons that
/// the page had no use for are still the host's.
pub const RUIN_TAKES_EVERYWHERE: RuinTakes = 1;
/// Nothing: the page gets its input and does what it does with it, and the game gets the same.
pub const RUIN_TAKES_NOTHING: RuinTakes = 2;

const TAKES: [Takes; 3] = [Takes::Shown, Takes::Everywhere, Takes::Nothing];

/// Sets what the page keeps of its input from what's behind it, which is what [`RuinResponse`]'s `taken` says.
/// Fails with RUIN_ERROR_RANGE for one that isn't a `RuinTakes`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_takes(doc: *mut RuinDocument, takes: RuinTakes) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let takes = (TAKES.get(takes as usize).copied())
                .ok_or_else(|| Fail::range(format!("{takes} isn't a RuinTakes")))?;
            Ok(d.doc.set_takes(takes))
        })
    }
}

/// Whether the page has the pointer at (`x`, `y`), in target pixels, or lets it by to what's behind it, as
/// [`ruin_document_set_takes`] says: for an engine that looks for the topmost control under the mouse before it sends it
/// anything. Beside the page it's false. Before the page's first frame it's there as a whole.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_covers(doc: *mut RuinDocument, x: f32, y: f32) -> bool {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, false, |d| {
            // The open inspector has all of it.
            #[cfg(feature = "inspector")]
            if d.inspector.as_ref().is_some_and(|i| i.overlay.is_some()) {
                return Ok(true);
            }
            let (x, y) = d.css(x, y);
            Ok(d.doc.covers(x, y))
        })
    }
}

/// A gamepad's stick moved: `index` is [`RUIN_PAD_AXIS_LEFT_X`] and the rest, and `value` goes from -1 to 1, right and
/// **down** positive, as in browsers and SDL. Unity, Unreal, Bevy and XInput have up positive: send the negation of
/// their y.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(index = RuinPadAxis))]
pub unsafe extern "C" fn ruin_document_pad_axis(doc: *mut RuinDocument, index: u32, value: f32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, FAILED, |d| {
            let axis = PadAxis::standard(index as usize)
                .ok_or_else(|| Fail::range(format!("{index} isn't a standard gamepad axis")))?;
            Ok(d.send(Input::Axis { axis, value }))
        })
    }
}

/// A finger is at (`x`, `y`) on a touch surface that isn't the screen, such as an Apple TV's remote or a gamepad's
/// touchpad: from the surface's middle, right and **down** positive, 1 at half its shorter side (the edge of a round one).
/// It moves the focus as arrows do and goes on when it's flicked, scrolls where they would, and moves a slider in
/// proportion, or by circling. Call it for each move, and [`ruin_document_swipe_end`] once the finger is off the surface.
/// The speed is told by the page's clock ([`ruin_document_set_time`](crate::document::ruin_document_set_time)).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_swipe(doc: *mut RuinDocument, x: f32, y: f32) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, FAILED, |d| Ok(d.send(Input::Swipe(Swipe::at(x, y))))) }
}

/// The finger is off the touch surface: see [`ruin_document_swipe`].
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_swipe_end(doc: *mut RuinDocument) -> RuinResponse {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, FAILED, |d| Ok(d.send(Input::Swipe(Swipe::lifted())))) }
}

/// How far the user's finger on a touch surface ([`ruin_document_swipe`]) is toward its next step, in `x` and `y`: from
/// -1 to 1, right and down positive, and 0 while it moves a slider or scrolls. Lean the focused element that way for
/// people to feel the surface before it does anything.
///
/// # Safety
///
/// `doc` is null or a live document; `x` and `y` are null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, out(x, y))]
pub unsafe extern "C" fn ruin_document_swipe_lean(doc: *mut RuinDocument, x: *mut f32, y: *mut f32) -> RuinStatus {
    // SAFETY: the caller promises `doc` is null or live, and `x` and `y` null or writable.
    unsafe {
        with_status(doc, |d| {
            let (across, down) = d.doc.swipe_lean(d.user);
            put(x, across);
            put(y, down);
            Ok(())
        })
    }
}
