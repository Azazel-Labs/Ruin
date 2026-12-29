//! UI that belongs to one player: the `player` attribute, and what another player's mouse, touch and keyboard
//! may do there. Gamepads always play as their own player.

#![cfg_attr(abi, values(RuinPlayerInput = RUIN_PLAYER_INPUT_*))]

use ruin::PlayerInput;

use crate::document::{RuinDocument, RuinNode};
use crate::domain::user_of;
use crate::ffi::{Fail, RuinChange, with, with_change};

/// Anyone's input works anywhere, as the user the host sends it as. The default.
pub const RUIN_PLAYER_INPUT_SHARED: u32 = 0;
/// Pressing into another player's UI (a click or a touch) makes that input act as that player from then on, until
/// it presses into a third player's UI: for trying every player of a split-screen game from one mouse and
/// keyboard, as in an editor's play mode.
pub const RUIN_PLAYER_INPUT_FOLLOW: u32 = 1;
/// Each player's UI takes only that player's input: another player's pointer doesn't hover or press it, and their
/// keys don't move the focus into it. For a split-screen game as shipped.
pub const RUIN_PLAYER_INPUT_OWNER: u32 = 2;

const MODES: [PlayerInput; 3] = [PlayerInput::Shared, PlayerInput::Follow, PlayerInput::Owner];

/// Chooses what one player's mouse, touch and keyboard may do in another player's UI (an element with a `player`
/// attribute, such as `player="2"`, and everything in it): one of the `RUIN_PLAYER_INPUT_*` modes. Fails with
/// RUIN_ERROR_RANGE for a number that isn't one.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(mode = RuinPlayerInput))]
pub unsafe extern "C" fn ruin_document_set_player_input(doc: *mut RuinDocument, mode: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let mode = (MODES.get(mode as usize).copied())
                .ok_or_else(|| Fail::range(format!("player input mode {mode} isn't one this library knows")))?;
            Ok(d.doc.set_player_input(mode))
        })
    }
}

/// What one player's input may do in another player's UI: a `RUIN_PLAYER_INPUT_*` mode (the shared one when
/// `doc` is null).
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, values(returns = RuinPlayerInput))]
pub unsafe extern "C" fn ruin_document_player_input(doc: *mut RuinDocument) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, RUIN_PLAYER_INPUT_SHARED, |d| {
            let mode = d.doc.player_input();
            Ok(MODES.iter().position(|&m| m == mode).unwrap_or(0) as u32)
        })
    }
}

/// Whom `user`'s (1 to 8) mouse, touch and keyboard act as: themselves, the player set with
/// ruin_document_set_acting_as, or (in RUIN_PLAYER_INPUT_FOLLOW) the player whose UI they last pressed into. A
/// host that shows who's playing shows this. 0 when `user` isn't from 1 to 8.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_acting_as(doc: *mut RuinDocument, user: u32) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe { with(doc, 0, |d| Ok(u32::from(d.doc.acting_as(user_of(user)?).number()))) }
}

/// Makes `user`'s mouse, touch and keyboard act as `player`'s (both 1 to 8) from now on, as an editor's menu of
/// players does: what `user` acted as before lets go of what the pointer hovered and pressed. Their gamepad still
/// plays as `user`.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_acting_as(doc: *mut RuinDocument, user: u32, player: u32) -> RuinChange {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with_change(doc, |d| {
            let (user, player) = (user_of(user)?, user_of(player)?);
            Ok(d.doc.set_acting_as(user, player))
        })
    }
}

/// The player `node` belongs to: the nearest `player` attribute at or above it, from 1 to 8. 0 for UI that
/// belongs to no one, which every player's input may use, and for a node that isn't the document's.
///
/// # Safety
///
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(get = player))]
pub unsafe extern "C" fn ruin_document_player_of(doc: *mut RuinDocument, node: RuinNode) -> u32 {
    // SAFETY: the caller promises `doc` is null or live.
    unsafe {
        with(doc, 0, |d| {
            Ok(d.doc.player_of(d.node(node)?).map_or(0, |p| u32::from(p.number())))
        })
    }
}
