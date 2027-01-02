//! What Steam says of the gamepad behind the one it gives a game. Steam Input stands in for the player's gamepad with
//! an Xbox 360 one of its own, whatever they hold; a file it names in the environment says what that is.

use std::path::PathBuf;

use crate::document::PadKind;

/// The vendor and product id of the gamepad Steam makes up.
pub(crate) const VIRTUAL: (u16, u16) = (0x28de, 0x11ff);

/// What Steam's environment says.
#[derive(Debug, Default)]
pub(crate) struct Steam {
    /// The file that lists the players' own gamepads.
    info: Option<PathBuf>,
    /// This is a Steam Deck.
    deck: bool,
}

impl Steam {
    pub(crate) fn from_env() -> Steam {
        let info = std::env::var_os("SteamVirtualGamepadInfo").filter(|v| !v.is_empty());
        Steam {
            info: info.map(PathBuf::from),
            deck: std::env::var_os("SteamDeck").is_some_and(|v| v == "1"),
        }
    }

    /// The kind of the gamepad behind the virtual one named `name` (Linux's end in their number), the `nth` the system
    /// has. The file is read each time, as it's written again when the player changes gamepads.
    pub(crate) fn kind(&self, name: &str, nth: usize) -> PadKind {
        let listed = self.info.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
        let slot = slot(name).unwrap_or(nth);
        let behind = listed.and_then(|text| listed_kind(&text, slot));
        behind.unwrap_or(if self.deck { PadKind::SteamDeck } else { PadKind::Xbox })
    }
}

/// The number in `Microsoft X-Box 360 pad 0`.
fn slot(name: &str) -> Option<usize> {
    let (_, rest) = name.split_once("pad ")?;
    let digits = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..digits].parse().ok()
}

/// The kind of the gamepad the file's `[slot N]` part describes, with lines such as `VID=0x054c`.
fn listed_kind(text: &str, slot: usize) -> Option<PadKind> {
    let head = format!("[slot {slot}]");
    let lines = text.lines().map(str::trim).skip_while(|l| *l != head).skip(1);
    let (mut name, mut vendor, mut product) = ("", 0, 0);
    let id = |v: &str| {
        let hex = v.trim_start_matches("0x").trim_start_matches("0X");
        u16::from_str_radix(hex, 16).unwrap_or(0)
    };
    for line in lines.take_while(|l| !l.starts_with('[')) {
        match line.split_once('=') {
            Some(("name", v)) => name = v,
            Some(("VID", v)) => vendor = id(v),
            Some(("PID", v)) => product = id(v),
            _ => {}
        }
    }
    let known = !name.is_empty() || vendor != 0;
    known.then(|| PadKind::identify(vendor, product, name))
}

#[cfg(test)]
mod tests;
