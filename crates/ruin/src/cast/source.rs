//! The page's end: what changed since the last look, by comparing the nodes the tree says were touched.

use ruin_css::sort::Sort as _;
use std::ops::Range;

use crate::document::{AccessAction, Document, KeyOutcome, User};
use crate::dom::{NodeId, NodeKind, Place, SourceId, Touch, Tree};
use crate::hash::SlimMap;
use crate::paint::Translate;
use crate::style::component::Component;

use super::{Ask, Change, Step, attr_goes, pseudo_name, tag_goes};

/// The app's end of a page that's shown elsewhere too: it watches a [`Document`] and says what changed.
///
/// Give [`Source::step`] the page after each update, or as often as the other end should hear, and send what it returns
/// to everyone who has the page. Someone new gets [`Source::whole`] first.
///
/// An element with `data-cast="none"` stays here, with everything in it: what only the player should see, such as a
/// chat or an address. Scripts and handlers never go, nor what's in a password field, even once a button shows it here.
#[derive(Debug, Default)]
pub struct Source {
    /// How far the tree's changes were read. `None` before the first step.
    place: Option<Place>,
    number: u64,
    time: f64,
    /// The last number given to an element or text.
    last: u32,
    size: (f32, f32),
    sheets: Vec<Sheet>,
    /// The sheets' text, as it was sent.
    css: Vec<String>,
    /// What the other end has.
    sent: SlimMap<NodeId, Sent>,
    ids: SlimMap<u32, NodeId>,
    /// What was scrolled somewhere, which goes back by itself when what it holds shrinks.
    scrolled: Vec<NodeId>,
    /// What someone at the other end used: they hear what the page made of it, whether it changed or not.
    used: Vec<NodeId>,
}

/// Where a style sheet's text is, and its `media` attribute: another of either is another sheet.
#[derive(Debug, PartialEq)]
struct Sheet {
    source: SourceId,
    within: Option<Range<usize>>,
    media: Option<String>,
}

#[derive(Debug)]
struct Sent {
    id: u32,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    what: What,
}

#[derive(Debug, PartialEq)]
enum What {
    Text(String),
    Element(Box<State>),
}

#[derive(Debug, Default, PartialEq)]
struct State {
    tag: String,
    attrs: Vec<(String, String)>,
    offset: Translate,
    scroll: (f32, f32),
    value: Option<String>,
    checked: Option<bool>,
}

/// The changes under way. What scrolls and what a field has come last, when everything they hold is there.
#[derive(Default)]
struct Changes {
    first: Vec<Change>,
    last: Vec<Change>,
}

/// Whether `node`, whose parent is sent, is sent as well.
fn goes(doc: &Document, node: NodeId) -> bool {
    match &doc.tree().node(node).kind {
        NodeKind::Document | NodeKind::Text(_) => true,
        NodeKind::Element(e) => {
            tag_goes(doc.atoms().name(e.tag)) && doc.attr(node, "data-cast").is_none_or(|v| v.trim() != "none")
        }
    }
}

/// What an element sent says of the components whose own styles reach it ([`Document::styled_by`]), by number.
pub(super) const STYLED_BY: &str = "data-ruin-styled-by";

/// To a thousandth of a pixel, as it's written: what's compared is what was sent.
fn round(v: f32) -> f32 {
    (v * 1000.0).round() / 1000.0
}

fn look(doc: &Document, node: NodeId) -> What {
    let e = match &doc.tree().node(node).kind {
        NodeKind::Text(t) => return What::Text(t.to_string()),
        NodeKind::Document => return What::Element(Box::default()),
        NodeKind::Element(e) => e,
    };
    let name = |a| doc.atoms().name(a);
    let tag = name(e.tag).to_owned();
    let secret = tag == "input" && doc.was_password(node);
    let mut attrs: Vec<(String, String)> = e
        .attrs
        .iter()
        .map(|a| (name(a.name), a.value.as_str()))
        .filter(|(n, _)| *n != "class" && attr_goes(n) && !(secret && *n == "value"))
        .map(|(n, v)| (n.to_owned(), v.to_owned()))
        .collect();
    if !e.classes.is_empty() {
        let all: Vec<&str> = e.classes.iter().map(|&c| name(c)).collect();
        attrs.push(("class".into(), all.join(" ")));
    }
    let styled = doc.tree().styled_by(node);
    if !styled.is_empty() {
        let all: Vec<String> = styled.iter().map(|c| c.index().to_string()).collect();
        attrs.push((STYLED_BY.into(), all.join(" ")));
    }
    let checked = doc.checked(node);
    let field = matches!(tag.as_str(), "input" | "textarea" | "select") && checked.is_none() && !secret;
    let (x, y) = doc.scroll_offset(node);
    let by = doc.offset(node).unwrap_or_default();
    What::Element(Box::new(State {
        tag,
        attrs,
        offset: Translate {
            x: round(by.x),
            y: round(by.y),
            x_percent: round(by.x_percent),
            y_percent: round(by.y_percent),
        },
        scroll: (round(x), round(y)),
        value: field.then(|| doc.value(node).unwrap_or("").to_owned()),
        checked,
    }))
}

