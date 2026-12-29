//! What keyboard a text field wants: its `inputmode` (else its `type`), `enterkeyhint`, `autocapitalize` and
//! `autocorrect`, for a host to show the system keyboard that fits (Steam's gamepad text input, Xbox's text
//! entry, a console's or a phone's): docs/guide.md maps each mode to them. Ruin's on-screen keyboard follows the
//! same hints. And which keyboard a user types on: the host's, or Ruin's own.

#![cfg_attr(abi, values(RuinInputMode = RUIN_INPUT_MODE_*, RuinEnterKey = RUIN_ENTER_KEY_*))]
#![cfg_attr(abi, values(RuinCapitalize = RUIN_CAPITALIZE_*, RuinKeyboardMode = RUIN_KEYBOARD_*))]

use ruin::{Capitalize, EnterKey, InputMode, KeyboardMode, TextInputHints};

use crate::document::{RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, put, with, with_change};

/// `inputmode=none`: the page shows keys of its own; open no keyboard.
pub const RUIN_INPUT_MODE_NONE: u32 = 0;
/// Letters.
pub const RUIN_INPUT_MODE_TEXT: u32 = 1;
/// Digits and a decimal point.
pub const RUIN_INPUT_MODE_DECIMAL: u32 = 2;
/// Digits alone: a PIN or a code.
pub const RUIN_INPUT_MODE_NUMERIC: u32 = 3;
/// A phone pad, with `+`, `*` and `#`.
pub const RUIN_INPUT_MODE_TEL: u32 = 4;
/// Letters, with a search key.
pub const RUIN_INPUT_MODE_SEARCH: u32 = 5;
/// Letters with `@` and `.` at hand.
pub const RUIN_INPUT_MODE_EMAIL: u32 = 6;
/// Letters with `/`, `.` and `.com` at hand.
pub const RUIN_INPUT_MODE_URL: u32 = 7;
/// `type=number`: digits with a sign and a decimal point.
pub const RUIN_INPUT_MODE_NUMBER: u32 = 8;

/// The page didn't say: show the keyboard's usual key.
pub const RUIN_ENTER_KEY_DEFAULT: u32 = 0;
/// A line break in a text area; in a one-line field, submits it.
pub const RUIN_ENTER_KEY_ENTER: u32 = 1;
/// Closes the keyboard.
pub const RUIN_ENTER_KEY_DONE: u32 = 2;
/// Submits the field, to go where it says.
pub const RUIN_ENTER_KEY_GO: u32 = 3;
/// Moves the focus on.
pub const RUIN_ENTER_KEY_NEXT: u32 = 4;
/// Moves the focus back.
pub const RUIN_ENTER_KEY_PREVIOUS: u32 = 5;
/// Submits the field, to search.
pub const RUIN_ENTER_KEY_SEARCH: u32 = 6;
/// Submits the field, to send it.
pub const RUIN_ENTER_KEY_SEND: u32 = 7;

/// The page didn't say: capitalize as the keyboard usually does.
pub const RUIN_CAPITALIZE_DEFAULT: u32 = 0;
/// Never.
pub const RUIN_CAPITALIZE_NONE: u32 = 1;
/// Each sentence's first letter.
pub const RUIN_CAPITALIZE_SENTENCES: u32 = 2;
/// Each word's first letter.
pub const RUIN_CAPITALIZE_WORDS: u32 = 3;
/// Every letter.
pub const RUIN_CAPITALIZE_CHARACTERS: u32 = 4;

/// What keyboard a text field wants.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinInputHints {
    /// The keys it wants: [`RUIN_INPUT_MODE_TEXT`] and the rest.
    #[cfg_attr(abi, values(RuinInputMode))]
    pub mode: u32,
    /// What its Enter key says and does: [`RUIN_ENTER_KEY_DEFAULT`] and the rest.
    #[cfg_attr(abi, values(RuinEnterKey))]
    pub enter: u32,
    /// When letters start capitalized: [`RUIN_CAPITALIZE_DEFAULT`] and the rest.
    #[cfg_attr(abi, values(RuinCapitalize))]
    pub capitalize: u32,
    /// Whether the keyboard may correct and suggest words.
    pub autocorrect: bool,
    /// A `textarea`: Enter can type line breaks. Read from the element, not set.
    pub multiline: bool,
    /// A password: keep the input method off and the keyboard from learning words.
    pub secret: bool,
}

const _: () = assert!(size_of::<RuinInputHints>() == 16);

/// The index of `v` in `all`, as the C API numbers it.
fn number<T: PartialEq>(all: &[T], v: T) -> u32 {
    all.iter().position(|x| *x == v).unwrap_or(0) as u32
}

/// The value C API number `n` names in `all`, or a failure naming `what`.
fn named<T: Copy>(all: &[T], n: u32, what: &str) -> Result<T, Fail> {
    all.get(n as usize)
        .copied()
        .ok_or_else(|| Fail::range(format!("{what} {n} isn't one this library knows")))
}

