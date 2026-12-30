//! Controls of the app's own, defined once as custom elements (`Document::define_element`) and then used in the
//! page's markup like any element: `<game-knob>` and `<emote-wheel>`.
//!
//! Each definition gives the element a template to fill it in with, and a `Behavior` that takes the presses,
//! drags, keys, wheel turns and gamepad input landing on it. The knob turns to where it's dragged round its
//! dial, a notch a wheel turn, by the arrow keys once focused, and to where the right stick points.
//!
//! The wheel works as a game's emote wheel does. Held open (a gamepad's A, or a press), it lights the wedge
//! either stick or the pointer aims at and plays it as it's let go; tapped open (A, or Enter), it plays what's
//! aimed at as the stick goes back to the middle, or A or Enter is pressed again. The bumpers (or Page Up and
//! Down, or the tabs) turn its pages, B or Escape shuts it, and the arrows and the d-pad step round it. Shut,
//! it takes nothing but the press that opens it, so the d-pad and the left stick move the focus past it.
//!
//! Both hold custom states while they're worked (`:state(turning)`, `:state(open)`, `:state(lit)`), which the
//! page's CSS styles, and raise events of their own (`knob-change`, `emote-pick`) that this app reads from the
//! event log to fill in the readouts.

use ruin::document::{Behavior, ElementDef, Handled, Key, PadButton, Pointed, Stick};
use ruin::{Document, EventCursor, EventKind, NodeId, User};

/// The knob's travel either side of straight up, in degrees.
const SWING: f32 = 135.0;
/// What an arrow key and a wheel notch move a knob by.
const KEY_STEP: i32 = 5;
const WHEEL_STEP: i32 = 2;
/// The emote wheel's wedges, and the degrees each spans.
const SLOTS: usize = 8;
const WEDGE: f32 = 360.0 / SLOTS as f32;
/// How far out from the ring's middle, of its radius, the hub ends and the wedges begin.
const HUB: f32 = 0.41;
/// How far past its edge the lit wedge stays lit, in degrees.
const STICKY: f32 = 8.0;
/// How far a stick goes before it aims, and how near the middle it's let go.
const AIM: f32 = 0.5;
const LET_GO: f32 = 0.25;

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

    /// The right stick, pushed well over, turns the knob to where it points; the left one moves the focus on.
    fn stick(&self, doc: &mut Document, user: User, node: NodeId, stick: Stick, x: f32, y: f32) -> Handled {
        if stick != Stick::Right {
            return Handled::No;
        }
        let on = x.hypot(y) >= AIM;
        doc.set_custom_state(node, "turning", on);
        if !on {
            return Handled::Taken;
        }
        let a = bearing(x, y).clamp(-SWING, SWING);
        Knob::set(doc, user, node, ((a + SWING) / (2.0 * SWING) * 100.0).round() as i32)
    }
}

struct Wheel;

/// The parts of a wheel the behavior changes: its template's page tabs, ring and hub, and the page's own
/// `emote-page`s, which went into the ring's `<slot>`.
struct Parts {
    tabs: Vec<NodeId>,
    ring: NodeId,
    pages: Vec<NodeId>,
    title: NodeId,
    pick: NodeId,
    hint: NodeId,
}

impl Wheel {
    fn parts(doc: &Document, node: NodeId) -> Option<Parts> {
        let [tabs, ring, ..] = children(doc, node)[..] else {
            return None;
        };
        let in_ring = children(doc, ring);
        let [_base, _glow, ref pages @ .., hub] = in_ring[..] else {
            return None;
        };
        let [title, pick, hint] = children(doc, hub)[..] else {
            return None;
        };
        // Between the bumpers' key caps.
        let tabs = children(doc, tabs);
        let tabs = tabs.get(1..tabs.len().saturating_sub(1)).unwrap_or_default().to_vec();
        Some(Parts {
            tabs,
            ring,
            pages: pages.to_vec(),
            title,
            pick,
            hint,
        })
    }

