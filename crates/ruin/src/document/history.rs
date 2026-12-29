//! What each recent update did and why: a fixed ring of small records, kept on by default, so a slow frame can
//! be explained after it happened (see [`Document::frame_history`]).

use super::*;
use crate::Change;
use crate::style::Feature;

/// How many updates [`Document::frame_history`] keeps.
pub const HISTORY_CAPACITY: usize = 240;

/// How many restyle causes an update keeps (see [`Document::restyle_causes`]); past it, they're counted.
pub const CAUSE_CAPACITY: usize = 512;

/// How an update turned its changes into display-list commands, cheapest first: what a renderer then had to take
/// in follows from it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PaintPath {
    /// Nothing changed that draws.
    #[default]
    None,
    /// Scroll containers' transforms were rewritten, nothing else.
    Scroll,
    /// Commands were rewritten in place.
    Patch,
    /// Commands were taken out or added in place (rows scrolled in, a background that came on hover).
    Splice,
    /// The list was spliced to a new layout's shape: whole to a renderer, though paint built only what changed.
    Reshape,
    /// The list was built again from the layout as it is, after an update in place was turned down.
    Rebuild,
    /// The whole pipeline ran: styles, layout and paint from scratch.
    Full,
}

impl PaintPath {
    pub fn name(self) -> &'static str {
        match self {
            PaintPath::None => "none",
            PaintPath::Scroll => "scroll",
            PaintPath::Patch => "patch",
            PaintPath::Splice => "splice",
            PaintPath::Reshape => "reshape",
            PaintPath::Rebuild => "rebuild",
            PaintPath::Full => "full",
        }
    }

    pub fn from_name(name: &str) -> Option<PaintPath> {
        [
            PaintPath::None,
            PaintPath::Scroll,
            PaintPath::Patch,
            PaintPath::Splice,
            PaintPath::Reshape,
            PaintPath::Rebuild,
            PaintPath::Full,
        ]
        .into_iter()
        .find(|p| p.name() == name)
    }
}

/// What a renderer did with an update's list, as a host reports it ([`Document::note_render`]): which path its
/// render core took, why it built again if it did, and what it uploaded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderNote {
    /// The core's path (`prepare`, `patch`, `splice`, `rebuilt`, `time`), and the reason it built again.
    pub path: &'static str,
    pub fallback: Option<&'static str>,
    /// When the reason was one command's, that command (an index into the list), and the element it draws for:
    /// [`Document::note_render`] finds the element when it isn't given. A capture file keeps neither.
    pub cmd: Option<u32>,
    pub element: Option<NodeId>,
    /// Bytes written to GPU buffers and textures, and instances the frame draws.
    pub uploaded: u64,
    pub instances: u64,
}

/// One update, as [`Document::frame_history`] keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameRecord {
    /// How many updates came before it, and the clock's time at it.
    pub frame: u64,
    pub time: f64,
    /// Its stages' times. They're measured whenever the history is on, whether or not
    /// [`Document::set_update_timing`] is.
    pub timings: UpdateTimings,
    /// The slowest paint path any of its passes took, and why it fell back to it, if it did.
    pub path: PaintPath,
    pub fallback: Option<Fallback>,
    /// The element it fell back for, when paint could tell one was why: the box drawn again whole that opens a
    /// layer, mask, filter or canvas a renderer can't splice into a list it drew ([`Fallback::LayerSpliced`]).
    pub element: Option<NodeId>,
    /// Elements restyled, boxes and texts laid out again, and elements repainted.
    pub restyled: u32,
    pub relaid: u32,
    pub texts: u32,
    pub repainted: u32,
    /// Restyle requests by cause: classes and attributes changed, states (hover, focus, active), other.
    pub class_causes: u32,
    pub state_causes: u32,
    pub other_causes: u32,
    /// Scroll containers scrolled, and boxes a translate moved.
    pub scrolled: u32,
    pub translated: u32,
    /// The list's commands after it, and how many the update rewrote (all of them for a whole list).
    pub cmds: u32,
    pub changed: u32,
    /// Whether the viewport changed size.
    pub resized: bool,
    /// What the renderer did with it, when the host said ([`Document::note_render`]).
    pub render: Option<RenderNote>,
}

