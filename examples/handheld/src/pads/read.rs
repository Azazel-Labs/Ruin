//! The buttons, read by gilrs.

use gilrs::{Axis, Button, EventType, Gilrs, MappingSource, ev};
use ruin::{PadAxis, PadButton, PadKind};

use super::Press;

/// The kind of gamepad `name` is. Handhelds have A and B where Nintendo has them, whoever made them.
fn kind(vendor: u16, product: u16, name: &str) -> PadKind {
    const HANDHELDS: [&str; 9] = [
        "anbernic",
        "deeplay",
        "muos",
        "retrogame",
        "retroid",
        "go-super",
        "go-advance",
        "odroidgo",
        "trimui",
    ];
    let lower = name.to_lowercase();
    if HANDHELDS.iter().any(|h| lower.contains(h)) {
        return PadKind::Switch;
    }
    PadKind::identify(vendor, product, name)
}

/// The buttons the kernel has no better names for than those of a gamepad: BTN_SOUTH to BTN_THUMBR, as gilrs has them,
/// under the kernel's number for keys and buttons. The directional pad's aren't among them.
const BUTTONS: std::ops::Range<u32> = 0x10130..0x1013F;

/// The place of the button the kernel calls `code` on Anbernic's own handhelds, which number them in an order of their
/// own: A, B, Y, X, L, R, Select and Start.
fn anbernic(code: u32) -> Option<PadButton> {
    Some(match code.checked_sub(BUTTONS.start)? {
        0 => PadButton::East,
        1 => PadButton::South,
        2 => PadButton::West,
        3 => PadButton::North,
        4 => PadButton::LeftBumper,
        5 => PadButton::RightBumper,
        6 => PadButton::Select,
        7 => PadButton::Start,
        _ => return None,
    })
}

/// What the names of a gamepad's buttons stand for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Names {
    /// Their places, as gilrs has them.
    Places,
    /// What's printed on them: SDL's mappings for handhelds call A the one that says so, which is to the right.
    Printed,
    /// Nothing: the kernel's codes say which is which.
    Anbernic,
}

impl Names {
    fn of(kind: PadKind, name: &str, mapped: bool) -> Names {
        let name = name.to_lowercase();
        if ["anbernic-keys", "deeplay-keys", "muos-keys"].contains(&&*name) {
            Names::Anbernic
        } else if kind == PadKind::Switch && mapped && PadKind::identify(0, 0, &name) != PadKind::Switch {
            Names::Printed
        } else {
            Names::Places
        }
    }
}

/// Reads the buttons on a thread of its own, which sleeps until one is touched, and tells `tell` of each until it says
/// nobody listens.
pub fn start(mut tell: impl FnMut(Press) -> bool + Send + 'static) {
    let read = move || {
        // It knows most gamepads' buttons, and takes SDL_GAMECONTROLLERCONFIG, which handhelds' systems set for theirs.
        let mut gilrs = match Gilrs::new() {
            Ok(gilrs) => gilrs,
            Err(e) => return eprintln!("can't read the buttons: {e}"),
        };
        let mut held = None;
        let first = gilrs.gamepads().next().map(|(id, _)| id);
        let mut event = first.map(|id| (id, EventType::Connected));
        loop {
            if let Some((id, what)) = event.take() {
                // The one that was used last says what the buttons are called.
                if what != EventType::Disconnected && held.is_none_or(|(h, _)| h != id) {
                    let pad = gilrs.gamepad(id);
                    let kind = kind(
                        pad.vendor_id().unwrap_or(0),
                        pad.product_id().unwrap_or(0),
                        pad.os_name(),
                    );
                    let mapped = pad.mapping_source() == MappingSource::SdlMappings;
                    held = Some((id, Names::of(kind, pad.os_name(), mapped)));
                    if !tell(Press::Now(Some(kind))) {
                        return;
                    }
                }
                if let Some((_, names)) = held
                    && let Some(press) = press(what, names)
                    && !tell(press)
                {
                    return;
                }
            }
            event = gilrs.next_event_blocking(None).map(|e| (e.id, e.event));
        }
    };
    if let Err(e) = std::thread::Builder::new().name("buttons".into()).spawn(read) {
        eprintln!("can't read the buttons: {e}");
    }
}

fn press(event: EventType, names: Names) -> Option<Press> {
    let named = |button, code: ev::Code| {
        if names == Names::Anbernic && BUTTONS.contains(&code.into_u32()) {
            return anbernic(code.into_u32());
        }
        Some(match button {
            Button::South if names == Names::Printed => PadButton::East,
            Button::East if names == Names::Printed => PadButton::South,
            Button::South => PadButton::South,
            Button::East => PadButton::East,
            Button::West => PadButton::West,
            Button::North => PadButton::North,
            Button::LeftTrigger => PadButton::LeftBumper,
            Button::RightTrigger => PadButton::RightBumper,
            Button::Select => PadButton::Select,
            Button::Start => PadButton::Start,
            Button::DPadUp => PadButton::Up,
            Button::DPadDown => PadButton::Down,
            Button::DPadLeft => PadButton::Left,
            Button::DPadRight => PadButton::Right,
            _ => return None,
        })
    };
    match event {
        EventType::ButtonPressed(b, code) => Some(Press::Button(named(b, code)?, true)),
        EventType::ButtonReleased(b, code) => Some(Press::Button(named(b, code)?, false)),
        // gilrs has up as positive.
        EventType::AxisChanged(Axis::LeftStickX, value, _) => Some(Press::Axis(PadAxis::LeftX, value)),
        EventType::AxisChanged(Axis::LeftStickY, value, _) => Some(Press::Axis(PadAxis::LeftY, 0.0 - value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_is_where_its_printed() {
        let names = |name, mapped| Names::of(kind(1, 1, name), name, mapped);
        assert_eq!(names("ANBERNIC-keys", true), Names::Anbernic);
        assert_eq!(names("Deeplay-keys", false), Names::Anbernic);
        assert_eq!(names("retrogame_joypad", true), Names::Printed);
        assert_eq!(names("retrogame_joypad", false), Names::Places);
        assert_eq!(names("Microsoft X-Box 360 pad", true), Names::Places);
        assert_eq!(names("Nintendo Switch Pro Controller", true), Names::Places);
        assert_eq!(anbernic(0x10130), Some(PadButton::East));
        assert_eq!(anbernic(0x10137), Some(PadButton::Start));
        assert_eq!(anbernic(0x10138), None);
    }
}
