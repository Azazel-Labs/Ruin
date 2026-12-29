//! The Cost section's recorder: Record keeps the reports of the page's frames from then on ([`FrameRecorder`]), the
//! strip shows each frame's update time and whether it was built again, so a hitch stands out, and stepping back
//! and forth through them shows each in the section, as it was. Save keeps the recording in a `.ruincap` file
//! that the inspector opens again ([`crate::reflector::Reflector::show_recording`]).

use crate::{Change, Toward};
use std::collections::VecDeque;

use crate::document::{Document, NodeId, RenderNote};
use crate::render::{FrameRecorder, FrameReport, Recording, Saves};
use crate::widgets::{Ui, Var, ui};

#[cfg(test)]
mod tests;

/// While recording, the status and the strip are brought up to date once in this many frames recorded: the
/// panel doesn't change each frame for it.
const EVERY: usize = 20;
/// The strip's bars' heights, in pixels: the shortest, and the tallest, for the slowest update recorded (or
/// [`SCALE_MS`], if none is slower).
const BAR_MIN: f64 = 3.0;
const BAR_MAX: f64 = 36.0;
const SCALE_MS: f64 = 4.0;

#[derive(Clone, Debug, PartialEq)]
struct Bar {
    frame: u64,
    height: u32,
    rebuilt: bool,
    tip: String,
}

/// What a button of the recorder's asks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ask {
    Record,
    Save,
    Step(isize),
    Rebuilt(bool),
    Live,
}

/// The recorder's controls, for the Draw section to have too.
#[derive(Clone)]
pub(crate) struct Reel {
    pub ask: Var<Option<Ask>>,
    pub recording: Var<bool>,
    /// The recorded frame shown, by the page's update it was; `None` for the live frame.
    pub pinned: Var<Option<u64>>,
}

/// What the section is to show after the recorder's controls were taken in.
pub(crate) enum Shown {
    /// What it shows now: the recorder's own controls may have changed.
    Same,
    /// The live frame's report, again.
    Live,
    /// The recorded frame [`RecordView::pinned`] gives.
    Frame,
}

pub(crate) struct RecordView {
    recorder: FrameRecorder,
    ask: Var<Option<Ask>>,
    recording: Var<bool>,
    /// The recorded frame the section shows, by the page's update it was; `None` for the live frame.
    pinned: Var<Option<u64>>,
    shown: Option<u64>,
    any: Var<bool>,
    status: Var<String>,
    bars: Var<Vec<Bar>>,
    /// How many times the status and the strip were brought up to date.
    reads: u64,
    /// Frames recorded since the status was last brought up to date.
    since: usize,
    /// Whether the frames are from a file: their element ids name another page's.
    opened: bool,
    /// Whether Save was pressed: it waits for the page, which says how what was drawn is styled.
    saving: bool,
    pub(crate) saves: Saves,
}

