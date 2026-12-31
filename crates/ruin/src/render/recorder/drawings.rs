//! What a recorder keeps to draw its frames from ([`Drawings`]): each one's display list, shared by the frames after it
//! that changed nothing, up to a limit in bytes.

use std::collections::VecDeque;
use std::collections::hash_map::Entry;
use std::mem::size_of;
use std::ops::Range;
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::sync::{Arc, Weak};
use std::time::Duration;

use super::FrameReport;
use super::kept::{Drawn, Keeper, KeptFrame};
use crate::Change;
use crate::document::{
    CapturedElement, Document, NodeId, PageCapture, PaintPath, RecordedFrame, RestyleCause, Viewport,
};
use crate::hash::FastMap;
use crate::image::Image;
use crate::paint::{Cmd, DisplayList};
use crate::text::GlyphFont;

/// The drawings of a recorder's frames, in step with its reports.
#[derive(Clone, Debug)]
pub(super) struct Drawings {
    limit: usize,
    /// What an opened file's frames drew: the first frames, before any recorded since. They don't count against the limit.
    opened: VecDeque<Option<KeptFrame>>,
    /// What the frames recorded here drew: nothing for a file's.
    frames: VecDeque<Option<Held>>,
    /// The page's update last taken, and the page's own number ([`Document::picture`]).
    last: Option<(u64, u64)>,
    /// What the frames held take, but for pictures.
    bytes: usize,
    /// The elements that frames held draw, as they were when first drawn: one may be gone when its frame is opened.
    names: FastMap<(u64, NodeId), Named>,
    /// Each page's fonts, as many as its lists held need: with them, a recording is saved without the page.
    fonts: FastMap<u64, Vec<GlyphFont>>,
    /// Why elements were restyled, in words, as only the page knows the names in them.
    words: FastMap<(u64, RestyleCause), Arc<str>>,
    /// Outlines by where they are, with how many commands held draw each: a page's lists share them.
    paths: FastMap<usize, (u32, usize)>,
    /// Pictures, likewise. They count against the limit only once nothing else has them.
    images: FastMap<usize, (u32, Weak<Image>)>,
}

// A list may hold a picture or an effect that the host draws itself, of which Rust can't tell that a panic leaves it
// whole. Only [`Drawings::capture`] runs one, and it takes the page by `&mut`, which whoever catches the panic has to
// vouch for already. Nothing here changes behind a `&`.
impl UnwindSafe for Drawings {}
impl RefUnwindSafe for Drawings {}

/// A frame's drawing: the list it shares, at its own time.
#[derive(Clone, Debug)]
struct Held {
    drawing: Arc<Drawing>,
    time: f64,
    causes: Box<[(NodeId, Arc<str>)]>,
}

#[derive(Debug)]
struct Drawing {
    page: u64,
    viewport: Viewport,
    list: DisplayList,
    owners: Vec<Option<NodeId>>,
}

#[derive(Clone, Debug)]
struct Named {
    refs: u32,
    element: CapturedElement,
}

/// How much a frame is worth keeping: one built again before any that wasn't, then the slowest update.
type Worth = (bool, Duration);

fn worth(report: &FrameReport) -> Worth {
    let took = report.record.map_or(Duration::ZERO, |r| r.timings.total);
    (report.rebuilt.is_some(), took)
}

/// What a list and its commands' elements take by themselves, without what the list shares.
fn list_bytes(list: &DisplayList) -> usize {
    list.cmds.len() * (size_of::<Cmd>() + size_of::<Option<NodeId>>())
        + size_of_val(list.glyphs.as_slice())
        + size_of_val(list.tracks.as_slice())
        + size_of_val(list.animated.as_slice())
}

fn name_bytes(e: &CapturedElement) -> usize {
    size_of::<Named>() + e.label.len() + e.path.len() + e.site.as_ref().map_or(0, String::len)
}

/// The owners of a list's commands, one for each run of commands of the same element.
fn owner_runs(owners: &[Option<NodeId>]) -> impl Iterator<Item = NodeId> {
    owners.chunk_by(|a, b| a == b).filter_map(|run| run[0])
}

