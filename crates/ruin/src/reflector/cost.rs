//! The Cost section: what each element costs the GPU in a frame (its part of the fragments shaded, the instances
//! drawn and the layer textures held, with the CSS that draws it), and why frames were built again, naming the
//! element. The host counts the costs when the section asks ([`crate::reflector::Reflector::costs_wanted`]) and
//! hands them over ([`crate::reflector::Reflector::show_costs`]); why a frame was built again comes from the page's
//! frame history, which the host fills in with [`Document::note_render`]. Its recorder ([`record`]) keeps the
//! reports of many frames, to step back through them and show each here as it was.

use crate::Change;
use crate::document::{Document, FrameRecord, NodeId, Rect, RenderNote};
use crate::render::{FrameRecorder, FrameReport, Rebuild, Recording, ReportedElement, Saves, why_rebuilt};
use crate::widgets::{Ui, Var, ui};

pub(crate) mod record;
#[cfg(feature = "remote")]
mod remote;
#[cfg(feature = "remote")]
pub(crate) use remote::CostWatch;
#[cfg(test)]
mod tests;

use record::{RecordView, Shown};

/// The most elements the list shows: what a host keeps of a frame's for it ([`FrameReport::of`]).
pub(crate) const ROWS: usize = 40;
/// While Live is on, the costs are counted again once in this many of the panel's updates.
const EVERY: u32 = 20;
/// The most frames built again that the section lists, above the costs.
const REBUILDS: usize = 6;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    index: usize,
    node: Option<NodeId>,
    title: String,
    detail: String,
}

pub(crate) struct CostView {
    open: Var<bool>,
    live: Var<bool>,
    want: Var<u64>,
    wanted: u64,
    status: Var<String>,
    rows: Var<Vec<Row>>,
    rebuilt: Var<String>,
    rebuilds: Var<Vec<Row>>,
    /// The row of the report's element picked on the page.
    picked: Var<Option<usize>>,
    /// The panel's updates since the costs were last counted, whether they ever were, and whether the frame
    /// counted now is to be shown.
    ticks: u32,
    counted: bool,
    due: bool,
    /// A recorded frame was just gone to: its costs are counted if they weren't.
    gone_to: bool,
    report: Option<FrameReport>,
    record: RecordView,
    /// A page on another device's last frames, as they came.
    #[cfg(feature = "remote")]
    past: std::collections::VecDeque<FrameReport>,
}

impl std::fmt::Debug for CostView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CostView").field("counted", &self.counted).finish()
    }
}

impl CostView {
    pub(crate) fn mount(
        ui: &mut Ui,
        panel: &mut Document,
        root: NodeId,
        selected: Var<Option<NodeId>>,
        open: Var<bool>,
    ) -> Self {
        let live = ui.var(true);
        let want = ui.var(0u64);
        let status = ui.var("Waiting for the page's next frame.".to_owned());
        let rows = ui.var(Vec::<Row>::new());
        let rebuilt = ui.var("No frame was built again.".to_owned());
        let rebuilds = ui.var(Vec::<Row>::new());
        let picked = ui.var(None::<usize>);
        let record = RecordView::mount(ui, panel, root);
        ui! { ui, panel, root; [live, want, status, rows, rebuilt, rebuilds, selected, picked]
            div.rf-frame {
                div.rf-bar {
                    button("Count again") => want.update(|n| *n = n.wrapping_add(1))
                    button.ru-button.rf-mode(class:on = live.get(), title = "Count the costs again a few times a second") { "Live" }
                        => live.update(|l| *l = !*l)
                }
                text("{}", rebuilt.get())
                div.rf-findings {
                    for row in rebuilds by row.index {
                        button.rf-finding.ru-button(class:on = row.get().node.is_some() && selected.get() == row.get().node) {
                            span.rf-name { text("{}", row.get().title) }
                            span.rf-src { text("{}", row.get().detail) }
                        } => if let Some(n) = row.peek().node { selected.set(Some(n)) }
                    }
                }
                text("{}", status.get())
                div.rf-findings {
                    for row in rows by row.index {
                        button.rf-finding.ru-button(
                            class:on = picked.get() == Some(row.get().index)
                                || row.get().node.is_some() && selected.get() == row.get().node,
                        ) {
                            span.rf-name { text("{}", row.get().title) }
                            span.rf-src { text("{}", row.get().detail) }
                        } => {
                            picked.set(Some(row.peek().index));
                            if let Some(n) = row.peek().node { selected.set(Some(n)) }
                        }
                    }
                }
            }
        }
        CostView {
            open,
            live,
            want,
            wanted: 0,
            status,
            rows,
            rebuilt,
            rebuilds,
            picked,
            ticks: 0,
            counted: false,
            due: false,
            gone_to: false,
            report: None,
            record,
            #[cfg(feature = "remote")]
            past: std::collections::VecDeque::new(),
        }
    }

