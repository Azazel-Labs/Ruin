//! The thread that reads the gamepads, and which player each is.

use gilrs::{Axis, Button, EventType, Gamepad, GamepadId, Gilrs};
use winit::event_loop::EventLoopProxy;

use super::steam::{Steam, VIRTUAL};
use super::{Gamepads, PadEvent};
use crate::document::{PadAxis, PadButton, PadKind, User};
use crate::window::input::Input;
use crate::window::pipeline::HostEvent;

/// How far a stick goes, or a player's other gamepad's does, to say its player picked it up.
const PICKED_UP: f32 = 0.5;

/// Starts reading the gamepads for the window whose event loop is `proxy`'s, until it's gone.
pub(crate) fn start(mode: Gamepads, proxy: EventLoopProxy<HostEvent>) {
    if mode == Gamepads::Off {
        return;
    }
    let read = move || {
        profiling::register_thread!("ruin gamepads");
        read(mode, &mut |user, event| {
            proxy.send_event(HostEvent::Input(Input::Pad { user, event })).is_ok()
        });
    };
    let thread = std::thread::Builder::new().name("ruin gamepads".into()).spawn(read);
    if let Err(e) = thread {
        eprintln!("can't read gamepads: {e}");
    }
}

/// Reads the gamepads as they're used, giving `tell` what each does, until it says nobody listens.
fn read(mode: Gamepads, tell: &mut dyn FnMut(User, PadEvent) -> bool) {
    let mut gilrs = match Gilrs::new() {
        Ok(gilrs) => gilrs,
        Err(gilrs::Error::NotImplemented(_)) => return,
        Err(e) => {
            eprintln!("can't read gamepads: {e}");
            return;
        }
    };
    let mut steam = Steam::from_env();
    let mut places = Places::new(mode);
    let mut said = Vec::new();
    for (id, pad) in gilrs.gamepads() {
        places.connected(usize::from(id), kind(&pad, id, &mut steam), &mut said);
    }
    loop {
        for (user, event) in said.drain(..) {
            if !tell(user, event) {
                return;
            }
        }
        // Without a timeout, this sleeps until there's something. None is something it read and has no event for.
        let Some(event) = gilrs.next_event_blocking(None) else {
            continue;
        };
        let id = usize::from(event.id);
        match event.event {
            EventType::Connected => {
                let kind = kind(&gilrs.gamepad(event.id), event.id, &mut steam);
                places.connected(id, kind, &mut said);
            }
            EventType::Disconnected => places.disconnected(id, &mut said),
            other => {
                if let Some(event) = translate(other) {
                    places.used(id, event, &mut said);
                }
            }
        }
    }
}

fn kind(pad: &Gamepad<'_>, id: GamepadId, steam: &mut Steam) -> PadKind {
    let (vendor, product) = (pad.vendor_id().unwrap_or(0), pad.product_id().unwrap_or(0));
    if (vendor, product) == VIRTUAL {
        return steam.kind(pad.os_name(), usize::from(id));
    }
    match PadKind::identify(vendor, product, pad.os_name()) {
        PadKind::Generic => PadKind::identify(0, 0, pad.name()),
        kind => kind,
    }
}

