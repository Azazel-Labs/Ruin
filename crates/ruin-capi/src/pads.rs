//! Which gamepad each player has, for the pictures of its buttons (`<img src="pad:south">`), which are those of the
//! gamepad, or the keyboard and mouse, the player used last.

use ruin::{PadButton, PadKind};

use crate::document::RuinDocument;
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, RuinStr, guard, utf8, with, with_change};

/// No gamepad: the keyboard and mouse.
pub const RUIN_PAD_NONE: u32 = 0;
/// A gamepad of no kind known here: its buttons are drawn by where they are.
pub const RUIN_PAD_GENERIC: u32 = 1;
pub const RUIN_PAD_XBOX: u32 = 2;
pub const RUIN_PAD_PLAYSTATION: u32 = 3;
pub const RUIN_PAD_SWITCH: u32 = 4;
pub const RUIN_PAD_STEAM_DECK: u32 = 5;

const KINDS: [Option<PadKind>; 6] = [
    None,
    Some(PadKind::Generic),
    Some(PadKind::Xbox),
    Some(PadKind::PlayStation),
    Some(PadKind::Switch),
    Some(PadKind::SteamDeck),
];

fn number(kind: Option<PadKind>) -> u32 {
    KINDS.iter().position(|&k| k == kind).unwrap_or(1) as u32
}

fn kind(pad: u32) -> Result<Option<PadKind>, Fail> {
    let found = KINDS.get(pad as usize).copied();
    found.ok_or_else(|| Fail::range(format!("gamepad kind {pad} isn't one this library knows")))
}

/// The kind of a gamepad, one of the `RUIN_PAD_*`, by its USB vendor and product id (0 when the host can't say) and
/// its name, as the system or an engine gives them: a name alone will do, such as `"Xbox Wireless Controller"` or `"DualSense"`. RUIN_PAD_GENERIC when they say nothing.
///
/// # Safety
///
/// `name` is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_pad_identify(vendor: u32, product: u32, name: RuinStr) -> u32 {
    guard(RUIN_PAD_GENERIC, || {
        // SAFETY: the caller promises a readable `name`.
        let name = unsafe { utf8(name, "a gamepad's name")? };
        let id = |id: u32| u16::try_from(id).unwrap_or(0);
        Ok(number(Some(PadKind::identify(id(vendor), id(product), name))))
    })
}

/// Says which gamepad `user` (1 to 8) has, one of the `RUIN_PAD_*`: when one is plugged in or picked up, and
/// RUIN_PAD_NONE when it's unplugged. Send their gamepad's input too (ruin_document_pad_button), or say what they play
/// with yourself (ruin_document_set_playing_with). Fails with RUIN_ERROR_RANGE for a user or a kind there isn't.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_pad(doc: *mut RuinDocument, user: u32, pad: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with_change(doc, |d| Ok(d.doc.set_pad(user_of(user)?, kind(pad)?))) }
}

/// What `user` (1 to 8) plays with, whichever they used last by the input the host sent: one of the `RUIN_PAD_*`,
/// RUIN_PAD_NONE for the keyboard and mouse (and when `user` isn't one).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_playing_with(doc: *mut RuinDocument, user: u32) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, RUIN_PAD_NONE, |d| Ok(number(d.doc.playing_with(user_of(user)?)))) }
}

/// Says what `user` (1 to 8) plays with, for a page that isn't sent all of their input, such as a HUD whose game has
/// the gamepad: one of the `RUIN_PAD_*`, RUIN_PAD_NONE for the keyboard and mouse. It holds until the page is sent
/// input that says otherwise. Fails with RUIN_ERROR_RANGE for a user or a kind there isn't.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_playing_with(doc: *mut RuinDocument, user: u32, pad: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, pad) = (user_of(user)?, kind(pad)?);
            let mut playing = d.doc.playing(user);
            if pad.is_some() {
                playing.set_pad(pad);
                playing.use_pad();
            } else {
                playing.use_keys();
            }
            Ok(d.doc.set_playing(user, playing))
        })
    }
}

fn button(index: u32) -> Result<PadButton, Fail> {
    let found = PadButton::standard(index as usize);
    found.ok_or_else(|| Fail::range(format!("{index} isn't a standard gamepad button")))
}

/// Has a gamepad's button do another's job on the page, for a player who can't reach it or is used to another: with
/// RUIN_PAD_BUTTON_NORTH for `index` and RUIN_PAD_BUTTON_SOUTH for `does`, North confirms. South still does too, until
/// it's given a job of its own. A button that does its own job is as it was. The pictures of buttons on the page
/// (`<img src="pad:south">`) follow, and `ruin_document_keep_state_from` carries it over. It's for the page alone: the
/// game's own actions are the game's to change. Fails with RUIN_ERROR_RANGE for a user (1 to 8) or a button there isn't.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(index = RuinPadButton, does = RuinPadButton))]
pub unsafe extern "C" fn ruin_document_set_pad_button(
    doc: *mut RuinDocument,
    user: u32,
    index: u32,
    does: u32,
) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            Ok(d.doc.set_pad_button(user_of(user)?, button(index)?, button(does)?))
        })
    }
}

/// Which button's job a gamepad's button does on the page: its own, until ruin_document_set_pad_button gives it another
/// (and for a null or unusable document, or a user or a button there isn't).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(index = RuinPadButton, returns = RuinPadButton))]
pub unsafe extern "C" fn ruin_document_pad_button_does(doc: *mut RuinDocument, user: u32, index: u32) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, index, |d| {
            let does = d.doc.pad_button_does(user_of(user)?, button(index)?);
            Ok(PadButton::ALL.iter().position(|&b| b == does).unwrap_or(0) as u32)
        })
    }
}