impl From<TextInputHints> for RuinInputHints {
    fn from(h: TextInputHints) -> Self {
        RuinInputHints {
            mode: number(&InputMode::ALL, h.mode),
            enter: number(&EnterKey::ALL, h.enter),
            capitalize: number(&Capitalize::ALL, h.capitalize),
            autocorrect: h.autocorrect,
            multiline: h.multiline,
            secret: h.secret,
        }
    }
}

impl RuinInputHints {
    fn hints(self) -> Result<TextInputHints, Fail> {
        Ok(TextInputHints {
            mode: named(&InputMode::ALL, self.mode, "input mode")?,
            enter: named(&EnterKey::ALL, self.enter, "Enter key")?,
            capitalize: named(&Capitalize::ALL, self.capitalize, "capitalize value")?,
            autocorrect: self.autocorrect,
            multiline: self.multiline,
            secret: self.secret,
        })
    }
}

/// Writes what keyboard the field `user` (1 to 8) is editing wants to `out`; false when they aren't editing one.
/// It's there whichever keyboard they type on: a host showing its own reads it when `ruin_document_text_input`
/// says the document's user is typing, and a split-screen game reads it for each player.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_input_hints(
    doc: *mut RuinDocument,
    user: u32,
    out: *mut RuinInputHints,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let Some(h) = d.doc.input_hints(user_of(user)?) else {
                return Ok(false);
            };
            put(out, h.into());
            Ok(true)
        })
    }
}

/// Writes what keyboard text field `node` wants to `out`; false when it isn't a text field.
///
/// # Safety
///
/// `doc` is null or a live document; `out` is null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get = input_hints))]
pub unsafe extern "C" fn ruin_document_input_hints_of(
    doc: *mut RuinDocument,
    node: RuinNode,
    out: *mut RuinInputHints,
) -> bool {
    // SAFETY: the caller promises `doc` is null or live, and `out` null or writable.
    unsafe {
        with(doc, false, |d| {
            let Some(h) = d.doc.input_hints_of(d.node(node)?) else {
                return Ok(false);
            };
            put(out, h.into());
            Ok(true)
        })
    }
}

/// Gives text field `node` the keyboard `hints` say, as its attributes: `inputmode` (`type=number` for
/// [`RUIN_INPUT_MODE_NUMBER`]), `enterkeyhint`, `autocapitalize`, `autocorrect`, and `type=password` for a
/// secret `input`. `multiline` is the element's and isn't set. Fails when `node` isn't a text field, or a number
/// in `hints` isn't one this library knows.
///
/// # Safety
///
/// `doc` is null or a live document; `hints` is readable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_set_input_hints(
    doc: *mut RuinDocument,
    node: RuinNode,
    hints: *const RuinInputHints,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live, and `hints` readable.
    unsafe {
        with_change(doc, |d| {
            let hints = hints.as_ref().ok_or_else(|| Fail::null("hints"))?.hints()?;
            let n = d.node(node)?;
            if !d.doc.is_text_field(n) {
                return Err(Fail::range("the node isn't a text field".to_string()));
            }
            Ok(d.doc.set_input_hints(n, hints))
        })
    }
}

/// The user types on a keyboard the host has: a real one, or the system's on-screen keyboard, which the host opens
/// while `ruin_document_text_input` says there's a field to type into. The default, and what phones and tablets have.
pub const RUIN_KEYBOARD_HOST: u32 = 0;
/// The user types on Ruin's own on-screen keyboard, which a click, a tap or Enter on a field opens on the page: for a
/// console, where a gamepad types on it, each player on one of their own.
pub const RUIN_KEYBOARD_ON_SCREEN: u32 = 1;

const KEYBOARDS: [KeyboardMode; 2] = [KeyboardMode::Host, KeyboardMode::OnScreen];

/// Chooses which keyboard `user` (1 to 8) types into text fields on: one of the `RUIN_KEYBOARD_*` modes. Leaving
/// Ruin's closes it. Fails with RUIN_ERROR_RANGE for a user or a mode that isn't one.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(mode = RuinKeyboardMode))]
pub unsafe extern "C" fn ruin_document_set_keyboard_mode(doc: *mut RuinDocument, user: u32, mode: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let user = user_of(user)?;
            let mode = (KEYBOARDS.get(mode as usize).copied())
                .ok_or_else(|| Fail::range(format!("keyboard mode {mode} isn't one this library knows")))?;
            Ok(d.doc.set_keyboard_mode(user, mode))
        })
    }
}

/// Which keyboard `user` (1 to 8) types into text fields on: a `RUIN_KEYBOARD_*` mode (the host's when `doc` is null
/// or `user` isn't from 1 to 8).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(returns = RuinKeyboardMode))]
pub unsafe extern "C" fn ruin_document_keyboard_mode(doc: *mut RuinDocument, user: u32) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_KEYBOARD_HOST, |d| {
            let mode = d.doc.keyboard_mode(user_of(user)?);
            Ok(KEYBOARDS.iter().position(|&m| m == mode).unwrap_or(0) as u32)
        })
    }
}

/// The Rust hints for C's, for the immediate-mode API.
#[cfg(feature = "im")]
pub(crate) fn hints_of(h: &RuinInputHints) -> Result<TextInputHints, Fail> {
    h.hints()
}
