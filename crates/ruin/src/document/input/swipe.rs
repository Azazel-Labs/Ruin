//! A finger on a touch surface that isn't the screen: an Apple TV's remote, a gamepad's touchpad, a car's. It points at
//! nothing on the page, so its swipes do what a remote's arrows do, and what the arrows can't:
//!
//! - It moves the focus a step each time it has gone far enough, further from a large element than from a small one, so
//!   a swipe covers about as much of the screen on every page. The arrows' own code takes each step, so a page that
//!   works with a d-pad works with this, `navkeys` and [`Behavior::key`](crate::document::Behavior::key) included.
//! - Let go moving fast, it goes on for a few steps, slowing, until something stops it: a finger, a key, a wall.
//! - Where the arrows would scroll, it scrolls with the finger, and flings.
//! - On a slider it moves the value in proportion, whatever its step, and circling on the surface's edge turns it as a
//!   knob, a step at a time.

use super::Response;
use crate::document::focus::{Key, KeyOutcome, User};
use crate::document::{Document, NodeId};

/// How far the finger goes for the first step at most, in half the surface's shorter side, as [`Swipe::at`] is.
const FIRST: f32 = 0.3;
/// How far for each step after: this much, and this much more for an element as large as the page, within these.
const STEP: f32 = 0.15;
const STEP_BY_SIZE: f32 = 1.75;
const STEP_LEAST: f32 = 0.2;
const STEP_MOST: f32 = 0.6;
/// How far for a step of a slider that only keys move.
const SLIDER_STEP: f32 = 0.04;
/// How far takes a slider from its one end to the other: twice across the surface.
const SLIDER_WHOLE: f32 = 4.0;
/// How far the page scrolls for the finger's going 1, in CSS pixels.
const SCROLL: f32 = 400.0;
/// The most steps one input takes: a surface that lost its finger for a while may say it's far away.
const MOST_STEPS: usize = 8;

/// Let go faster than this, a second, it goes on by what it had over it, which falls by e in [`GLIDE_TAU`] seconds.
const GLIDE_START: f32 = 3.0;
const GLIDE_TAU: f32 = 0.3;
const GLIDE_MOST: f32 = 9.0;
const GLIDE_STOP: f32 = 0.2;

/// A finger this far from the middle is on the edge, where it can circle, and off it again this near.
const EDGE: f32 = 0.6;
const EDGE_OFF: f32 = 0.55;
/// How far round it goes before it's circling, and then for each step, in degrees.
const CIRCLES: f32 = 60.0;
const CIRCLE_STEP: f32 = 12.0;

/// Where a finger is on a touch surface that isn't the screen: see [`Input::Swipe`](super::Input::Swipe).
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Swipe {
    /// From the surface's middle, right and down positive: 1 is half its shorter side, so its edge, on a round one.
    /// `None` once the finger is off it.
    pub at: Option<(f32, f32)>,
    /// When, in seconds on a clock of the host's own, for how fast it goes. NaN: [`Document::set_time`]'s.
    pub time: f64,
}

impl Swipe {
    /// The finger is on the surface, at (`x`, `y`) from its middle.
    pub fn at(x: f32, y: f32) -> Swipe {
        Swipe {
            at: Some((x, y)),
            time: f64::NAN,
        }
    }

    /// The finger left the surface.
    pub fn lifted() -> Swipe {
        Swipe {
            at: None,
            time: f64::NAN,
        }
    }

    /// At `time` on the host's clock, in seconds.
    pub fn with_time(self, time: f64) -> Swipe {
        Swipe { time, ..self }
    }
}

/// Whether a finger circles on the surface's edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Circle {
    #[default]
    No,
    /// It has stayed on the edge since it came down, on a slider: how far round it went, in degrees clockwise, and what
    /// it has moved by, for when it turns out to swipe.
    Maybe { round: f32, held: (f32, f32) },
    /// It circles, this far past its last step.
    Yes { round: f32 },
}

/// One user's finger.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Swiper {
    finger: Option<(f32, f32)>,
    /// Its last places and their times, and how many there were in all.
    samples: [(f64, f32, f32); 8],
    sampled: usize,
    /// How far it went since its last step.
    lean: (f32, f32),
    /// Whether it took a step since it came down.
    stepped: bool,
    /// Whether it scrolls, from a step that scrolled until it's lifted.
    scrolls: bool,
    circle: Circle,
    /// The way it goes on by itself, and how fast over [`GLIDE_START`].
    glide: Option<(f32, f32)>,
}

