//! Frame recordings: the reports of a page's last frames ([`FrameReport`]), kept in a ring while recording
//! ([`FrameRecorder`]), to step back through one frame at a time after a hitch, and kept in a file
//! ([`Recording`]).

mod drawings;
mod kept;

use drawings::Drawings;
use kept::{Kept, KeptFrame};
use std::collections::VecDeque;
use std::sync::Arc;

use super::*;
use crate::Change;
use crate::document::{
    CapturedDeclaration, CapturedElement, Document, Fallback, NodeId, PageCapture, PaintPath, Toward,
};
use crate::paint::capture::{CaptureError, Reader, Writer};

/// What a recording file starts with, and the version of its form this writes: it reads those from 2 on. It's a `.ruincap` as a
/// frame capture is: [`capture::CaptureFile`] opens either.
pub const RECORDING_MAGIC: [u8; 8] = *b"RUIN-REC";
pub const RECORDING_VERSION: u32 = 3;

/// The frames a recorder keeps unless told otherwise: four seconds at 60 frames a second.
pub const RECORDED_FRAMES: usize = 240;

/// The bytes a recorder's drawings may take unless told otherwise ([`FrameRecorder::set_drawing_limit`]): 32 MB.
pub const RECORDED_DRAWINGS: usize = 32 << 20;

/// The reports of a page's last frames, kept while recording: the newest [`FrameRecorder::capacity`] of them, the
/// oldest let go as new ones come. Off, it counts nothing: a host asks [`FrameRecorder::wants`] once a frame and
/// counts the frame's costs only when it says so.
///
/// It keeps what each frame drew too, so that any of them opens as a capture does ([`FrameRecorder::capture`]).
///
/// ```
/// use ruin::document::{Document, Viewport};
/// use ruin::render::{CostSource, FrameCosts, FrameRecorder};
///
/// let mut doc = Document::from_html("page.html", r#"<body><p id="p">Hello</p></body>"#);
/// let viewport = Viewport { width: 128.0, height: 64.0, auto_height: false };
/// let mut recorder = FrameRecorder::new(2);
/// recorder.start();
/// for _ in 0..3 {
///     doc.update(viewport);
///     if recorder.wants(&doc) {
///         let list = doc.current().unwrap().display_list.clone();
///         let costs = FrameCosts::of_list(&list, doc.engine_mut());
///         recorder.record(&doc, &costs, CostSource::List, 10);
///     }
///     // Asked again for the same frame, it doesn't want it.
///     assert!(!recorder.wants(&doc));
/// }
/// // The last two frames are kept.
/// let frames: Vec<u64> = recorder.frames().iter().map(|r| r.frame).collect();
/// assert_eq!(frames, [1, 2]);
/// ```
#[derive(Clone, Debug)]
pub struct FrameRecorder {
    frames: VecDeque<FrameReport>,
    drawings: Drawings,
    capacity: usize,
    on: bool,
    /// The page's update last recorded.
    last: Option<u64>,
}

impl Default for FrameRecorder {
    fn default() -> FrameRecorder {
        FrameRecorder::new(RECORDED_FRAMES)
    }
}

impl FrameRecorder {
    /// A recorder, off, that keeps the last `capacity` frames (at least one) once started.
    pub fn new(capacity: usize) -> FrameRecorder {
        FrameRecorder {
            frames: VecDeque::new(),
            drawings: Drawings::new(RECORDED_DRAWINGS),
            capacity: capacity.max(1),
            on: false,
            last: None,
        }
    }

    /// Starts a new recording, letting go of the frames of the last.
    pub fn start(&mut self) {
        self.frames.clear();
        self.drawings.clear();
        self.last = None;
        self.on = true;
    }

    /// Records again after the frames it has, as it was before it stopped.
    pub fn resume(&mut self) {
        self.on = true;
    }

    /// Stops recording, keeping the frames recorded.
    pub fn stop(&mut self) {
        self.on = false;
    }

    pub fn is_recording(&self) -> bool {
        self.on
    }

    /// How many frames it keeps.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Keeps the last `capacity` frames (at least one) from now on, letting go of older ones it has.
    pub fn set_capacity(&mut self, capacity: usize) -> Change {
        let change = Change::set(&mut self.capacity, capacity.max(1));
        while self.frames.len() > self.capacity {
            self.pop_front();
        }
        change
    }