/// What the page is told of a gamepad's event, if anything. gilrs's sticks are positive up; the page's, down.
fn translate(event: EventType) -> Option<PadEvent> {
    let button = |b: Button, down: bool| {
        let button = match b {
            Button::South => PadButton::South,
            Button::East => PadButton::East,
            Button::West => PadButton::West,
            Button::North => PadButton::North,
            Button::LeftTrigger => PadButton::LeftBumper,
            Button::RightTrigger => PadButton::RightBumper,
            Button::LeftTrigger2 => PadButton::LeftTrigger,
            Button::RightTrigger2 => PadButton::RightTrigger,
            Button::Select => PadButton::Select,
            Button::Start => PadButton::Start,
            Button::Mode => PadButton::Home,
            Button::LeftThumb => PadButton::LeftStick,
            Button::RightThumb => PadButton::RightStick,
            Button::DPadUp => PadButton::Up,
            Button::DPadDown => PadButton::Down,
            Button::DPadLeft => PadButton::Left,
            Button::DPadRight => PadButton::Right,
            Button::C | Button::Z | Button::Unknown => return None,
        };
        Some(PadEvent::Button { button, down })
    };
    match event {
        EventType::ButtonPressed(b, _) => button(b, true),
        EventType::ButtonReleased(b, _) => button(b, false),
        EventType::AxisChanged(axis, value, _) => {
            // Taken from zero, a stick at rest is at 0, not -0.
            let (axis, value) = match axis {
                Axis::LeftStickX => (PadAxis::LeftX, value),
                Axis::LeftStickY => (PadAxis::LeftY, 0.0 - value),
                Axis::RightStickX => (PadAxis::RightX, value),
                Axis::RightStickY => (PadAxis::RightY, 0.0 - value),
                // The triggers are buttons, and gilrs makes buttons of a d-pad's axes.
                _ => return None,
            };
            Some(PadEvent::Axis { axis, value })
        }
        _ => None,
    }
}

/// Which player each gamepad is.
struct Places {
    mode: Gamepads,
    pads: Vec<Place>,
}

struct Place {
    id: usize,
    kind: PadKind,
    connected: bool,
    /// Its player, kept while it's unplugged; none past the eighth.
    user: Option<User>,
    /// Its player plays with this one, not another of theirs.
    active: bool,
}

type Said = Vec<(User, PadEvent)>;

impl Places {
    fn new(mode: Gamepads) -> Places {
        Places { mode, pads: Vec::new() }
    }

    /// A gamepad was plugged in, or was as the window opened (the system may say so of that one again).
    fn connected(&mut self, id: usize, kind: PadKind, said: &mut Said) {
        if self.pads.iter().any(|p| p.id == id && p.connected) {
            return;
        }
        let was = self.pads.iter().position(|p| p.id == id).map(|i| self.pads.remove(i));
        let taken = |u: User| self.pads.iter().any(|p| p.connected && p.user == Some(u));
        let user = match self.mode {
            Gamepads::OnePlayer => Some(User::FIRST),
            _ => {
                (was.and_then(|p| p.user).filter(|&u| !taken(u))).or_else(|| User::ALL.into_iter().find(|&u| !taken(u)))
            }
        };
        let active = user.is_some_and(|u| !taken(u));
        self.pads.push(Place {
            id,
            kind,
            connected: true,
            user,
            active,
        });
        if let (Some(user), true) = (user, active) {
            said.push((user, PadEvent::Now(Some(kind))));
        }
    }

    fn disconnected(&mut self, id: usize, said: &mut Said) {
        let Some(p) = self.pads.iter_mut().find(|p| p.id == id && p.connected) else {
            return;
        };
        p.connected = false;
        if !std::mem::take(&mut p.active) {
            return;
        }
        let Some(user) = p.user else { return };
        // The player goes on with another of theirs, if they have one.
        let next = self.pads.iter_mut().find(|p| p.connected && p.user == Some(user));
        let kind = next.map(|p| {
            p.active = true;
            p.kind
        });
        said.push((user, PadEvent::Now(kind)));
    }

