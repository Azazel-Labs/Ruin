//! Numeric editing and stepping shared by markup hosts and both widget front ends.

use crate::document::{Document, Event, EventKind, FocusFrom, Key, NodeId, User};

use crate::components::DragSpec;

/// A spin box's step, inclusive bounds and displayed decimal places.
/// Construct with [`Self::new`]; invalid bounds, nonpositive steps and more than nine decimals are rejected.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpinSpec {
    step: f64,
    min: f64,
    max: f64,
    decimals: u8,
}

impl Default for SpinSpec {
    fn default() -> Self {
        Self {
            step: 1.0,
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
            decimals: 3,
        }
    }
}

impl SpinSpec {
    /// Infinity can leave either end unbounded. There must be at least one finite value in the range.
    pub fn new(step: f64, min: f64, max: f64, decimals: u8) -> Option<Self> {
        (step.is_finite()
            && step > 0.0
            && min <= max
            && min < f64::INFINITY
            && max > f64::NEG_INFINITY
            && decimals <= 9)
            .then_some(Self {
                step,
                min,
                max,
                decimals,
            })
    }

    pub fn step(self) -> f64 {
        self.step
    }
    pub fn min(self) -> f64 {
        self.min
    }
    pub fn max(self) -> f64 {
        self.max
    }
    pub fn decimals(self) -> u8 {
        self.decimals
    }

    fn number(self) -> DragSpec {
        DragSpec {
            speed: self.step,
            min: self.min,
            max: self.max,
            decimals: self.decimals,
        }
    }

    /// Parse finite decimal/scientific notation, then round and clamp it. Invalid text stays uncommitted.
    pub fn parse(self, text: &str) -> Option<f64> {
        self.number().parse(text)
    }

    /// Move relative to the current value (not to a min-based grid). Arithmetic overflow saturates.
    pub fn advance(self, value: f64, steps: i32) -> f64 {
        let value = if value.is_finite() { value } else { 0.0 };
        let next = (value + self.step * f64::from(steps)).clamp(-f64::MAX, f64::MAX);
        self.number().keep(next)
    }
}

/// Behavior for a [`crate::components::SPIN`] component or equivalent host-authored markup.
/// Keep one instance per control and feed its non-consuming document events to [`Self::event`],
/// then call [`Self::sync`] each UI update. This does not register handlers or request redraws by itself.
#[derive(Debug)]
pub struct SpinControl {
    pub field: NodeId,
    pub increase: NodeId,
    pub decrease: NodeId,
    dirty: bool,
    editor: User,
    shown: Option<(f64, SpinSpec)>,
    text: String,
}

impl SpinControl {
    pub fn new(field: NodeId, increase: NodeId, decrease: NodeId) -> Self {
        Self {
            field,
            increase,
            decrease,
            dirty: false,
            editor: User::FIRST,
            shown: None,
            text: String::new(),
        }
    }

    /// Resolve the input and two buttons from the shared component's body and handle.
    pub fn from_parts(doc: &Document, field: NodeId, buttons: NodeId) -> Self {
        let mut children = doc.tree().children(buttons);
        Self::new(
            field,
            children.next().expect("spin increase button"),
            children.next().expect("spin decrease button"),
        )
    }

    /// Apply one event. True means it belongs to this control's editing/stepping behavior.
    /// Enter or leaving the field commits valid input; Escape and invalid commits restore the model.
    /// Up/Down step once (Shift: ten); PageUp/PageDown step ten times. Home/End retain text-caret behavior.
    pub fn event(&mut self, doc: &mut Document, event: &Event, value: &mut f64, spec: SpinSpec) -> bool {
        let steps = if event.node == self.increase && event.kind == EventKind::Activated {
            1
        } else if event.node == self.decrease && event.kind == EventKind::Activated {
            -1
        } else if event.node == self.field {
            match event.kind {
                EventKind::Edited => {
                    self.dirty = true;
                    self.editor = event.user;
                    return true;
                }
                EventKind::Submitted => {
                    self.commit(doc, value, spec);
                    return true;
                }
                EventKind::Key { key: Key::Escape, .. } => {
                    self.dirty = false;
                    self.shown = None;
                    doc.focus(event.user, Some(self.field), FocusFrom::Keyboard);
                    return true;
                }
                EventKind::Key { key, shift } => match key {
                    Key::Up => {
                        if shift {
                            10
                        } else {
                            1
                        }
                    }
                    Key::Down => {
                        if shift {
                            -10
                        } else {
                            -1
                        }
                    }
                    Key::PageUp => 10,
                    Key::PageDown => -10,
                    _ => return false,
                },
                _ => return false,
            }
        } else {
            return false;
        };
        // A step uses valid pending text, or the last committed value when the text is incomplete.
        let from = if self.dirty {
            spec.parse(doc.value(self.field).unwrap_or("")).unwrap_or(*value)
        } else {
            *value
        };
        *value = spec.advance(from, steps);
        self.dirty = false;
        self.shown = None;
        true
    }

    fn commit(&mut self, doc: &Document, value: &mut f64, spec: SpinSpec) {
        if self.dirty
            && let Some(parsed) = spec.parse(doc.value(self.field).unwrap_or(""))
        {
            *value = parsed;
        }
        self.dirty = false;
        self.shown = None;
    }

    /// Synchronize the displayed value without replacing an unfinished edit. Returns whether a blur
    /// committed a new value. Unchanged controls do not format strings or mutate the document.
    pub fn sync(&mut self, doc: &mut Document, value: &mut f64, spec: SpinSpec) -> bool {
        let before = *value;
        if self.dirty && doc.focused(self.editor) != Some(self.field) {
            self.commit(doc, value, spec);
        }
        if !self.dirty && self.shown != Some((*value, spec)) {
            self.text.clear();
            spec.number().write(*value, &mut self.text);
            doc.set_value(self.field, &self.text);
            self.shown = Some((*value, spec));
        }
        *value != before
    }
}