    /// Whether the host should count the costs of `page`'s live frame for [`CostView::take`] now: the recorder
    /// wants the frame, or the section is shown, isn't showing a recorded frame, and it never counted them,
    /// Count again was pressed, or Live is on and they're due. Call it once a frame.
    pub(crate) fn wanted(&mut self, page: &Document) -> bool {
        let pressed = self.want.peek() != self.wanted;
        self.wanted = self.want.peek();
        if pressed {
            // Count again shows the live frame.
            self.record.show_at(None);
        }
        self.due = false;
        if self.open.peek() && self.record.pinned().is_none() {
            self.ticks = self.ticks.saturating_add(1);
            self.due = !self.counted || pressed || (self.live.peek() && self.ticks >= EVERY);
            if self.due {
                self.ticks = 0;
            }
        }
        self.due || self.record.wants(page)
    }

    /// Records `page`'s live frame, if it's recording, with no costs: [`CostView::wanted`] then asks only for those
    /// the section shows. A recorded frame has its own counted when it's looked at ([`CostView::uncounted`]).
    pub(crate) fn record_frame(&mut self, page: &Document) {
        self.record.record(page);
    }

    /// The recorded frame that was just gone to, the first time it's asked after that, when its costs weren't counted.
    pub(crate) fn uncounted(&mut self) -> Option<u64> {
        let report = std::mem::take(&mut self.gone_to)
            .then(|| self.record.pinned())
            .flatten()?;
        (!report.counted()).then_some(report.frame)
    }

    /// Shows recorded frame `report` with the costs counted for it.
    pub(crate) fn show_counted(&mut self, report: &FrameReport) {
        self.record.count(report);
        if let Some(shown) = self.record.pinned().cloned() {
            self.show_rows(shown, true);
        }
    }

    /// Takes the report of `page`'s live frame, counted when [`CostView::wanted`] said: the recorder keeps it if
    /// it wanted it, and the section shows it if it's due.
    pub(crate) fn take(&mut self, page: &Document, report: FrameReport) {
        if self.record.recorder().is_recording() {
            self.record.count(&report);
        }
        match (self.record.wants(page), self.due) {
            (true, true) => {
                self.record.push(Some(page), report.clone());
                self.show(page, report);
            }
            (true, false) => self.record.push(Some(page), report),
            (false, true) => self.show(page, report),
            (false, false) => {}
        }
    }

    /// Where its recorder's Save puts recordings.
    pub(crate) fn saves(&mut self) -> &mut Saves {
        &mut self.record.saves
    }

    /// The recorder.
    pub(crate) fn recorder(&self) -> &FrameRecorder {
        self.record.recorder()
    }

    /// The recorder's controls, and a number that changes when it has something new to show.
    pub(crate) fn reel(&self) -> record::Reel {
        self.record.reel()
    }

    pub(crate) fn reads(&self) -> u64 {
        self.record.reads()
    }