impl Swiper {
    pub(super) fn moving(&self) -> bool {
        self.glide.is_some()
    }

    fn sample(&mut self, time: f64, (x, y): (f32, f32)) {
        self.samples[self.sampled % self.samples.len()] = (time, x, y);
        self.sampled += 1;
    }

    /// Something else was pressed: the finger, which may shake as it presses, starts again from where it is.
    pub(super) fn interrupt(&mut self) {
        self.lean = (0.0, 0.0);
        self.glide = None;
        self.circle = Circle::No;
    }
}

/// What a finger moves on the slider with the focus.
#[derive(Clone, Copy, PartialEq)]
enum Slides {
    /// It isn't on one.
    No,
    /// This `input type="range"`'s value.
    Value(NodeId),
    /// One that hears only keys: a component's.
    Keys,
}

impl Document {
    /// `user`'s finger moved on a touch surface, came down on it or left it.
    pub(super) fn swipe(&mut self, user: User, swipe: Swipe) -> Response {
        let u = user.index();
        let time = if swipe.time.is_nan() {
            self.media.time
        } else {
            swipe.time
        };
        let Some(at) = swipe.at.filter(|(x, y)| x.is_finite() && y.is_finite()) else {
            return self.swipe_lifted(user, time);
        };
        let edge = at.0.hypot(at.1);
        let Some(last) = self.input.swipes[u].finger else {
            let circle = if edge >= EDGE && self.slides(user) != Slides::No {
                Circle::Maybe {
                    round: 0.0,
                    held: (0.0, 0.0),
                }
            } else {
                Circle::No
            };
            let swiper = &mut self.input.swipes[u];
            *swiper = Swiper {
                finger: Some(at),
                circle,
                ..Swiper::default()
            };
            swiper.sample(time, at);
            self.stop_flings(user);
            return Response::IGNORED;
        };
        let swiper = &mut self.input.swipes[u];
        swiper.finger = Some(at);
        swiper.sample(time, at);
        let by = (at.0 - last.0, at.1 - last.1);
        let mut turn = (at.1.atan2(at.0) - last.1.atan2(last.0)).to_degrees();
        if turn > 180.0 {
            turn -= 360.0;
        } else if turn < -180.0 {
            turn += 360.0;
        }
        match swiper.circle {
            Circle::No => self.swipe_by(user, by),
            Circle::Maybe { held, .. } if edge < EDGE_OFF => {
                swiper.circle = Circle::No;
                self.swipe_by(user, (held.0 + by.0, held.1 + by.1))
            }
            Circle::Maybe { round, held } => {
                let round = round + turn;
                swiper.circle = if round.abs() >= CIRCLES {
                    Circle::Yes { round: 0.0 }
                } else {
                    Circle::Maybe {
                        round,
                        held: (held.0 + by.0, held.1 + by.1),
                    }
                };
                Response::taken(KeyOutcome::Ignored)
            }
            // A finger that cuts across the middle turns nothing: its angle says little there.
            Circle::Yes { .. } if edge < EDGE_OFF / 2.0 => Response::taken(KeyOutcome::Ignored),
            Circle::Yes { round } => {
                let steps = ((round + turn) / CIRCLE_STEP).trunc();
                swiper.circle = Circle::Yes {
                    round: round + turn - steps * CIRCLE_STEP,
                };
                let key = if steps > 0.0 { Key::Right } else { Key::Left };
                let mut last = Response::taken(KeyOutcome::Ignored);
                for _ in 0..(steps.abs() as usize).min(MOST_STEPS) {
                    self.tell_step(user, last.outcome);
                    last = self.nav_key_down(user, key, false, true);
                }
                last
            }
        }
    }

    /// `user`'s finger left the surface: it goes on for a while if it was fast.
    fn swipe_lifted(&mut self, user: User, time: f64) -> Response {
        let u = user.index();
        if self.input.swipes[u].finger.take().is_none() {
            return Response::IGNORED;
        }
        let circle = std::mem::take(&mut self.input.swipes[u].circle);
        let mut r = Response::IGNORED;
        if let Circle::Maybe { held, .. } = circle {
            r = self.swipe_by(user, held);
        }
        let swiper = &mut self.input.swipes[u];
        let v = super::pointer::speed(&swiper.samples, swiper.sampled, time);
        if swiper.scrolls {
            self.fling_focused(user, v);
            return r;
        }
        let v = if v.0.abs() > v.1.abs() { (v.0, 0.0) } else { (0.0, v.1) };
        let fast = v.0.abs().max(v.1.abs());
        let over = (fast - GLIDE_START).min(GLIDE_MOST);
        if over > GLIDE_STOP && !matches!(circle, Circle::Yes { .. }) {
            swiper.glide = Some((v.0 / fast * over, v.1 / fast * over));
        } else {
            swiper.lean = (0.0, 0.0);
        }
        r
    }