    fn num(doc: &Document, node: NodeId, name: &str) -> Option<usize> {
        doc.attr(node, name)?.parse().ok()
    }

    fn lit(doc: &Document, node: NodeId) -> Option<usize> {
        Wheel::num(doc, node, "data-lit")
    }

    fn page(doc: &Document, node: NodeId) -> usize {
        Wheel::num(doc, node, "data-page").unwrap_or(0)
    }

    fn open(doc: &Document, node: NodeId) -> bool {
        doc.has_custom_state(node, "open")
    }

    /// The emote on the shown page's slot `i`.
    fn slot(doc: &Document, node: NodeId, i: usize) -> Option<NodeId> {
        let parts = Wheel::parts(doc, node)?;
        children(doc, *parts.pages.get(Wheel::page(doc, node))?).get(i).copied()
    }

    /// Shows the wheel as its attributes and states have it: the shown page and its tab, the lit wedge and
    /// emote, and the hub's words.
    fn show(doc: &mut Document, node: NodeId) {
        let Some(parts) = Wheel::parts(doc, node) else { return };
        let (page, lit, open) = (Wheel::page(doc, node), Wheel::lit(doc, node), Wheel::open(doc, node));
        for (i, (&tab, &p)) in parts.tabs.iter().zip(&parts.pages).enumerate() {
            let name = doc.attr(p, "name").unwrap_or("").to_owned();
            doc.set_text(tab, &name);
            doc.set_class(tab, "shown", i == page);
        }
        for (i, &p) in parts.pages.iter().enumerate() {
            doc.set_class(p, "shown", i == page);
            for (j, s) in children(doc, p).into_iter().enumerate() {
                doc.set_class(s, "lit", i == page && Some(j) == lit);
            }
        }
        doc.set_custom_state(node, "lit", lit.is_some());
        let title = doc.attr(parts.pages[page.min(parts.pages.len().saturating_sub(1))], "name");
        let title = title.unwrap_or("").to_owned();
        doc.set_text(parts.title, &title);
        let name = lit
            .and_then(|i| Wheel::slot(doc, node, i))
            .and_then(|s| doc.attr(s, "name"));
        let (pick, hint) = match (open, name) {
            (_, Some(name)) => (name.to_owned(), "Let go to play"),
            (true, None) => ("Aim".to_owned(), "at an emote"),
            (false, None) => ("Hold".to_owned(), "and aim"),
        };
        doc.set_text(parts.pick, &pick);
        doc.set_text(parts.hint, hint);
    }

    /// Lights wedge `lit` (or none), turning the glow to it the short way round.
    fn light(doc: &mut Document, node: NodeId, lit: Option<usize>) {
        if let Some(i) = lit {
            let turn: f32 = doc.attr(node, "data-turn").and_then(|t| t.parse().ok()).unwrap_or(0.0);
            let to = i as f32 * WEDGE;
            let turn = turn + ((to - turn).rem_euclid(360.0) + 180.0).rem_euclid(360.0) - 180.0;
            doc.set_attr(node, "data-turn", Some(&turn.to_string()));
            let _ = doc.set_style(node, "--turn", Some(&format!("{turn}deg")));
        }
        let index = lit.map(|i| i.to_string());
        doc.set_attr(node, "data-lit", index.as_deref());
        Wheel::show(doc, node);
    }

    /// The wedge at `degrees` from straight up, keeping the lit one until it's well past its edge, so a stick
    /// held near a line doesn't flicker between two.
    fn wedge(doc: &Document, node: NodeId, degrees: f32) -> usize {
        let a = degrees.rem_euclid(360.0);
        if let Some(lit) = Wheel::lit(doc, node) {
            let off = ((a - lit as f32 * WEDGE).rem_euclid(360.0) + 180.0).rem_euclid(360.0) - 180.0;
            if off.abs() < WEDGE / 2.0 + STICKY {
                return lit;
            }
        }
        (a / WEDGE).round() as usize % SLOTS
    }

