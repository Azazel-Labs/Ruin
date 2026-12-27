//! The hero carousel's spin: drag across the stage and the ring turns under the pointer, then settles on the
//! nearest hero when it's let go, thrown further the faster it went. The page picks a hero with a radio per card
//! and turns the ring with CSS on its own (a click on a card or a pip); this app turns it by hand, and always the
//! short way round: from the last hero to the first is one step on, not seven back.
//!
//! The ring's turn is the custom property `--turn` in its inline style, in degrees and never wrapped, so a
//! transition between two turns goes the way the ring went. While the pointer holds it the `spinning` class turns
//! the transition off, so the ring keeps up with the pointer.

use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// Degrees between neighboring cards: eight round the ring.
const STEP: f32 = 45.0;
/// Degrees the ring turns per pixel dragged: the front card stays about under the pointer (a step is about 200
/// pixels of the ring's front at its radius).
const DEG_PER_PX: f32 = 0.22;
/// Pixels a press moves before it's a spin rather than a click on a card.
const SLOP: f32 = 6.0;
/// Seconds of the release's speed a throw carries on for, when picking the hero it settles on.
const THROW: f32 = 0.18;

/// A spin in progress: where the press was, the turn then, and the latest movement, for the throw.
struct Spin {
    x0: f32,
    turn0: f32,
    moved: bool,
    last: (f32, f64),
    /// Degrees a second, smoothed.
    speed: f32,
}

pub struct CarouselDemo {
    stage: Option<NodeId>,
    ring: Option<NodeId>,
    /// The radios that pick each hero, in ring order.
    radios: Vec<NodeId>,
    events: EventCursor,
    /// The ring's turn in degrees, unwrapped.
    turn: f32,
    /// The hero picked when the app last looked, to tell a pick the page made (a click on a card or pip).
    picked: usize,
    spin: Option<Spin>,
}

impl CarouselDemo {
    pub fn new(doc: &mut Document) -> CarouselDemo {
        doc.set_event_log(true);
        let radios: Vec<NodeId> = (1..=8).filter_map(|k| doc.element_by_id(&format!("h{k}"))).collect();
        let picked = radios.iter().position(|&r| doc.checked(r) == Some(true)).unwrap_or(0);
        let demo = CarouselDemo {
            stage: doc.element_by_id("stage"),
            ring: doc.element_by_id("ring"),
            radios,
            events: EventCursor::default(),
            turn: -(picked as f32) * STEP,
            picked,
            spin: None,
        };
        demo.show(doc);
        demo
    }

    /// The hero a turn faces: the card nearest the front.
    fn facing(&self, turn: f32) -> usize {
        (-turn / STEP).round().rem_euclid(self.radios.len().max(1) as f32) as usize
    }

    /// The turn that faces hero `k`, the nearest to the ring's turn now.
    fn turn_to(&self, k: usize) -> f32 {
        let at = -(k as f32) * STEP;
        let laps = ((self.turn - at) / 360.0).round();
        at + laps * 360.0
    }

    /// Writes the turn to the ring.
    fn show(&self, doc: &mut Document) {
        if let Some(ring) = self.ring {
            let _ = doc.set_style(ring, "--turn", Some(&format!("{:.2}deg", self.turn)));
        }
    }

    /// Picks hero `k`: checks its radio, which shows its details and colors the stage.
    fn pick(&mut self, doc: &mut Document, k: usize) {
        if let Some(&radio) = self.radios.get(k) {
            doc.set_checked(radio, true);
        }
        self.picked = k;
    }
}

impl crate::samples::App for CarouselDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(stage) = self.stage else { return };
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            let on_stage = e.node == stage || doc.tree().is_inside(e.node, stage);
            match e.kind {
                EventKind::Press { x, .. } if on_stage => {
                    self.spin = Some(Spin {
                        x0: x,
                        turn0: self.turn,
                        moved: false,
                        last: (x, time),
                        speed: 0.0,
                    });
                }
                EventKind::Drag { x, .. } => {
                    let Some(spin) = &mut self.spin else { continue };
                    if !spin.moved && (x - spin.x0).abs() > SLOP {
                        spin.moved = true;
                        if let Some(ring) = self.ring {
                            doc.set_class(ring, "spinning", true);
                        }
                    }
                    if spin.moved {
                        let dt = (time - spin.last.1) as f32;
                        if dt > 0.0 {
                            let v = (x - spin.last.0) * DEG_PER_PX / dt;
                            spin.speed = spin.speed * 0.5 + v * 0.5;
                        }
                        spin.last = (x, time);
                        self.turn = spin.turn0 + (x - spin.x0) * DEG_PER_PX;
                        // The hero at the front is picked as it passes, so the stage's color and details follow.
                        let k = self.facing(self.turn);
                        if k != self.picked {
                            self.pick(doc, k);
                        }
                        self.show(doc);
                    }
                }
                EventKind::Release => {
                    let Some(spin) = self.spin.take() else { continue };
                    if spin.moved {
                        // Settles on the hero the throw would carry it to; the click a release makes on a card is
                        // undone by picking here, after it.
                        let k = self.facing(self.turn + spin.speed * THROW);
                        self.pick(doc, k);
                        self.turn = self.turn_to(k);
                        if let Some(ring) = self.ring {
                            doc.set_class(ring, "spinning", false);
                        }
                        self.show(doc);
                    }
                }
                _ => {}
            }
        }
        // A pick the page made, by a click on a card or a pip, or a key: turn to it the short way.
        if self.spin.as_ref().is_none_or(|s| !s.moved)
            && let Some(k) = self.radios.iter().position(|&r| doc.checked(r) == Some(true))
            && k != self.picked
        {
            self.picked = k;
            self.turn = self.turn_to(k);
            self.show(doc);
        }
    }
}
