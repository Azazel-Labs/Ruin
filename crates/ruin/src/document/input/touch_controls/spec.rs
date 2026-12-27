//! What an element's `touch-control` attribute and those beside it say it does, and what's wrong with them.

use crate::document::{Document, NodeId, PadAxis, PadButton};
use crate::dom::tree::Element;
use crate::dom::{
    Atom,
    diag::{Diagnostic, suggest},
};

/// The attribute that makes an element a control.
pub(crate) const ATTRIBUTE: &str = "touch-control";
/// The one on an element around several buttons a finger slides between.
pub(super) const SLIDE: &str = "touch-slide";

/// The gamepad's buttons by the names their pictures have (`pad:south`).
const BUTTONS: [(&str, PadButton); 17] = [
    ("south", PadButton::South),
    ("east", PadButton::East),
    ("west", PadButton::West),
    ("north", PadButton::North),
    ("left-bumper", PadButton::LeftBumper),
    ("right-bumper", PadButton::RightBumper),
    ("left-trigger", PadButton::LeftTrigger),
    ("right-trigger", PadButton::RightTrigger),
    ("select", PadButton::Select),
    ("start", PadButton::Start),
    ("home", PadButton::Home),
    ("left-stick-press", PadButton::LeftStick),
    ("right-stick-press", PadButton::RightStick),
    ("dpad-up", PadButton::Up),
    ("dpad-down", PadButton::Down),
    ("dpad-left", PadButton::Left),
    ("dpad-right", PadButton::Right),
];
/// The attributes with something to get wrong ([`Document::check_touch_controls`]).
const CHECKED: [&str; 6] = [
    ATTRIBUTE,
    "touch-origin",
    "touch-axis",
    "touch-ways",
    "touch-dead-zone",
    "touch-curve",
];
/// What isn't a gamepad's button.
const OTHERS: [&str; 6] = ["left-stick", "right-stick", "dpad", "look", "gestures", "button"];

/// What a control has that follows its finger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Motion {
    #[default]
    None,
    /// A stick, and the axes it moves.
    Stick(PadAxis, PadAxis),
    Dpad,
    Look,
}

/// Where a stick's middle is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Origin {
    #[default]
    Fixed,
    Floating,
    Follow,
}

/// What a control does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Spec {
    pub motion: Motion,
    pub gestures: bool,
    /// The gamepad's buttons it holds down, a bit for each.
    pub buttons: u32,
    /// Whether it's a button at all: the gamepad's, or one of the game's own.
    pub button: bool,
    pub origin: Origin,
    pub dead_zone: f32,
    /// What how far a stick is out is raised to: 1 for as far as the thumb is, more for finer moves near the middle.
    pub curve: f32,
    /// Whether a stick let go of well past its top stays there.
    pub lock: bool,
    /// The ways a stick goes, across and down.
    pub along: [bool; 2],
    /// Whether a d-pad has diagonals.
    pub diagonals: bool,
    pub toggle: bool,
}

/// How far from its middle a stick starts when its page doesn't say.
const DEAD_ZONE: f32 = 0.1;
/// The largest dead zone: past it there's no stick left.
const MOST_DEAD: f32 = 0.9;

/// The least and most a stick's curve can be.
const CURVES: (f32, f32) = (1.0, 4.0);

fn curve(value: &str) -> Option<f32> {
    let v: f32 = value.trim().parse().ok()?;
    (CURVES.0..=CURVES.1).contains(&v).then_some(v)
}

fn dead_zone(value: &str) -> Option<f32> {
    let v: f32 = value.trim().parse().ok()?;
    (0.0..=MOST_DEAD).contains(&v).then_some(v)
}

/// `button`'s bit in [`Spec::buttons`].
pub(super) fn bit(button: PadButton) -> u32 {
    1 << button as u32
}

impl Document {
    /// What `node` does as a touch control; `None` when it isn't one, or it's disabled.
    pub(super) fn touch_spec(&self, node: NodeId) -> Option<Spec> {
        let list = self.attr(node, ATTRIBUTE)?;
        if self.attr(node, "disabled").is_some() {
            return None;
        }
        let mut spec = Spec {
            dead_zone: DEAD_ZONE,
            curve: 1.0,
            along: [true; 2],
            diagonals: true,
            ..Spec::default()
        };
        for name in list.split_ascii_whitespace() {
            match name {
                "left-stick" => spec.motion = Motion::Stick(PadAxis::LeftX, PadAxis::LeftY),
                "right-stick" => spec.motion = Motion::Stick(PadAxis::RightX, PadAxis::RightY),
                "dpad" => spec.motion = Motion::Dpad,
                "look" => spec.motion = Motion::Look,
                "gestures" => spec.gestures = true,
                "button" => spec.button = true,
                _ => {
                    if let Some((_, b)) = BUTTONS.iter().find(|(n, _)| *n == name) {
                        spec.button = true;
                        spec.buttons |= bit(*b);
                    }
                }
            }
        }
        if spec.motion == Motion::None && !spec.gestures && !spec.button {
            return None;
        }
        match self.attr(node, "touch-origin").map(str::trim) {
            Some("floating") => spec.origin = Origin::Floating,
            Some("follow") => spec.origin = Origin::Follow,
            _ => {}
        }
        if let Some(v) = self.attr(node, "touch-dead-zone").and_then(dead_zone) {
            spec.dead_zone = v;
        }
        if let Some(v) = self.attr(node, "touch-curve").and_then(curve) {
            spec.curve = v;
        }
        spec.lock = matches!(spec.motion, Motion::Stick(..)) && self.attr(node, "touch-lock").is_some();
        match self.attr(node, "touch-axis").map(str::trim) {
            Some("x") => spec.along = [true, false],
            Some("y") => spec.along = [false, true],
            _ => {}
        }
        spec.diagonals = self.attr(node, "touch-ways").map(str::trim) != Some("4");
        spec.toggle = spec.button && self.attr(node, "touch-toggle").is_some();
        Some(spec)
    }