    fn pop_front(&mut self) {
        self.frames.pop_front();
        self.drawings.pop_front();
    }

    /// Lets the drawings it keeps take up to `bytes`, [`RECORDED_DRAWINGS`] unless told otherwise: 0 keeps none. Past
    /// it, the frames whose updates were quickest lose theirs first, and those built again last. Every frame keeps its
    /// report. Says whether that's another limit than it had.
    pub fn set_drawing_limit(&mut self, bytes: usize) -> Change {
        self.drawings.set_limit(bytes, &self.frames)
    }

    /// Whether `page`'s last update is one to record: it's recording, and hasn't recorded that update. Without the
    /// page's frame history ([`Document::set_frame_history`]) it records nothing, as it can't tell its frames
    /// apart.
    pub fn wants(&self, page: &Document) -> bool {
        self.on && page.frame_history().last().is_some_and(|r| self.last != Some(r.frame))
    }

    /// Records `page`'s last update, with `costs` counted for it (`from` saying how),
    /// keeping its `elements` costliest, if it [`FrameRecorder::wants`] it. Returns whether it did.
    pub fn record(&mut self, page: &Document, costs: &FrameCosts, from: CostSource, elements: usize) -> bool {
        let wanted = self.wants(page);
        if wanted {
            self.push_drawn(page, FrameReport::of(page, costs, from, elements));
        }
        wanted
    }

    /// Keeps `report` as the newest frame, letting go of the oldest past [`FrameRecorder::capacity`]. Nothing
    /// when it isn't recording. The frame has no drawing: [`FrameRecorder::record`] keeps one.
    pub fn push(&mut self, report: FrameReport) {
        if self.push_report(report) {
            self.drawings.push_none();
        }
    }

    /// [`FrameRecorder::push`] of a report of `page`'s live frame, with what it drew.
    pub(crate) fn push_drawn(&mut self, page: &Document, report: FrameReport) {
        if self.push_report(report) {
            self.drawings.push(page, &self.frames);
        }
    }

    fn push_report(&mut self, report: FrameReport) -> bool {
        if self.on {
            self.last = Some(report.frame);
            while self.frames.len() >= self.capacity {
                self.pop_front();
            }
            self.frames.push_back(report);
        }
        self.on
    }

    /// The frames recorded, oldest first.
    pub fn frames(&self) -> &VecDeque<FrameReport> {
        &self.frames
    }

    /// The report of the page's update `frame`, to fill in what's learned of it after it was recorded: what a
    /// renderer on another thread did with it, say.
    pub fn frame_mut(&mut self, frame: u64) -> Option<&mut FrameReport> {
        self.frames.iter_mut().find(|r| r.frame == frame)
    }

    /// The frame recorded as the page's update `frame`, as an index into [`FrameRecorder::frames`].
    pub fn position(&self, frame: u64) -> Option<usize> {
        self.frames.iter().position(|r| r.frame == frame)
    }

    /// Whether [`FrameRecorder::capture`] can open frame `i` (an index into [`FrameRecorder::frames`]).
    pub fn has_drawing(&self, i: usize) -> bool {
        self.drawings.has(i)
    }