impl Source {
    /// One that hasn't looked at a page yet: its first [`Source::step`] is the whole page.
    pub fn new() -> Source {
        Source::default()
    }

    /// What changed in `doc` since the last step, for everyone who has the page: call it after [`Document::update`].
    /// `None` when nothing did. The first is the whole page, and so is the one after the app went on to another
    /// [`Document`].
    pub fn step(&mut self, doc: &mut Document) -> Option<Step> {
        profiling::scope!("ruin cast page");
        let now = doc.watch();
        let before = self.place.replace(now).filter(|p| p.same_tree(now));
        self.time = doc.time();
        if before.is_none() {
            self.start_over(doc);
        }
        let mut changes = Changes::default();
        self.page(doc, &mut changes);
        let known = self.last;
        let touched = before.and_then(|p| doc.tree().touched_since(p));
        let (nodes, restarted) = self.which(doc, touched);
        self.shape(doc, &nodes, &mut changes);
        self.states(doc, &nodes, &mut changes);
        let sent = &self.sent;
        self.scrolled.sort_unstable();
        self.scrolled.dedup();
        self.scrolled.retain(|n| sent.get(n).is_some_and(|s| s.what.scrolled()));
        for node in restarted {
            // What's new starts its animations anyway.
            if let Some(s) = self.sent.get(&node).filter(|s| s.id <= known) {
                changes.first.push(Change::Restart { id: s.id });
            }
        }
        let Changes { mut first, mut last } = changes;
        first.append(&mut last);
        if before.is_some() && first.is_empty() {
            return None;
        }
        self.number += 1;
        if before.is_none() {
            return Some(self.whole(doc));
        }
        Some(Step {
            number: self.number,
            time: self.time,
            whole: false,
            changes: first,
        })
    }

    /// The whole page as it was at the last [`Source::step`], for someone new. The steps after that one follow it.
    pub fn whole(&self, doc: &Document) -> Step {
        profiling::scope!("ruin cast whole page");
        let mut changes = Changes::default();
        if self.size != (0.0, 0.0) {
            changes.first.push(Change::Size {
                width: self.size.0,
                height: self.size.1,
            });
        }
        changes.first.push(Change::Sheets(self.css.clone()));
        let root = self.ids.get(&0).and_then(|r| self.sent.get(r));
        let mut stack: Vec<NodeId> = root.map_or(Vec::new(), |r| r.children.iter().rev().copied().collect());
        while let Some(n) = stack.pop() {
            let Some(s) = self.sent.get(&n) else { continue };
            self.make(s, 0, &mut changes);
            stack.extend(s.children.iter().rev());
        }
        let Changes { mut first, mut last } = changes;
        first.append(&mut last);
        // As far along as they were at the last step, which this one is of.
        let since = doc.time() - self.time;
        for a in doc.animation_ages() {
            let Some(s) = self.sent.get(&a.node) else { continue };
            first.push(Change::Animation {
                id: s.id,
                pseudo: pseudo_name(a.pseudo).into(),
                name: a.name.to_string(),
                nth: a.nth,
                seconds: a.seconds - since,
            });
        }
        Step {
            number: self.number,
            time: self.time,
            whole: true,
            changes: first,
        }
    }

