//! Controls of the app's own, defined once as custom elements (`Document::define_element`) and then used in the
//! page's markup like any element: `<game-knob>` and `<emote-wheel>`.
//!
//! Each definition gives the element a template to fill it in with, and a `Behavior` that takes the presses,
//! drags, keys and wheel turns landing on it. The knob turns to where it's dragged round its dial, a notch a
//! wheel turn, and by the arrow keys once focused; the wheel lights the slot under the pointer and picks it when
//! it's let go (or Enter picks the lit one). Both hold a custom state while they're worked (`:state(turning)`,
//! `:state(open)`), which the page's CSS styles, and raise events of their own (`knob-change`, `emote-pick`)
//! that this app reads from the event log to fill in the readouts.

use ruin::document::{Behavior, ElementDef, Handled, Key, Pointed};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The knob's travel either side of straight up, in degrees.
const SWING: f32 = 135.0;
/// What an arrow key and a wheel notch move a knob by.
const KEY_STEP: i32 = 5;
const WHEEL_STEP: i32 = 2;
/// The emote wheel's slots, and how much of the wheel's width from its middle is the hub, where nothing's lit.
const SLOTS: usize = 8;
const HUB: f32 = 0.14;

/// The element's child elements: the template's, then the page's own.
fn children(doc: &Document, node: NodeId) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.children(node).filter(|&n| tree.element(n).is_some()).collect()
}

/// The degrees from straight up, clockwise, of (`dx`, `dy`) from a middle.
fn bearing(dx: f32, dy: f32) -> f32 {
    dx.atan2(-dy).to_degrees()
}

struct Knob;

impl Knob {
    fn value(doc: &Document, node: NodeId) -> i32 {
        doc.attr(node, "value").and_then(|v| v.parse().ok()).unwrap_or(50)
    }

    /// Sets the knob to `value` (kept 0 to 100) and shows it: the dial's turn, the readout, and an event.
    fn set(doc: &mut Document, user: User, node: NodeId, value: i32) -> Handled {
        let value = value.clamp(0, 100);
        let changed = Knob::value(doc, node) != value || doc.attr(node, "style").is_none();
        let text = value.to_string();
        doc.set_attr(node, "value", Some(&text));
        Knob::show(doc, node);
        if !changed {
            return Handled::Taken;
        }
        doc.emit(user, node, "knob-change", &text);
        Handled::Edited
    }

    /// Shows the knob's `label` and `value` attributes.
    fn show(doc: &mut Document, node: NodeId) {
        let value = Knob::value(doc, node);
        let turn = format!("--turn: {:.3}", value as f32 / 100.0);
        doc.set_attr(node, "style", Some(&turn));
        let label = doc.attr(node, "label").unwrap_or("").to_owned();
        if let [_, name, shown, ..] = children(doc, node)[..] {
            doc.set_text(name, &label);
            doc.set_text(shown, &format!("{value}%"));
        }
    }

    /// The value where the pointer is round the dial (the template's first child).
    fn at(doc: &Document, at: &Pointed) -> Option<i32> {
        let dial = *children(doc, at.node).first()?;
        let r = doc.element_rect(dial)?;
        let a = bearing(at.x - (r.x + r.w / 2.0), at.y - (r.y + r.h / 2.0)).clamp(-SWING, SWING);
        Some(((a + SWING) / (2.0 * SWING) * 100.0).round() as i32)
    }
}

impl Behavior for Knob {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        doc.set_custom_state(at.node, "turning", true);
        match Knob::at(doc, at) {
            Some(v) => Knob::set(doc, at.user, at.node, v),
            None => Handled::Taken,
        }
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        match Knob::at(doc, at) {
            Some(v) => Knob::set(doc, at.user, at.node, v),
            None => Handled::Taken,
        }
    }

    fn release(&self, doc: &mut Document, _: User, node: NodeId) {
        doc.set_custom_state(node, "turning", false);
    }

    fn key(&self, doc: &mut Document, user: User, node: NodeId, key: Key, _: bool) -> Handled {
        let v = Knob::value(doc, node);
        match key {
            Key::Right | Key::Up => Knob::set(doc, user, node, v + KEY_STEP),
            Key::Left | Key::Down => Knob::set(doc, user, node, v - KEY_STEP),
            Key::Home => Knob::set(doc, user, node, 0),
            Key::End => Knob::set(doc, user, node, 100),
            _ => Handled::No,
        }
    }

    fn wheel(&self, doc: &mut Document, at: &Pointed, _: f32, dy: f32) -> Handled {
        let v = Knob::value(doc, at.node);
        Knob::set(doc, at.user, at.node, v - dy.signum() as i32 * WHEEL_STEP)
    }
}

struct Wheel;

impl Wheel {
    /// The slots: the wheel's `emote-slot` children, after the template's hub.
    fn slots(doc: &Document, node: NodeId) -> Vec<NodeId> {
        children(doc, node).into_iter().skip(1).take(SLOTS).collect()
    }

    fn lit(doc: &Document, node: NodeId) -> Option<usize> {
        doc.attr(node, "data-lit")?.parse().ok()
    }

