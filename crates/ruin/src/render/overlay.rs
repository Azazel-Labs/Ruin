//! The perf overlay ([`PerfOverlay`]): a page's frame times with its rebuilt frames marked, the costliest elements
//! and why the page was last built again, in a small document of its own that the host draws over the page, as a
//! shipped game can turn on. Its frames are a [`FrameRecorder`]'s: frozen after a hitch, they step back one at a
//! time, and save as a `.ruincap` the inspector opens.

use super::*;
use crate::Change;
use crate::document::{Document, Input, KeyEvent, KeyOutcome, RenderNote, Toward, User};

mod view;
use view::View;

/// The frames the overlay keeps and its graph shows, one bar each: two seconds at 60 frames a second.
pub const OVERLAY_FRAMES: usize = 120;

/// How many of a frame's costliest elements the overlay lists.
pub const OVERLAY_ELEMENTS: usize = 3;

/// How often the overlay counts a frame's costs unless told otherwise ([`PerfOverlay::set_cost_interval`]).
pub const OVERLAY_COST_INTERVAL: std::time::Duration = std::time::Duration::from_millis(500);

/// How long its numbers stay up before they're counted again: long enough to read.
const REFRESH: f64 = 0.25;

/// A gap between frames longer than this is the host not drawing (nothing changed), not a slow frame.
const IDLE: f64 = 0.25;

/// Which corner of the view the overlay sits in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OverlayCorner {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl OverlayCorner {
    /// Its name, kebab case: `top-left`.
    pub fn name(self) -> &'static str {
        match self {
            OverlayCorner::TopLeft => "top-left",
            OverlayCorner::TopRight => "top-right",
            OverlayCorner::BottomLeft => "bottom-left",
            OverlayCorner::BottomRight => "bottom-right",
        }
    }
}

/// A key and the modifiers held with it, as [`PerfOverlay::set_hotkey`] reads them.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Hotkey {
    /// Lowercase: a key's name (`f3`, `p`, `` ` ``) or its code (`backquote`, `keyp`).
    key: String,
    ctrl: bool,
    shift: bool,
    alt: bool,
    meta: bool,
}

/// A hotkey [`PerfOverlay::set_hotkey`] couldn't read: what it was given, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HotkeyError {
    pub text: String,
    pub why: &'static str,
}

impl std::fmt::Display for HotkeyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "can't read the hotkey {:?}: {}", self.text, self.why)
    }
}

impl std::error::Error for HotkeyError {}

impl Hotkey {
    fn parse(text: &str) -> Result<Hotkey, HotkeyError> {
        let fail = |why| HotkeyError {
            text: text.to_string(),
            why,
        };
        let mut parts: Vec<&str> = text.split('+').map(str::trim).collect();
        // `Ctrl++` is Ctrl and the plus key.
        if text.ends_with("++") {
            parts.truncate(parts.len().saturating_sub(2));
            parts.push("+");
        }
        let key = parts
            .pop()
            .filter(|k| !k.is_empty())
            .ok_or_else(|| fail("it names no key"))?;
        let mut hotkey = Hotkey {
            key: key.to_lowercase(),
            ctrl: false,
            shift: false,
            alt: false,
            meta: false,
        };
        for m in parts {
            let held = match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => &mut hotkey.ctrl,
                "shift" => &mut hotkey.shift,
                "alt" | "option" => &mut hotkey.alt,
                "meta" | "cmd" | "command" | "super" | "win" => &mut hotkey.meta,
                _ => return Err(fail("a modifier is none of Ctrl, Shift, Alt and Meta")),
            };
            *held = true;
        }
        Ok(hotkey)
    }

    /// Whether `e` is its key, whatever's held.
    fn is_key(&self, e: &KeyEvent<'_>) -> bool {
        let k = self.key.as_str();
        e.key.eq_ignore_ascii_case(k)
            || e.code.eq_ignore_ascii_case(k)
            || (k.len() == 1
                && (e.code.strip_prefix("Key").or_else(|| e.code.strip_prefix("Digit")))
                    .is_some_and(|c| c.eq_ignore_ascii_case(k)))
    }

    /// Whether `e` is its key with its modifiers, and no others.
    fn matches(&self, e: &KeyEvent<'_>) -> bool {
        let m = e.mods;
        self.is_key(e)
            && m.ctrl == self.ctrl
            && m.shift == self.shift
            && m.alt == self.alt
            && m.meta == self.meta
            && !m.alt_graph
    }
}