impl Drawings {
    pub(super) fn new(limit: usize) -> Drawings {
        Drawings {
            limit,
            opened: VecDeque::new(),
            frames: VecDeque::new(),
            last: None,
            bytes: 0,
            names: FastMap::default(),
            fonts: FastMap::default(),
            words: FastMap::default(),
            paths: FastMap::default(),
            images: FastMap::default(),
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Drawings::new(self.limit);
    }

    /// Lets go of what it has and holds a file's frames.
    pub(super) fn open(&mut self, frames: Vec<Option<KeptFrame>>) {
        self.clear();
        self.frames.resize(frames.len(), None);
        self.opened = frames.into();
    }

    /// What its frames drew, by value, for a file. Given the page, its elements have what styles them now.
    pub(super) fn kept(&self, page: Option<&Document>) -> Vec<Option<KeptFrame>> {
        profiling::scope!("ruin keep recording");
        let mut out: Vec<_> = self.opened.iter().cloned().collect();
        out.resize(self.frames.len(), None);
        let mut pages: Vec<u64> = Vec::new();
        for held in self.frames.iter().flatten() {
            if !pages.contains(&held.drawing.page) {
                pages.push(held.drawing.page);
            }
        }
        for id in pages {
            let mut keeper = Keeper::new(self.fonts.get(&id).map_or(&[], Vec::as_slice));
            let name = |n| self.names.get(&(id, n)).map(|n| n.element.clone());
            let mut numbers = Vec::new();
            for (i, held) in self.frames.iter().enumerate() {
                let Some(held) = held.as_ref().filter(|h| h.drawing.page == id) else {
                    continue;
                };
                let frame = Drawn {
                    viewport: held.drawing.viewport,
                    list: &held.drawing.list,
                    time: held.time,
                    owners: &held.drawing.owners,
                    causes: &held.causes,
                };
                numbers.push((i, keeper.add(frame, &name)));
            }
            let mut kept = keeper.finish();
            if let Some(page) = page.filter(|p| p.picture().0 == id)
                && let (elements, Some(viewport)) = kept.elements_mut()
            {
                page.declarations(elements, viewport);
            }
            let kept = Arc::new(kept);
            for (i, k) in numbers {
                out[i] = Some((kept.clone(), k));
            }
        }
        out
    }

    pub(super) fn set_limit(&mut self, limit: usize, reports: &VecDeque<FrameReport>) -> Change {
        let change = Change::set(&mut self.limit, limit);
        self.fit(reports);
        change
    }

    pub(super) fn has(&self, i: usize) -> bool {
        self.frames.get(i).is_some_and(Option::is_some) || self.opened.get(i).is_some_and(Option::is_some)
    }

    /// What its frames' drawings take, in bytes: their lists, elements and outlines, and the pictures nothing else has.
    pub(super) fn bytes(&self) -> usize {
        let pictures = self.images.values().filter_map(|(refs, image)| {
            let image = image.upgrade()?;
            // The one just made to look at it, and the commands' own.
            let only_here = Arc::strong_count(&image) <= *refs as usize + 1;
            (only_here && image.has_cpu_pixels()).then(|| image.width() as usize * image.height() as usize * 4)
        });
        self.bytes + pictures.sum::<usize>()
    }

    /// Lets go of the oldest frame.
    pub(super) fn pop_front(&mut self) {
        self.opened.pop_front();
        if let Some(Some(held)) = self.frames.pop_front() {
            self.release(held);
        }
    }

    /// Adds a frame that has no page to draw it from.
    pub(super) fn push_none(&mut self) {
        self.last = None;
        self.frames.push_back(None);
    }

    /// Adds `page`'s live frame, the one the last of `reports` is of.
    pub(super) fn push(&mut self, page: &Document, reports: &VecDeque<FrameReport>) {
        let before = self.last.take();
        let held = reports
            .back()
            .and_then(|report| self.hold(page, report, before, reports));
        self.frames.push_back(held);
        debug_assert_eq!(self.frames.len(), reports.len());
        self.fit(reports);
    }

    fn hold(
        &mut self,
        page: &Document,
        report: &FrameReport,
        before: Option<(u64, u64)>,
        reports: &VecDeque<FrameReport>,
    ) -> Option<Held> {
        let record = report.record.as_ref()?;
        let current = page.current()?;
        let list = &current.display_list;
        let id = page.picture().0;
        self.last = Some((id, record.frame));
        if self.limit == 0 {
            return None;
        }
        // A frame that changed nothing draws what the one before did, when that one was seen. An update that starts a
        // transition nothing drawn has yet says that it changed nothing, too.
        let same = |held: &Held| {
            let was = &held.drawing.list;
            before == Some((id, record.frame.wrapping_sub(1)))
                && record.path == PaintPath::None
                && held.drawing.viewport == current.viewport
                && was.cmds.len() == list.cmds.len()
                && was.tracks == list.tracks
                && was.animated == list.animated
        };
        let shared = self.frames.back().and_then(Option::as_ref).filter(|h| same(h));
        let drawing = match shared.map(|h| h.drawing.clone()) {
            Some(drawing) => drawing,
            None => {
                let size = list_bytes(list);
                // One that would be the first to go isn't copied: a page too big for the limit pays for its slow
                // frames alone.
                let full = self.bytes().saturating_add(size) > self.limit;
                if size > self.limit || full && self.least(reports).is_some_and(|(least, _)| worth(report) < least) {
                    return None;
                }
                self.copy(page, id, current.viewport, list)
            }
        };
        let causes: Box<[_]> = page
            .restyle_causes()
            .iter()
            .filter(|&&(n, _)| page.tree().get(n).is_some())
            .map(|&(n, cause)| {
                let words = self.words.entry((id, cause));
                let words = words.or_insert_with(|| page.cause_in_words(cause).into());
                (n, words.clone())
            })
            .collect();
        for &(node, _) in &causes {
            self.name(page, id, node);
        }
        self.bytes += size_of_val(&*causes);
        Some(Held {
            drawing,
            time: list.time,
            causes,
        })
    }

    /// Copies the live list and notes the elements that its commands draw for.
    fn copy(&mut self, page: &Document, id: u64, viewport: Viewport, list: &DisplayList) -> Arc<Drawing> {
        profiling::scope!("ruin record drawing");
        let mut owners = page.command_owners();
        for owner in &mut owners {
            *owner = owner.filter(|&n| page.tree().get(n).is_some());
        }
        for node in owner_runs(&owners) {
            self.name(page, id, node);
        }
        let fonts = self.fonts.entry(id).or_default();
        fonts.extend_from_slice(page.glyph_fonts().get(fonts.len()..).unwrap_or_default());
        for cmd in &list.cmds {
            match cmd {
                Cmd::Path { path, .. } => {
                    let bytes = size_of_val(path.segs());
                    let (refs, _) = self.paths.entry(Arc::as_ptr(path) as usize).or_insert_with(|| {
                        self.bytes += bytes;
                        (0, bytes)
                    });
                    *refs += 1;
                }
                Cmd::Image { image, .. } => {
                    let at = Arc::as_ptr(image) as usize;
                    self.images.entry(at).or_insert_with(|| (0, Arc::downgrade(image))).0 += 1;
                }
                _ => {}
            }
        }
        self.bytes += list_bytes(list);
        Arc::new(Drawing {
            page: id,
            viewport,
            list: list.clone(),
            owners,
        })
    }

    fn name(&mut self, page: &Document, id: u64, node: NodeId) {
        let named = self.names.entry((id, node)).or_insert_with(|| {
            let element = page.name_element(node);
            self.bytes += name_bytes(&element);
            Named { refs: 0, element }
        });
        named.refs += 1;
    }

    fn unname(&mut self, id: u64, node: NodeId) {
        if let Entry::Occupied(mut e) = self.names.entry((id, node)) {
            e.get_mut().refs -= 1;
            if e.get().refs == 0 {
                self.bytes -= name_bytes(&e.remove().element);
            }
        }
    }

    /// Lets go of a frame's drawing, and of its list if it was the last with it.
    fn release(&mut self, held: Held) {
        let Held { drawing, causes, .. } = held;
        self.bytes -= size_of_val(&*causes);
        for &(node, _) in &causes {
            self.unname(drawing.page, node);
        }
        // Frames that share a list follow each other.
        let shared = |h: &Option<Held>| h.as_ref().is_some_and(|h| Arc::ptr_eq(&h.drawing, &drawing));
        if self.frames.iter().any(shared) {
            return;
        }
        self.bytes -= list_bytes(&drawing.list);
        for node in owner_runs(&drawing.owners) {
            self.unname(drawing.page, node);
        }
        for cmd in &drawing.list.cmds {
            match cmd {
                Cmd::Path { path, .. } => {
                    if let Entry::Occupied(mut e) = self.paths.entry(Arc::as_ptr(path) as usize) {
                        e.get_mut().0 -= 1;
                        if e.get().0 == 0 {
                            self.bytes -= e.remove().1;
                        }
                    }
                }
                Cmd::Image { image, .. } => {
                    if let Entry::Occupied(mut e) = self.images.entry(Arc::as_ptr(image) as usize) {
                        e.get_mut().0 -= 1;
                        if e.get().0 == 0 {
                            e.remove();
                        }
                    }
                }
                _ => {}
            }
        }
        if !self.frames.iter().flatten().any(|h| h.drawing.page == drawing.page) {
            self.fonts.remove(&drawing.page);
            self.words.retain(|(page, _), _| *page != drawing.page);
        }
    }

    /// The frames that share the list least worth keeping (the oldest of several as little), and how much it's worth:
    /// as much as the best of them.
    fn least(&self, reports: &VecDeque<FrameReport>) -> Option<(Worth, Range<usize>)> {
        let list = |i: usize| self.frames[i].as_ref().map(|h| Arc::as_ptr(&h.drawing));
        let mut least: Option<(Worth, Range<usize>)> = None;
        let mut i = 0;
        while i < self.frames.len() {
            let from = i;
            let drawing = list(i);
            while i < self.frames.len() && list(i) == drawing {
                i += 1;
            }
            let Some(best) = reports.range(from..i).map(worth).max().filter(|_| drawing.is_some()) else {
                continue;
            };
            if least.as_ref().is_none_or(|(w, _)| best < *w) {
                least = Some((best, from..i));
            }
        }
        least
    }

    /// Lets go of the drawings least worth keeping until the rest are within the limit.
    fn fit(&mut self, reports: &VecDeque<FrameReport>) {
        // An empty page's drawing takes nothing, and a limit of 0 still keeps none.
        while self.limit == 0 || self.bytes() > self.limit {
            let Some((_, frames)) = self.least(reports) else {
                return;
            };
            for i in frames {
                if let Some(held) = self.frames[i].take() {
                    self.release(held);
                }
            }
        }
    }

    /// Frame `i` as [`Document::capture_page`] would have captured it, but for what
    /// [`FrameRecorder::capture`](super::FrameRecorder::capture) says isn't kept.
    pub(super) fn capture(
        &self,
        i: usize,
        reports: &VecDeque<FrameReport>,
        page: &mut Document,
        scale: f32,
    ) -> Option<PageCapture> {
        let history = reports.iter().take(i + 1).filter_map(|r| r.record).collect();
        if let Some(Some((kept, k))) = self.opened.get(i) {
            return kept.capture(*k, scale, history);
        }
        let held = self.frames.get(i)?.as_ref()?;
        let drawing = &held.drawing;
        // Its fonts are numbers in the page's own text engine.
        if page.picture().0 != drawing.page {
            return None;
        }
        Some(page.capture_recorded(RecordedFrame {
            viewport: drawing.viewport,
            list: &drawing.list,
            time: held.time,
            scale,
            owners: &drawing.owners,
            causes: &held.causes,
            history,
            name: &|n| self.names.get(&(drawing.page, n)).map(|n| n.element.clone()),
        }))
    }
}

#[cfg(test)]
mod tests;
