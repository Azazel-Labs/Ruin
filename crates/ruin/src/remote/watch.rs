//! What a viewer keeps an eye on in a page ([`Watch`]), and the device's side of it: each frame it sends what's new,
//! and no more than the link takes.

use std::collections::VecDeque;
use std::time::Duration;

use crate::document::{Document, EventTrace, HISTORY_CAPACITY, NodeId, User};
use crate::outline;
use crate::outline::cascade::{self, CascadeAsk};
use crate::outline::events;
use crate::outline::motion::Motion;
use crate::render::{CostCounter, CostSource, FrameReport};

use super::message::{self, Tell};
use super::packet::{Channel, crc32, tick};

/// How many of the costliest elements a frame's costs come with.
const ROWS: usize = 40;
/// A frame's report waits this many polls for what the renderer did with the frame.
const PATIENCE: u32 = 3;
/// The most reports in one message.
const BATCH: usize = 64;
/// The most reports kept for a slow link: the history a page has when it's first watched, and as many again.
const MOST_KEPT: usize = 2 * HISTORY_CAPACITY;
/// How long after the elements, or the element picked, were sent they're looked at again.
const ELEMENTS_EVERY: Duration = Duration::from_millis(250);
const ELEMENT_EVERY: Duration = Duration::from_millis(100);
const WORDS_EVERY: Duration = Duration::from_millis(250);

/// What a viewer looks at in a page, for the device to go on sending ([`super::Viewer::watch`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Watch {
    /// The page's number ([`super::PageInfo::id`]).
    pub page: u32,
    /// Each frame's record: when it was, what its stages took, how it was painted and why it was built again.
    pub frames: bool,
    /// What one frame in this many costs the GPU, element by element, with [`Watch::frames`]; 0 for none. The device
    /// counts them, which takes it longer than an update does, after the frame was timed.
    pub costs: u32,
    /// The page's elements and problems, a few times a second while they change.
    pub elements: bool,
    /// An element to send what there is to say of, whenever that changes.
    pub element: Option<NodeId>,
    /// Outlines that element on the device's own screen too.
    pub mark: bool,
    /// Which declarations that element's styles come from, in words, whenever that changes.
    pub cascade: Option<CascadeAsk>,
    /// What moves that element, in words, a few times a second while it does.
    pub motion: bool,
    /// What happens in the page from now on: what input did, and animations and transitions as they start and end.
    pub events: bool,
}

/// Something that happened in a page ([`Watch::events`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Happened {
    /// The element it happened to, unless that was gone by then.
    pub node: Option<NodeId>,
    /// When, what, and the element as it was called then.
    pub text: String,
}

/// A [`Watch`] on the device.
pub(super) struct Watching {
    pub(super) number: u32,
    pub(super) what: Watch,
    /// The page's root, which is another when the page is loaded again.
    root: Option<NodeId>,
    /// The update last seen, and the frames since the last whose costs were counted.
    last: Option<u64>,
    since: u32,
    counter: CostCounter,
    /// Reports to send, oldest first, each with the polls it waited; and how many were dropped since the last sent, the
    /// link being too slow.
    kept: VecDeque<(FrameReport, u32)>,
    missed: u32,
    elements: Told,
    element: Told,
    cascade: Told,
    motion: Told,
    moves: Motion,
    events: Option<Happening>,
}

/// The page's events, as they come.
struct Happening {
    trace: EventTrace,
    /// The history's revision when it was last read, and the number of the event after the last one sent.
    seen: u64,
    next: u64,
}

impl Happening {
    fn new(page: &mut Document) -> Happening {
        let trace = page.trace_events();
        let seen = trace.revision();
        Happening { trace, seen, next: 0 }
    }

    /// The events since this was last asked, and how many before them are lost.
    fn news(&mut self) -> Option<(u32, Vec<Happened>)> {
        let now = self.trace.snapshot_since(Some(self.seen))?;
        self.seen = now.revision;
        let records = || now.records.iter().filter(|r| r.sequence >= self.next);
        let missed = records().next()?.sequence - self.next;
        let events = records()
            .map(|r| Happened {
                node: r.element,
                text: events::text(r),
            })
            .collect();
        self.next = now.records.last()?.sequence + 1;
        Some((u32::try_from(missed).unwrap_or(u32::MAX), events))
    }
}

