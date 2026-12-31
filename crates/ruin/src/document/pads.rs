//! What each player plays with: whose gamepad they hold (which of the consoles' its buttons are labeled as), or the
//! keyboard and mouse, and the pictures of its buttons a page shows.
//!
//! `<img src="pad:south">` is the picture of the button at the bottom of the four, as the pad in the player's hands
//! labels it: an A, a cross, a B. See [`pictures`] for the addresses.

mod draw;
pub(crate) mod pictures;
pub(crate) use pictures::by_label as button_by_label;
mod playing;

pub use playing::PlayingWith;

/// A gamepad's make, as far as its buttons' labels go: what a page calls them, and draws them as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PadKind {
    /// One Ruin doesn't know: its buttons are told by where they are.
    #[default]
    Generic,
    /// An Xbox controller, and the many labeled as one: A, B, X and Y.
    Xbox,
    /// A PlayStation controller: Cross, Circle, Square and Triangle.
    PlayStation,
    /// A Nintendo Switch controller, which has A and B, and X and Y, the other way around from an Xbox one's.
    Switch,
    /// A Steam Deck's own controls, or a Steam Controller: an Xbox controller's letters, with L1, R1, L2 and R2.
    SteamDeck,
}

impl PadKind {
    /// Every kind.
    pub const ALL: [PadKind; 5] = [
        PadKind::Generic,
        PadKind::Xbox,
        PadKind::PlayStation,
        PadKind::Switch,
        PadKind::SteamDeck,
    ];

    /// What an address of a button's picture calls it: `playstation` in `pad:playstation/south`.
    pub fn name(self) -> &'static str {
        match self {
            PadKind::Generic => "generic",
            PadKind::Xbox => "xbox",
            PadKind::PlayStation => "playstation",
            PadKind::Switch => "switch",
            PadKind::SteamDeck => "steam-deck",
        }
    }

    /// The kind [`PadKind::name`] calls `name`.
    pub fn from_name(name: &str) -> Option<PadKind> {
        PadKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The kind of a gamepad with this USB vendor and product id (0 when the host can't say) and name, as the system
    /// or an engine gives them. A name alone will do: `"Xbox Wireless Controller"`, `"DualSense"`, or a browser's
    /// `Gamepad.id`, whose ids are read too.
    pub fn identify(vendor: u16, product: u16, name: &str) -> PadKind {
        const VALVE_VIRTUAL: u16 = 0x11ff;
        let name = name.to_ascii_lowercase();
        let (vendor, product) = match vendor {
            0 => browser_ids(&name).unwrap_or((0, 0)),
            _ => (vendor, product),
        };
        match vendor {
            0x045e => return PadKind::Xbox,
            0x054c => return PadKind::PlayStation,
            0x057e => return PadKind::Switch,
            // What Steam gives a game in place of the player's own is an Xbox 360 controller.
            0x28de if product == VALVE_VIRTUAL => return PadKind::Xbox,
            0x28de => return PadKind::SteamDeck,
            _ => {}
        }
        let has = |words: &[&str]| words.iter().any(|w| name.contains(w));
        if has(&["steam deck", "steamdeck", "steam controller"]) {
            PadKind::SteamDeck
        } else if has(&["xbox", "x-box", "xinput"]) {
            PadKind::Xbox
        } else if has(&["playstation", "dualshock", "dualsense", "ps3", "ps4", "ps5"]) {
            PadKind::PlayStation
        } else if has(&[
            "nintendo",
            "joy-con",
            "joycon",
            "switch pro",
            "switchpro",
            "pro controller",
        ]) {
            PadKind::Switch
        } else {
            PadKind::Generic
        }
    }
}

/// The ids in a browser's `Gamepad.id`, in lowercase: Chrome's `"... (standard gamepad vendor: 054c product: 0ce6)"`,
/// or Firefox's and Safari's `"054c-0ce6-..."`.
fn browser_ids(name: &str) -> Option<(u16, u16)> {
    let hex = |s: &str| s.get(..4).and_then(|s| u16::from_str_radix(s, 16).ok());
    if let Some((_, rest)) = name.split_once("vendor: ") {
        return Some((hex(rest)?, hex(rest.split_once("product: ")?.1)?));
    }
    let mut parts = name.split('-');
    let (vendor, product) = (parts.next()?, parts.next()?);
    // Firefox leaves out leading zeros on some systems.
    let id = |s: &str| (1..=4).contains(&s.len()).then(|| u16::from_str_radix(s, 16).ok())?;
    parts.next()?;
    Some((id(vendor)?, id(product)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pad_is_known_by_its_ids_or_its_name() {
        use PadKind::*;
        for (vendor, product, name, kind) in [
            (0x045e, 0x02ea, "Microsoft X-Box One S pad", Xbox),
            (0x054c, 0x0ce6, "Wireless Controller", PlayStation),
            (0x057e, 0x2009, "Nintendo Switch Pro Controller", Switch),
            (0x28de, 0x1205, "Valve Software Steam Deck Controller", SteamDeck),
            (0x28de, 0x11ff, "Microsoft X-Box 360 pad 0", Xbox),
            (0x2dc8, 0x3106, "8BitDo Ultimate Wireless", Generic),
            (0, 0, "Xbox 360 Controller for Windows", Xbox),
            (0, 0, "DualSense Wireless Controller", PlayStation),
            (0, 0, "Joy-Con (L)", Switch),
            (
                0,
                0,
                "Wireless Controller (STANDARD GAMEPAD Vendor: 054c Product: 09cc)",
                PlayStation,
            ),
            (0, 0, "57e-2009-Pro Controller", Switch),
            (0, 0, "045e-028e-Microsoft X-Box 360 pad", Xbox),
            (0, 0, "", Generic),
            (0, 0, "a-b", Generic),
            (0, 0, "vendor: é", Generic),
        ] {
            assert_eq!(
                PadKind::identify(vendor, product, name),
                kind,
                "{vendor:04x}:{product:04x} {name}"
            );
        }
    }
}