/// A page's frames as a game's developer wants them while playing: a graph of the last frames' times, the
/// rebuilt ones marked, the costliest elements of a recent frame and why the page was last built again, in a
/// document of its own ([`PerfOverlay::document`]) that the host lays out and draws over the page. Hidden, it
/// keeps nothing and counts nothing; shown, it records each frame into a [`FrameRecorder`] (its times and why
/// it was built again), and counts what a frame costs only a few times a second ([`PerfOverlay::wants_costs`]).
/// Freezing it stops the recording on the frame shown, to step back through ([`PerfOverlay::step`]) and save
/// as a `.ruincap` ([`PerfOverlay::recording`]) that the inspector opens.
///
/// Ruin's window and the C API draw it for you (`ruin::window::Options::perf_overlay`,
/// `ruin_document_show_perf_overlay`); a host of its own does what they do each frame:
///
/// ```
/// use ruin::document::{Document, Viewport};
/// use ruin::render::{CostSource, PerfOverlay};
///
/// let view = Viewport { width: 640.0, height: 360.0, auto_height: false };
/// let mut page = Document::from_html("game.html", r#"<body><p id="score">0</p></body>"#);
/// let mut overlay = PerfOverlay::new();
/// overlay.set_shown(true);
/// for frame in 0..3 {
///     page.set_time(frame as f64 / 60.0);
///     page.update(view);
///     // The costs are counted only when it wants them: here as a GPU would draw the frame, at 1 device pixel per
///     // CSS pixel.
///     let costs = overlay.count_costs(&mut page, 1.0);
///     overlay.sync(&page, costs.as_ref(), CostSource::List);
///     // Laid out over the view, and drawn over the page by a renderer of its own.
///     let doc = overlay.document_mut().unwrap();
///     let damage = doc.update(view);
///     doc.give_back_damage(damage);
/// }
/// assert_eq!(overlay.recorder().frames().len(), 3);
/// ```
pub struct PerfOverlay {
    shown: bool,
    hotkey: Option<Hotkey>,
    /// Whether the hotkey is down: its repeats and its release are the overlay's too.
    held: bool,
    /// The time a frame has, in seconds: the graph's line, and what makes a frame slow.
    budget: f64,
    cost_interval: f64,
    corner: OverlayCorner,
    recorder: FrameRecorder,
    /// The frame shown while frozen, as an index into the recorder's frames.
    pinned: Option<usize>,
    /// The document and what's in it, while shown.
    view: Option<Box<View>>,
    /// How many documents it has made: a new one is drawn afresh.
    generation: u64,
    /// The page time costs were last counted at, and of the frame before the last recorded.
    counted_at: Option<f64>,
    last_time: Option<f64>,
    /// The frames since the numbers were last counted: when that was, how many, their gaps added and the longest,
    /// and their updates added.
    window: Window,
    /// The newest frame built again: its update, the page time, and why.
    rebuilt: Option<(u64, f64, String)>,
    /// What Save said, until the next frame is shown.
    said: Option<String>,
    saves: Saves,
    /// Counts the page's costs for a host with no core that drew it, while the overlay is shown.
    pub(super) counter: CostCounter,
    /// Whether the pointer is over the overlay, and whether a press began on it.
    over: bool,
    pressed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Window {
    start: Option<f64>,
    frames: u32,
    gaps: f64,
    gapped: u32,
    worst: f64,
    update: f64,
}

impl Default for PerfOverlay {
    fn default() -> PerfOverlay {
        PerfOverlay::new()
    }
}

impl PerfOverlay {
    /// An overlay, hidden, with no hotkey, at the top left, for frames of 60 a second.
    pub fn new() -> PerfOverlay {
        PerfOverlay {
            shown: false,
            hotkey: None,
            held: false,
            budget: 1.0 / 60.0,
            cost_interval: OVERLAY_COST_INTERVAL.as_secs_f64(),
            corner: OverlayCorner::TopLeft,
            recorder: FrameRecorder::new(OVERLAY_FRAMES),
            pinned: None,
            view: None,
            generation: 0,
            counted_at: None,
            last_time: None,
            window: Window::default(),
            rebuilt: None,
            said: None,
            saves: Saves::default(),
            counter: CostCounter::default(),
            over: false,
            pressed: false,
        }
    }