    /// Opens frame `i` (an index into [`FrameRecorder::frames`]) as [`capture::FrameCapture::current`] would have
    /// captured it then, its list drawn at `scale`: what it drew, step by step, and for which elements. `page` is the
    /// page recorded, which may have moved on; a file's frame ([`FrameRecorder::open`]) needs nothing of it. `None` when the
    /// frame has no drawing: it was let go of ([`FrameRecorder::set_drawing_limit`]), or `page` is another page.
    ///
    /// Elements are named as they were when first drawn, those the page no longer has too. Their declarations are as
    /// the page has them now, and an element that's gone has none. What the update touched
    /// ([`PageCapture::detail`](crate::document::PageCapture::detail)) isn't kept, nor what a host drew itself
    /// ([`Cmd::Host`](crate::paint::Cmd::Host)), as in any capture.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::render::{CostSource, FrameCosts, FrameRecorder};
    ///
    /// let mut doc = Document::from_html("page.html", r#"<body><p id="p">Hello</p></body>"#);
    /// let viewport = Viewport { width: 128.0, height: 64.0, auto_height: false };
    /// let mut recorder = FrameRecorder::default();
    /// recorder.start();
    /// let p = doc.element_by_id("p").unwrap();
    /// for text in ["One", "Two"] {
    ///     doc.set_text(p, text);
    ///     doc.update(viewport);
    ///     recorder.record(&doc, &FrameCosts::default(), CostSource::List, 0);
    /// }
    /// let (one, two) = (recorder.capture(0, &mut doc, 1.0).unwrap(), recorder.capture(1, &mut doc, 1.0).unwrap());
    /// assert_ne!(one.render().pixels, two.render().pixels);
    /// assert!(one.page.elements.iter().any(|e| e.label == "p#p"));
    /// ```
    pub fn capture(&self, i: usize, page: &mut Document, scale: f32) -> Option<capture::FrameCapture> {
        let page = self.capture_page(i, page, scale)?;
        Some(capture::FrameCapture::of_page(page))
    }

    /// [`FrameRecorder::capture`] without the renderer's side.
    pub(crate) fn capture_page(&self, i: usize, page: &mut Document, scale: f32) -> Option<PageCapture> {
        self.drawings.capture(i, &self.frames, page, scale)
    }

    /// The frame `by` frames on from frame `at` (an index into [`FrameRecorder::frames`]; `None`, the live
    /// frame, steps back from past the newest), stopping at the first and the last; `None` with nothing
    /// recorded.
    pub fn step(&self, at: Option<usize>, by: isize) -> Option<usize> {
        let last = self.frames.len().checked_sub(1)?;
        let from = at.map_or(last as isize + 1, |a| a.min(last) as isize);
        Some((from + by).clamp(0, last as isize) as usize)
    }

    /// The nearest frame before frame `at` (or after it) that was built again: a hitch. `None` past the
    /// last one. From the live frame (`at` `None`), back from the newest.
    pub fn step_rebuilt(&self, at: Option<usize>, toward: Toward) -> Option<usize> {
        let forward = toward == Toward::Next;
        let n = self.frames.len();
        let rebuilt = |i: &usize| self.frames[*i].rebuilt.is_some();
        match (at, forward) {
            (None, true) => None,
            (None, false) => (0..n).rev().find(rebuilt),
            (Some(a), true) => (a + 1..n).find(rebuilt),
            (Some(a), false) => (0..a.min(n)).rev().find(rebuilt),
        }
    }

    /// What a frame strip says of frame `i` (an index into [`FrameRecorder::frames`]): its update, what the update took, how long after the frame
    /// before it came, and why it was built again.
    pub fn describe(&self, i: usize) -> String {
        let frames = &self.frames;
        let Some(f) = frames.get(i) else {
            return String::new();
        };
        let mut out = format!("frame {}", f.frame);
        if let Some(r) = &f.record {
            out += &format!(" · update {:.2} ms", r.timings.total.as_secs_f64() * 1e3);
            if let Some(before) = i.checked_sub(1).and_then(|b| frames[b].record.as_ref()) {
                out += &format!(", {:.1} ms after the one before", (r.time - before.time) * 1e3);
            }
            out += &format!(" · paint {}", r.path.name());
        }
        if let Some(why) = &f.rebuilt {
            out += " · built again:";
            if let Some(render) = why.render {
                out += &format!(" {}", render.name());
            }
            if let Some((path, f)) = why.paint {
                out += &format!(" paint {} ({})", path.name(), f.name());
            }
            if let Some(e) = &why.element {
                out += &format!(" for {}", e.label);
            }
        }
        out
    }

    /// The frames, by value, to keep in a file, with what they drew. Its elements have the declarations that style them only
    /// where a report has ([`FrameReport::elements`]), as those are the page's to say.
    pub fn recording(&self) -> Recording {
        self.keep(None)
    }

    /// [`FrameRecorder::recording`] with every element's declarations, as `page` has them now.
    #[cfg(feature = "reflector")]
    pub(crate) fn recording_of(&self, page: &Document) -> Recording {
        self.keep(Some(page))
    }