    /// Does what someone at the other end asked for, as `user`, and returns what came of it: as a click or a key here
    /// would have, so the app hears of it in [`Document::events`] and its bindings. An element that wasn't sent, is
    /// disabled or isn't shown takes nothing ([`KeyOutcome::Ignored`]). The next step says what the element has then,
    /// so that the other end shows what the page made of it.
    ///
    /// Whoever asks can do what a player can with what was sent, and no more. An app that never calls this has a page
    /// others can only look at.
    pub fn answer(&mut self, doc: &mut Document, user: User, ask: &Ask) -> KeyOutcome {
        let (Ask::Activate { id } | Ask::Value { id, .. }) = ask;
        let Some(node) = self.node(*id).filter(|&n| doc.tree().element(n).is_some()) else {
            return KeyOutcome::Ignored;
        };
        self.used.push(node);
        let action = match ask {
            Ask::Activate { .. } => AccessAction::Click,
            Ask::Value { value, .. } => AccessAction::SetValue(value),
        };
        doc.access_action(user, node, action)
    }

    /// The node here that goes by the number `id` at the other end.
    pub fn node(&self, id: u32) -> Option<NodeId> {
        self.ids.get(&id).copied()
    }

    /// The number `node` goes by at the other end, when it was sent.
    pub fn id(&self, node: NodeId) -> Option<u32> {
        self.sent.get(&node).map(|s| s.id)
    }

    fn start_over(&mut self, doc: &Document) {
        *self = Source {
            place: self.place,
            number: self.number,
            time: self.time,
            last: self.last,
            ..Source::default()
        };
        let root = doc.tree().root();
        let page = Sent {
            id: 0,
            parent: None,
            children: Vec::new(),
            what: What::Element(Box::default()),
        };
        self.sent.insert(root, page);
        self.ids.insert(0, root);
    }

    /// The page's size and its style sheets.
    fn page(&mut self, doc: &Document, changes: &mut Changes) {
        if let Some(v) = doc.current().map(|f| f.viewport) {
            let (width, height) = (round(v.width), round(v.height));
            if (width, height) != self.size {
                self.size = (width, height);
                changes.first.push(Change::Size { width, height });
            }
        }
        let now: Vec<Sheet> = doc
            .author_sheets()
            .map(|(_, source, within, owner)| Sheet {
                source,
                within,
                media: owner.and_then(|n| doc.attr(n, "media")).map(|m| m.trim().to_owned()),
            })
            .collect();
        if now != self.sheets {
            self.css = now
                .iter()
                .zip(doc.author_sheets())
                .map(|(s, (n, ..))| {
                    let css = doc.sheet_alone(n);
                    let css = match doc.sheet_component(n) {
                        // DEBT(until a cast says which elements are written in a component's template): these reach what
                        // the page puts in the component's slots too.
                        Some(Component::Template { tag, .. }) => {
                            format!("@scope ({}) {{\n{css}\n}}", doc.atoms().name(tag)).into()
                        }
                        // DEBT(until a cast says how near each component's styles are): of two whose rules are as
                        // specific, the nearer element's wins, not that of the one that uses the other. And `body`
                        // itself is no component's.
                        Some(Component::Named(name)) => {
                            let of = format!("[{STYLED_BY}~=\"{}\"]", name.index());
                            // A rule in a scope reaches what's below its root, and so that's the parent.
                            format!("@scope (:has(> {of})) to (:scope :not({of})) {{\n{css}\n}}").into()
                        }
                        None => css,
                    };
                    match s.media.as_deref().filter(|m| !m.is_empty()) {
                        Some(media) => format!("@media {media} {{\n{css}\n}}"),
                        None => css.into_owned(),
                    }
                })
                .collect();
            self.sheets = now;
            changes.first.push(Change::Sheets(self.css.clone()));
        }
    }

    /// The sent nodes to compare, outermost first, and those whose animations start again.
    fn which(&self, doc: &Document, touched: Option<&[(NodeId, Touch)]>) -> (Vec<NodeId>, Vec<NodeId>) {
        let tree = doc.tree();
        let mut nodes = Vec::new();
        let mut restarted = Vec::new();
        match touched {
            None => nodes.extend(self.sent.keys().copied()),
            Some(touched) => {
                nodes.extend(&self.scrolled);
                for &(node, what) in touched {
                    if what == Touch::Restarted {
                        restarted.push(node);
                        continue;
                    }
                    // For part of a field, a generated box or what stays here, the element it's in.
                    let Some(near) = nearest(tree, node, &self.sent) else {
                        continue;
                    };
                    nodes.push(near);
                    // Its parent takes it away when it stays here from now on.
                    if !goes(doc, near) {
                        nodes.extend(self.sent[&near].parent);
                    }
                }
            }
        }
        // What's in something that stays here is taken away with it, whatever else happened to it.
        let shown = |n: NodeId| std::iter::once(n).chain(tree.ancestors(n)).all(|a| goes(doc, a));
        nodes.retain(|&n| tree.get(n).is_some() && shown(n));
        for list in [&mut nodes, &mut restarted] {
            list.sort_unstable();
            list.dedup();
        }
        nodes.sort_by_cached_key(|&n| tree.ancestors(n).count());
        (nodes, restarted)
    }

