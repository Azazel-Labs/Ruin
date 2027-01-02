//! What the users did, told to the handlers it's for. Most of it is the page's events as they are (`events.rs`), and the
//! rest takes knowing what was before: who left a field, which of two events are one click, what a field was changed to.

use std::collections::HashMap;
use std::sync::Arc;

use ruin::document::Key;
use ruin::{Document, Event, EventKind, Modifiers, NodeId, User};

use super::Ui;
use crate::rnx::events::{self, Fields, Happening, Sent, at, key_name, number, text};
use crate::rnx::form;
use crate::rnx::markup::Site;
use crate::rnx::page::InPage;
use crate::rnx::tasks::Whose;
use crate::rnx::value::{component_value, value};

/// What was heard so far.
#[derive(Default)]
pub(super) struct Hearing {
    users: [Person; User::ALL.len()],
    /// The elements that hear it when they scroll or have another size, with both as they were last.
    measured: Vec<(NodeId, Option<Measure>)>,
    /// Counts the events.
    turn: u64,
    /// When a handler last failed.
    failed: u64,
}

#[derive(Clone, Copy, PartialEq)]
struct Measure {
    scrolled: (f32, f32),
    size: Option<(f32, f32)>,
}

/// One user, as the page's handlers know of them.
#[derive(Default)]
struct Person {
    focused: Option<NodeId>,
    /// What the pointer is over: the innermost element, and those around it.
    over: Vec<NodeId>,
    pointer: Option<(f32, f32)>,
    is_pressing: bool,
    /// The control they changed and may go on changing, and whether that was with the pointer down.
    changing: Option<(NodeId, bool)>,
    /// What their last event clicked, and whether a handler stopped that.
    clicked: Option<(NodeId, bool)>,
    /// The key that their last events were.
    key: Option<(Arc<str>, Option<Key>)>,
}

impl Hearing {
    /// `now` are the elements that hear it when they scroll or have another size.
    pub fn measures(&mut self, now: Vec<NodeId>) {
        let was: HashMap<_, _> = self.measured.drain(..).collect();
        let known = |node| (node, was.get(&node).copied().flatten());
        self.measured.extend(now.into_iter().map(known));
    }
}

/// Whether the user meant to do `name`, and so has seen what went wrong before it.
fn is_meant(name: &str) -> bool {
    let those = [
        "onclick",
        "onkeydown",
        "oninput",
        "onchange",
        "onsubmit",
        "onpointerdown",
        "ondrop",
    ];
    those.contains(&name) || name.starts_with("on:") || name.starts_with("bind:")
}

impl Ui {
    /// What's around `node`: what's in a `<Portal>` is where that's written, and not where it's shown.
    fn outside(&self, doc: &Document, node: NodeId) -> Option<NodeId> {
        let written = self.around.get(&node).copied();
        written.or_else(|| doc.tree().get(node).and_then(|n| n.parent()))
    }

    /// `node` and all that's around it, from the inside out.
    fn path(&self, doc: &Document, node: NodeId) -> impl Iterator<Item = NodeId> {
        std::iter::successors(Some(node), |&n| self.outside(doc, n))
    }

    pub(super) fn hear(&mut self, doc: &mut Document, events: &[Event]) {
        for event in events {
            self.hearing.turn += 1;
            let actions = self
                .components
                .take_events_with_payload(doc, std::slice::from_ref(event));
            // An HTML component's own are for who shows it: they're called with what it sends, and nothing around hears.
            let edits = self.components.take_edits().into_iter();
            let edits = edits.map(|(host, name, v)| {
                let edit = Happening::new("edit", vec![("value", component_value(v))], event.mods);
                (host, format!("bind:{name}"), value(edit))
            });
            let actions = actions.into_iter().map(|(action, payload)| {
                let given = payload.map_or_else(|| value(()), component_value);
                (action.host, format!("on:{}", action.name), given)
            });
            for (host, name, given) in edits.chain(actions).collect::<Vec<_>>() {
                self.call(doc, event.user, host, &name, &given);
            }
            self.hear_one(doc, event);
        }
    }

    fn person(&mut self, user: User) -> &mut Person {
        &mut self.hearing.users[user.index()]
    }

