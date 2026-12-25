//! Animation triggers: `timeline-trigger`s fire as scrolling brings their timeline into a range, and the animations
//! that name them (`animation-trigger`) start, stop, turn round and start again rather than playing as soon as
//! they're applied (CSS Animation Triggers).
//!
//! A triggered animation still plays by the clock, so its tracks are those of any other and the renderers play them:
//! waiting for its trigger it's held before its start, and played backwards it's the same animation mirrored,
//! forwards.

use std::sync::Arc;

use super::scroll::{self, Driven, Source};
use super::{Animating, Ctx};
use crate::dom::{NodeId, Tree};
use crate::paint::Media;
use crate::style::Styles;
use crate::style::animation::{AnimationTimeline, Direction, Fill, Timing, TriggerAction};

/// Where a triggered animation is. Its times are those of its style, played forwards: 0 is where its delay ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Run {
    /// Not started, or reset.
    Idle,
    /// Playing since it was at 0 at this time, or, backwards, until it's at 0 then.
    Playing(f64),
    Paused(f64),
}

/// How a triggered animation is told apart by what triggers do to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Initial,
    Playing,
    Paused,
    Finished,
}

/// A triggered animation's playback.
#[derive(Clone, Debug)]
pub(super) struct Triggered {
    /// Its timing as the style gives it: its timeline's is as its tracks play it.
    pub raw: Timing,
    run: Run,
    backwards: bool,
    /// Whether `animation-play-state: paused` stopped it, and `running` lets it go on.
    halted: bool,
    /// The iterations it's played back through, for one with no end: even, so `alternate` keeps its way.
    laps: f32,
    /// Whether each trigger of `raw` was active when last seen.
    on: Vec<bool>,
}

impl Triggered {
    /// `old`, if the animation was triggered already, with the timing its style has now, `raw`.
    pub fn new(old: Option<&Triggered>, raw: Timing, time: f64) -> Triggered {
        let Some(old) = old else {
            return Triggered {
                on: vec![false; raw.trigger.len()],
                raw,
                run: Run::Idle,
                backwards: false,
                halted: false,
                laps: 2.0,
            };
        };
        let seen = |name: &str| old.raw.trigger.iter().position(|t| *t.name == *name);
        let on = (raw.trigger.iter())
            .map(|t| seen(&t.name).is_some_and(|i| old.on[i]))
            .collect();
        let mut new = Triggered { on, ..old.clone() };
        if raw.paused && !old.raw.paused && new.state(time) == State::Playing {
            new.run = Run::Paused(new.at(time));
            new.halted = true;
        }
        new.raw = raw;
        if new.halted && !new.raw.paused {
            new.halted = false;
            if let Run::Paused(at) = new.run {
                new.play_from(at, time);
            }
        }
        new
    }

    /// How far it is before its start.
    fn first(&self) -> f64 {
        -f64::from(self.raw.delay)
    }

    /// Where it ends.
    fn last(&self) -> f64 {
        let length = f64::from(self.raw.duration) * f64::from(self.raw.iterations);
        // No time forever is no time.
        if length.is_nan() { 0.0 } else { length.max(self.first()) }
    }

    /// Where it is, at `time`.
    fn at(&self, time: f64) -> f64 {
        match self.run {
            Run::Idle => self.first(),
            Run::Playing(zero) if self.backwards => (zero - time).max(self.first()),
            Run::Playing(zero) => (time - zero).min(self.last()),
            Run::Paused(at) => at,
        }
    }

    fn state(&self, time: f64) -> State {
        match self.run {
            Run::Idle => State::Initial,
            Run::Paused(_) => State::Paused,
            Run::Playing(_) => {
                let at = self.at(time);
                if self.backwards && at <= self.first() || !self.backwards && at >= self.last() {
                    State::Finished
                } else {
                    State::Playing
                }
            }
        }
    }