    /// Lights slot `lit` (or none), and names it in the hub.
    fn light(doc: &mut Document, node: NodeId, lit: Option<usize>) {
        let slots = Wheel::slots(doc, node);
        for (i, &s) in slots.iter().enumerate() {
            doc.set_class(s, "lit", Some(i) == lit);
        }
        let index = lit.map(|i| i.to_string());
        doc.set_attr(node, "data-lit", index.as_deref());
        let name = match lit.and_then(|i| slots.get(i)) {
            Some(&s) => doc.attr(s, "name").unwrap_or("").to_owned(),
            None => "Hold and pick".to_owned(),
        };
        if let Some(&hub) = children(doc, node).first() {
            doc.set_text(hub, &name);
        }
    }

    /// The slot the pointer's toward, if it's off the hub.
    fn at(at: &Pointed) -> Option<usize> {
        let (dx, dy) = (at.across - 0.5, at.down - 0.5);
        if dx.hypot(dy) < HUB {
            return None;
        }
        let step = 360.0 / SLOTS as f32;
        Some(((bearing(dx, dy).rem_euclid(360.0) / step).round() as usize) % SLOTS)
    }

    /// Picks the lit slot: an `emote-pick` event with its name.
    fn pick(doc: &mut Document, user: User, node: NodeId) -> Handled {
        let Some(i) = Wheel::lit(doc, node) else {
            return Handled::Taken;
        };
        let Some(&slot) = Wheel::slots(doc, node).get(i) else {
            return Handled::Taken;
        };
        let name = doc.attr(slot, "name").unwrap_or("").to_owned();
        doc.emit(user, node, "emote-pick", &name);
        Handled::Edited
    }
}

impl Behavior for Wheel {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        doc.set_custom_state(at.node, "open", true);
        Wheel::light(doc, at.node, Wheel::at(at));
        Handled::Taken
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        Wheel::light(doc, at.node, Wheel::at(at));
        Handled::Taken
    }

    fn release(&self, doc: &mut Document, user: User, node: NodeId) {
        Wheel::pick(doc, user, node);
        doc.set_custom_state(node, "open", false);
        Wheel::light(doc, node, None);
    }

    fn key(&self, doc: &mut Document, user: User, node: NodeId, key: Key, _: bool) -> Handled {
        let lit = Wheel::lit(doc, node);
        let turn = |by: usize| Some(lit.map_or(0, |i| (i + by) % SLOTS));
        match key {
            Key::Right | Key::Down => Wheel::light(doc, node, turn(1)),
            Key::Left | Key::Up => Wheel::light(doc, node, turn(SLOTS - 1)),
            Key::Enter | Key::Space => return Wheel::pick(doc, user, node),
            Key::Escape => Wheel::light(doc, node, None),
            _ => return Handled::No,
        }
        Handled::Taken
    }

    fn wheel(&self, doc: &mut Document, at: &Pointed, _: f32, dy: f32) -> Handled {
        let lit = Wheel::lit(doc, at.node).unwrap_or(0);
        let next = if dy > 0.0 {
            (lit + 1) % SLOTS
        } else {
            (lit + SLOTS - 1) % SLOTS
        };
        Wheel::light(doc, at.node, Some(next));
        Handled::Taken
    }
}

/// Defines the two elements on the page and fills in the readouts from what they raise.
pub struct ControlsDemo {
    events: EventCursor,
    knobs: Vec<NodeId>,
    mix: Option<NodeId>,
    said: Option<NodeId>,
}

impl ControlsDemo {
    pub fn new(doc: &mut Document) -> ControlsDemo {
        doc.set_event_log(true);
        let knob = ElementDef::new()
            // Text to replace: `set_text` changes an element's text, and an empty one has none.
            .template(r#"<div class="dial"><div class="cap"><i class="tick"></i></div></div><span class="name">-</span><span class="value">-</span>"#)
            .attr("role", "slider")
            .focusable()
            .behavior(Knob);
        let wheel = ElementDef::new()
            .template(r#"<div class="hub">Hold and pick</div><slot></slot>"#)
            .attr("role", "menu")
            .focusable()
            .behavior(Wheel);
        // Defined twice only if the page is opened twice in one document, which the playground doesn't do.
        let _ = doc.define_element("game-knob", knob);
        let _ = doc.define_element("emote-wheel", wheel);
        let knobs: Vec<NodeId> = ["music", "effects", "voice"]
            .iter()
            .filter_map(|id| doc.element_by_id(id))
            .collect();
        for &k in &knobs {
            Knob::show(doc, k);
        }
        ControlsDemo {
            events: EventCursor::default(),
            knobs,
            mix: doc.element_by_id("mix"),
            said: doc.element_by_id("said"),
        }
    }
}

impl crate::samples::App for ControlsDemo {
    fn frame(&mut self, doc: &mut Document, _time: f64) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            let EventKind::Custom { name, detail } = &e.kind else {
                continue;
            };
            match &**name {
                "knob-change" => {
                    let Some(mix) = self.mix else { continue };
                    let line: Vec<String> = self
                        .knobs
                        .iter()
                        .map(|&k| format!("{} {}%", doc.attr(k, "label").unwrap_or(""), Knob::value(doc, k)))
                        .collect();
                    doc.set_text(mix, &line.join(" · "));
                }
                "emote-pick" => {
                    if let Some(said) = self.said {
                        doc.set_text(said, &format!("“{detail}!”"));
                        doc.set_class(said, "picked", true);
                    }
                }
                _ => {}
            }
        }
    }
}
