//! Animation Triggers (CSS Animation Triggers): what starts, stops and turns round an animation instead of its being
//! applied (`animation-trigger`), and the triggers elements name that fire as a timeline comes into a range
//! (`timeline-trigger`) or as input does something to the element (`event-trigger`).

use std::sync::Arc;

use super::{AnimationTimeline, RangeEdge, TimelineScope, Timelines, cycled};

/// What a trigger does to an animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TriggerAction {
    #[default]
    None,
    /// Plays it on the way it was going, from its start again once it has finished.
    Play,
    /// Plays it, but not again once it has finished.
    PlayOnce,
    PlayForwards,
    PlayBackwards,
    Pause,
    /// Back to its start, waiting there.
    Reset,
    /// From its start.
    Replay,
}

impl TriggerAction {
    pub fn named(name: &str) -> Option<TriggerAction> {
        Some(match name {
            "none" => TriggerAction::None,
            "play" => TriggerAction::Play,
            "play-once" => TriggerAction::PlayOnce,
            "play-forwards" => TriggerAction::PlayForwards,
            "play-backwards" => TriggerAction::PlayBackwards,
            "pause" => TriggerAction::Pause,
            "reset" => TriggerAction::Reset,
            "replay" => TriggerAction::Replay,
            _ => return None,
        })
    }
}

/// A trigger an animation answers to, and what it does as that becomes active and, if a second is given, inactive.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationTrigger {
    /// `--` and all.
    pub name: Arc<str>,
    pub actions: Arc<[TriggerAction]>,
}

impl AnimationTrigger {
    /// What it does as its trigger becomes active (`on`) or inactive. A timeline trigger takes one action or two:
    /// given more it does nothing, as CSS has it.
    pub fn action(&self, on: bool) -> TriggerAction {
        match (&*self.actions, on) {
            ([enter] | [enter, _], true) => *enter,
            ([_, exit], false) => *exit,
            _ => TriggerAction::None,
        }
    }

    /// What it does each time its trigger fires, for one that's never inactive: given a second action, nothing.
    pub fn pulse(&self) -> TriggerAction {
        match &*self.actions {
            [action] => *action,
            _ => TriggerAction::None,
        }
    }
}

/// The triggers an element names (`timeline-trigger`'s longhands), each list repeated to as many as the names.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineTriggers {
    /// `timeline-trigger-name`: `None` entries are `none`.
    pub name: Arc<[Option<Arc<str>>]>,
    /// `timeline-trigger-source`.
    pub source: Arc<[AnimationTimeline]>,
    /// The range that makes it active as its timeline comes in.
    pub activation_start: Arc<[RangeEdge]>,
    pub activation_end: Arc<[RangeEdge]>,
    /// The range that makes it inactive as its timeline goes out: `None` is `auto`, the activation range's edge.
    pub active_start: Arc<[Option<RangeEdge>]>,
    pub active_end: Arc<[Option<RangeEdge>]>,
}

impl Default for TimelineTriggers {
    fn default() -> TimelineTriggers {
        TimelineTriggers {
            name: Arc::from([None]),
            source: Arc::from([AnimationTimeline::Auto]),
            activation_start: Arc::from([RangeEdge::Normal]),
            activation_end: Arc::from([RangeEdge::Normal]),
            active_start: Arc::from([None]),
            active_end: Arc::from([None]),
        }
    }
}

/// One trigger an element names.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineTrigger {
    pub name: Arc<str>,
    pub source: AnimationTimeline,
    pub activation: (RangeEdge, RangeEdge),
    pub active: (RangeEdge, RangeEdge),
}