    pub(crate) fn set_recording(&mut self, on: bool) -> Change {
        self.record.set_recording(on)
    }

    pub(crate) fn set_recorded_frames(&mut self, frames: usize) -> Change {
        self.record.set_capacity(frames)
    }

    /// Holds `recording`'s frames, as if recorded, showing its first frame built again.
    pub(crate) fn open_recording(&mut self, recording: Recording) {
        self.record.open(recording);
    }

    /// Shows recorded frame `at` (an index into the recorder's frames), or the live frame.
    pub(crate) fn show_recorded(&mut self, at: Option<usize>) {
        self.record.show_at(at);
    }

    /// The recorded frame the section shows, if it shows one.
    pub(crate) fn pinned(&self) -> Option<&FrameReport> {
        self.record.pinned()
    }

    /// Whether the frames recorded are a file's: their element ids name another page's.
    pub(crate) fn opened(&self) -> bool {
        self.record.opened()
    }

    /// Saves the recording if its button was pressed: see [`record::Recorder::save`].
    pub(crate) fn save_recording(&mut self, page: Option<&Document>) -> bool {
        self.record.save(page)
    }

    /// Takes in the recorder's controls: once a frame, after the panel took its input. Returns whether it changed
    /// what the section shows.
    pub(crate) fn step(&mut self) -> bool {
        match self.record.step() {
            Some(Shown::Frame) => {
                if let Some(report) = self.record.pinned().cloned() {
                    // The live frames' rebuilds give way to the recorded frame's own, which its status says.
                    self.rebuilt.set(format!(
                        "Showing recorded frame {}: Live frame goes back to the live ones.",
                        report.frame
                    ));
                    self.rebuilds.set(Vec::new());
                    self.show_rows(report, true);
                    self.gone_to = true;
                }
                true
            }
            Some(Shown::Live) => {
                // Counted again at the next frame.
                self.counted = false;
                true
            }
            Some(Shown::Same) => true,
            None => false,
        }
    }

    /// With a recorded frame shown, picks the element of it drawn at page point (`x`, `y`) ([`FrameReport::element_at`]):
    /// its row is marked, and it's returned when the page open now drew that frame, to be selected. `None` with no
    /// recorded frame shown.
    pub(crate) fn pick(&mut self, page: &Document, x: f32, y: f32) -> Option<Option<NodeId>> {
        self.pick_of(|n| page.tree().element(n).is_some(), x, y)
    }

    fn pick_of(&mut self, has: impl Fn(NodeId) -> bool, x: f32, y: f32) -> Option<Option<NodeId>> {
        let report = self.record.pinned()?;
        let hit = report.element_at(x, y);
        let index = hit.and_then(|h| report.elements.iter().position(|e| std::ptr::eq(e, h)));
        let node = hit
            .and_then(|h| h.cost.node)
            .filter(|&n| !self.record.opened() && has(n));
        self.picked.set(index);
        Some(node)
    }

    /// Where the recorded frame shown drew its picked element (or else `selected`), in page pixels.
    pub(crate) fn highlight(&self, selected: Option<NodeId>) -> Option<Rect> {
        let report = self.record.pinned()?;
        let e = match self.picked.peek() {
            Some(i) => report.elements.get(i),
            None => report
                .elements
                .iter()
                .find(|e| selected.is_some() && e.cost.node == selected),
        }?;
        let [x, y, w, h] = e.rect?;
        Some(Rect { x, y, w, h })
    }

    /// Whether the section is shown.
    pub(crate) fn is_open(&self) -> bool {
        self.open.peek()
    }

    /// Adds what the renderer did with `page`'s update `frame`, for a renderer that says so after the frame was
    /// counted, as `page`'s history now has it. Returns whether the section shows something new for it.
    pub(crate) fn note_render(&mut self, page: &Document, frame: u64, note: RenderNote) -> bool {
        self.record.note_render(page, frame, note);
        if !self.is_open() {
            return false;
        }
        let before = (self.rebuilt.peek(), self.rebuilds.peek());
        self.read_history(page);
        before != (self.rebuilt.peek(), self.rebuilds.peek())
    }