/// Why an element was restyled, as [`Document::restyle_causes`] lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RestyleCause {
    /// A class or attribute changed (a class change is both).
    Class(Atom),
    Attr(Atom),
    Id(Atom),
    /// Hover, focus or active came or went.
    State,
    /// A `@container` query answered otherwise.
    Container,
    /// A list marker's image loaded.
    ImageLoaded,
}

/// The ring and the update being recorded.
pub(crate) struct History {
    pub(crate) on: bool,
    ring: Vec<FrameRecord>,
    /// Where the next record goes, and how many updates were recorded.
    next: usize,
    frames: u64,
    /// The update being recorded.
    pub(crate) pending: FrameRecord,
    /// Why elements were restyled since the last update, in order: kept for one update, then cleared.
    pub(crate) causes: Vec<(NodeId, RestyleCause)>,
    pub(crate) lost_causes: u32,
    /// The last update's, kept for a capture.
    pub(crate) last_causes: Vec<(NodeId, RestyleCause)>,
    /// Elements the update being recorded restyled, laid out again, repainted, and texts laid out again: kept
    /// only while a capture is armed.
    pub(crate) detail: Option<UpdateDetail>,
}

/// What an update touched, element by element: what a capture keeps of the CPU's work.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateDetail {
    pub restyled: Vec<NodeId>,
    pub relaid: Vec<NodeId>,
    pub texts: Vec<NodeId>,
    pub repainted: Vec<NodeId>,
    pub scrolled: Vec<NodeId>,
    pub translated: Vec<NodeId>,
    /// Each pass's path and reason, in order (the update runs another for `@container` queries, focus moves,
    /// carets).
    pub passes: Vec<(PaintPath, Option<Fallback>)>,
}

impl Default for History {
    fn default() -> History {
        History {
            on: true,
            ring: Vec::new(),
            next: 0,
            frames: 0,
            pending: FrameRecord::default(),
            causes: Vec::new(),
            lost_causes: 0,
            last_causes: Vec::new(),
            detail: None,
        }
    }
}

impl History {
    /// Notes a restyle request, if it's on.
    #[inline]
    pub(crate) fn cause(&mut self, node: NodeId, cause: RestyleCause) {
        if !self.on {
            return;
        }
        match cause {
            RestyleCause::State => self.pending.state_causes += 1,
            RestyleCause::Class(_) | RestyleCause::Attr(_) | RestyleCause::Id(_) => self.pending.class_causes += 1,
            _ => self.pending.other_causes += 1,
        }
        if self.causes.len() < CAUSE_CAPACITY {
            self.causes.push((node, cause));
        } else {
            self.lost_causes += 1;
        }
    }

    /// Notes the path a pass took, keeping the slowest of the update's.
    pub(crate) fn path(&mut self, path: PaintPath, fallback: Option<Fallback>) {
        self.path_for(path, fallback, None);
    }

    /// Notes the path a pass took and the element it fell back for, if one was why, keeping the slowest of the
    /// update's.
    pub(crate) fn path_for(&mut self, path: PaintPath, fallback: Option<Fallback>, element: Option<NodeId>) {
        if path > self.pending.path || (path == self.pending.path && self.pending.fallback.is_none()) {
            self.pending.path = path;
            self.pending.fallback = fallback;
            self.pending.element = element;
        }
        if let Some(d) = &mut self.detail {
            d.passes.push((path, fallback));
        }
    }