    fn hear_one(&mut self, doc: &mut Document, event: &Event) {
        let (user, node, mods) = (event.user, event.node, event.mods);
        let sent = |name: &str, fields: Fields| Sent::new(user, node, name, fields, mods);
        let person = self.person(user);
        if matches!(event.kind, EventKind::TouchAdjusted { .. } | EventKind::Scene { .. }) {
            return;
        }
        let clicked = person.clicked.take();
        let key = person.key.take();
        match &event.kind {
            EventKind::Clicked { x, y, count } => {
                let mut fields = at(*x, *y);
                fields.push(("count", value(i64::from(*count))));
                let click = sent("onclick", fields.clone());
                self.dispatch(doc, &click);
                self.person(user).clicked = Some((node, click.happening.is_stopped()));
                if *count == 2 {
                    self.dispatch(doc, &sent("ondblclick", fields));
                }
            }
            EventKind::Activated => {
                // A pointer's click was heard of already, from what's deepest in the button.
                let stopped = match clicked {
                    Some((n, stopped)) if doc.tree().get(n).is_some() && doc.tree().is_inside(n, node) => stopped,
                    _ => {
                        let click = sent("onclick", vec![("count", value(0))]);
                        self.dispatch(doc, &click);
                        click.happening.is_stopped()
                    }
                };
                if !stopped
                    && !doc.is_text_field(node)
                    && let Some(form) = doc.submits_form(node)
                {
                    self.submit(doc, user, form, Some(node), mods);
                }
            }
            EventKind::Edited => {
                self.dispatch(doc, &sent("oninput", form::values(doc, node)));
                let person = self.person(user);
                if person.is_pressing || doc.is_text_field(node) {
                    person.changing = Some((node, person.is_pressing));
                } else {
                    self.dispatch(doc, &sent("onchange", form::values(doc, node)));
                }
            }
            EventKind::Submitted => {
                self.changed(doc, user, mods);
                let form = doc.submits_form(node);
                let submit = sent("onsubmit", form::values(doc, node));
                // The form, and what's around it, hear of its own instead.
                let around = self.path(doc, node).skip(1).find(|&n| doc.tag_name(n) == Some("form"));
                self.dispatch_within(doc, &submit, around);
                if let Some(form) = form.filter(|_| !submit.happening.is_stopped()) {
                    self.submit(doc, user, form, None, mods);
                }
            }
            EventKind::Focused => self.focus_is(doc, user, Some(node), mods),
            EventKind::Press { x, y } => {
                let person = self.person(user);
                person.is_pressing = true;
                person.pointer = Some((*x, *y));
                self.dispatch(doc, &sent("onpointerdown", at(*x, *y)));
            }
            EventKind::Drag { x, y } => {
                self.person(user).pointer = Some((*x, *y));
                self.dispatch(doc, &sent("onpointermove", at(*x, *y)));
            }
            EventKind::Release => {
                let person = self.person(user);
                person.is_pressing = false;
                let with_it = matches!(person.changing, Some((_, true)));
                let fields = doc.pointer(user).map_or_else(Vec::new, |p| at(p.x, p.y));
                self.dispatch(doc, &sent("onpointerup", fields));
                if with_it {
                    self.changed(doc, user, mods);
                }
            }
            EventKind::Keyboard {
                key,
                code,
                down,
                repeat,
                nav,
            } => {
                if *down {
                    self.person(user).key = Some((key.clone(), *nav));
                }
                let fields = vec![("key", text(key)), ("code", text(code)), ("repeat", value(*repeat))];
                self.dispatch(doc, &sent(if *down { "onkeydown" } else { "onkeyup" }, fields));
            }
            // A keyboard's was heard of already, and a gamepad's wasn't.
            EventKind::Key { key: nav, .. } => {
                if !matches!(key, Some((_, Some(told))) if told == *nav) {
                    self.dispatch(doc, &sent("onkeydown", vec![("key", text(key_name(*nav)))]));
                }
            }
            EventKind::Text { text: typed, .. } => {
                if !matches!(key, Some((told, _)) if told == *typed) {
                    self.dispatch(doc, &sent("onkeydown", vec![("key", text(typed))]));
                }
            }
            _ => {
                if let Some(sent) = events::of(doc, event) {
                    self.dispatch(doc, &sent);
                }
            }
        }
    }