    fn keep(&self, page: Option<&Document>) -> Recording {
        Recording {
            frames: self.frames.iter().cloned().collect(),
            drawn: self.drawings.kept(page),
        }
    }

    /// Stops recording and holds `recording`'s frames instead, all of them.
    pub fn open(&mut self, recording: Recording) {
        self.on = false;
        self.capacity = self.capacity.max(recording.frames.len());
        self.last = recording.frames.last().map(|r| r.frame);
        self.frames = recording.frames.into();
        self.drawings.open(recording.drawn);
    }
}

/// A recorder's frames, by value, oldest first, with what they drew: what a recording file holds (see
/// [`Recording::save`]).
#[derive(Clone, Debug, Default)]
pub struct Recording {
    frames: Vec<FrameReport>,
    /// Parallel to the frames.
    drawn: Vec<Option<KeptFrame>>,
}

/// Recordings of the same frames that drew the same.
impl PartialEq for Recording {
    fn eq(&self, other: &Recording) -> bool {
        let bytes = |r: &Recording| {
            let mut w = Writer::new();
            r.write_drawn(&mut w);
            w.bytes
        };
        self.frames == other.frames && bytes(self) == bytes(other)
    }
}

impl Recording {
    /// A recording of reports alone, with nothing of what the frames drew. [`FrameRecorder::recording`] has that.
    pub fn new(frames: Vec<FrameReport>) -> Recording {
        Recording {
            drawn: vec![None; frames.len()],
            frames,
        }
    }

    /// Its frames' reports, oldest first.
    pub fn frames(&self) -> &[FrameReport] {
        &self.frames
    }

    /// Whether [`Recording::capture`] can open frame `i` (an index into [`Recording::frames`]).
    pub fn has_drawing(&self, i: usize) -> bool {
        self.drawn.get(i).is_some_and(Option::is_some)
    }

    /// Opens frame `i` (an index into [`Recording::frames`]) as [`FrameRecorder::capture`] does, but without the page. `None`
    /// when it has no drawing: the recorder let go of it, or an older Ruin saved the file.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::render::{CostSource, FrameCosts, FrameRecorder, Recording};
    ///
    /// let mut doc = Document::from_html("page.html", r#"<body><p>Hello</p></body>"#);
    /// let mut recorder = FrameRecorder::default();
    /// recorder.start();
    /// doc.update(Viewport { width: 128.0, height: 64.0, auto_height: false });
    /// recorder.record(&doc, &FrameCosts::default(), CostSource::List, 0);
    /// let file = recorder.recording().save();
    ///
    /// // Later, with nothing but the file:
    /// let frame = Recording::load(&file).unwrap().capture(0, 1.0).unwrap();
    /// assert_eq!(frame.render().pixels, doc.capture_page(1.0).unwrap().list.render().pixels);
    /// ```
    pub fn capture(&self, i: usize, scale: f32) -> Option<capture::FrameCapture> {
        let (kept, k) = self.drawn.get(i)?.as_ref()?;
        let history = self.frames[..=i].iter().filter_map(|r| r.record).collect();
        Some(capture::FrameCapture::of_page(kept.capture(*k, scale, history)?))
    }

    /// What its frames drew: what's kept of each page, then which of it each frame has.
    fn write_drawn(&self, w: &mut Writer) {
        let mut all: Vec<&Arc<Kept>> = Vec::new();
        let mut of = Vec::with_capacity(self.drawn.len());
        for drawn in &self.drawn {
            of.push(drawn.as_ref().map(|(kept, k)| {
                let at = all.iter().position(|a| Arc::ptr_eq(a, kept));
                let at = at.unwrap_or_else(|| {
                    all.push(kept);
                    all.len() - 1
                });
                (at as u32, *k)
            }));
        }
        w.len(all.len());
        for kept in all {
            kept.write(w);
        }
        for drawn in of {
            w.bool(drawn.is_some());
            if let Some((at, k)) = drawn {
                w.u32(at);
                w.u32(k);
            }
        }
    }