    /// Ends the update being recorded: into the ring it goes (allocated once, the first time).
    pub(crate) fn finish(&mut self, time: f64, cmds: usize) {
        let mut record = std::mem::take(&mut self.pending);
        record.frame = self.frames;
        record.time = time;
        record.cmds = cmds as u32;
        self.frames += 1;
        if self.ring.capacity() == 0 {
            self.ring.reserve_exact(HISTORY_CAPACITY);
        }
        if self.ring.len() < HISTORY_CAPACITY {
            self.ring.push(record);
        } else {
            self.ring[self.next] = record;
        }
        self.next = (self.next + 1) % HISTORY_CAPACITY;
        std::mem::swap(&mut self.causes, &mut self.last_causes);
        self.causes.clear();
        self.lost_causes = 0;
    }

    /// The records, oldest first.
    pub(crate) fn records(&self) -> impl Iterator<Item = &FrameRecord> {
        let (newer, older) = self.ring.split_at(if self.ring.len() < HISTORY_CAPACITY {
            0
        } else {
            self.next
        });
        older.iter().chain(newer)
    }
}

impl Document {
    /// Turns the frame history on or off; it's on until turned off. On, each update reads the clock a few times
    /// a pass (as [`Document::set_update_timing`] does), notes its paint path and counts, and writes one
    /// [`FrameRecord`] into a ring of [`HISTORY_CAPACITY`] allocated once: nothing is allocated per frame.
    pub fn set_frame_history(&mut self, on: bool) -> Change {
        Change::set(&mut self.history.on, on)
    }

    /// Whether updates are recorded: see [`Document::set_frame_history`].
    pub fn frame_history_on(&self) -> bool {
        self.history.on
    }

    /// The last updates, up to [`HISTORY_CAPACITY`], oldest first: what each spent in each stage, which paint
    /// path it took and why it fell back to it, and how much it touched.
    ///
    /// ```
    /// use ruin::document::{Document, PaintPath, Viewport};
    ///
    /// let html = r#"<style>.on { color: teal }</style><body><p id="p">Hello</p></body>"#;
    /// let mut doc = Document::from_html("page.html", html);
    /// let viewport = Viewport { width: 320.0, height: 200.0, auto_height: false };
    /// doc.update(viewport);
    /// let p = doc.element_by_id("p").unwrap();
    /// doc.set_class(p, "on", true);
    /// doc.update(viewport);
    /// let last = doc.frame_history().last().unwrap();
    /// assert_eq!(last.path, PaintPath::Patch);
    /// assert_eq!(last.restyled, 1);
    /// ```
    pub fn frame_history(&self) -> impl Iterator<Item = &FrameRecord> {
        self.history.records()
    }

    /// Notes what the renderer did with the last update's list (see [`RenderNote`]): hosts call it after
    /// uploading, so [`Document::frame_history`] has the GPU side's path too.
    pub fn note_render(&mut self, mut note: RenderNote) {
        if !self.history.on || self.history.ring.is_empty() {
            return;
        }
        if note.element.is_none()
            && let Some(cmd) = note.cmd
        {
            note.element = self.command_owner(cmd as usize);
        }
        let last = (self.history.next + HISTORY_CAPACITY - 1) % HISTORY_CAPACITY;
        if let Some(r) = self.history.ring.get_mut(last) {
            r.render = Some(note);
        }
    }

    /// [`Document::note_render`] for a renderer on another thread, which says what it did with update `frame` after
    /// the page may have moved on. Returns the note as the history has it, with its element found while the page's
    /// list still has that update's commands where they were; `None` when the history no longer has the update.
    pub fn note_render_of(&mut self, frame: u64, mut note: RenderNote) -> Option<RenderNote> {
        let in_place = |p: PaintPath| matches!(p, PaintPath::None | PaintPath::Scroll | PaintPath::Patch);
        let same_commands = self.history.records().all(|r| r.frame <= frame || in_place(r.path));
        if note.element.is_none() && same_commands {
            note.element = note.cmd.and_then(|c| self.command_owner(c as usize));
        }
        let record = self.history.ring.iter_mut().find(|r| r.frame == frame)?;
        record.render = Some(note);
        Some(note)
    }