    /// Sends `form` to its `onsubmit`, if it has one and is filled in as it asks.
    fn submit(&mut self, doc: &mut Document, user: User, form: NodeId, button: Option<NodeId>, mods: Modifiers) {
        let hears = |n: NodeId| {
            let node = self.nodes.get(&n);
            node.is_some_and(|n| n.handlers.iter().any(|(name, _)| &**name == "onsubmit"))
        };
        let is_heard = self.path(doc, form).any(hears);
        if !is_heard && self.tree.listeners("onsubmit").is_empty() {
            return;
        }
        let unchecked =
            doc.attr(form, "novalidate").is_some() || button.is_some_and(|b| doc.attr(b, "formnovalidate").is_some());
        if !unchecked && !doc.report_validity(user, form) {
            return;
        }
        let mut fields = vec![("data", form::data(doc, form, button))];
        fields.extend(button.map(|b| ("submitter", value(InPage(b)))));
        self.dispatch(doc, &Sent::new(user, form, "onsubmit", fields, mods));
    }

    /// `user` is done changing what they were changing, if anything.
    fn changed(&mut self, doc: &mut Document, user: User, mods: Modifiers) {
        if let Some((node, _)) = self.person(user).changing.take()
            && doc.tree().get(node).is_some()
        {
            let sent = Sent::new(user, node, "onchange", form::values(doc, node), mods);
            self.dispatch(doc, &sent);
        }
    }

    /// `user`'s focus is on `now`.
    fn focus_is(&mut self, doc: &mut Document, user: User, now: Option<NodeId>, mods: Modifiers) {
        let was = std::mem::replace(&mut self.person(user).focused, now);
        if was == now {
            return;
        }
        let other = |n: Option<NodeId>| vec![("related_target", n.map_or_else(|| value(()), |n| value(InPage(n))))];
        if self.person(user).changing.is_some_and(|(n, _)| Some(n) != now) {
            self.changed(doc, user, mods);
        }
        if let Some(was) = was.filter(|&n| doc.tree().get(n).is_some()) {
            self.dispatch(doc, &Sent::new(user, was, "onblur", other(now), mods));
        }
        if let Some(now) = now.filter(|&n| doc.tree().get(n).is_some()) {
            self.dispatch(doc, &Sent::new(user, now, "onfocus", other(was), mods));
        }
    }

    /// What the pointers are over, which is to be told before what's pressed there is.
    pub(super) fn look_at_pointers(&mut self, doc: &mut Document) {
        if self.program.is_some() && !self.waits {
            self.hearing.turn += 1;
            User::ALL.into_iter().for_each(|user| self.pointer_is(doc, user));
        }
    }

    /// Tells what no event of the page does: a focus that a script or a click on nothing moved, what the pointer is over now,
    /// and what scrolled or has another size.
    pub(super) fn look_around(&mut self, doc: &mut Document) {
        if self.program.is_none() || self.waits {
            return;
        }
        self.hearing.turn += 1;
        for user in User::ALL {
            let now = doc.focused(user);
            self.focus_is(doc, user, now, Modifiers::NONE);
            self.pointer_is(doc, user);
        }
        self.measure(doc);
    }

    fn pointer_is(&mut self, doc: &mut Document, user: User) {
        let (over, mods) = (doc.hovered(user), doc.modifiers(user));
        let point = doc.pointer(user).map(|p| (p.x, p.y));
        let is_same = self.hearing.users[user.index()].over.first().copied() == over;
        let now: Vec<NodeId> = match over {
            Some(node) if !is_same => self.path(doc, node).collect(),
            _ => vec![],
        };
        let person = self.person(user);
        let moved = point != person.pointer;
        person.pointer = point;
        if !is_same {
            let was = std::mem::replace(&mut person.over, now.clone());
            let tell = |name: &str, node, other: Option<&NodeId>| {
                let mut fields = point.map_or_else(Vec::new, |(x, y)| at(x, y));
                fields.extend(other.map(|&n| ("related_target", value(InPage(n)))));
                Sent::new(user, node, name, fields, mods)
            };
            for &left in was.iter().filter(|n| !now.contains(n)) {
                self.dispatch(doc, &tell("onpointerleave", left, now.first()));
            }
            for &entered in now.iter().rev().filter(|n| !was.contains(n)) {
                self.dispatch(doc, &tell("onpointerenter", entered, was.first()));
            }
        }
        // While the button is down, a drag's events say it.
        if moved
            && !self.person(user).is_pressing
            && let (Some(node), Some((x, y))) = (over, point)
            && doc.tree().get(node).is_some()
        {
            self.dispatch(doc, &Sent::new(user, node, "onpointermove", at(x, y), mods));
        }
    }