impl TimelineTriggers {
    /// Each trigger named; of several of one name, the last.
    pub fn each(&self) -> impl Iterator<Item = TimelineTrigger> + '_ {
        self.name.iter().enumerate().filter_map(|(i, name)| {
            let name = name.as_ref()?;
            if self.name[i + 1..].iter().flatten().any(|n| n == name) {
                return None;
            }
            let activation = (
                cycled(&self.activation_start, i, RangeEdge::Normal),
                cycled(&self.activation_end, i, RangeEdge::Normal),
            );
            Some(TimelineTrigger {
                name: name.clone(),
                source: cycled(&self.source, i, AnimationTimeline::Auto),
                activation,
                active: (
                    cycled(&self.active_start, i, None).unwrap_or(activation.0),
                    cycled(&self.active_end, i, None).unwrap_or(activation.1),
                ),
            })
        })
    }

    /// Whether it names `name`.
    pub fn names(&self, name: &str) -> bool {
        self.name.iter().flatten().any(|n| **n == *name)
    }
}

/// What happens to an element for an event trigger of its to activate (`<event-function>`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TriggerEvent {
    Click,
    DoubleClick,
    PointerEnter,
    PointerLeave,
    PointerDown,
    PointerUp,
    /// A key that types something, or Enter: these, or any for none.
    KeyPress(Arc<[Arc<str>]>),
    FocusIn,
    FocusOut,
    Input,
    Change,
}

impl TriggerEvent {
    /// The event function called `name` that takes no argument.
    pub fn named(name: &str) -> Option<TriggerEvent> {
        Some(match name {
            "click" => TriggerEvent::Click,
            "dblclick" => TriggerEvent::DoubleClick,
            "pointerenter" => TriggerEvent::PointerEnter,
            "pointerleave" => TriggerEvent::PointerLeave,
            "pointerdown" => TriggerEvent::PointerDown,
            "pointerup" => TriggerEvent::PointerUp,
            "focusin" => TriggerEvent::FocusIn,
            "focusout" => TriggerEvent::FocusOut,
            "input" => TriggerEvent::Input,
            "change" => TriggerEvent::Change,
            _ => return None,
        })
    }

    /// Whether `happened`, which names the key of a key press, is this.
    pub fn is(&self, happened: &TriggerEvent) -> bool {
        match (self, happened) {
            (TriggerEvent::KeyPress(any), TriggerEvent::KeyPress(key)) => {
                any.is_empty() || key.iter().all(|k| any.contains(k))
            }
            _ => self == happened,
        }
    }
}

/// One `event-trigger-source` entry. With no `enter`, it's `none`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventSource {
    pub enter: Arc<[TriggerEvent]>,
    /// What deactivates it, for one that's told apart active and inactive (`enter / exit`).
    pub exit: Option<Arc<[TriggerEvent]>>,
}

/// The event triggers an element names (`event-trigger`'s longhands), the sources repeated to as many as the names.
#[derive(Clone, Debug, PartialEq)]
pub struct EventTriggers {
    /// `event-trigger-name`: `None` entries are `none`.
    pub name: Arc<[Option<Arc<str>>]>,
    pub source: Arc<[EventSource]>,
}

impl Default for EventTriggers {
    fn default() -> EventTriggers {
        EventTriggers {
            name: Arc::from([None]),
            source: Arc::from([EventSource::default()]),
        }
    }
}

impl EventTriggers {
    /// Each trigger named that something activates, with what does; of several of one name, the last.
    pub fn each(&self) -> impl Iterator<Item = (&Arc<str>, &EventSource)> {
        self.name.iter().enumerate().filter_map(|(i, name)| {
            let name = name.as_ref()?;
            if self.name[i + 1..].iter().flatten().any(|n| n == name) {
                return None;
            }
            let source = self.source.get(i % self.source.len().max(1))?;
            (!source.enter.is_empty()).then_some((name, source))
        })
    }
}

impl Timelines {
    /// `trigger-scope`: the names of triggers that nothing outside the element finds in it, nor anything in it outside.
    pub fn scopes_trigger(&self, name: &str) -> bool {
        self.trigger_scope != TimelineScope::None && self.trigger_scope.scopes(name)
    }
}