    /// Notes how long the last update took as the host measured it, for [`Document::frame_history`] to have it
    /// where the document can't read a clock itself (in a web page its updates' times are otherwise zero). Its
    /// stages' times stay as they were.
    pub fn note_update_time(&mut self, total: std::time::Duration) {
        if !self.history.on || self.history.ring.is_empty() {
            return;
        }
        let last = (self.history.next + HISTORY_CAPACITY - 1) % HISTORY_CAPACITY;
        if let Some(r) = self.history.ring.get_mut(last) {
            r.timings.total = total;
        }
    }

    /// Why elements were restyled in the last update, in the order asked: up to [`CAUSE_CAPACITY`].
    pub fn restyle_causes(&self) -> &[(NodeId, RestyleCause)] {
        &self.history.last_causes
    }

    /// Records what the next updates touch, element by element, until [`Document::take_update_detail`].
    pub fn record_update_detail(&mut self) {
        self.history.detail = Some(UpdateDetail::default());
    }

    /// What the updates since [`Document::record_update_detail`] touched, and stops recording it.
    pub fn take_update_detail(&mut self) -> Option<UpdateDetail> {
        self.history.detail.take()
    }

    /// Notes what an update pass was asked to do, from its lists before it runs: scrolls and translates.
    pub(crate) fn note_asked(&mut self, work: &UpdateWork) {
        if !self.history.on {
            return;
        }
        let p = &mut self.history.pending;
        p.scrolled += work.scrolled.len() as u32;
        p.translated += work.translated.len() as u32;
        if let Some(d) = &mut self.history.detail {
            d.scrolled.extend_from_slice(&work.scrolled);
            d.translated.extend_from_slice(&work.translated);
        }
    }

    /// Notes what an update pass did, from its lists after it ran and what it changed in the list.
    pub(crate) fn note_done(&mut self, work: &UpdateWork, damage: &Damage) {
        if !self.history.on {
            return;
        }
        let cmds = self.current.as_ref().map_or(0, |f| f.0.display_list.cmds.len());
        let changed = match damage {
            Damage::None => 0,
            Damage::Paint(ranges) => ranges.iter().map(|r| r.len()).sum(),
            Damage::Splice(s) => s.added().iter().chain(s.changed()).map(|r| r.len()).sum(),
            Damage::Full => cmds,
        };
        let p = &mut self.history.pending;
        p.restyled += work.changes.len() as u32;
        p.relaid += work.moved.len() as u32;
        p.texts += work.texts.len() as u32;
        p.repainted += work.nodes.len() as u32;
        p.changed += changed as u32;
        if let Some(d) = &mut self.history.detail {
            d.restyled.extend(work.changes.iter().map(|c| c.node));
            d.relaid.extend_from_slice(&work.moved);
            if let Some((frame, _)) = &self.current {
                d.texts.extend(
                    work.texts
                        .iter()
                        .filter_map(|&t| frame.layout.texts.get(t).map(|t| t.owner)),
                );
            }
            d.repainted.extend_from_slice(&work.nodes);
        }
    }
}

impl From<Feature> for RestyleCause {
    fn from(f: Feature) -> RestyleCause {
        match f {
            Feature::Class(a) => RestyleCause::Class(a),
            Feature::Id(a) => RestyleCause::Id(a),
            Feature::Attr(a) => RestyleCause::Attr(a),
            Feature::State => RestyleCause::State,
        }
    }
}

impl RestyleCause {
    /// What it was, in words: `class .open`, `attribute [disabled]`, `hover, focus or active`.
    pub fn describe(self, atoms: &Atoms) -> String {
        match self {
            RestyleCause::Class(a) => format!("class .{} changed", atoms.name(a)),
            RestyleCause::Attr(a) => format!("attribute [{}] changed", atoms.name(a)),
            RestyleCause::Id(a) => format!("id #{} changed", atoms.name(a)),
            RestyleCause::State => "hover, focus or active changed".into(),
            RestyleCause::Container => "a @container query answered otherwise".into(),
            RestyleCause::ImageLoaded => "its list marker's image loaded".into(),
        }
    }
}