    fn measure(&mut self, doc: &mut Document) {
        if self.hearing.measured.is_empty() || !doc.lay_out_now() {
            return;
        }
        for i in 0..self.hearing.measured.len() {
            let Some(&(node, was)) = self.hearing.measured.get(i) else {
                return;
            };
            if doc.tree().get(node).is_none() {
                continue;
            }
            let now = Measure {
                scrolled: doc.scroll_offset(node),
                size: doc.element_rect(node).map(|r| (r.w, r.h)),
            };
            self.hearing.measured[i].1 = Some(now);
            let sent = |name, fields| Sent::new(User::FIRST, node, name, fields, Modifiers::NONE);
            if was.is_some_and(|was| was.scrolled != now.scrolled) {
                self.dispatch(doc, &sent("onscroll", vec![]));
            }
            // The first time as well, as of a `ResizeObserver`.
            if was.is_none_or(|was| was.size != now.size)
                && let Some((w, h)) = now.size
            {
                self.dispatch(
                    doc,
                    &sent("onresize", vec![("width", number(w)), ("height", number(h))]),
                );
            }
        }
    }

    pub(super) fn hear_motion(&mut self, doc: &mut Document) {
        self.hearing.turn += 1;
        for sent in events::of_motion(doc) {
            self.dispatch(doc, &sent);
        }
    }

    /// Calls the handlers of what `sent` happened to and of what's around that, and then what hears it in the whole page.
    fn dispatch(&mut self, doc: &mut Document, sent: &Sent) {
        self.dispatch_within(doc, sent, None);
    }

    /// The same, but of nothing from `end` on.
    fn dispatch_within(&mut self, doc: &mut Document, sent: &Sent, end: Option<NodeId>) {
        let given = value(sent.happening.clone());
        let mut at = Some(sent.node);
        while let Some(node) = at {
            if at == end {
                return;
            }
            sent.happening.is_at(at);
            self.call(doc, sent.user, node, &sent.name, &given);
            if !sent.bubbles || sent.happening.is_stopped() {
                return;
            }
            at = self.outside(doc, node);
        }
        sent.happening.is_at(None);
        for listener in self.tree.listeners(&sent.name) {
            self.run(doc, sent.user, &sent.name, &listener.site, &listener.run, &given);
            if sent.happening.is_stopped() {
                return;
            }
        }
    }

    /// Calls the handler that `node` has for `name`, if it has one.
    fn call(&mut self, doc: &mut Document, user: User, node: NodeId, name: &str, given: &rune::Value) {
        let Some(n) = self.nodes.get(&node).cloned() else {
            return;
        };
        if let Some((_, handler)) = n.handlers.iter().find(|(n, _)| **n == *name) {
            self.run(doc, user, name, &n.site, handler, given);
        }
    }

    fn run(
        &mut self,
        doc: &mut Document,
        user: User,
        name: &str,
        site: &Arc<Site>,
        handler: &rune::Value,
        given: &rune::Value,
    ) {
        let Some(program) = &self.program else { return };
        let takes = &self.tree.takes;
        let run = || takes.run(program, &Whose::handler(site), handler, Some(given));
        match self.lender.lend(doc, user, takes.tasks.clone(), run) {
            Err(e) => {
                self.failed = Some(e);
                self.hearing.failed = self.hearing.turn;
            }
            // What went wrong stays until the user has gone on with something, and nothing of the same event hides it.
            Ok(_) if is_meant(name) && self.hearing.failed != self.hearing.turn => self.failed = None,
            Ok(_) => {}
        }
        self.stale = true;
    }
}
