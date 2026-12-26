//! Knobs: elements that turn the parameter of their `data-param`.

use std::sync::{Arc, Mutex};

use ruin::document::{Behavior, Handled, Key, Pointed};
use ruin::{Document, NodeId, User};

use crate::params::Controls;

/// How far a drag goes from one end of a knob's travel to the other, in CSS pixels.
const TRAVEL: f32 = 180.0;
/// How much farther with Shift.
const FINE: f32 = 8.0;
/// How soon a second press makes a double click, in seconds, and how near the first it is.
const DOUBLE_TIME: f64 = 0.4;
const DOUBLE_NEAR: f32 = 4.0;

pub(crate) struct Knob {
    controls: Arc<Controls>,
    hand: Mutex<Hand>,
}

/// The user's hand on the knobs: one is turned at a time.
#[derive(Default)]
struct Hand {
    turning: Option<Turning>,
    /// The last press: where on the page and when.
    pressed: Option<(f32, f32, f64)>,
}

struct Turning {
    which: usize,
    y: f32,
    /// Where the drag has it, which a parameter with steps isn't quite at.
    value: f32,
}

impl Knob {
    pub fn new(controls: Arc<Controls>) -> Knob {
        Knob {
            controls,
            hand: Mutex::default(),
        }
    }

    fn which(&self, doc: &Document, node: NodeId) -> Option<usize> {
        self.controls.find(doc.attr(node, "data-param")?)
    }

    fn step(&self, which: usize, up: bool, fine: bool) -> Handled {
        let control = self.controls.get(which);
        self.controls.set_once(which, control.step(control.value(), up, fine));
        Handled::Edited
    }
}

impl Behavior for Knob {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        // A press on the field in it, which shows the value, is the field's.
        let field = |n: NodeId| doc.is_text_field(n) || doc.tree().ancestors(n).any(|n| doc.is_text_field(n));
        if doc.hovered(at.user).is_some_and(field) {
            return Handled::No;
        }
        let Some(which) = self.which(doc, at.node) else {
            return Handled::No;
        };
        let Ok(mut hand) = self.hand.lock() else {
            return Handled::No;
        };
        let now = doc.time();
        let double = hand
            .pressed
            .is_some_and(|(x, y, time)| now - time < DOUBLE_TIME && (at.x - x).hypot(at.y - y) < DOUBLE_NEAR);
        hand.pressed = (!double).then_some((at.x, at.y, now));
        self.controls.begin(which);
        if double {
            self.controls.set(which, self.controls.get(which).default_value());
        }
        hand.turning = Some(Turning {
            which,
            y: at.y,
            value: self.controls.get(which).value(),
        });
        doc.set_custom_state(at.node, "turning", true);
        if double { Handled::Edited } else { Handled::Taken }
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        let fine = doc.modifiers(at.user).shift;
        let Ok(mut hand) = self.hand.lock() else {
            return Handled::Taken;
        };
        let Some(turning) = &mut hand.turning else {
            return Handled::Taken;
        };
        let by = (turning.y - at.y) / if fine { TRAVEL * FINE } else { TRAVEL };
        turning.y = at.y;
        turning.value = (turning.value + by).clamp(0.0, 1.0);
        self.controls.set(turning.which, turning.value);
        Handled::Edited
    }

    fn release(&self, doc: &mut Document, _: User, node: NodeId) {
        doc.set_custom_state(node, "turning", false);
        if let Some(turning) = self.hand.lock().ok().and_then(|mut hand| hand.turning.take()) {
            self.controls.end(turning.which);
        }
    }

    fn key(&self, doc: &mut Document, _: User, node: NodeId, key: Key, shift: bool) -> Handled {
        let Some(which) = self.which(doc, node) else {
            return Handled::No;
        };
        match key {
            Key::Up | Key::Right => self.step(which, true, shift),
            Key::Down | Key::Left => self.step(which, false, shift),
            _ => Handled::No,
        }
    }

    fn wheel(&self, doc: &mut Document, at: &Pointed, _: f32, dy: f32) -> Handled {
        match self.which(doc, at.node) {
            Some(which) if dy != 0.0 => self.step(which, dy < 0.0, doc.modifiers(at.user).shift),
            _ => Handled::No,
        }
    }
}

/// An editor closed with a knob in hand lets go of it: a host may record until it hears so.
impl Drop for Knob {
    fn drop(&mut self) {
        if let Some(turning) = self.hand.get_mut().ok().and_then(|hand| hand.turning.take()) {
            self.controls.end(turning.which);
        }
    }
}