    /// A button or stick of gamepad `id` moved. A player's other gamepad takes over with a press, or a stick pushed
    /// halfway, not as it's bumped on the table.
    fn used(&mut self, id: usize, event: PadEvent, said: &mut Said) {
        let Some(i) = self.pads.iter().position(|p| p.id == id && p.connected) else {
            return;
        };
        let Some(user) = self.pads[i].user else { return };
        if !self.pads[i].active {
            let picked_up = match event {
                PadEvent::Button { down, .. } => down,
                PadEvent::Axis { value, .. } => value.abs() >= PICKED_UP,
                PadEvent::Now(_) => false,
            };
            if !picked_up {
                return;
            }
            for p in self.pads.iter_mut().filter(|p| p.user == Some(user)) {
                p.active = p.id == id;
            }
            said.push((user, PadEvent::Now(Some(self.pads[i].kind))));
        }
        said.push((user, event));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESS: PadEvent = PadEvent::Button {
        button: PadButton::South,
        down: true,
    };

    fn user(n: u8) -> User {
        User::new(n).unwrap()
    }

    fn did(places: &mut Places, act: impl FnOnce(&mut Places, &mut Said)) -> Said {
        let mut said = Vec::new();
        act(places, &mut said);
        said
    }

    #[test]
    fn each_gamepad_is_a_player_and_keeps_its_place() {
        let mut p = Places::new(Gamepads::Players);
        let now = |k| PadEvent::Now(Some(k));
        let first = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
        assert_eq!(first, [(user(1), now(PadKind::Xbox))]);
        assert_eq!(
            did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s)),
            [],
            "told of twice"
        );
        let second = did(&mut p, |p, s| p.connected(1, PadKind::PlayStation, s));
        assert_eq!(second, [(user(2), now(PadKind::PlayStation))]);
        assert_eq!(did(&mut p, |p, s| p.used(1, PRESS, s)), [(user(2), PRESS)]);
        assert_eq!(
            did(&mut p, |p, s| p.disconnected(0, s)),
            [(user(1), PadEvent::Now(None))]
        );
        assert_eq!(did(&mut p, |p, s| p.used(0, PRESS, s)), []);
        // Player 2 stays player 2, and the first is player 1 again.
        assert_eq!(did(&mut p, |p, s| p.used(1, PRESS, s)), [(user(2), PRESS)]);
        let back = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
        assert_eq!(back, [(user(1), now(PadKind::Xbox))]);
        // A third gamepad has a free place, not an unplugged one's owner's when they're back.
        did(&mut p, |p, s| p.disconnected(0, s));
        let third = did(&mut p, |p, s| p.connected(2, PadKind::Switch, s));
        assert_eq!(third, [(user(1), now(PadKind::Switch))]);
        let back = did(&mut p, |p, s| p.connected(0, PadKind::Xbox, s));
        assert_eq!(back, [(user(3), now(PadKind::Xbox))]);
    }

    #[test]
    fn the_ninth_gamepad_plays_no_one() {
        let mut p = Places::new(Gamepads::Players);
        for id in 0..8 {
            assert_eq!(did(&mut p, |p, s| p.connected(id, PadKind::Xbox, s)).len(), 1);
        }
        assert_eq!(did(&mut p, |p, s| p.connected(8, PadKind::Xbox, s)), []);
        assert_eq!(did(&mut p, |p, s| p.used(8, PRESS, s)), []);
        assert_eq!(did(&mut p, |p, s| p.disconnected(8, s)), []);
    }

    #[test]
    fn one_player_plays_with_the_gamepad_they_pick_up() {
        let mut p = Places::new(Gamepads::OnePlayer);
        let now = |k| PadEvent::Now(k);
        did(&mut p, |p, s| p.connected(0, PadKind::SteamDeck, s));
        assert_eq!(did(&mut p, |p, s| p.connected(1, PadKind::PlayStation, s)), []);
        let nudge = |value| PadEvent::Axis {
            axis: PadAxis::LeftX,
            value,
        };
        assert_eq!(did(&mut p, |p, s| p.used(1, nudge(0.2), s)), []);
        let taken_up = did(&mut p, |p, s| p.used(1, PRESS, s));
        assert_eq!(taken_up, [(user(1), now(Some(PadKind::PlayStation))), (user(1), PRESS)]);
        assert_eq!(did(&mut p, |p, s| p.used(1, nudge(0.2), s)), [(user(1), nudge(0.2))]);
        let left = did(&mut p, |p, s| p.disconnected(1, s));
        assert_eq!(left, [(user(1), now(Some(PadKind::SteamDeck)))]);
        assert_eq!(did(&mut p, |p, s| p.disconnected(0, s)), [(user(1), now(None))]);
    }
}
