//! The other end, when that's Ruin too: it makes the changes to a document of its own.

use crate::document::copied::Age;
use crate::document::{Document, EventKind};
use crate::dom::NodeId;
use crate::hash::FastMap;

use super::{Ask, Change, Step, attr_goes, pseudo_of, tag_goes};

/// A step can't be played: one before it was missed, or it isn't this page's. The player needs the whole page again
/// ([`Source::whole`](super::Source::whole)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missed;

impl std::fmt::Display for Missed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a step was missed: the whole page is needed again")
    }
}

impl std::error::Error for Missed {}

/// The end that shows a page an app runs somewhere else, in a [`Document`] of its own.
///
/// That document is a page like any other: this end lays it out, draws it, runs its animations and transitions, and
/// hovers, focuses, scrolls and types in it at once, without waiting for the other. What a click or an edit means is
/// the app's business there: [`Player::asks`] has them to send.
#[derive(Debug, Default)]
pub struct Player {
    number: Option<u64>,
    nodes: FastMap<u32, NodeId>,
    ids: FastMap<NodeId, u32>,
    sheets: usize,
    size: Option<(f32, f32)>,
    /// What was typed here and the app hasn't answered yet, oldest first: its answers to all but the last are old news.
    asked: Vec<(u32, String)>,
}

impl Player {
    /// One without a page yet: it plays a [`Step::whole`] first.
    pub fn new() -> Player {
        Player::default()
    }

    /// Makes `step`'s changes to `doc`, for its next [`Document::update`]. A whole page takes the place of everything
    /// in `doc`, which can start as [`Document::new`].
    pub fn play(&mut self, doc: &mut Document, step: &Step) -> Result<(), Missed> {
        profiling::scope!("ruin play cast");
        if step.whole {
            let root = doc.tree().root();
            for n in doc.tree().children(root).collect::<Vec<_>>() {
                doc.remove(n).map_err(|_| Missed)?;
            }
            doc.forget_begun();
            doc.set_event_log(true);
            (self.nodes, self.ids) = Default::default();
            self.asked.clear();
            self.nodes.insert(0, root);
        } else if self.number.is_none_or(|n| n + 1 != step.number) {
            self.number = None;
            return Err(Missed);
        }
        self.number = Some(step.number);
        for change in &step.changes {
            if self.make(doc, change).is_none() {
                self.number = None;
                return Err(Missed);
            }
        }
        Ok(())
    }

    /// The size the page is laid out at in the app, in CSS pixels. What the app places by the pixel is right at that size: lay it
    /// out so, and scale what's drawn.
    pub fn size(&self) -> Option<(f32, f32)> {
        self.size
    }

    /// What someone did here since the last [`Document::update`], to send to the app: call it after the page's input and
    /// before its update. A checkbox shows its new state at once, and what the app made of it a moment later.
    pub fn asks(&mut self, doc: &Document) -> Vec<Ask> {
        let mut asks = Vec::new();
        for e in doc.events() {
            let known = std::iter::once(e.node).chain(doc.tree().ancestors(e.node));
            let Some((node, id)) = known.into_iter().find_map(|n| Some((n, *self.ids.get(&n)?))) else {
                continue;
            };
            match e.kind {
                EventKind::Activated => asks.push(Ask::Activate { id }),
                EventKind::Edited if doc.checked(node).is_some() => asks.push(Ask::Activate { id }),
                EventKind::Edited => {
                    let value = doc.value(node).unwrap_or("").to_owned();
                    if self.asked.last() != Some(&(id, value.clone())) {
                        self.asked.push((id, value.clone()));
                        asks.push(Ask::Value { id, value });
                    }
                }
                _ => {}
            }
        }
        asks
    }

    /// The node here that goes by the number `id`.
    pub fn node(&self, id: u32) -> Option<NodeId> {
        self.nodes.get(&id).copied()
    }

    /// `None` when `change` is of something that isn't here.
    fn make(&mut self, doc: &mut Document, change: &Change) -> Option<()> {
        let at = |id: &u32| self.nodes.get(id).copied();
        let place = |before: &u32| if *before == 0 { Some(None) } else { at(before).map(Some) };
        match change {
            Change::Size { width, height } => self.size = Some((*width, *height)),
            Change::Sheets(sheets) => {
                for i in 0..sheets.len().max(self.sheets) {
                    let css = sheets.get(i).map_or("", |s| s);
                    doc.set_stylesheet(&format!("cast {i}"), css);
                }
                self.sheets = sheets.len();
            }
            Change::Element {
                id,
                parent,
                before,
                tag,
                attrs,
            } => {
                // What's wrong with it is the source's to say. What a source keeps isn't taken from one that doesn't.
                let tag = if tag_goes(tag) { tag } else { "div" };
                let attrs: Vec<(&str, &str)> = attrs
                    .iter()
                    .filter(|(n, _)| attr_goes(n))
                    .map(|(n, v)| (n.as_str(), v.as_str()))
                    .collect();
                let node = doc.make_element(at(parent)?, place(before)?, tag, &attrs).ok()?;
                self.nodes.insert(*id, node);
                self.ids.insert(node, *id);
            }
            Change::Text {
                id,
                parent,
                before,
                text,
            } => {
                let node = doc.create_text(at(parent)?, place(before)?, text).ok()?;
                self.nodes.insert(*id, node);
                self.ids.insert(node, *id);
            }
            Change::Write { id, text } => _ = doc.set_text(at(id)?, text),
            Change::Attr { id, name, value } => {
                let node = at(id)?;
                if attr_goes(name) {
                    doc.set_attr(node, name, value.as_deref());
                }
            }
            Change::Move { id, parent, before } => doc.move_node(at(id)?, at(parent)?, place(before)?).ok()?,
            Change::Offset { id, by } => {
                let by = Some(*by).filter(|b| *b != Default::default());
                doc.set_offset(at(id)?, by);
            }
            Change::Scroll { id, x, y } => doc.scroll_ahead(at(id)?, (*x, *y)),
            Change::Value { id, value } => {
                let node = at(id)?;
                match self.asked.iter().position(|(i, v)| i == id && v == value) {
                    // The answer to what was typed here, and perhaps typed on since.
                    Some(found) => {
                        let mut i = 0;
                        self.asked.retain(|(asked, _)| {
                            i += 1;
                            asked != id || i - 1 > found
                        });
                    }
                    None => {
                        self.asked.retain(|(i, _)| i != id);
                        doc.set_value(node, value);
                    }
                }
            }
            Change::Checked { id, on } => _ = doc.set_checked(at(id)?, *on),
            Change::Remove { id } => {
                let node = at(id)?;
                for n in doc.tree().descendants(node) {
                    if let Some(id) = self.ids.remove(&n) {
                        self.nodes.remove(&id);
                    }
                }
                doc.remove(node).ok()?;
            }
            Change::Restart { id } => _ = doc.restart_animations(at(id)?),
            Change::Animation {
                id,
                pseudo,
                name,
                nth,
                seconds,
            } => doc.begin_animation(Age {
                node: at(id)?,
                pseudo: pseudo_of(pseudo)?,
                name: name.as_str().into(),
                nth: *nth,
                seconds: *seconds,
            }),
        }
        Some(())
    }
}
