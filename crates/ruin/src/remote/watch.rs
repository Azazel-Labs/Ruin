//! What a viewer keeps an eye on in a page ([`Watch`]), and the device's side of it: each frame it sends what's new,
//! and no more than the link takes.

use std::collections::VecDeque;
use std::time::Duration;

use crate::document::{Document, HISTORY_CAPACITY, NodeId, User};
use crate::outline;
use crate::render::{FrameCosts, FrameReport, RenderCore};

use super::message;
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
}

/// A [`Watch`] on the device.
pub(super) struct Watching {
    pub(super) number: u32,
    pub(super) what: Watch,
    /// The update last seen, and the frames since the last whose costs were counted.
    last: Option<u64>,
    since: u32,
    core: Option<Box<RenderCore>>,
    /// Reports to send, oldest first, each with the polls it waited; and how many were dropped since the last sent, the
    /// link being too slow.
    kept: VecDeque<(FrameReport, u32)>,
    missed: u32,
    elements: Told,
    element: Told,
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
                last: None,
                since: 0,
                core: None,
                kept: VecDeque::new(),
                missed: 0,
                elements: Told::new(),
                element: Told::new(),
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
            watching.core = None;
        }
        if !what.elements || !watching.what.elements {
            watching.elements = Told::new();
        }
        if what.element != watching.what.element {
            watching.element = Told::new();
        }
        watching.number = number;
        watching.what = what;
        watching
    }

    /// Whether it needs the page's next frame: an app that draws only when something changes makes one for it.
    pub(super) fn wants_frame(&self) -> bool {
        (self.what.elements && self.elements.due(ELEMENTS_EVERY))
            || (self.what.element.is_some() && self.element.due(ELEMENT_EVERY))
            || (self.what.costs > 0 && self.since == u32::MAX)
    }

    /// Takes in `page`'s update, which `changed` it or not.
    pub(super) fn follow(&mut self, page: &mut Document, changed: bool, channel: &mut Channel) {
        // A class that changed nothing drawn still names another element.
        let changed = changed || page.frame_history().last().is_some_and(|r| r.restyled > 0);
        self.elements.stale |= changed;
        self.element.stale |= changed;
        if self.what.frames {
            self.record(page);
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
            && let Some(frame) = page.current()
        {
            profiling::scope!("ruin remote costs");
            self.since = 0;
            let list = frame.display_list.clone();
            let core = self.core.get_or_insert_with(|| Box::new(RenderCore::new(8192)));
            let costs = FrameCosts::of_list_with(core, &list, page.engine_mut());
            if let Some((last, _)) = self.kept.back_mut() {
                *last = FrameReport::of(page, &costs, false, ROWS);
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