    /// Shows `report`, of `page`'s live frame or of one kept from before, and keeps it.
    pub(crate) fn show(&mut self, page: &Document, report: FrameReport) {
        self.show_rows(report, false);
        self.read_history(page);
    }

    /// Shows `report`'s costs, of a `recorded` frame or not.
    fn show_rows(&mut self, report: FrameReport, recorded: bool) {
        self.counted = true;
        self.picked.set(None);
        self.rows.set(
            report
                .elements
                .iter()
                .enumerate()
                .map(|(index, e)| Row {
                    index,
                    node: e.cost.node,
                    title: title(&report, e),
                    detail: detail(&report, e),
                })
                .collect(),
        );
        let said = status(&report);
        self.status
            .set(if recorded { format!("Recorded: {said}") } else { said });
        self.report = Some(report);
    }

    /// The report the section shows, if it has counted one.
    pub(crate) fn report(&self) -> Option<&FrameReport> {
        self.report.as_ref()
    }

    /// Lists the frames of `page`'s history that were built again, newest first, with why and the element.
    pub(crate) fn read_history(&mut self, page: &Document) {
        if self.record.pinned().is_some() {
            return;
        }
        let history: Vec<&FrameRecord> = page.frame_history().collect();
        let noted = history.iter().any(|r| r.render.is_some());
        let rebuilt: Vec<(u64, Rebuild)> = history
            .iter()
            .rev()
            .filter_map(|r| Some((r.frame, why_rebuilt(r)?)))
            .collect();
        let named = |why: &Rebuild| {
            let node = why.node.filter(|&n| page.tree().element(n).is_some());
            (node, node.map(|n| page.selector(n)))
        };
        self.list_rebuilds(history.len(), noted, &rebuilt, named);
    }

    /// Lists the `rebuilt` ones of the last `frames`, newest first, with the element and its label that `named` gives.
    fn list_rebuilds(
        &mut self,
        frames: usize,
        noted: bool,
        rebuilt: &[(u64, Rebuild)],
        named: impl Fn(&Rebuild) -> (Option<NodeId>, Option<String>),
    ) {
        let said = match (rebuilt.len(), noted) {
            (0, false) => "Why frames were built again shows once the host notes what its renderer did.".to_owned(),
            (0, true) => format!("Why it rebuilt: none of the last {frames} frames was built again."),
            (n, _) => format!("Why it rebuilt: {n} of the last {frames} frames, newest first."),
        };
        let rows: Vec<Row> = rebuilt
            .iter()
            .take(REBUILDS)
            .enumerate()
            .map(|(index, (frame, why))| {
                let (node, label) = named(why);
                let mut title = format!("frame {frame}");
                let detail = rebuild_words(&mut title, why);
                if let Some(label) = label {
                    title += &format!(" · {label}");
                }
                Row {
                    index,
                    node,
                    title,
                    detail,
                }
            })
            .collect();
        // Read after each of the page's updates: what's set the same changes nothing.
        self.rebuilt.set(said);
        self.rebuilds.set(rows);
    }
}

/// Adds why a frame was built again to `title` (`rebuilt: transform-changed`, `paint rebuild: ...`), and says it
/// in words.
fn rebuild_words(title: &mut String, why: &Rebuild) -> String {
    let mut detail = Vec::new();
    if let Some(f) = why.render {
        *title += &format!(" · rebuilt: {}", f.name());
        detail.push(f.why());
    }
    if let Some((path, f)) = why.paint {
        *title += &format!(" · paint {}: {}", path.name(), f.name());
        detail.push(f.why());
    }
    detail.join("; ")
}