    fn play_from(&mut self, at: f64, time: f64) {
        self.run = Run::Playing(if self.backwards { time + at } else { time - at });
        if self.backwards && self.raw.iterations.is_infinite() && self.raw.duration > 0.0 {
            let laps = (at / f64::from(self.raw.duration)).ceil().max(1.0);
            self.laps = (laps + laps % 2.0) as f32;
        }
    }

    /// Plays it the way it goes, from the other end if it's at the end it goes to.
    fn play(&mut self, time: f64) {
        let (at, first, last) = (self.at(time), self.first(), self.last());
        let from = match (self.backwards, self.run) {
            (true, Run::Idle) => last,
            (true, _) if at <= first => last,
            (false, _) if at >= last => first,
            _ => at,
        };
        // One with no end can't be played back from it.
        if from.is_finite() {
            self.play_from(from, time);
        }
    }

    fn turn(&mut self, backwards: bool, time: f64) {
        if self.backwards == backwards {
            return;
        }
        let at = self.at(time);
        self.backwards = backwards;
        if matches!(self.run, Run::Playing(_)) {
            self.play_from(at, time);
        }
    }

    pub(super) fn act(&mut self, action: TriggerAction, time: f64) {
        // What `animation-play-state` holds stays held.
        if self.raw.paused {
            return;
        }
        let state = self.state(time);
        match action {
            TriggerAction::None => {}
            TriggerAction::PlayOnce if state == State::Finished => {}
            TriggerAction::Play | TriggerAction::PlayOnce => {
                if state != State::Playing {
                    self.play(time);
                }
            }
            TriggerAction::PlayForwards | TriggerAction::PlayBackwards => {
                self.turn(action == TriggerAction::PlayBackwards, time);
                if state != State::Playing {
                    self.play(time);
                }
            }
            TriggerAction::Pause => {
                if state == State::Playing {
                    self.run = Run::Paused(self.at(time));
                }
            }
            TriggerAction::Reset => self.run = Run::Idle,
            TriggerAction::Replay => {
                self.run = Run::Idle;
                self.play(time);
            }
        }
    }

    /// Starts it again from now, if it has started.
    pub fn restart(&mut self, time: f64) {
        if !self.raw.paused && self.run != Run::Idle {
            self.run = Run::Idle;
            self.play(time);
        }
    }

    /// The iterations it's played back through.
    fn back_laps(&self) -> f32 {
        if self.raw.iterations.is_finite() {
            self.raw.iterations.ceil()
        } else {
            self.laps
        }
    }

    /// How long those are: backwards, where its tracks' start is.
    fn whole(&self) -> f64 {
        f64::from(self.raw.duration) * f64::from(self.back_laps())
    }

    /// Where it is when its tracks are `elapsed` from their start.
    pub fn active(&self, elapsed: f64) -> f64 {
        if self.backwards && self.run != Run::Idle {
            (self.whole() - elapsed).max(0.0)
        } else {
            elapsed
        }
    }

    /// The timing its tracks play with, when they start, and where they're held if they don't move.
    pub fn played(&self) -> (Timing, f64, Option<f32>) {
        // Before its start, however short its delay.
        let waiting = (-self.raw.delay).min(-1e-3);
        if !self.backwards || self.run == Run::Idle {
            let raw = self.raw.clone();
            return match self.run {
                Run::Idle => (raw, 0.0, Some(waiting)),
                Run::Playing(zero) => (raw, zero, None),
                Run::Paused(at) => (raw, 0.0, Some(at as f32)),
            };
        }
        let laps = self.back_laps();
        let whole = self.whole();
        let mut timing = Timing {
            delay: 0.0,
            iterations: laps,
            direction: mirrored(self.raw.direction, laps),
            fill: match self.raw.fill {
                Fill::Forwards => Fill::Backwards,
                Fill::Backwards => Fill::Forwards,
                f => f,
            },
            ..self.raw.clone()
        };
        // A negative delay started it partway: it ends there going back, still in its first iteration, so that shows.
        if self.first() > 0.0 && self.raw.duration > 0.0 {
            timing.iterations = (laps + self.raw.delay / self.raw.duration).max(0.0);
            timing.fill = match timing.fill {
                Fill::None | Fill::Forwards => Fill::Forwards,
                Fill::Backwards | Fill::Both => Fill::Both,
            };
        }
        match self.run {
            Run::Paused(at) => (timing, 0.0, Some((whole - at) as f32)),
            Run::Playing(zero) => (timing, zero - whole, None),
            Run::Idle => (timing, 0.0, Some(waiting)),
        }
    }
}