    /// Moves on the fingers that were let go fast, by `dt` seconds.
    pub(super) fn advance_swipes(&mut self, dt: f32) {
        for user in User::ALL {
            let u = user.index();
            let Some(v) = self.input.swipes[u].glide else { continue };
            let decay = (-dt / GLIDE_TAU).exp();
            let gone = GLIDE_TAU * (1.0 - decay);
            // What it does is the next frame's, as it comes in with the clock.
            self.events.carry = true;
            let r = self.swipe_by(user, (v.0 * gone, v.1 * gone));
            self.tell_step(user, r.outcome);
            self.events.carry = false;
            self.leave_unscrolled(r.unscrolled);
            let slower = (v.0 * decay, v.1 * decay);
            let swiper = &mut self.input.swipes[u];
            // A wall or a scroll ended it.
            if swiper.glide.is_none() {
                continue;
            }
            if swiper.scrolls {
                swiper.glide = None;
                self.fling_focused(user, slower);
            } else if slower.0.abs().max(slower.1.abs()) < GLIDE_STOP {
                swiper.interrupt();
            } else {
                swiper.glide = Some(slower);
            }
        }
    }

    /// `user`'s finger went `by`: takes the steps that are due, or scrolls.
    fn swipe_by(&mut self, user: User, by: (f32, f32)) -> Response {
        let u = user.index();
        if self.input.swipes[u].scrolls {
            return self.swipe_scroll(user, by);
        }
        let lean = &mut self.input.swipes[u].lean;
        *lean = (lean.0 + by.0, lean.1 + by.1);
        let mut last = Response::IGNORED;
        for _ in 0..MOST_STEPS {
            let slides = self.slides(user);
            if let Slides::Value(node) = slides
                && let Some(r) = self.swipe_value(user, node)
            {
                self.tell_step(user, last.outcome);
                last = r;
                break;
            }
            let went = self.input.swipes[u].lean;
            let Some(key) = self.swipe_step(user, slides) else {
                break;
            };
            self.tell_step(user, last.outcome);
            let swiper = &mut self.input.swipes[u];
            let repeat = std::mem::replace(&mut swiper.stepped, true);
            last = self.nav_key_down(user, key, false, repeat);
            let nowhere = self.focused(user).is_none();
            let swiper = &mut self.input.swipes[u];
            match last.outcome {
                KeyOutcome::Scrolled(_) => {
                    swiper.scrolls = true;
                    let rest = std::mem::take(&mut swiper.lean);
                    last.unscrolled = self.swipe_scroll(user, rest).unscrolled;
                    break;
                }
                // With nothing focused, the arrows are the host's; the finger scrolls the page.
                KeyOutcome::Ignored if nowhere => {
                    swiper.scrolls = true;
                    swiper.lean = (0.0, 0.0);
                    last = self.swipe_scroll(user, went);
                    break;
                }
                KeyOutcome::Blocked { .. } | KeyOutcome::Ignored => {
                    swiper.interrupt();
                    break;
                }
                _ => {}
            }
        }
        last
    }

    /// The step due by how far `user`'s finger went, taken off what it went: the way it went further, for how far a
    /// step is there. The other way starts again, so that a swipe that isn't quite straight stays in its row.
    fn swipe_step(&mut self, user: User, slides: Slides) -> Option<Key> {
        let step = self.swipe_steps(user, slides);
        let lean = &mut self.input.swipes[user.index()].lean;
        let (x, y) = (lean.0 / step.0, lean.1 / step.1);
        if x.abs().max(y.abs()) < 1.0 {
            return None;
        }
        Some(if x.abs() > y.abs() {
            *lean = (lean.0 - step.0.copysign(x), 0.0);
            if x > 0.0 { Key::Right } else { Key::Left }
        } else {
            *lean = (0.0, lean.1 - step.1.copysign(y));
            if y > 0.0 { Key::Down } else { Key::Up }
        })
    }

