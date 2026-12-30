//! What the person did while frames were recorded, so a slow one is told as "your click on Pause", not as a number.

use crate::document::{Document, EventKind, EventTrace, Key, NodeId, TraceEvent};

/// How many updates count as an input's doing, from the one that takes it in: the page may answer a frame or two later.
const ANSWER: u64 = 3;
/// The most moments kept. The recorder keeps fewer frames than would have more.
const MOST: usize = 2000;
/// How much of an element's text names it.
const NAME: usize = 28;
/// How many elements around one without a name may name it.
const AROUND: usize = 2;

/// Something the person did.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Moment {
    /// The page's update that took it in.
    pub frame: u64,
    /// How telling it is: of those that come together, the highest names the frame.
    rank: u8,
    /// `your click on Pause`.
    pub words: String,
}

impl Moment {
    pub fn rank(&self) -> u8 {
        self.rank
    }
}

/// Hears a page's input while its frames are recorded.
#[derive(Debug, Default)]
pub(super) struct Moments {
    trace: Option<EventTrace>,
    list: Vec<Moment>,
}

impl Moments {
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Takes in what `page` heard since the last call: once a frame, after its update, which is the one that took it
    /// in. It listens only while `recording`.
    pub(super) fn listen(&mut self, page: &mut Document, recording: bool) {
        if let Some(trace) = self.trace.as_ref().filter(|t| t.is_for(page))
            && let Some(heard) = trace.snapshot_since(None)
            && !heard.records.is_empty()
        {
            let frame = page.frame_history().last().map_or(0, |r| r.frame);
            for r in &heard.records {
                let TraceEvent::Input(e) = &r.event else { continue };
                let Some((rank, words)) = words(page, r.element, &r.selector, &e.kind) else {
                    continue;
                };
                let same = |m: &Moment| m.words == words && m.frame + ANSWER > frame;
                let full = self.list.len() >= MOST;
                match self.list.last_mut() {
                    // One drag or scroll is many events.
                    Some(last) if rank == 0 && same(last) => last.frame = frame,
                    _ if full => {}
                    _ => self.list.push(Moment { frame, rank, words }),
                }
            }
            trace.clear();
        }
        if !recording {
            self.trace = None;
        } else if self.trace.as_ref().is_none_or(|t| !t.is_for(page)) {
            self.trace = Some(page.trace_events());
        }
    }

    /// What the page's update `frame` came of, if the person did something just before it.
    pub fn at(&self, frame: u64) -> Option<&Moment> {
        self.list
            .iter()
            .filter(|m| (m.frame..m.frame + ANSWER).contains(&frame))
            .max_by_key(|m| (m.rank, m.frame))
    }
}

fn words(page: &Document, node: Option<NodeId>, selector: &str, kind: &EventKind) -> Option<(u8, String)> {
    let on = || place(page, node).unwrap_or_else(|| selector.to_owned());
    Some(match kind {
        EventKind::Submitted => (4, format!("sending {}", on())),
        EventKind::Activated => (3, format!("your click on {}", on())),
        EventKind::Edited => (2, format!("your typing in {}", on())),
        EventKind::Drop { .. } => (2, format!("your drop on {}", on())),
        EventKind::ContextMenu { .. } => (2, format!("the menu of {}", on())),
        EventKind::Key { key, .. } => (1, format!("your {} key", key_name(*key))),
        EventKind::Press { .. } => (1, format!("your press on {}", on())),
        EventKind::Drag { .. } => (0, format!("your drag on {}", on())),
        EventKind::Wheel { .. } => (0, "your scrolling".to_owned()),
        _ => return None,
    })
}

fn key_name(key: Key) -> String {
    format!("{key:?}")
}

/// What someone would call the place: the element, or what it's a part of when only that has a name, as an icon's
/// button does. Without one, the nearest element with an id or a class.
pub(super) fn place(page: &Document, node: Option<NodeId>) -> Option<String> {
    let node = node.filter(|&n| page.tree().get(n).is_some())?;
    let around = || std::iter::once(node).chain(page.tree().ancestors(node));
    around().take(1 + AROUND).find_map(|n| name(page, n)).or_else(|| {
        let mut selectors = around().map(|n| page.selector(n));
        selectors.find(|s| s.trim_start_matches('#').contains(['#', '.']))
    })
}

/// The element's text when that's short, or its label.
fn name(page: &Document, node: NodeId) -> Option<String> {
    let tree = page.tree();
    let mut text = String::new();
    for t in tree.descendants(node).filter_map(|n| tree.get(n)?.text()) {
        for word in t.split_whitespace() {
            if !text.is_empty() {
                text.push(' ');
            }
            text += word;
        }
        if text.chars().count() > NAME {
            break;
        }
    }
    if !text.is_empty() && text.chars().count() <= NAME {
        return Some(text);
    }
    ["aria-label", "title", "placeholder", "name"]
        .iter()
        .filter_map(|a| page.attr(node, a))
        .find(|v| !v.trim().is_empty() && v.chars().count() <= NAME)
        .map(|v| v.trim().to_owned())
}
