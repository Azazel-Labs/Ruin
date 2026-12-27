//! A page shown somewhere else as it runs: over a stream in OBS or a Twitch extension, on a second screen's browser,
//! or by another Ruin at the end of a network. The app stays where it is, and what goes over is the page and then its
//! changes, not pictures of it.
//!
//! It's one stream, whatever is at the other end of it:
//!
//! - A [`Source`] watches the app's [`Document`](crate::Document) and makes [`Step`]s: numbered lists of [`Change`]s,
//!   which are JSON on one line ([`Step::to_json`]).
//! - A player makes the changes at the other end. [`PLAYER_JS`] is one for a browser, with nothing to compile and
//!   nothing it runs from the stream; [`Player`] is one for another Ruin.
//! - What people do there can come back as [`Ask`]s, when the app wants them: [`Source::answer`].
//!
//! How steps get there is the app's choice: its own network, a relay, a file. [`Host`] is there for the usual case, a
//! browser on this computer or beside it, as OBS has: a small web server that has the page, its player and the steps.
//!
//! ```
//! use ruin::cast::{Player, Source, Step};
//! use ruin::{Document, Viewport};
//!
//! let viewport = Viewport { width: 200.0, height: 100.0, auto_height: false };
//! let mut game = Document::from_html("hud.html", r#"<body><p id="gold">10</p></body>"#);
//! let mut source = Source::new();
//! let mut screen = Document::new();
//! let mut player = Player::new();
//!
//! // Each frame of the game: its update, then what changed.
//! game.update(viewport);
//! let step = source.step(&mut game).expect("the whole page, the first time");
//! player.play(&mut screen, &step)?;
//!
//! let gold = game.element_by_id("gold").unwrap();
//! let text = game.tree().children(gold).next().unwrap();
//! game.set_text(text, "25");
//! game.update(viewport);
//! let sent = source.step(&mut game).unwrap().to_json();
//! assert_eq!(sent, r#"{"step":2,"time":0,"whole":false,"changes":[["write",3,"25"]]}"#);
//! player.play(&mut screen, &Step::from_json(&sent)?)?;
//!
//! // Both draw the same.
//! let (here, there) = (game.frame(viewport), screen.frame(viewport));
//! assert!(game.render(&here, 1.0).pixels == screen.render(&there, 1.0).pixels);
//! // Nothing changed since, so there's nothing to send.
//! assert!(source.step(&mut game).is_none());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # What goes
//!
//! Elements, their attributes and texts, the style sheets, what fields have, how far things are scrolled, and where the
//! app moved boxes. The other end lays out, draws, animates and transitions the page itself. What the app draws into a
//! `canvas`, a 3D view or a control of its own doesn't go, nor do hover, press and focus, which each end has of its own.
//!
//! An element with `data-cast="none"` stays, with all that's in it. So does whatever is typed into a password field,
//! even while a button shows it here (`type="text"`), and scripts, handlers (`onclick`, `data-on-activated`) and frames.

#[cfg(not(target_arch = "wasm32"))]
mod host;
mod player;
mod source;
mod step;

#[cfg(not(target_arch = "wasm32"))]
pub use host::{Host, Listen, PORT};
pub use player::{Missed, Player};
pub use source::Source;
pub use step::{Ask, Change, Step, Unreadable};

#[cfg(test)]
mod tests;

use crate::style::selector::PseudoElement;

/// The player for a browser, as a script of a page of its own: it reads the steps from where the page is
/// ([`Host`] has both) or is given them (`new RuinPlayer(document).play(step)`), and is meant to be read, as a Twitch
/// extension's review asks. It needs no WebAssembly, no `eval` and no `innerHTML`.
pub const PLAYER_JS: &str = include_str!("player.js");

/// Elements that are never sent: those a browser would run or fetch, those that aren't shown, and style sheets, which
/// go on their own.
const KEPT: &[&str] = &[
    "base", "embed", "frame", "frameset", "head", "iframe", "link", "meta", "noscript", "object", "script", "style",
    "template", "title",
];

/// Whether elements of this name go. Ruin's own parts of a field or a select (`ruin-text`) are made at the other end.
fn tag_goes(tag: &str) -> bool {
    !tag.starts_with("ruin-") && !KEPT.contains(&tag)
}

/// Whether an attribute goes: not a handler, which is the app's own business, and which a browser would run.
fn attr_goes(name: &str) -> bool {
    !(name.starts_with("on") || name.starts_with("data-on-") || matches!(name, "data-cast" | "srcdoc"))
}

const PSEUDO: [(PseudoElement, &str); 6] = [
    (PseudoElement::None, ""),
    (PseudoElement::Before, "::before"),
    (PseudoElement::After, "::after"),
    (PseudoElement::Marker, "::marker"),
    (PseudoElement::BeforeMarker, "::before::marker"),
    (PseudoElement::AfterMarker, "::after::marker"),
];

fn pseudo_name(pseudo: PseudoElement) -> &'static str {
    PSEUDO.iter().find(|(p, _)| *p == pseudo).map_or("", |(_, n)| n)
}

fn pseudo_of(name: &str) -> Option<PseudoElement> {
    PSEUDO.iter().find(|(_, n)| *n == name).map(|(p, _)| *p)
}