    /// Shows it, starting a new recording, or hides it, letting go of its document and frames.
    pub fn set_shown(&mut self, shown: bool) -> Change {
        if shown == self.shown {
            return Change::Unchanged;
        }
        self.shown = shown;
        self.pinned = None;
        self.counted_at = None;
        self.last_time = None;
        self.window = Window::default();
        self.rebuilt = None;
        self.said = None;
        self.over = false;
        self.pressed = false;
        if shown {
            self.recorder.start();
            self.generation += 1;
            self.view = Some(Box::new(View::new(self.corner, self.budget)));
        } else {
            self.recorder = FrameRecorder::new(OVERLAY_FRAMES);
            self.view = None;
            self.counter = CostCounter::default();
        }
        Change::Changed
    }

    pub fn is_shown(&self) -> bool {
        self.shown
    }

    /// Shows it if it's hidden, hides it if it's shown: what its hotkey does.
    pub fn toggle(&mut self) {
        self.set_shown(!self.shown);
    }

    /// Lets `key` show and hide it (see [`PerfOverlay::input`]): a key's name or code with the modifiers held,
    /// joined by `+`, as `F3`, `Ctrl+Shift+P` or `Backquote`. `None`, the default, leaves it to code.
    pub fn set_hotkey(&mut self, key: Option<&str>) -> Change<HotkeyError> {
        let hotkey = match key.map(Hotkey::parse).transpose() {
            Ok(hotkey) => hotkey,
            Err(why) => return Change::Failed(why),
        };
        self.held = false;
        Change::set(&mut self.hotkey, hotkey)
    }

    /// The time a frame has (a 120 Hz game's is 8.3 ms): the graph's line is at it, a bar is tall up to three
    /// times it, and a frame over it is slow. 1/60 s unless told otherwise.
    pub fn set_budget(&mut self, budget: std::time::Duration) -> Change {
        let change = Change::set(&mut self.budget, budget.as_secs_f64().max(1e-4));
        if let Some(view) = &mut self.view {
            view.set_budget(self.budget);
        }
        change
    }

    pub fn budget(&self) -> std::time::Duration {
        std::time::Duration::from_secs_f64(self.budget)
    }

    /// Counts a frame's costs at most once in `interval` (a frame built again sooner, once a fifth of it has
    /// passed): the costliest elements it lists are at most that old. Zero counts every frame, which costs the
    /// most. [`OVERLAY_COST_INTERVAL`] unless told otherwise.
    pub fn set_cost_interval(&mut self, interval: std::time::Duration) -> Change {
        Change::set(&mut self.cost_interval, interval.as_secs_f64())
    }

    pub fn set_corner(&mut self, corner: OverlayCorner) -> Change {
        let change = Change::set(&mut self.corner, corner);
        if let Some(view) = &mut self.view {
            view.set_corner(corner);
        }
        change
    }

    pub fn corner(&self) -> OverlayCorner {
        self.corner
    }

    /// The frames it keeps, oldest first; each has its record and why it was built again, and those whose costs
    /// were counted have their costliest elements.
    pub fn recorder(&self) -> &FrameRecorder {
        &self.recorder
    }

    /// Its frames, by value, to keep in a `.ruincap` file ([`Recording::write_file`]) for the inspector.
    pub fn recording(&self) -> Recording {
        self.recorder.recording()
    }

    /// Its document, to lay out over the view and draw over the page, while it's shown.
    pub fn document(&self) -> Option<&Document> {
        self.view.as_ref().map(|v| &v.doc)
    }

    pub fn document_mut(&mut self) -> Option<&mut Document> {
        self.view.as_mut().map(|v| &mut v.doc)
    }

    /// Which document it shows: a new number each time it's shown, for a host to draw the new one afresh.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Whether to count the costs of `page`'s last update for [`PerfOverlay::sync`]: it's shown and recording, the
    /// update is new to it, and costs were last counted at least the cost interval ago (a fifth of it for a frame
    /// built again).
    pub fn wants_costs(&self, page: &Document) -> bool {
        if !self.shown || self.pinned.is_some() || !self.recorder.wants(page) {
            return false;
        }
        let Some(r) = page.frame_history().last() else {
            return false;
        };
        let since = self.counted_at.map_or(f64::INFINITY, |t| r.time - t);
        // A clock that went back (a page loaded again) counts afresh.
        since < 0.0 || since >= self.cost_interval || (since >= self.cost_interval / 5.0 && why_rebuilt(r).is_some())
    }