/// The direction that plays `laps` iterations of one with `direction` from its end to its start.
fn mirrored(direction: Direction, laps: f32) -> Direction {
    let odd = laps % 2.0 == 1.0;
    match direction {
        Direction::Normal => Direction::Reverse,
        Direction::Reverse => Direction::Normal,
        Direction::Alternate if odd => Direction::AlternateReverse,
        Direction::AlternateReverse if odd => Direction::Alternate,
        d => d,
    }
}

/// A trigger an element names, as last measured.
#[derive(Clone, Debug)]
pub(super) struct Attached {
    node: NodeId,
    name: Arc<str>,
    source: Option<Source>,
    on: bool,
}

/// The element trigger `name` is looked for in from `node`: the nearest that scopes it, itself included, or the root.
pub(super) fn scope(tree: &Tree, styles: &Styles, node: NodeId, name: &str) -> NodeId {
    let scopes = |n: &NodeId| {
        let t = styles.get(*n).and_then(|s| s.timelines.as_deref());
        t.is_some_and(|t| t.scopes_trigger(name))
    };
    std::iter::once(node)
        .chain(tree.ancestors(node))
        .find(scopes)
        .unwrap_or(tree.root())
}

impl Animating {
    /// Notes whether `node`, restyled, names triggers.
    pub(super) fn note_triggers(&mut self, cx: &Ctx<'_>, node: NodeId) {
        let style = cx.tree.get(node).and_then(|_| cx.styles.get(node));
        let names = style
            .and_then(|s| s.timelines.as_deref())
            .is_some_and(|t| t.triggers.name.iter().any(Option::is_some));
        match (self.triggering.binary_search(&node), names) {
            (Err(at), true) => self.triggering.insert(at, node),
            (Ok(at), false) => {
                self.triggering.remove(at);
            }
            _ => {}
        }
        self.triggers_stale |= names;
        self.event_triggers.note(cx, node);
    }

    /// Measures the triggers whose scroll container is among `scrolled`, or every one, its timeline found again, for
    /// `None`, after a layout. Those the page's own view scrolls are measured each time. Returns whether any did
    /// something.
    pub(super) fn measure_triggers(&mut self, media: &Media, cx: &Ctx<'_>, scrolled: Option<&[NodeId]>) -> bool {
        if scrolled.is_none() {
            self.awaiting_layout = false;
        }
        // Boxes about to be laid out again say nothing by where they are now.
        if self.awaiting_layout || self.triggering.is_empty() && self.attached.is_empty() {
            return false;
        }
        self.triggers_stale = false;
        let mut changed = false;
        let was = std::mem::take(&mut self.attached);
        for &node in &self.triggering {
            let Some(style) = cx.styles.get(node) else { continue };
            for t in style.timelines().triggers.each() {
                let old = was.iter().find(|a| a.node == node && a.name == t.name);
                let source = match (scrolled, old) {
                    (Some(s), Some(old)) => {
                        if !old
                            .source
                            .is_some_and(|src| src.scroller().is_none_or(|n| s.contains(&n)))
                        {
                            self.attached.push(old.clone());
                            continue;
                        }
                        old.source
                    }
                    _ => scroll::resolve(cx.tree, cx.styles, cx.layout, node, &t.source, true),
                };
                let was_on = old.is_some_and(|a| a.on);
                let within = |range| {
                    let driven = Driven {
                        raw: Timing {
                            range,
                            ..Timing::default()
                        },
                        source,
                    };
                    scroll::within(media, cx.styles, cx.layout, cx.viewport, self.page, node, &driven)
                };
                let on = match (&t.source, source) {
                    // The clock is always in range.
                    (AnimationTimeline::Auto, _) => true,
                    (_, None) => false,
                    _ if was_on => within(t.active).unwrap_or(true),
                    _ => within(t.activation).unwrap_or(false),
                };
                changed |= old.is_none() || on != was_on;
                self.attached.push(Attached {
                    node,
                    name: t.name,
                    source,
                    on,
                });
            }
        }
        changed || was.len() != self.attached.len()
    }