    /// Reports what's wrong with the touch controls in `root`'s subtree, as the page is read.
    pub(crate) fn check_touch_controls(&mut self, root: NodeId) {
        // Nothing to look for on a page that never names them: their names are looked up once, not on each element.
        let names: Vec<Atom> = CHECKED.iter().filter_map(|name| self.atoms.get(name)).collect();
        if names.is_empty() {
            return;
        }
        let mut found = Vec::new();
        for n in self.tree.descendants(root) {
            let has = |e: &Element| e.attrs.iter().any(|a| names.contains(&a.name));
            if self.tree.element(n).is_some_and(has) {
                self.touch_problems(n, &mut found);
            }
        }
        self.parse_diagnostics.extend(found);
    }

    fn touch_problems(&self, node: NodeId, found: &mut Vec<Diagnostic>) {
        let named = |name: &str| {
            let name = self.atoms.get(name)?;
            self.tree.element(node)?.attr(name)
        };
        let mut wrong = |span, code, text: String, help: String| {
            found.push(Diagnostic::error(code, self.page, span, text).with_help(help));
        };
        if let Some(a) = named(ATTRIBUTE) {
            let mut motions = Vec::new();
            for name in a.value.split_ascii_whitespace() {
                if matches!(name, "left-stick" | "right-stick" | "dpad" | "look") {
                    motions.push(name);
                }
                if OTHERS.contains(&name) || BUTTONS.iter().any(|(n, _)| *n == name) {
                    continue;
                }
                let names = BUTTONS.iter().map(|(n, _)| *n).chain(OTHERS);
                // What the makers call them, by where they are on an Xbox controller.
                let help = match name.to_ascii_lowercase().as_str() {
                    "a" | "cross" => Some("south"),
                    "b" | "circle" => Some("east"),
                    "x" | "square" => Some("west"),
                    "y" | "triangle" => Some("north"),
                    "lb" | "l1" => Some("left-bumper"),
                    "rb" | "r1" => Some("right-bumper"),
                    "lt" | "l2" => Some("left-trigger"),
                    "rt" | "r2" => Some("right-trigger"),
                    "stick" | "joystick" => Some("left-stick"),
                    "camera" => Some("look"),
                    _ => suggest(name, names),
                };
                let help = help.map_or_else(
                    || "name a gamepad's button (`south`), `left-stick`, `right-stick`, `dpad`, `look`, `gestures` or `button`".to_owned(),
                    |s| format!("did you mean `{s}`?"),
                );
                let text = format!("`{name}` isn't something a touch control does");
                wrong(a.value_span, "unknown-touch-control", text, help);
            }
            if a.value.trim().is_empty() {
                let help = "say what it does: `south`, `left-stick`, `dpad`, `look`".to_owned();
                wrong(
                    a.value_span,
                    "unknown-touch-control",
                    "`touch-control` is empty".into(),
                    help,
                );
            }
            if let [first, second, ..] = motions[..] {
                let text = format!("a control can't be `{first}` and `{second}`: both follow its finger");
                let help = "give each an element of its own".to_owned();
                wrong(a.value_span, "touch-control-conflict", text, help);
            }
        }
        let one_of = [
            ("touch-origin", &["fixed", "floating", "follow"][..]),
            ("touch-axis", &["x", "y"]),
            ("touch-ways", &["4", "8"]),
        ];
        for (name, values) in one_of {
            if let Some(a) = named(name)
                && !values.contains(&a.value.trim())
            {
                let text = format!("`{name}` can't be `{}`", a.value.as_str());
                let help = format!("it's one of `{}`", values.join("`, `"));
                wrong(a.value_span, "touch-control-value", text, help);
            }
        }
        if let Some(a) = named("touch-dead-zone")
            && dead_zone(&a.value).is_none()
        {
            let text = format!("`touch-dead-zone` can't be `{}`", a.value.as_str());
            let help = format!("it's a share of the stick's way, from 0 to {MOST_DEAD}");
            wrong(a.value_span, "touch-control-value", text, help);
        }
        if let Some(a) = named("touch-curve")
            && curve(&a.value).is_none()
        {
            let text = format!("`touch-curve` can't be `{}`", a.value.as_str());
            let help = format!(
                "it's what how far the stick is out is raised to, from {} (as far as the thumb is) to {}",
                CURVES.0, CURVES.1
            );
            wrong(a.value_span, "touch-control-value", text, help);
        }
    }
}