    /// The costs of `page`'s last update for [`PerfOverlay::sync`], if it wants them ([`PerfOverlay::wants_costs`]),
    /// counted as a GPU would draw the frame afresh at `scale` device pixels per CSS pixel: for a host that draws on
    /// the CPU or on another thread. One with the core that drew the frame at hand asks that ([`RenderCore::costs`]).
    pub fn count_costs(&mut self, page: &mut Document, scale: f32) -> Option<FrameCosts> {
        self.wants_costs(page)
            .then(|| self.counter.count(page, scale))
            .flatten()
    }

    /// Records `page`'s last update, if it's new and the overlay is shown and live, with `costs` when they were
    /// counted for it (`from` saying how), and brings its document up to date. Call
    /// it once a frame, after the page's update and, where the renderer notes what it did
    /// ([`Document::note_render`]), after that.
    pub fn sync(&mut self, page: &Document, costs: Option<&FrameCosts>, from: CostSource) {
        let Some(view) = &mut self.view else { return };
        view.doc.set_time(page.time());
        if self.pinned.is_none() && self.recorder.wants(page) {
            let report = match costs {
                Some(costs) => FrameReport::of(page, costs, from, OVERLAY_ELEMENTS),
                None => FrameReport::uncounted(page),
            };
            let Some(record) = report.record else { return };
            if costs.is_some() {
                self.counted_at = Some(record.time);
            }
            let gap = self.last_time.map(|t| record.time - t).filter(|g| *g >= 0.0);
            self.last_time = Some(record.time);
            if let Some(why) = &report.rebuilt {
                self.rebuilt = Some((report.frame, record.time, view::rebuild_text(why)));
            }
            let w = &mut self.window;
            let start = *w.start.get_or_insert(record.time);
            w.frames += 1;
            if let Some(g) = gap.filter(|g| *g < IDLE) {
                w.gaps += g;
                w.gapped += 1;
                w.worst = w.worst.max(g);
            }
            w.update += record.timings.total.as_secs_f64();
            let class = bar_class(gap, report.rebuilt.is_some(), self.budget);
            let height = gap.unwrap_or(record.timings.total.as_secs_f64());
            let counted = !report.elements.is_empty();
            if counted {
                view.show_costs(&report, None);
            }
            self.recorder.push_drawn(page, report);
            self.said = None;
            view.push_bar(class, height / (3.0 * self.budget));
            if record.time - start >= REFRESH || record.time < start {
                view.show_numbers(&self.window, record.time, self.rebuilt.as_ref());
                self.window = Window {
                    start: Some(record.time),
                    ..Window::default()
                };
            }
        }
        self.show_pinned();
    }

    /// Notes what the renderer did with `page`'s update `frame`, for a renderer that's told after the overlay
    /// recorded the frame (one on another thread): where it built the frame again, the frame's bar is marked and
    /// the last rebuild says why. True when it was built again, and the overlay changed. A renderer that draws the
    /// update before [`PerfOverlay::sync`] tells the page instead ([`Document::note_render`]).
    pub fn note_render(&mut self, page: &Document, frame: u64, mut note: RenderNote) -> bool {
        let Some(view) = &mut self.view else { return false };
        let (Some(i), len) = (self.recorder.position(frame), self.recorder.frames().len()) else {
            return false;
        };
        let Some(report) = self.recorder.frame_mut(frame) else {
            return false;
        };
        let Some(time) = report.record.as_ref().map(|r| r.time) else {
            return false;
        };
        // The page's list is the frame's while it's the newest: then the command names its element.
        let newest = page.frame_history().last().is_some_and(|r| r.frame == frame);
        if note.element.is_none() && newest {
            note.element = note.cmd.and_then(|c| page.command_owner(c as usize));
        }
        let was = report.rebuilt.is_some();
        report.note_render(page, note);
        let Some(why) = &report.rebuilt else { return false };
        if !was {
            view.mark_rebuilt(view.slot_of(i, len));
        }
        if self.rebuilt.as_ref().is_none_or(|(f, ..)| *f <= frame) {
            self.rebuilt = Some((frame, time, view::rebuild_text(why)));
        }
        true
    }

    /// Whether [`PerfOverlay::input`] may take anything: it's shown, or has a hotkey. A host skips it otherwise.
    pub fn takes_input(&self) -> bool {
        self.shown || self.hotkey.is_some()
    }