    fn read_drawn(r: &mut Reader<'_>, frames: usize) -> Result<Vec<Option<KeptFrame>>, CaptureError> {
        let mut all = Vec::new();
        for _ in 0..r.len(40)? {
            all.push(Arc::new(Kept::read(r)?));
        }
        let mut out = Vec::with_capacity(frames);
        for _ in 0..frames {
            if !r.bool()? {
                out.push(None);
                continue;
            }
            let (at, k) = (r.u32()?, r.u32()?);
            let kept = all.get(at as usize).filter(|kept| (k as usize) < kept.len());
            let kept =
                kept.ok_or_else(|| r.error(format!("a frame drew {k} of {at}, which aren't in the recording")))?;
            out.push(Some((kept.clone(), k)));
        }
        Ok(out)
    }

    /// The recording as a file's bytes: [`RECORDING_MAGIC`], [`RECORDING_VERSION`], its frames, then what they drew.
    ///
    /// ```
    /// use ruin::document::{Document, Viewport};
    /// use ruin::render::{CostSource, FrameCosts, FrameReport, Recording};
    ///
    /// let mut doc = Document::from_html("page.html", r#"<body><p>Hello</p></body>"#);
    /// doc.update(Viewport { width: 128.0, height: 64.0, auto_height: false });
    /// let list = doc.current().unwrap().display_list.clone();
    /// let costs = FrameCosts::of_list(&list, doc.engine_mut());
    /// let recording = Recording::new(vec![FrameReport::of(&doc, &costs, CostSource::List, 10)]);
    /// assert_eq!(Recording::load(&recording.save()).unwrap(), recording);
    /// ```
    pub fn save(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bytes.extend_from_slice(&RECORDING_MAGIC);
        w.u32(RECORDING_VERSION);
        w.len(self.frames.len());
        for f in &self.frames {
            write_report(&mut w, f);
        }
        self.write_drawn(&mut w);
        w.bytes
    }

    /// Reads what [`Recording::save`] wrote: an error, never a panic, for bytes that aren't a recording this
    /// version reads. Element ids are read back as written: they name the recorded page's elements, which the
    /// page open now has only if it's that page, still open.
    pub fn load(bytes: &[u8]) -> Result<Recording, CaptureError> {
        let mut r = Reader::new(bytes);
        if r.take(RECORDING_MAGIC.len())? != RECORDING_MAGIC {
            return Err(CaptureError {
                at: 0,
                message: "not a Ruin frame recording".into(),
            });
        }
        let version = r.u32()?;
        if !(2..=RECORDING_VERSION).contains(&version) {
            return Err(r.error(format!(
                "a version {version} recording; this Ruin reads versions 2 to {RECORDING_VERSION}"
            )));
        }
        let n = r.len(16)?;
        let frames = (0..n).map(|_| read_report(&mut r)).collect::<Result<Vec<_>, _>>()?;
        // Version 2 had reports alone.
        let drawn = match version {
            2 => vec![None; n],
            _ => Recording::read_drawn(&mut r, n)?,
        };
        if !r.done() {
            return Err(r.error("bytes past the end of the recording"));
        }
        Ok(Recording { frames, drawn })
    }

    /// Saves it to `path`.
    pub fn write_file(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        std::fs::write(path, self.save())
    }
}

fn write_cost(w: &mut Writer, c: &CommandCost) {
    w.u32(c.cmd);
    w.u32(c.instances);
    w.u64(c.fragments);
    w.u64(c.kept);
    w.f64(c.cost);
    w.u32(c.layers);
    w.u64(c.layer_pixels);
    w.u8(c.kind);
}

fn read_cost(r: &mut Reader<'_>) -> Result<CommandCost, CaptureError> {
    Ok(CommandCost {
        cmd: r.u32()?,
        instances: r.u32()?,
        fragments: r.u64()?,
        kept: r.u64()?,
        cost: r.f64()?,
        layers: r.u32()?,
        layer_pixels: r.u64()?,
        kind: r.u8()?,
    })
}

fn write_node(w: &mut Writer, node: Option<NodeId>) {
    w.bool(node.is_some());
    if let Some(n) = node {
        w.u64(n.to_bits());
    }
}

fn read_node(r: &mut Reader<'_>) -> Result<Option<NodeId>, CaptureError> {
    Ok(if r.bool()? { NodeId::from_bits(r.u64()?) } else { None })
}