/// The line above the list: which frame, how its costs were counted, its totals, what its update took and why
/// it was built again.
fn status(report: &FrameReport) -> String {
    let mut out = if report.counted() {
        counts(report)
    } else {
        format!("Frame {}: what it cost wasn't counted.", report.frame)
    };
    if let Some(r) = report.record.as_ref().filter(|r| !r.timings.total.is_zero()) {
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
        let u = &r.timings;
        out += &format!(" Its update took {:.2} ms", ms(u.total));
        // A host that timed the update itself (a web page's) has no stages' times.
        if !(u.style + u.layout + u.paint).is_zero() {
            out += &format!(
                " (style {:.2}, layout {:.2}, paint {:.2})",
                ms(u.style),
                ms(u.layout),
                ms(u.paint)
            );
        }
        out += ".";
    }
    if let Some(r) = &report.rebuilt {
        let mut said = String::from(" It was built again");
        let words = rebuild_words(&mut said, r);
        out += &said;
        if let Some(e) = &r.element {
            out += &format!(" · {}", e.label);
        }
        out += &format!(": {words}.");
    }
    if report.counted() {
        out += " Costliest first; the cost is fragments weighed by what the shader does for each.";
    }
    out
}

/// The frame's totals, and how they were counted.
fn counts(report: &FrameReport) -> String {
    let t = &report.total;
    format!(
        "Frame {}, {}: {} instances, {} fragments shaded{}, {} layer textures ({}).",
        report.frame,
        if report.drawn {
            "as the GPU renderer drew it"
        } else {
            "as the GPU would draw it afresh"
        },
        count(u64::from(t.instances)),
        count(t.fragments),
        if t.kept > 0 {
            format!(" ({} more kept in layers from the frame before)", count(t.kept))
        } else {
            String::new()
        },
        t.layers,
        megabytes(t.layer_pixels),
    )
}

/// `e`'s row title: its part of the frame's cost, the element and what costs it most.
fn title(report: &FrameReport, e: &ReportedElement) -> String {
    let label = match &e.element {
        Some(el) => el.label.as_str(),
        None => "(no element: the canvas)",
    };
    format!(
        "{:.1}%  {label} · {}",
        report.share(&e.cost).cost * 100.0,
        e.cost.kind_name()
    )
}

/// `e`'s row detail: the CSS that draws what costs it most, then its fragments, instances and layers, each with
/// its part of the frame's.
fn detail(report: &FrameReport, e: &ReportedElement) -> String {
    let c = &e.cost;
    let share = report.share(c);
    let percent = |x: f64| format!("{:.1}%", x * 100.0);
    let css = e
        .css
        .as_ref()
        .map_or_else(|| e.properties().join(", "), |d| d.text.clone());
    let mut out = vec![css];
    out.push(format!(
        "{} fragments ({})",
        count(c.fragments),
        percent(share.fragments)
    ));
    out.push(format!(
        "{} {} ({})",
        count(u64::from(c.instances)),
        if c.instances == 1 { "instance" } else { "instances" },
        percent(share.instances)
    ));
    if c.layers > 0 {
        out.push(format!(
            "{} {} {} ({})",
            c.layers,
            if c.layers == 1 { "layer" } else { "layers" },
            megabytes(c.layer_pixels),
            percent(share.layer_pixels)
        ));
    }
    if c.kept > 0 {
        out.push(format!("{} kept in layers", count(c.kept)));
    }
    out.retain(|s| !s.is_empty());
    out.join(" · ")
}

/// `n`, short: `950`, `12.5k`, `3.2M`.
pub(crate) fn count(n: u64) -> String {
    match n {
        0..1_000 => n.to_string(),
        1_000..1_000_000 => format!("{:.1}k", n as f64 / 1e3),
        _ => format!("{:.1}M", n as f64 / 1e6),
    }
}

/// What `pixels` of four bytes each take, in megabytes.
fn megabytes(pixels: u64) -> String {
    format!("{:.1} MB", pixels as f64 * 4.0 / 1e6)
}