/// Something sent again when it's another than before.
#[derive(Default)]
struct Told {
    /// Whether the page changed since it was last looked at.
    stale: bool,
    /// When it was, and the sum of what was sent.
    at: Duration,
    sent: Option<(usize, u32)>,
}

impl Told {
    fn new() -> Told {
        Told {
            stale: true,
            ..Told::default()
        }
    }

    fn due(&self, every: Duration) -> bool {
        self.stale && (self.sent.is_none() || tick(self.at).saturating_sub(self.at) >= every)
    }

    /// Whether `bytes` is something new.
    fn news(&mut self, bytes: &[u8]) -> bool {
        self.stale = false;
        self.at = tick(self.at);
        let sum = Some((bytes.len(), crc32(bytes)));
        std::mem::replace(&mut self.sent, sum) != sum
    }
}

impl Watching {
    /// Starts on `what`, going on from `before` where that was the same page's.
    pub(super) fn new(number: u32, what: Watch, before: Option<Watching>) -> Watching {
        let mut watching = match before.filter(|b| b.what.page == what.page) {
            Some(before) => before,
            None => Watching {
                number,
                what: Watch::default(),
                root: None,
                last: None,
                since: 0,
                counter: CostCounter::default(),
                kept: VecDeque::new(),
                missed: 0,
                elements: Told::new(),
                element: Told::new(),
                cascade: Told::new(),
                motion: Told::new(),
                moves: Motion::default(),
                events: None,
            },
        };
        if !what.frames {
            watching.kept.clear();
            watching.missed = 0;
            watching.last = None;
        }
        // Asked for again, they're counted again.
        watching.since = u32::MAX;
        if what.costs == 0 {
            watching.counter = CostCounter::default();
        }
        if !what.elements || !watching.what.elements {
            watching.elements = Told::new();
        }
        if what.element != watching.what.element {
            watching.element = Told::new();
        }
        if (what.element, &what.cascade) != (watching.what.element, &watching.what.cascade) {
            watching.cascade = Told::new();
        }
        if (what.element, what.motion) != (watching.what.element, watching.what.motion) {
            watching.motion = Told::new();
        }
        if !what.motion {
            watching.moves = Motion::default();
        }
        if !what.events {
            watching.events = None;
        }
        watching.number = number;
        watching.what = what;
        watching
    }

    /// Whether it needs the page's next frame: an app that draws only when something changes makes one for it.
    pub(super) fn wants_frame(&self) -> bool {
        (self.what.elements && self.elements.due(ELEMENTS_EVERY))
            || (self.what.element.is_some() && self.element.due(ELEMENT_EVERY))
            || (self.what.element.is_some()
                && ((self.what.cascade.is_some() && self.cascade.due(WORDS_EVERY))
                    || (self.what.motion && self.motion.due(WORDS_EVERY))))
            || (self.what.costs > 0 && self.since == u32::MAX)
            || (self.what.events && self.events.as_ref().is_none_or(|e| e.seen != e.trace.revision()))
    }

    /// Takes in `page`'s update, which `changed` it or not.
    pub(super) fn follow(&mut self, page: &mut Document, changed: bool, channel: &mut Channel) {
        // Loaded again, its elements go first: they say where the one picked is now, before its details say it's gone.
        if self.root.replace(page.tree().root()) != Some(page.tree().root()) {
            self.elements = Told::new();
        }
        // A class that changed nothing drawn still names another element.
        let changed = changed || page.frame_history().last().is_some_and(|r| r.restyled > 0);
        self.elements.stale |= changed;
        self.element.stale |= changed;
        self.cascade.stale |= changed;
        self.motion.stale |= changed;
        if self.what.motion && self.moves.look_at(page, self.what.element) {
            self.motion.stale = true;
        }
        if self.what.frames {
            self.record(page);
        }
        // A page loaded anew has another history.
        if self.what.events && !self.events.as_ref().is_some_and(|e| e.trace.is_for(page)) {
            self.events = Some(Happening::new(page));
        }
        // What the link can't take yet is looked at when it can, as it is then.
        if channel.waiting() > 0 {
            return;
        }
        if self.what.elements && self.elements.due(ELEMENTS_EVERY) {
            let (lines, problems) = (outline::outline(page), outline::problems(page));
            let bytes = message::elements(
                self.number,
                self.what.page,
                &lines,
                &problems,
                page.focused(User::FIRST),
            );
            if self.elements.news(&bytes) {
                channel.push(bytes);
            }
        }
        if let Some(node) = self.what.element.filter(|_| self.element.due(ELEMENT_EVERY)) {
            let details = super::change::details(page, node);
            let bytes = message::element(self.number, self.what.page, Some(node), &details);
            if self.element.news(&bytes) {
                channel.push(bytes);
            }
        }
        if let Some((missed, events)) = self.events.as_mut().and_then(Happening::news) {
            let page = self.what.page;
            channel.push(Tell::Events { page, missed, events }.write(self.number));
        }
        // Of an element that's gone its details say so.
        let there = self.what.element.filter(|&n| page.tree().element(n).is_some());
        match there {
            Some(node) => self.words(page, node, channel),
            None => (self.cascade.stale, self.motion.stale) = (false, false),
        }
    }