    /// Does what triggers that became active or inactive say to the animations that name them. Returns the elements
    /// whose animations that changed.
    pub(super) fn fire(&mut self, cx: &Ctx<'_>, time: f64) -> Vec<NodeId> {
        let mut out = Vec::new();
        if self.attached.is_empty() && !self.event_triggers.listens() {
            return out;
        }
        for t in &mut self.timelines {
            let node = t.node;
            let Some(tr) = &mut t.triggered else { continue };
            let mut acted = false;
            for i in 0..tr.raw.trigger.len() {
                let name = tr.raw.trigger[i].name.clone();
                let from = scope(cx.tree, cx.styles, node, &name);
                let mut found = self
                    .attached
                    .iter()
                    .filter(|a| a.name == name && scope(cx.tree, cx.styles, a.node, &name) == from)
                    .peekable();
                let by_event = self.event_triggers.active(cx, from, &name);
                // One taken away leaves things as they are.
                if found.peek().is_none() && by_event.is_none() {
                    continue;
                }
                let on = found.any(|a| a.on) || by_event == Some(true);
                if on != tr.on[i] {
                    tr.on[i] = on;
                    tr.act(tr.raw.trigger[i].action(on), time);
                    acted = true;
                }
            }
            if acted {
                t.play_triggered();
                if out.last() != Some(&node) {
                    out.push(node);
                }
            }
        }
        out
    }