impl RecordView {
    pub(crate) fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId) -> Self {
        let ask = ui.var(None::<Ask>);
        let recording = ui.var(false);
        let pinned = ui.var(None::<u64>);
        let any = ui.var(false);
        let status = ui.var("Record keeps the next frames' costs, to step back through after a hitch.".to_owned());
        let bars = ui.var(Vec::<Bar>::new());
        ui! { ui, panel, root; [ask, recording, pinned, any, status, bars]
            div.rf-frame.rf-record {
                div.rf-bar {
                    button.ru-button.rf-mode(class:on = recording.get(), title = "Keep each frame's costs from now on") {
                        text("{}", if recording.get() { "Stop" } else { "Record" })
                    } => ask.set(Some(Ask::Record))
                    button.ru-button(class:none = !any.get(), title = "The frame before") { "Previous" }
                        => ask.set(Some(Ask::Step(-1)))
                    button.ru-button(class:none = !any.get(), title = "The frame after") { "Next" }
                        => ask.set(Some(Ask::Step(1)))
                    button.ru-button(class:none = !any.get(), title = "The frame before that was built again") { "Previous rebuild" }
                        => ask.set(Some(Ask::Rebuilt(false)))
                    button.ru-button(class:none = !any.get(), title = "The frame after that was built again") { "Next rebuild" }
                        => ask.set(Some(Ask::Rebuilt(true)))
                    button.ru-button(class:none = pinned.get().is_none(), title = "Show the live frame again") { "Live frame" }
                        => ask.set(Some(Ask::Live))
                    button.ru-button(class:none = !any.get() || recording.get()) { "Save" }
                        => ask.set(Some(Ask::Save))
                }
                text("{}", status.get())
                div.rf-strip(class:none = bars.with(Vec::is_empty)) {
                    for bar in bars by bar.frame {
                        button.rf-strip-bar(
                            style = format!("height: {}px", bar.get().height),
                            class:rebuilt = bar.get().rebuilt,
                            class:on = pinned.get() == Some(bar.get().frame),
                            title = bar.get().tip,
                        ) => pinned.set(Some(bar.peek().frame))
                    }
                }
            }
        }
        RecordView {
            recorder: FrameRecorder::default(),
            ask,
            recording,
            pinned,
            shown: None,
            any,
            status,
            bars,
            reads: 0,
            since: 0,
            opened: false,
            saving: false,
            saves: Saves::default(),
        }
    }

    pub(crate) fn recorder(&self) -> &FrameRecorder {
        &self.recorder
    }

    pub(crate) fn reel(&self) -> Reel {
        Reel {
            ask: self.ask.clone(),
            recording: self.recording.clone(),
            pinned: self.pinned.clone(),
        }
    }

    /// A number that changes when the recorder has something new to show.
    pub(crate) fn reads(&self) -> u64 {
        self.reads
    }

    /// Whether `page`'s last update is one to record.
    pub(crate) fn wants(&self, page: &Document) -> bool {
        self.recorder.wants(page)
    }

    /// Keeps `page`'s last update, if it's one to record, with what it drew: its costs wait until it's looked at.
    pub(crate) fn record(&mut self, page: &Document) {
        if self.wants(page) {
            self.push(Some(page), FrameReport::uncounted(page));
        }
    }

    /// Gives the frame of `report` its costs, if it was recorded without them.
    pub(crate) fn count(&mut self, report: &FrameReport) {
        if let Some(r) = self.recorder.frame_mut(report.frame).filter(|r| !r.counted()) {
            r.take_costs(report.clone());
        }
    }

    /// Keeps `report`, of the page's last update, with what it drew when the `page` is here.
    pub(crate) fn push(&mut self, page: Option<&Document>, report: FrameReport) {
        match page {
            Some(page) => self.recorder.push_drawn(page, report),
            None => self.recorder.push(report),
        }
        self.since += 1;
        if self.since >= EVERY {
            self.read();
        }
    }

    /// The page whose frames were recorded is another now: their element ids name nothing.
    #[cfg(feature = "remote")]
    pub(crate) fn page_gone(&mut self) {
        self.opened = !self.recorder.frames().is_empty();
    }

    /// Adds what the renderer did with the page's update `frame`, when it's one recorded.
    pub(crate) fn note_render(&mut self, page: &Document, frame: u64, note: RenderNote) {
        if self.opened {
            return;
        }
        let Some(report) = self.recorder.frame_mut(frame) else {
            return;
        };
        report.note_render(page, note);
        // The strip was drawn when the recording stopped: the last frames' notes come after it.
        if report.rebuilt.is_some() && !self.recorder.is_recording() {
            self.read();
        }
    }

    /// The recorded frame the section shows, if it shows one.
    pub(crate) fn pinned(&self) -> Option<&FrameReport> {
        let at = self.recorder.position(self.shown?)?;
        self.recorder.frames().get(at)
    }

    /// Whether the frames shown are from a file, not the page open now.
    pub(crate) fn opened(&self) -> bool {
        self.opened
    }

    pub(crate) fn set_recording(&mut self, on: bool) -> Change {
        let was = self.recorder.is_recording();
        if on {
            self.recorder.start();
            self.opened = false;
            self.pinned.set(None);
        } else {
            self.recorder.stop();
        }
        self.read();
        Change::when(on != was)
    }

    pub(crate) fn set_capacity(&mut self, frames: usize) -> Change {
        let change = self.recorder.set_capacity(frames);
        self.read();
        change
    }

    /// Holds `recording`'s frames, from a file, and shows its first rebuilt frame (or its first).
    pub(crate) fn open(&mut self, recording: Recording) {
        self.recorder.open(recording);
        self.opened = true;
        let frames = self.recorder.frames();
        let first = frames.iter().find(|r| r.rebuilt.is_some()).or(frames.front());
        self.pinned.set(first.map(|r| r.frame));
        self.read();
    }

    /// Shows recorded frame `at` (an index into the recorder's frames; `None`, the live frame).
    pub(crate) fn show_at(&mut self, at: Option<usize>) {
        let frame = at.and_then(|a| self.recorder.frames().get(a)).map(|r| r.frame);
        self.pinned.set(frame);
    }

    /// Takes in the recorder's controls: once a frame, after the panel took its input. Returns what the section
    /// is to show, when the controls changed anything.
    pub(crate) fn step(&mut self) -> Option<Shown> {
        let at = self.pinned.peek().and_then(|f| self.recorder.position(f));
        let asked = self.ask.peek();
        if let Some(ask) = asked {
            self.ask.set(None);
            let to = |i: Option<usize>| i.map(|i| self.recorder.frames()[i].frame);
            match ask {
                Ask::Record => {
                    let on = !self.recorder.is_recording();
                    self.set_recording(on);
                }
                Ask::Save => self.saving = true,
                Ask::Step(by) => {
                    let f = to(self.recorder.step(at, by));
                    self.pinned.set(f);
                }
                Ask::Rebuilt(forward) => {
                    if let Some(f) = to(self
                        .recorder
                        .step_rebuilt(at, if forward { Toward::Next } else { Toward::Previous }))
                    {
                        self.pinned.set(Some(f));
                    }
                }
                Ask::Live => self.pinned.set(None),
            }
        }
        let pinned = self.pinned.peek();
        if pinned == self.shown {
            return asked.map(|_| Shown::Same);
        }
        self.shown = pinned;
        self.read();
        Some(match self.pinned() {
            Some(_) => Shown::Frame,
            None => Shown::Live,
        })
    }

    /// Brings the status and the strip up to date with the frames recorded.
    fn read(&mut self) {
        self.since = 0;
        self.reads += 1;
        let frames = self.recorder.frames();
        let on = self.recorder.is_recording();
        if self.recording.peek() != on {
            self.recording.set(on);
        }
        self.any.set(!frames.is_empty());
        let rebuilt = frames.iter().filter(|r| r.rebuilt.is_some()).count();
        let status = if on {
            format!(
                "Recording: {} frames kept, the last {} at most; {rebuilt} built again.",
                frames.len(),
                self.recorder.capacity()
            )
        } else if frames.is_empty() {
            "Record keeps the next frames' costs, to step back through after a hitch.".to_owned()
        } else {
            let at = self.shown.and_then(|f| self.recorder.position(f));
            let mut s = format!(
                "{} frames recorded{}, {rebuilt} built again (the red bars); bar heights are update times.",
                frames.len(),
                if self.opened { " (from a file)" } else { "" }
            );
            if let Some(slowest) = slowest(frames) {
                s += &format!(" Slowest: {}.", self.recorder.describe(slowest));
            }
            match at {
                Some(a) => s += &format!(" Showing {} of {}: {}.", a + 1, frames.len(), self.recorder.describe(a)),
                None => s += " Pick a bar, or step, to see that frame below.",
            }
            s
        };
        self.status.set(status);
        // While recording, the strip waits for the recording to stop.
        let bars = if on { Vec::new() } else { strip(&self.recorder) };
        self.bars.set(bars);
    }

    /// Saves the frames if Save was pressed, and says so. Given their page, what they drew has the declarations that style it.
    pub(crate) fn save(&mut self, page: Option<&Document>) -> bool {
        let saving = std::mem::take(&mut self.saving);
        if saving {
            self.save_now(page);
        }
        saving
    }

    fn save_now(&mut self, page: Option<&Document>) {
        let frames = self.recorder.frames();
        let (Some(first), Some(last)) = (frames.front(), frames.back()) else {
            return;
        };
        let name = format!("ruin-recording-{}-{}.ruincap", first.frame, last.frame);
        let recording = match page {
            Some(page) => self.recorder.recording_of(page),
            None => self.recorder.recording(),
        };
        let said = match self.saves.save(name, recording.save()) {
            Ok(path) => format!(
                "Saved {} frames to {} (drop it on the page's window with the inspector open to step through it again)",
                frames.len(),
                path.display()
            ),
            Err(e) => e.to_string(),
        };
        self.status.set(said);
    }
}

/// The frame whose update took longest.
fn slowest(frames: &VecDeque<FrameReport>) -> Option<usize> {
    let ms = |r: &FrameReport| r.record.as_ref().map(|r| r.timings.total);
    (0..frames.len())
        .filter(|&i| ms(&frames[i]).is_some())
        .max_by_key(|&i| ms(&frames[i]))
}

/// The strip's bars: one a frame, as tall as its update took against the slowest's.
fn strip(recorder: &FrameRecorder) -> Vec<Bar> {
    let frames = recorder.frames();
    let ms = |r: &FrameReport| r.record.as_ref().map_or(0.0, |r| r.timings.total.as_secs_f64() * 1e3);
    let top = frames.iter().map(ms).fold(SCALE_MS, f64::max);
    (0..frames.len())
        .map(|i| {
            let r = &frames[i];
            Bar {
                frame: r.frame,
                height: (BAR_MIN + (BAR_MAX - BAR_MIN) * (ms(r) / top).clamp(0.0, 1.0)).round() as u32,
                rebuilt: r.rebuilt.is_some(),
                tip: recorder.describe(i),
            }
        })
        .collect()
}