fn write_element(w: &mut Writer, e: Option<&CapturedElement>) {
    w.bool(e.is_some());
    if let Some(e) = e {
        e.write(w);
    }
}

fn read_element(r: &mut Reader<'_>) -> Result<Option<CapturedElement>, CaptureError> {
    r.bool()?.then(|| CapturedElement::read(r)).transpose()
}

pub(crate) fn write_report(w: &mut Writer, f: &FrameReport) {
    w.u64(f.frame);
    w.bool(f.record.is_some());
    if let Some(r) = &f.record {
        crate::document::write_record(w, r);
        // The render note's command and element, and the element paint fell back for, which a frame capture
        // leaves out.
        let note = r.render.unwrap_or_default();
        w.bool(note.cmd.is_some());
        w.u32(note.cmd.unwrap_or(0));
        write_node(w, note.element);
        write_node(w, r.element);
    }
    w.bool(f.drawn);
    write_cost(w, &f.total);
    w.len(f.elements.len());
    for e in &f.elements {
        let c = &e.cost;
        write_node(w, c.node);
        w.u32(c.commands);
        w.u32(c.instances);
        w.u64(c.fragments);
        w.u64(c.kept);
        w.f64(c.cost);
        w.u32(c.layers);
        w.u64(c.layer_pixels);
        w.u8(c.kind);
        w.f64(c.kind_cost);
        write_element(w, e.element.as_ref());
        w.bool(e.css.is_some());
        if let Some(d) = &e.css {
            d.write(w);
        }
        w.bool(e.rect.is_some());
        if let Some(rect) = e.rect {
            w.f32s(&rect);
        }
    }
    w.u32(u32::try_from(f.more).unwrap_or(u32::MAX));
    w.bool(f.rebuilt.is_some());
    if let Some(b) = &f.rebuilt {
        w.opt_str(b.render.map(RenderFallback::name));
        w.bool(b.paint.is_some());
        if let Some((path, why)) = b.paint {
            w.str(path.name());
            w.str(why.name());
        }
        write_node(w, b.node);
        write_element(w, b.element.as_ref());
    }
}

pub(crate) fn read_report(r: &mut Reader<'_>) -> Result<FrameReport, CaptureError> {
    let frame = r.u64()?;
    let record = if r.bool()? {
        let mut record = crate::document::read_record(r, &render_name)?;
        let cmd = r.bool()?.then_some(r.u32()?).filter(|_| record.render.is_some());
        let element = read_node(r)?;
        if let Some(note) = &mut record.render {
            note.cmd = cmd;
            note.element = element;
        }
        record.element = read_node(r)?;
        Some(record)
    } else {
        None
    };
    let drawn = r.bool()?;
    let total = read_cost(r)?;
    let n = r.len(57)?;
    let mut elements = Vec::with_capacity(n);
    for _ in 0..n {
        let cost = ElementCost {
            node: read_node(r)?,
            commands: r.u32()?,
            instances: r.u32()?,
            fragments: r.u64()?,
            kept: r.u64()?,
            cost: r.f64()?,
            layers: r.u32()?,
            layer_pixels: r.u64()?,
            kind: r.u8()?,
            kind_cost: r.f64()?,
        };
        let element = read_element(r)?;
        let css = r.bool()?.then(|| CapturedDeclaration::read(r)).transpose()?;
        let rect = r.bool()?.then(|| r.f32s::<4>()).transpose()?;
        elements.push(ReportedElement {
            cost,
            element,
            css,
            rect,
        });
    }
    let more = r.u32()? as usize;
    let rebuilt = if r.bool()? {
        let render = r.opt_str()?.and_then(|n| RenderFallback::from_name(&n));
        let paint = if r.bool()? {
            let path = r.str()?;
            let path = PaintPath::from_name(&path).ok_or_else(|| r.error(format!("{path} isn't a paint path")))?;
            let why = r.str()?;
            Fallback::from_name(&why).map(|f| (path, f))
        } else {
            None
        };
        Some(Rebuild {
            render,
            paint,
            node: read_node(r)?,
            element: read_element(r)?,
        })
    } else {
        None
    };
    Ok(FrameReport {
        frame,
        record,
        drawn,
        total,
        elements,
        more,
        rebuilt,
    })
}