    /// Lights the wedge the pointer is toward, or none on the hub; off the ring, nothing.
    fn aim_pointer(doc: &mut Document, at: &Pointed) {
        let Some(r) = Wheel::parts(doc, at.node).and_then(|p| doc.element_rect(p.ring)) else {
            return;
        };
        let (dx, dy) = (at.x - (r.x + r.w / 2.0), at.y - (r.y + r.h / 2.0));
        let out = dx.hypot(dy) / (r.w / 2.0);
        let lit = (out >= HUB).then(|| Wheel::wedge(doc, at.node, bearing(dx, dy)));
        Wheel::light(doc, at.node, lit);
    }

    fn set_open(doc: &mut Document, node: NodeId, open: bool) {
        doc.set_custom_state(node, "open", open);
        if !open {
            doc.set_custom_state(node, "held", false);
            doc.set_attr(node, "data-aim", None);
            doc.set_attr(node, "data-lit", None);
        }
        Wheel::show(doc, node);
    }

    /// Plays the lit emote, if one is, as an `emote-pick` event with its name, and shuts the wheel.
    fn pick(doc: &mut Document, user: User, node: NodeId) -> Handled {
        let name = Wheel::lit(doc, node)
            .and_then(|i| Wheel::slot(doc, node, i))
            .and_then(|s| doc.attr(s, "name"));
        let name = name.map(str::to_owned);
        Wheel::set_open(doc, node, false);
        match name {
            Some(name) => {
                doc.emit(user, node, "emote-pick", &name);
                Handled::Edited
            }
            None => Handled::Taken,
        }
    }

    /// Turns to the next page (`by` 1) or the one before (`by` -1), keeping the wedge lit.
    fn turn_page(doc: &mut Document, node: NodeId, by: isize) {
        let n = Wheel::parts(doc, node).map_or(1, |p| p.pages.len().max(1)) as isize;
        let page = (Wheel::page(doc, node) as isize + by).rem_euclid(n).to_string();
        doc.set_attr(node, "data-page", Some(&page));
        Wheel::show(doc, node);
    }
}

impl Behavior for Wheel {
    fn press(&self, doc: &mut Document, at: &Pointed) -> Handled {
        // A page's tab turns to it.
        if let Some(parts) = Wheel::parts(doc, at.node) {
            for (i, &tab) in parts.tabs.iter().enumerate() {
                let on = |r: ruin::document::Rect| (r.x..r.x + r.w).contains(&at.x) && (r.y..r.y + r.h).contains(&at.y);
                if doc.element_rect(tab).is_some_and(on) {
                    doc.set_attr(at.node, "data-page", Some(&i.to_string()));
                    Wheel::show(doc, at.node);
                    return Handled::Taken;
                }
            }
        }
        Wheel::set_open(doc, at.node, true);
        Wheel::aim_pointer(doc, at);
        Handled::Taken
    }

    fn drag(&self, doc: &mut Document, at: &Pointed) -> Handled {
        if Wheel::open(doc, at.node) {
            Wheel::aim_pointer(doc, at);
        }
        Handled::Taken
    }

    fn release(&self, doc: &mut Document, user: User, node: NodeId) {
        if Wheel::open(doc, node) {
            Wheel::pick(doc, user, node);
        }
    }