    /// Forgets the triggers of elements no longer in the page.
    pub(super) fn retain_triggers(&mut self, tree: &Tree) {
        self.triggering.retain(|&n| tree.get(n).is_some());
        self.attached.retain(|a| tree.get(a.node).is_some());
        self.event_triggers.retain(tree);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::animation::Animation;

    fn timing(duration: f32, iterations: f32) -> Timing {
        Timing {
            duration,
            iterations,
            ..Timing::default()
        }
    }

    /// Where a triggered animation's tracks are at `time`, as its style has it, forwards.
    fn drawn(t: &Triggered, time: f64) -> f64 {
        let (timing, start, held) = t.played();
        let at = held.map_or(time - start, f64::from);
        let whole = f64::from(timing.duration) * f64::from(timing.iterations);
        if t.backwards { whole - at } else { at }
    }

    #[test]
    fn it_turns_round_where_it_is() {
        let mut t = Triggered::new(None, timing(1.0, 1.0), 0.0);
        assert_eq!(t.state(5.0), State::Initial);
        t.act(TriggerAction::PlayForwards, 5.0);
        assert_eq!(drawn(&t, 5.4), 5.4 - 5.0);
        t.act(TriggerAction::PlayBackwards, 5.4);
        assert!((drawn(&t, 5.5) - 0.3).abs() < 1e-6);
        assert_eq!(t.state(6.0), State::Finished);
        // Done, it plays again from its start; and back from its end.
        t.act(TriggerAction::PlayForwards, 7.0);
        assert!((drawn(&t, 7.25) - 0.25).abs() < 1e-6);
        t.act(TriggerAction::PlayBackwards, 9.0);
        assert!((drawn(&t, 9.25) - 0.75).abs() < 1e-6);
    }

    /// How far through its keyframes `t` is at `time`, as its tracks show it.
    fn shown(t: &Triggered, time: f64) -> Option<f32> {
        let (timing, start, held) = t.played();
        let animation = Animation {
            name: Arc::from("a"),
            delay: timing.delay,
            stops: Arc::from([]),
            iterations: timing.iterations,
            direction: timing.direction,
            fill: timing.fill,
            held,
            size: None,
        };
        animation.progress(held.map_or(time - start, f64::from), timing.duration)
    }

    #[test]
    fn it_goes_back_the_way_it_came() {
        use Direction::{Alternate, AlternateReverse, Normal, Reverse};
        // An iteration's end is the next one's start.
        let near = |a: Option<f32>, b: Option<f32>| {
            let d = (a.unwrap() - b.unwrap()).abs();
            !(0.002..=0.998).contains(&d)
        };
        for direction in [Normal, Reverse, Alternate, AlternateReverse] {
            for iterations in [1.0, 2.0, 2.5, 3.0, f32::INFINITY] {
                for delay in [0.0, 0.5, -0.3] {
                    for turn in [0.2, 0.7, 1.4, 2.0, 2.2, 7.0] {
                        let raw = Timing {
                            delay,
                            direction,
                            fill: Fill::Both,
                            ..timing(1.0, iterations)
                        };
                        let case = format!("{direction:?} {iterations} {delay} turned at {turn}");
                        let mut t = Triggered::new(None, raw, 0.0);
                        t.act(TriggerAction::PlayForwards, 0.0);
                        let there = t.clone();
                        t.act(TriggerAction::PlayBackwards, turn);
                        // Where it was when it turned: its end, if it got there.
                        let at = turn.min(f64::from(iterations + delay));
                        for back in [0.0, 0.1, 0.33, 0.61, 1.13, 1.9, 6.0, 9.0] {
                            let (got, want) = (shown(&t, turn + back), shown(&there, (at - back).max(0.0)));
                            assert!(near(got, want), "{case}, {back} back: {got:?}, not {want:?}");
                        }
                        // And on again from there.
                        t.act(TriggerAction::PlayForwards, turn + 0.1);
                        let (got, want) = (shown(&t, turn + 0.3), shown(&there, at + 0.1));
                        assert!(near(got, want), "{case}, and on: {got:?}, not {want:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn actions_do_what_the_table_says() {
        let mut t = Triggered::new(None, timing(1.0, 1.0), 0.0);
        t.act(TriggerAction::Pause, 0.0);
        assert_eq!(t.state(0.0), State::Initial);
        t.act(TriggerAction::PlayOnce, 0.0);
        t.act(TriggerAction::Pause, 0.5);
        assert_eq!((t.state(3.0), drawn(&t, 3.0)), (State::Paused, 0.5));
        t.act(TriggerAction::Play, 3.0);
        assert_eq!(drawn(&t, 3.25), 0.75);
        assert_eq!(t.state(4.0), State::Finished);
        t.act(TriggerAction::PlayOnce, 4.0);
        assert_eq!(t.state(4.1), State::Finished);
        t.act(TriggerAction::Replay, 5.0);
        assert_eq!(drawn(&t, 5.25), 0.25);
        t.act(TriggerAction::Reset, 5.5);
        assert_eq!(t.state(5.5), State::Initial);
        // Paused by its style, a trigger doesn't start it.
        let held = Timing {
            paused: true,
            ..timing(1.0, 1.0)
        };
        let mut t = Triggered::new(Some(&t), held, 6.0);
        t.act(TriggerAction::Play, 6.0);
        assert_eq!(t.state(6.5), State::Initial);
    }

    #[test]
    fn one_with_no_end_plays_back_to_its_start() {
        let mut t = Triggered::new(None, timing(1.0, f32::INFINITY), 0.0);
        t.act(TriggerAction::PlayBackwards, 0.0);
        assert_eq!(t.state(0.0), State::Initial, "there's no end to start from");
        t.act(TriggerAction::PlayForwards, 0.0);
        t.act(TriggerAction::PlayBackwards, 2.5);
        assert_eq!(t.laps, 4.0);
        assert_eq!(drawn(&t, 3.0), 2.0);
        assert_eq!(t.state(5.0), State::Finished);
        assert_eq!(mirrored(Direction::Alternate, 4.0), Direction::Alternate);
        assert_eq!(mirrored(Direction::Alternate, 3.0), Direction::AlternateReverse);
    }
}