    /// Takes `input` if it's the overlay's, in the view's CSS pixels: its hotkey (down, repeats and up), and
    /// while it's shown, the pointer over it (its buttons, and a click on its graph freezing it on that frame).
    /// Returns whether it took it: the host doesn't give it to the page.
    pub fn input(&mut self, input: Input<'_>) -> bool {
        if let Input::Key(e) = input {
            return self.key(&e);
        }
        if !self.shown {
            return false;
        }
        let point = match input {
            Input::PointerMove(p) | Input::PointerDown { pointer: p, .. } | Input::PointerUp { pointer: p, .. } => {
                Some((p.x, p.y))
            }
            Input::Wheel { .. } => None,
            Input::PointerLeave(_) | Input::PointerCancel(_) | Input::Blur => {
                if let Some(view) = &mut self.view {
                    view.doc.input(User::FIRST, input);
                }
                self.over = false;
                self.pressed = false;
                return false;
            }
            _ => return false,
        };
        let Some(view) = &mut self.view else { return false };
        let inside = point.is_some_and(|(x, y)| view.holds(x, y));
        match input {
            Input::Wheel { .. } => self.over,
            Input::PointerMove(p) => {
                if inside || self.pressed {
                    view.doc.input(User::FIRST, input);
                    self.over = inside;
                    true
                } else {
                    if std::mem::take(&mut self.over) {
                        view.doc.input(User::FIRST, Input::PointerLeave(p));
                    }
                    false
                }
            }
            Input::PointerDown { pointer, .. } if inside => {
                self.pressed = true;
                self.over = true;
                view.doc.input(User::FIRST, input);
                if let Some(i) = view.graph_frame(pointer.x, pointer.y, &self.recorder) {
                    self.pin(i);
                }
                true
            }
            Input::PointerUp { .. } if self.pressed => {
                self.pressed = false;
                let r = view.doc.input(User::FIRST, input);
                if let KeyOutcome::Activated(node) = r.outcome
                    && let Some(button) = view.button(node)
                {
                    self.press(button);
                }
                true
            }
            _ => false,
        }
    }

    fn key(&mut self, e: &KeyEvent<'_>) -> bool {
        let Some(hotkey) = &self.hotkey else { return false };
        if self.held && hotkey.is_key(e) {
            self.held = e.down;
            return true;
        }
        if e.down && !e.repeat && hotkey.matches(e) {
            self.held = true;
            self.toggle();
            return true;
        }
        false
    }

    fn press(&mut self, button: view::Button) {
        use view::Button;
        match button {
            Button::Freeze if self.pinned.is_some() => self.live(),
            Button::Freeze => self.freeze(),
            Button::BackRebuilt => self.step_rebuilt(Toward::Previous),
            Button::Back => self.step(-1),
            Button::Forward => self.step(1),
            Button::ForwardRebuilt => self.step_rebuilt(Toward::Next),
            Button::Save => {
                self.freeze();
                // What came of it is on the overlay.
                let _ = self.save();
            }
        }
    }

    /// Saves its frames in a `.ruincap` file in `RUIN_CAPTURE_DIR`, or else the current directory, as its Save
    /// button does, and says where (or why it couldn't) on the overlay. Returns the file's path. A host that keeps
    /// the files itself ([`PerfOverlay::set_saves_to_host`]) has it from [`PerfOverlay::take_save`], and the path is
    /// the file's name.
    pub fn save(&mut self) -> std::io::Result<std::path::PathBuf> {
        let frames = self.recorder.frames();
        let (first, last) = (
            frames.front().map_or(0, |f| f.frame),
            frames.back().map_or(0, |f| f.frame),
        );
        let (n, bytes) = (frames.len(), self.recording().save());
        let result = self.saves.save(format!("ruin-frames-{first}-{last}.ruincap"), bytes);
        self.said = Some(match &result {
            Ok(path) => format!("Saved {n} frames to {}", path.display()),
            Err(e) => e.to_string(),
        });
        if let Some(view) = &mut self.view {
            view.dirty = true;
        }
        self.show_pinned();
        result.map_err(|e| e.error)
    }

    /// Gives what Save saves to the host, from [`PerfOverlay::take_save`], rather than writing it to a file: for a
    /// host with no files, as in a browser. Off by default.
    pub fn set_saves_to_host(&mut self, on: bool) -> Change {
        self.saves.set_to_host(on)
    }

    /// The oldest save the host hasn't had, when it keeps them ([`PerfOverlay::set_saves_to_host`]).
    pub fn take_save(&mut self) -> Option<SavedCapture> {
        self.saves.take()
    }