    fn key(&self, doc: &mut Document, user: User, node: NodeId, key: Key, _: bool) -> Handled {
        let open = Wheel::open(doc, node);
        let lit = Wheel::lit(doc, node);
        let step = |by: usize| Some(lit.map_or(if by == 1 { 0 } else { SLOTS - 1 }, |i| (i + by) % SLOTS));
        match key {
            // Enter opens the wheel, and plays what the arrows lit.
            Key::Enter | Key::Space if open && lit.is_some() => return Wheel::pick(doc, user, node),
            Key::Enter | Key::Space => Wheel::set_open(doc, node, !open),
            // Shut, the arrows (and the d-pad) move the focus on as they would anywhere.
            Key::Right | Key::Down if open => Wheel::light(doc, node, step(1)),
            Key::Left | Key::Up if open => Wheel::light(doc, node, step(SLOTS - 1)),
            Key::PageDown if open => Wheel::turn_page(doc, node, 1),
            Key::PageUp if open => Wheel::turn_page(doc, node, -1),
            Key::Escape if open => Wheel::set_open(doc, node, false),
            _ => return Handled::No,
        }
        Handled::Taken
    }

    fn wheel(&self, doc: &mut Document, at: &Pointed, _: f32, dy: f32) -> Handled {
        if !Wheel::open(doc, at.node) {
            return Handled::No;
        }
        let lit = Wheel::lit(doc, at.node);
        let next = match (lit, dy > 0.0) {
            (None, down) => {
                if down {
                    0
                } else {
                    SLOTS - 1
                }
            }
            (Some(i), true) => (i + 1) % SLOTS,
            (Some(i), false) => (i + SLOTS - 1) % SLOTS,
        };
        Wheel::light(doc, at.node, Some(next));
        Handled::Taken
    }

    fn pad(&self, doc: &mut Document, user: User, node: NodeId, button: PadButton, down: bool) -> Handled {
        let open = Wheel::open(doc, node);
        match button {
            // A held opens the wheel and plays what's aimed at as it's let go; tapped, it opens it to aim at
            // one and let the stick go, or press A again.
            PadButton::South if down => {
                doc.set_custom_state(node, "held", true);
                if !open {
                    Wheel::set_open(doc, node, true);
                }
                Handled::Taken
            }
            PadButton::South => {
                doc.set_custom_state(node, "held", false);
                if open && Wheel::lit(doc, node).is_some() {
                    return Wheel::pick(doc, user, node);
                }
                Handled::Taken
            }
            PadButton::East if down && open => {
                Wheel::set_open(doc, node, false);
                Handled::Taken
            }
            PadButton::LeftBumper | PadButton::RightBumper if down && open => {
                Wheel::turn_page(doc, node, if button == PadButton::LeftBumper { -1 } else { 1 });
                Handled::Taken
            }
            _ => Handled::No,
        }
    }

    fn stick(&self, doc: &mut Document, user: User, node: NodeId, stick: Stick, x: f32, y: f32) -> Handled {
        if !Wheel::open(doc, node) {
            return Handled::No;
        }
        let which = if stick == Stick::Left { "left" } else { "right" };
        let tilt = x.hypot(y);
        if tilt >= AIM {
            doc.set_attr(node, "data-aim", Some(which));
            let lit = Wheel::wedge(doc, node, bearing(x, y));
            Wheel::light(doc, node, Some(lit));
        } else if tilt < LET_GO && doc.attr(node, "data-aim") == Some(which) {
            // The stick that aimed, let go back to the middle: what it aimed at plays, unless A's still held,
            // which plays it as it comes up instead.
            doc.set_attr(node, "data-aim", None);
            if !doc.has_custom_state(node, "held") {
                return Wheel::pick(doc, user, node);
            }
        }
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
            .template(concat!(
                r#"<div class="pages"><b>LB</b><span class="page">-</span><span class="page">-</span><b>RB</b></div>"#,
                r#"<div class="ring"><div class="base"></div><div class="glow"></div><slot></slot>"#,
                r#"<div class="hub"><span class="title">-</span><span class="pick">-</span><span class="hint">-</span></div></div>"#,
                r#"<div class="keys"><span><b>A</b> hold, aim, let go</span><span><b>LB</b> <b>RB</b> page</span>"#,
                r#"<span>or press, slide, let go</span></div>"#,
            ))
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
        if let Some(w) = doc.element_by_id("wheel") {
            Wheel::show(doc, w);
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