    /// How far `user`'s finger goes for its next step, along and down.
    fn swipe_steps(&self, user: User, slides: Slides) -> (f32, f32) {
        match slides {
            Slides::Keys => return (SLIDER_STEP, FIRST),
            Slides::Value(_) => return (FIRST, FIRST),
            Slides::No => {}
        }
        let most = if self.input.swipes[user.index()].stepped {
            STEP_MOST
        } else {
            FIRST
        };
        let rect = self.focused(user).and_then(|n| self.drawn_rect(n));
        let page = self
            .current
            .as_ref()
            .map(|(f, _)| (f.viewport.width, f.viewport.height));
        let (Some(rect), Some((w, h))) = (rect, page) else {
            return (FIRST, FIRST);
        };
        let step = |size: f32, page: f32| {
            let part = if page > 0.0 { size / page } else { 0.0 };
            (STEP + STEP_BY_SIZE * part).clamp(STEP_LEAST, STEP_MOST).min(most)
        };
        (step(rect.w, w), step(rect.h, h))
    }

    /// What `user`'s finger moves on the slider they have focused.
    fn slides(&self, user: User) -> Slides {
        let Some(node) = self.focused(user) else {
            return Slides::No;
        };
        if self.attr(node, "disabled").is_some() || self.attr(node, "aria-disabled") == Some("true") {
            return Slides::No;
        }
        if self.range_at(node) == Some(node) {
            return Slides::Value(node);
        }
        if self.attr(node, "role") == Some("slider") {
            return Slides::Keys;
        }
        Slides::No
    }

    /// Moves `user`'s slider `node` by how far their finger went along. `None` when it's going up or down instead, or
    /// each of the slider's steps is as far as one of the focus: those are keys'.
    fn swipe_value(&mut self, user: User, node: NodeId) -> Option<Response> {
        let u = user.index();
        let lean = self.input.swipes[u].lean;
        if lean.1.abs() >= FIRST && lean.1.abs() > lean.0.abs() || self.behavior_of(node).is_some() {
            return None;
        }
        let (went, edited) = self.range_by(node, lean.0 / SLIDER_WHOLE, FIRST / SLIDER_WHOLE)?;
        if went == 0.0 {
            return Some(Response::taken(KeyOutcome::Ignored));
        }
        let swiper = &mut self.input.swipes[u];
        swiper.lean = (lean.0 - went * SLIDER_WHOLE, 0.0);
        swiper.stepped = true;
        if !edited {
            return Some(Response::taken(KeyOutcome::Ignored));
        }
        // As a key that moves it does: see `Document::key_down_from`.
        let out = KeyOutcome::Edited(node);
        self.set_blocked(user, None);
        self.user_changed(out);
        self.cue_outcome(user, out);
        Some(Response::taken(out))
    }

    /// Scrolls what `user` has focused by how far their finger went: the way it goes, as the arrows do.
    fn swipe_scroll(&mut self, user: User, by: (f32, f32)) -> Response {
        let delta = (by.0 * SCROLL, by.1 * SCROLL);
        let rest = self.scroll_focused(user, delta);
        Response {
            taken: rest != delta,
            unscrolled: rest,
            ..Response::IGNORED
        }
    }

    /// Flings what `user` has focused, at the speed `v` of their finger.
    fn fling_focused(&mut self, user: User, v: (f32, f32)) {
        let from = self.focused(user).or(self.hovered(user));
        self.fling(user, from, (v.0 * SCROLL, v.1 * SCROLL));
    }

    /// How far `user`'s finger, on a touch surface that isn't the screen ([`Input::Swipe`](super::Input::Swipe)), is
    /// toward its next step: from -1 to 1, right and down positive, and 0 while it moves a slider or scrolls. An app
    /// can lean the focused element that way, as an Apple TV's do, so that people feel the surface before it does
    /// anything.
    pub fn swipe_lean(&self, user: User) -> (f32, f32) {
        let swiper = &self.input.swipes[user.index()];
        let slides = self.slides(user);
        if swiper.scrolls || slides != Slides::No {
            return (0.0, 0.0);
        }
        let step = self.swipe_steps(user, slides);
        let part = |lean: f32, step: f32| (lean / step).clamp(-1.0, 1.0);
        (part(swiper.lean.0, step.0), part(swiper.lean.1, step.1))
    }
}