    /// Stops on the newest frame, to step back from: the recording waits until it's live again.
    pub fn freeze(&mut self) {
        if self.pinned.is_none()
            && let Some(last) = self.recorder.frames().len().checked_sub(1)
        {
            self.pin(last);
        }
    }

    /// Goes back to the live frames, recording again after the ones it has.
    pub fn live(&mut self) {
        if self.pinned.take().is_some() {
            self.recorder.resume();
            if let Some(view) = &mut self.view {
                view.dirty = true;
            }
            self.show_pinned();
        }
    }

    /// Whether it's frozen on a frame.
    pub fn is_frozen(&self) -> bool {
        self.pinned.is_some()
    }

    /// Shows the frame `by` frames on from the one shown (from the newest when live), freezing it.
    pub fn step(&mut self, by: isize) {
        if let Some(i) = self.recorder.step(self.pinned, by) {
            self.pin(i);
        }
    }

    /// Shows the nearest frame built again before the one shown (or after it), freezing it; from the
    /// newest when live. Where there's none, it says so.
    pub fn step_rebuilt(&mut self, toward: Toward) {
        match self.recorder.step_rebuilt(self.pinned, toward) {
            Some(i) => self.pin(i),
            None => {
                self.freeze();
                let which = match toward {
                    Toward::Next => "after",
                    Toward::Previous => "before",
                };
                let kept = self.recorder.frames().len();
                self.said = Some(format!("None built again {which} it, of the {kept} kept"));
                if let Some(view) = &mut self.view {
                    view.dirty = true;
                }
                self.show_pinned();
            }
        }
    }

    /// Shows frame `i` (an index into [`PerfOverlay::recorder`]'s frames), freezing it.
    pub fn pin(&mut self, i: usize) {
        if i >= self.recorder.frames().len() || !self.shown {
            return;
        }
        self.recorder.stop();
        self.pinned = Some(i);
        self.said = None;
        if let Some(view) = &mut self.view {
            view.dirty = true;
        }
        self.show_pinned();
    }

    /// The frame it's frozen on.
    pub fn pinned(&self) -> Option<&FrameReport> {
        self.recorder.frames().get(self.pinned?)
    }

    /// Brings the document up to date with what it's frozen on, or with going live.
    fn show_pinned(&mut self) {
        let Some(view) = &mut self.view else { return };
        if !std::mem::take(&mut view.dirty) {
            return;
        }
        let frames = self.recorder.frames();
        match self.pinned {
            Some(i) => {
                let f = &frames[i];
                let gap = i.checked_sub(1).and_then(|b| {
                    Some(f.record.as_ref()?.time - frames[b].record.as_ref()?.time).filter(|g| *g >= 0.0)
                });
                view.show_frame(f, gap, i, frames.len(), self.said.as_deref());
                // Its costs, or else the nearest counted before it.
                let counted = (0..=i).rev().find(|&b| !frames[b].elements.is_empty());
                match counted {
                    Some(b) => view.show_costs(&frames[b], (b != i).then_some(f.frame)),
                    None => view.show_uncounted(),
                }
                let slot = view.slot_of(i, frames.len());
                view.mark(Some(slot));
            }
            None => {
                view.mark(None);
                view.show_live(self.said.as_deref());
            }
        }
    }
}

/// A bar's class: rebuilt, idle (the host drew nothing for a while), a hitch (over twice the budget), slow (over
/// a quarter more than it), or none.
fn bar_class(gap: Option<f64>, rebuilt: bool, budget: f64) -> &'static str {
    match gap {
        _ if rebuilt => "rebuilt",
        Some(g) if g >= IDLE => "idle",
        Some(g) if g > 2.0 * budget => "hitch",
        Some(g) if g > 1.25 * budget => "slow",
        _ => "",
    }
}

impl FrameReport {
    /// Reports `page`'s live frame without counting its costs: its record and why it was built again, for the
    /// element that was why. What a recorder keeps of the frames between those it counts.
    pub fn uncounted(page: &Document) -> FrameReport {
        let record = page.frame_history().last().copied();
        let rebuilt = record.as_ref().and_then(why_rebuilt).map(|r| Rebuild {
            element: r.node.and_then(|n| page.captured_elements(&[n]).into_iter().next()),
            ..r
        });
        FrameReport {
            frame: record.map_or(0, |r| r.frame),
            record,
            rebuilt,
            ..FrameReport::default()
        }
    }
}