    /// Puts what's new where it goes, moves what's elsewhere and takes away what's gone. From the outermost in, so
    /// that nothing is ever put inside itself.
    fn shape(&mut self, doc: &Document, nodes: &[NodeId], changes: &mut Changes) {
        let mut gone = Vec::new();
        for &parent in nodes {
            let Some(s) = self.sent.get(&parent) else { continue };
            let want: Vec<NodeId> = doc.tree().children(parent).filter(|&c| goes(doc, c)).collect();
            if s.children == want {
                continue;
            }
            // Where each child is there now: some have been moved out.
            let places: SlimMap<NodeId, usize> = s
                .children
                .iter()
                .enumerate()
                .filter(|(_, c)| self.sent.get(c).is_some_and(|c| c.parent == Some(parent)))
                .map(|(i, &c)| (c, i))
                .collect();
            let stays = in_order(&want.iter().map(|c| places.get(c).copied()).collect::<Vec<_>>());
            let mut before = vec![None; want.len()];
            let mut next = None;
            for i in (0..want.len()).rev() {
                before[i] = next;
                if stays[i] {
                    next = Some(want[i]);
                }
            }
            for (i, &child) in want.iter().enumerate() {
                if !stays[i] {
                    self.put(doc, parent, child, before[i], changes);
                }
            }
            let kept: SlimMap<NodeId, ()> = want.iter().map(|&c| (c, ())).collect();
            gone.extend(
                places
                    .into_iter()
                    .filter(|(c, _)| !kept.contains_key(c))
                    .map(|(c, _)| (c, parent)),
            );
            self.sent.get_mut(&parent).expect("a sent node").children = want;
        }
        gone.order();
        for (child, parent) in gone {
            // One that's elsewhere now was moved there.
            if let Some(s) = self.sent.get(&child).filter(|c| c.parent == Some(parent)) {
                changes.first.push(Change::Remove { id: s.id });
                self.forget(child);
            }
        }
    }

    /// Puts `node` into `parent`: moved there when it was sent before, made with all that's in it when it wasn't.
    fn put(&mut self, doc: &Document, parent: NodeId, node: NodeId, before: Option<NodeId>, changes: &mut Changes) {
        let before = before.map_or(0, |b| self.sent[&b].id);
        let into = self.sent[&parent].id;
        if let Some(s) = self.sent.get_mut(&node) {
            s.parent = Some(parent);
            changes.first.push(Change::Move {
                id: s.id,
                parent: into,
                before,
            });
            return;
        }
        self.last += 1;
        let children: Vec<NodeId> = doc.tree().children(node).filter(|&c| goes(doc, c)).collect();
        let s = Sent {
            id: self.last,
            parent: Some(parent),
            children: children.clone(),
            what: look(doc, node),
        };
        self.make(&s, before, changes);
        if s.what.scrolled() {
            self.scrolled.push(node);
        }
        self.ids.insert(s.id, node);
        self.sent.insert(node, s);
        for child in children {
            self.put(doc, node, child, None, changes);
        }
    }

    /// The changes that make `s` at the other end.
    fn make(&self, s: &Sent, before: u32, changes: &mut Changes) {
        let id = s.id;
        let parent = s.parent.and_then(|p| self.sent.get(&p)).map_or(0, |p| p.id);
        let e = match &s.what {
            What::Text(text) => {
                changes.first.push(Change::Text {
                    id,
                    parent,
                    before,
                    text: text.clone(),
                });
                return;
            }
            What::Element(e) => e,
        };
        changes.first.push(Change::Element {
            id,
            parent,
            before,
            tag: e.tag.clone(),
            attrs: e.attrs.clone(),
        });
        let plain = State::default();
        e.settle(&plain, id, false, changes);
    }