    /// Sends the cascade and the motion of `node`.
    fn words(&mut self, page: &Document, node: NodeId, channel: &mut Channel) {
        let (number, page_id) = (self.number, self.what.page);
        if let Some(ask) = self.what.cascade.as_ref().filter(|_| self.cascade.due(WORDS_EVERY)) {
            let (text, links) = cascade::text(page, node, ask);
            let links = links.into_iter().map(|l| (l.node, l.label)).collect();
            let bytes = Tell::Cascade {
                page: page_id,
                node,
                text,
                links,
            }
            .write(number);
            if self.cascade.news(&bytes) {
                channel.push(bytes);
            }
        }
        if self.what.motion && self.motion.due(WORDS_EVERY) {
            let text = self.moves.text(page, node);
            let bytes = Tell::Motion {
                page: page_id,
                node,
                text,
            }
            .write(number);
            if self.motion.news(&bytes) {
                channel.push(bytes);
            }
        }
    }

    fn record(&mut self, page: &mut Document) {
        // What the renderer did with a frame is noted after its update.
        for (report, _) in &mut self.kept {
            if report.record.is_some_and(|r| r.render.is_none())
                && let Some(note) = page
                    .frame_history()
                    .find(|r| r.frame == report.frame)
                    .and_then(|r| r.render)
            {
                report.note_render(page, note);
            }
        }
        let newest = page.frame_history().last().map(|r| r.frame);
        if newest.is_none() || newest == self.last {
            return;
        }
        // A page loaded anew counts from 0 again.
        let last = self.last.filter(|&l| newest.is_some_and(|n| n > l));
        for record in page.frame_history().filter(|r| last.is_none_or(|l| r.frame > l)) {
            self.kept.push_back((FrameReport::of_record(page, record), 0));
        }
        self.last = newest;
        self.since = self.since.saturating_add(1);
        if self.what.costs > 0
            && self.since >= self.what.costs
            && let Some(costs) = self.counter.count(page, 1.0)
        {
            self.since = 0;
            if let Some((last, _)) = self.kept.back_mut() {
                *last = FrameReport::of(page, &costs, CostSource::List, ROWS);
            }
        }
        while self.kept.len() > MOST_KEPT {
            self.kept.pop_front();
            self.missed += 1;
        }
    }

    /// Adds what the renderer did with frame `frame`, learned while the page has no other to tell of.
    pub(super) fn note_render(&mut self, page: &Document, frame: u64, note: crate::document::RenderNote) {
        if let Some((report, _)) = self.kept.iter_mut().find(|(r, _)| r.frame == frame) {
            report.note_render(page, note);
        }
    }

    /// Sends the reports that have what they waited for, when what was sent before is out.
    pub(super) fn send(&mut self, channel: &mut Channel) {
        for (_, waited) in &mut self.kept {
            *waited += 1;
        }
        if channel.waiting() > 0 {
            return;
        }
        let ready = |(report, waited): &(FrameReport, u32)| {
            *waited > PATIENCE || report.record.is_none_or(|r| r.render.is_some())
        };
        let n = self.kept.iter().take(BATCH).take_while(|r| ready(r)).count();
        if n > 0 {
            let reports: Vec<FrameReport> = self.kept.drain(..n).map(|(r, _)| r).collect();
            let missed = std::mem::take(&mut self.missed);
            channel.push(message::frames(self.number, self.what.page, missed, &reports));
        }
    }
}

#[cfg(test)]
mod tests;
