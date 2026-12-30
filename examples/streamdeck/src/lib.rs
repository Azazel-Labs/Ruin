//! A page behind the keys of a Stream Deck.
//!
//! [`Deck`] is any page on any Stream Deck: which part of it each key shows, and which part a key presses. [`Show`] is
//! what this one does.

mod deck;
mod show;

pub use deck::{Deck, Keys, Usb};
pub use show::{Asked, PAGE, Show};