    fn forget(&mut self, node: NodeId) {
        let mut stack = vec![(self.sent.get(&node).and_then(|s| s.parent), node)];
        while let Some((parent, n)) = stack.pop() {
            // What was moved out of it stays.
            if self.sent.get(&n).is_none_or(|s| s.parent != parent) {
                continue;
            }
            if let Some(s) = self.sent.remove(&n) {
                self.ids.remove(&s.id);
                stack.extend(s.children.into_iter().map(|c| (Some(n), c)));
            }
        }
    }

    /// Compares what each of `nodes` is with what was sent of it.
    fn states(&mut self, doc: &Document, nodes: &[NodeId], changes: &mut Changes) {
        let mut used = std::mem::take(&mut self.used);
        used.sort_unstable();
        used.dedup();
        let others = nodes.iter().filter(|n| used.binary_search(n).is_err());
        for (&node, asked) in others.map(|n| (n, false)).chain(used.iter().map(|n| (n, true))) {
            if doc.tree().get(node).is_none() {
                continue;
            }
            let Some(s) = self.sent.get_mut(&node) else { continue };
            let now = look(doc, node);
            if now == s.what && !asked {
                continue;
            }
            let id = s.id;
            match (&s.what, &now) {
                (What::Text(_), What::Text(text)) => changes.first.push(Change::Write { id, text: text.clone() }),
                (What::Element(old), What::Element(new)) => {
                    for (name, value) in &new.attrs {
                        if !old.attrs.iter().any(|(n, v)| n == name && v == value) {
                            changes.first.push(Change::Attr {
                                id,
                                name: name.clone(),
                                value: Some(value.clone()),
                            });
                        }
                    }
                    for (name, _) in &old.attrs {
                        if !new.attrs.iter().any(|(n, _)| n == name) {
                            changes.first.push(Change::Attr {
                                id,
                                name: name.clone(),
                                value: None,
                            });
                        }
                    }
                    new.settle(old, id, asked, changes);
                }
                // A node is one or the other for as long as it lives.
                _ => {}
            }
            if now.scrolled() {
                self.scrolled.push(node);
            }
            s.what = now;
        }
    }
}

impl What {
    fn scrolled(&self) -> bool {
        matches!(self, What::Element(e) if e.scroll != (0.0, 0.0))
    }
}

impl State {
    /// The changes from `old` besides the attributes; with `asked`, what a control has, whether it changed or not.
    fn settle(&self, old: &State, id: u32, asked: bool, changes: &mut Changes) {
        if self.offset != old.offset {
            changes.first.push(Change::Offset { id, by: self.offset });
        }
        if self.scroll != old.scroll {
            let (x, y) = self.scroll;
            changes.last.push(Change::Scroll { id, x, y });
        }
        if let Some(value) = self.value.clone().filter(|_| asked || self.value != old.value) {
            changes.last.push(Change::Value { id, value });
        }
        if let Some(on) = self.checked.filter(|_| asked || self.checked != old.checked) {
            changes.last.push(Change::Checked { id, on });
        }
    }
}

/// `node`, or the nearest above it that was sent.
fn nearest(tree: &Tree, node: NodeId, sent: &SlimMap<NodeId, Sent>) -> Option<NodeId> {
    tree.get(node)?;
    std::iter::once(node)
        .chain(tree.ancestors(node))
        .find(|n| sent.contains_key(n))
}

/// Which of `places` are in the longest run that rises, so that the fewest are moved. Those without a place are new.
fn in_order(places: &[Option<usize>]) -> Vec<bool> {
    // For each length of run, the index of the lowest place one ends at; and the index before each in its run.
    let mut ends: Vec<usize> = Vec::new();
    let mut previous = vec![None; places.len()];
    for (i, place) in places.iter().enumerate() {
        if place.is_none() {
            continue;
        }
        let at = ends.partition_point(|&e| places[e] < *place);
        previous[i] = at.checked_sub(1).map(|a| ends[a]);
        if at == ends.len() {
            ends.push(i);
        } else {
            ends[at] = i;
        }
    }
    let mut stays = vec![false; places.len()];
    let mut at = ends.last().copied();
    while let Some(i) = at {
        stays[i] = true;
        at = previous[i];
    }
    stays
}
