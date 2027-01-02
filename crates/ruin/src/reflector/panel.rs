//! Renderer-neutral inspector panel shared by native and foreign hosts.

use crate::Change;
use crate::document::{Document, EventCursor, EventKind, NodeId, Rect, Toward};
use crate::reflector::Reflector;
use crate::widgets::{Edge, resize_rect};

const HTML: &str = r#"<html><head><style>
html, body { margin:0; background:transparent; }
#screen { position:fixed; left:0; top:0; right:0; bottom:0; pointer-events:none; }
#highlight { position:fixed; pointer-events:none; border:2px solid #48bdff;
    background:rgba(72,189,255,0.12); display:none; box-sizing:border-box; }
#highlight.pointed { border:2px dashed #ffd166; background:rgba(255,209,102,0.10); }
#inspector { position:fixed; right:0; top:0; width:380px; max-width:100%; height:100vh;
    box-sizing:border-box; background:#1a1d25; color:#e6e9ef; border-left:1px solid #3a4152;
    display:flex; flex-direction:column; font-size:12px;
    --ru-line-strong:#3a4152; --ru-accent:#7c5cff; --ru-accent-soft:rgba(124,92,255,0.35); }
#inspector.floating { border:1px solid #4a5366; border-radius:8px; overflow:hidden;
    box-shadow:0 14px 40px rgba(0,0,0,0.5); }
#inspector.full, #inspector.window { left:0; top:0; width:100%; height:100%; border:0; }
#inspector-bar { display:flex; align-items:center; gap:6px; flex-shrink:0; padding:5px 6px 5px 10px;
    background:#252a35; border-bottom:1px solid #2c3240; cursor:move; user-select:none; }
#inspector.full #inspector-bar, #inspector.window #inspector-bar { cursor:default; }
#inspector-bar h2 { margin:0; font-size:13px; font-weight:600; flex:1; white-space:nowrap; overflow:hidden;
    text-overflow:ellipsis; user-select:none; }
#inspector-bar button { font-size:11px; padding:2px 8px; min-height:0; border-radius:4px; border:1px solid #3a4152;
    background:#2f3543; color:#e6e9ef; cursor:pointer; white-space:nowrap; }
#inspector-bar button:hover { background:#7c5cff; border-color:#7c5cff; color:white; }
#inspector-bar button.none { display:none; }
#inspector-body { flex:1; display:flex; flex-direction:column; min-height:0; overflow:hidden; }
#reflector { flex:1; min-height:0; }
#inspector .ru-edge { display:none; }
#inspector.floating .ru-edge, #inspector.docked .ru-edge.w { display:block; }
#inspector .ru-edge:hover, #inspector .ru-edge.held { background:rgba(124,92,255,0.6); }
</style></head><body><div id="screen"></div><div id="highlight"></div><section id="inspector" class="docked">
<div id="inspector-bar" title="Ctrl+Shift+W or Escape closes; Ctrl+Tab switches tabs. Drag this bar to float the panel."><h2>Ruin inspector</h2>
<button id="inspector-window" class="none" title="Open the inspector in a window of its own">Window</button>
<button id="inspector-place" title="Float the panel over the page">Float</button>
<button id="inspector-full" title="Fill the window with the inspector">Expand</button>
<button id="inspector-close" title="Close the inspector (Ctrl+Shift+W)">Close</button></div>
<div id="inspector-body"><div id="reflector"></div></div>
<div class="ru-edge n"></div><div class="ru-edge s"></div><div class="ru-edge w"></div><div class="ru-edge e"></div>
<div class="ru-edge nw"></div><div class="ru-edge ne"></div><div class="ru-edge sw"></div><div class="ru-edge se"></div>
</section></body></html>"#;

/// The page window's outline of the picked element, when the panel is in a window of its own: see [`PageHighlight`].
const HIGHLIGHT_HTML: &str = r#"<html><head><style>
html, body { margin:0; background:transparent; }
#highlight { position:fixed; pointer-events:none; border:2px solid #48bdff;
    background:rgba(72,189,255,0.12); display:none; box-sizing:border-box; }
#highlight.pointed { border:2px dashed #ffd166; background:rgba(255,209,102,0.10); }
</style></head><body><div id="highlight"></div></body></html>"#;

/// Where the panel is: docked down the right edge (as wide as it was dragged by its left edge), floating as a
/// window at a place and size of its own, filling the page's window as a whole tool, or in an OS window of its
/// own that the host opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelPlace {
    Docked,
    Floating(Rect),
    /// Filling the overlay: the inspector as a whole tool, its sections side by side.
    Full,
    /// In a window of its own: the panel fills its document, which the host shows in that window, and the page's
    /// window shows only the outline of what's picked, drawn with a [`PageHighlight`].
    Window,
}

/// What a press on the panel's chrome is doing.
#[derive(Clone, Copy)]
enum Grab {
    /// Moving the panel by its bar, from where the press began and where the panel was.
    Move { from: (f32, f32), at: PanelPlace },
    /// Sizing a floating panel by one of its edges or corners.
    Size { from: (f32, f32), at: Rect, edge: Edge },
    /// Sizing a docked panel by its left edge, from the width it had.
    Width { from: f32, at: f32 },
}

/// How far a docked panel's bar is dragged before it comes off as a window.
const TEAR_OFF: f32 = 6.0;
/// The smallest a floating panel gets, and how much of it stays on screen.
const MIN_W: f32 = 260.0;
const MIN_H: f32 = 180.0;
const KEEP: f32 = 48.0;
/// How wide a docked panel opens.
const DOCK_W: f32 = 380.0;

/// What the inspected page's last update did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PageUpdate {
    /// Nothing: `damage` was `Damage::None`.
    Unchanged,
    Changed,
}

ruin_css::when!(PageUpdate: Changed else Unchanged);

/// The inspector's widgets and highlight, in a separate document owned by the host.
/// Keep the document returned by `create` paired with this panel.
pub struct InspectorPanel {
    pub(crate) reflector: Reflector,
    panel: NodeId,
    highlight: NodeId,
    highlight_rect: Option<Rect>,
    highlight_pointed: bool,
    /// Whether the highlight is drawn by the page's window, not the overlay: the panel is in a window of its own.
    highlight_away: bool,
    dirty: bool,
    /// The picked element whose outline line was last scrolled into view.
    pub(super) revealed: Option<NodeId>,
    /// Whether the page's next update records what it touched, for the frame capture taken after it.
    pub(super) capturing: bool,
    /// Counts the page's costs when the host has no core that drew it, while the Cost section shows or records.
    pub(super) counter: crate::render::CostCounter,
    chrome: Chrome,
}

/// The window chrome around the inspector: its bar, buttons and edges, and where it is.
struct Chrome {
    screen: NodeId,
    bar: NodeId,
    window_button: NodeId,
    place_button: NodeId,
    full_button: NodeId,
    close_button: NodeId,
    events: EventCursor,
    place: PanelPlace,
    /// Where the panel was before it filled the overlay, for Restore.
    before_full: PanelPlace,
    /// How wide the docked panel is.
    dock_w: f32,
    /// Whether the host can give the panel a window of its own: its Window button shows.
    windows: bool,
    /// What was last written to the panel's style: its place, its docked width and whether windows are offered.
    shown: Option<(PanelPlace, f32, bool)>,
    grab: Option<Grab>,
    held: Option<NodeId>,
    close: bool,
}

impl InspectorPanel {
    /// Make a transparent overlay document and mount its inspector widgets.
    pub fn create(page: &mut Document) -> (Document, Self) {
        let mut doc = Document::from_html("ruin-inspector.html", HTML);
        let root = doc.element_by_id("reflector").unwrap();
        let mut panel = Self {
            reflector: Reflector::mount(&mut doc, root).expect("the inspector root exists"),
            panel: doc.element_by_id("inspector").unwrap(),
            highlight: doc.element_by_id("highlight").unwrap(),
            highlight_rect: None,
            highlight_pointed: false,
            highlight_away: false,
            dirty: true,
            revealed: None,
            capturing: false,
            counter: Default::default(),
            chrome: Chrome {
                screen: doc.element_by_id("screen").unwrap(),
                bar: doc.element_by_id("inspector-bar").unwrap(),
                window_button: doc.element_by_id("inspector-window").unwrap(),
                place_button: doc.element_by_id("inspector-place").unwrap(),
                full_button: doc.element_by_id("inspector-full").unwrap(),
                close_button: doc.element_by_id("inspector-close").unwrap(),
                events: EventCursor::default(),
                place: PanelPlace::Docked,
                before_full: PanelPlace::Docked,
                dock_w: DOCK_W,
                windows: false,
                shown: None,
                grab: None,
                held: None,
                close: false,
            },
        };
        panel.reflector.observe_events(page);
        // It opens pointing, as a widget reflector does: point at the page to see what's there.
        panel.reflector.start_picking();
        (doc, panel)
    }

    /// Where the panel is.
    pub fn place(&self) -> PanelPlace {
        self.chrome.place
    }

    /// Dock the panel, float it (kept on screen at the next sync), fill the overlay with it, or put it in a window
    /// of its own. A host that shows [`PanelPlace::Window`] opens that window when it sees the place and closes it
    /// when the place changes, as the panel's own buttons change it.
    pub fn set_place(&mut self, place: PanelPlace) -> Change {
        if place == PanelPlace::Full && self.chrome.place != PanelPlace::Full {
            self.chrome.before_full = self.chrome.place;
        }
        self.chrome.grab = None;
        Change::set(&mut self.chrome.place, place)
    }

    /// Says whether the host can show the panel in a window of its own: the panel's Window button shows, and
    /// pressing it sets [`PanelPlace::Window`]. Off by default.
    pub fn set_windows(&mut self, can: bool) -> Change {
        Change::set(&mut self.chrome.windows, can)
    }

    /// Whether the outline of what's picked shows over the page: the host draws the overlay's own outline, or with
    /// the panel in a window of its own, a [`PageHighlight`].
    pub fn highlight_pointed(&self) -> bool {
        self.highlight_pointed
    }

    /// Whether the panel's Close button was pressed since the host last asked: the host closes the inspector
    /// as it does for Ctrl+Shift+W.
    pub fn take_close_request(&mut self) -> bool {
        std::mem::take(&mut self.chrome.close)
    }

    /// The code or markup line clicked in the details since the host last asked, for the host to open in the
    /// developer's editor: see [`crate::reflector::open_in_editor`].
    pub fn take_open_request(&mut self) -> Option<crate::document::CodeSite> {
        self.reflector.take_open_request()
    }

    /// Whether the Frame section's Capture frame was pressed since the host last asked: see
    /// [`crate::reflector::Reflector::take_capture_request`].
    pub fn take_capture_request(&mut self) -> bool {
        self.reflector.take_capture_request()
    }

    /// Shows a captured frame in the Frame section.
    pub fn show_capture(&mut self, capture: crate::render::capture::FrameCapture) {
        self.reflector.show_capture(capture);
        self.dirty = true;
    }

    /// Whether the Cost section wants the page's costs counted now: see
    /// [`crate::reflector::Reflector::costs_wanted`].
    pub fn costs_wanted(&mut self, page: &Document) -> bool {
        self.reflector.costs_wanted(page)
    }

    /// Shows what each element of `page`'s live frame costs in the Cost section: see
    /// [`crate::reflector::Reflector::show_costs`].
    pub fn show_costs(&mut self, page: &Document, costs: &crate::render::FrameCosts, drawn: bool) {
        self.reflector.show_costs(page, costs, drawn);
    }

    /// Opens a recording in the Cost section: see [`crate::reflector::Reflector::show_recording`].
    pub fn show_recording(&mut self, recording: crate::render::Recording) {
        self.reflector.show_recording(recording);
        self.dirty = true;
    }

    /// Starts recording the page's frames, or stops: see [`crate::reflector::Reflector::set_recording`].
    pub fn set_recording(&mut self, on: bool) -> Change {
        self.dirty = true;
        self.reflector.set_recording(on)
    }

    /// Records the page's frames to say what to change in them: see [`crate::reflector::Reflector::record_to_fix`].
    pub fn record_to_fix(&mut self) {
        self.reflector.record_to_fix();
        self.dirty = true;
    }

    /// Stops that, and says it: see [`crate::reflector::Reflector::stop_recording_to_fix`].
    pub fn stop_recording_to_fix(&mut self) {
        self.reflector.stop_recording_to_fix();
        self.dirty = true;
    }

    /// Whether it needs the page's next frame even when the page is at rest: it plays a captured frame, or waits for an
    /// update to capture or to weigh. A host that draws only what changes asks for one.
    pub fn wants_frame(&self) -> bool {
        self.capturing || self.dirty || self.reflector.frame.wants_frame()
    }

    /// Gives what the Save buttons save to the host rather than writing it to a file: see
    /// [`crate::reflector::Reflector::set_saves_to_host`].
    pub fn set_saves_to_host(&mut self, on: bool) -> Change {
        self.reflector.set_saves_to_host(on)
    }

    /// The oldest save the host hasn't had: see [`crate::reflector::Reflector::take_save`].
    pub fn take_save(&mut self) -> Option<crate::render::SavedCapture> {
        self.reflector.take_save()
    }

    /// The Cost section's recorder: see [`crate::reflector::Reflector::recorder`].
    pub fn recorder(&self) -> &crate::render::FrameRecorder {
        self.reflector.recorder()
    }

    /// The frame the Draw section shows, captured: see [`crate::reflector::Reflector::capture`].
    pub fn capture(&self) -> Option<&crate::render::capture::FrameCapture> {
        self.reflector.capture()
    }

    /// Shows a frame report in the Cost section: see [`crate::reflector::Reflector::show_report`].
    pub fn show_report(&mut self, page: &Document, report: crate::render::FrameReport) {
        self.reflector.show_report(page, report);
    }

    /// The frame report the Cost section shows, if it has one.
    pub fn cost_report(&self) -> Option<&crate::render::FrameReport> {
        self.reflector.cost_report()
    }

    pub fn selected(&self) -> Option<NodeId> {
        self.reflector.selected()
    }
    pub fn picking(&self) -> bool {
        self.reflector.picking()
    }
    pub fn highlight_rect(&self) -> Option<Rect> {
        self.highlight_rect
    }

    /// Select a page node, or clear selection after replacing the inspected page.
    pub fn select(&mut self, node: Option<NodeId>) {
        self.reflector.select(node);
        self.dirty = true;
    }

    /// Replace the observed page, discarding old event IDs as well as selection.
    pub fn observe(&mut self, page: &mut Document) {
        self.select(None);
        self.reflector.observe_events(page);
    }

    /// Pick in page coordinates. The host consumes the whole selection gesture.
    pub fn pick(&mut self, page: &Document, x: f32, y: f32) {
        self.reflector.pick(page, x, y);
        self.dirty = true;
    }

    /// While picking, selects what's under the pointer at page coordinates `(x, y)` as it moves
    /// ([`crate::reflector::Reflector::hover`]). The host keeps the move from the page.
    pub fn hover(&mut self, page: &Document, x: f32, y: f32) {
        if self.reflector.hover(page, x, y) {
            self.dirty = true;
        }
    }

    /// Shows the next section (or the one before), as Ctrl+Tab (Ctrl+Shift+Tab) does: see
    /// [`crate::reflector::Reflector::next_section`].
    pub fn next_section(&mut self, toward: Toward) -> &'static str {
        self.reflector.next_section(toward)
    }

    /// Whether its sections are side by side, the panel being wide enough: see [`crate::reflector::Reflector::is_wide`].
    pub fn is_wide(&self) -> bool {
        self.reflector.is_wide()
    }

    /// Shows section `name`: see [`crate::reflector::Reflector::show_section`].
    pub fn show_section(&mut self, name: &str) -> bool {
        self.reflector.show_section(name)
    }

    /// Starts picking, as the panel's Pick button does: what's under the pointer is selected as it moves, until a
    /// click keeps it or Escape stops. The panel opens picking.
    pub fn start_picking(&mut self) {
        self.reflector.start_picking();
    }

    /// Stops picking and keeps what's picked: the host's Escape while [`InspectorPanel::picking`].
    pub fn stop_picking(&mut self) {
        self.reflector.stop_picking();
    }

    /// Whether an overlay-coordinate pointer is over the inspector panel: anywhere when it fills the overlay,
    /// nowhere when it's in a window of its own.
    pub fn contains(&self, overlay: &Document, x: f32, y: f32) -> bool {
        match self.chrome.place {
            PanelPlace::Window => return false,
            PanelPlace::Full => return true,
            _ => {}
        }
        // Until the first frame establishes hit regions, an opening overlay owns
        // pointer input. Queued clicks must not reach the page behind it.
        if overlay.current().is_none() {
            return true;
        }
        overlay
            .element_rect(self.panel)
            .is_some_and(|r| x >= r.x && y >= r.y && x < r.right() && y < r.bottom())
    }

    /// Apply panel events and refresh inspected data before updating the overlay, `update` saying what the page's own
    /// update did.
    /// `scroll` is the host's vertical translation of the entire inspected page.
    pub fn sync(&mut self, overlay: &mut Document, page: &Document, update: PageUpdate, scroll: f32) {
        self.chrome.handle(overlay, self.panel);
        let old = self.reflector.selected();
        self.reflector.update(overlay);
        if update == PageUpdate::Changed || self.dirty || old != self.reflector.selected() {
            self.reflector.inspect(page);
            self.reflector.update(overlay);
            self.dirty = false;
        } else if self.reflector.refresh_events(page) {
            self.reflector.update(overlay);
        }
        // A new pick shows its line in the outline, once the line is laid out.
        let picked = self.reflector.selected();
        if picked != self.revealed && self.reflector.reveal(overlay) {
            self.revealed = picked;
        }
        // A row under the pointer shows where its element is, dashed; otherwise the pick is outlined.
        let pointed = self.reflector.pointed(overlay).filter(|&n| Some(n) != picked);
        let rect = pointed
            .map_or_else(|| self.reflector.highlight(page), |n| page.drawn_rect(n))
            .map(|mut r| {
                r.y -= scroll;
                r
            });
        let window = self.chrome.place == PanelPlace::Window;
        let drawn = rect.filter(|_| !window);
        if rect != self.highlight_rect || pointed.is_some() != self.highlight_pointed || window != self.highlight_away {
            if let Some(r) = drawn {
                overlay.set_attr(
                    self.highlight,
                    "style",
                    Some(&format!(
                        "display:block;left:{}px;top:{}px;width:{}px;height:{}px",
                        r.x, r.y, r.w, r.h
                    )),
                );
            } else {
                overlay.set_attr(self.highlight, "style", Some("display:none"));
            }
            overlay.set_attr(self.highlight, "class", pointed.map(|_| "pointed"));
            self.highlight_rect = rect;
            self.highlight_pointed = pointed.is_some();
            self.highlight_away = window;
        }
        self.chrome.show(overlay, self.panel);
        overlay.set_screen_density(page.screen_density());
        overlay.set_time(page.current().map_or(0.0, |f| f.display_list.time));
    }
}

impl Chrome {
    /// Moves, sizes, floats, docks, expands or closes the panel for what was done to its chrome since the last sync.
    fn handle(&mut self, overlay: &mut Document, panel: NodeId) {
        let screen = overlay.element_rect(self.screen);
        let events = self.events.read(overlay).to_vec();
        for e in events {
            let tree = overlay.tree();
            let on = |part: NodeId| tree.is_inside(e.node, part);
            let edge = Edge::of(overlay, panel, e.node);
            match e.kind {
                EventKind::Activated if on(self.close_button) => self.close = true,
                EventKind::Activated if on(self.window_button) => {
                    self.grab = None;
                    self.place = match self.place {
                        PanelPlace::Window => PanelPlace::Docked,
                        _ => PanelPlace::Window,
                    };
                }
                EventKind::Activated if on(self.full_button) => {
                    self.grab = None;
                    self.place = match self.place {
                        PanelPlace::Full => self.before_full,
                        at => {
                            self.before_full = at;
                            PanelPlace::Full
                        }
                    };
                }
                EventKind::Activated if on(self.place_button) => {
                    self.grab = None;
                    self.place = match self.place {
                        PanelPlace::Docked => {
                            let docked = overlay
                                .element_rect(panel)
                                .unwrap_or(Rect::new(0.0, 0.0, DOCK_W, 600.0));
                            PanelPlace::Floating(float_from(docked, screen))
                        }
                        _ => PanelPlace::Docked,
                    };
                }
                EventKind::Press { x, y } if edge.is_some() => {
                    let held = std::iter::once(e.node).chain(tree.ancestors(e.node)).find(|&n| {
                        overlay
                            .atoms()
                            .get("ru-edge")
                            .is_some_and(|c| tree.element(n).is_some_and(|el| el.has_class(c)))
                    });
                    match (self.place, edge) {
                        (PanelPlace::Floating(at), Some(edge)) => {
                            self.grab = Some(Grab::Size { from: (x, y), at, edge });
                            self.held = held;
                        }
                        (PanelPlace::Docked, Some(Edge::Left)) => {
                            self.grab = Some(Grab::Width {
                                from: x,
                                at: self.dock_w,
                            });
                            self.held = held;
                        }
                        _ => {}
                    }
                }
                EventKind::Press { x, y }
                    if on(self.bar)
                        && ![
                            self.window_button,
                            self.place_button,
                            self.full_button,
                            self.close_button,
                        ]
                        .into_iter()
                        .any(on)
                        && matches!(self.place, PanelPlace::Docked | PanelPlace::Floating(_)) =>
                {
                    self.grab = Some(Grab::Move {
                        from: (x, y),
                        at: self.place,
                    });
                }
                EventKind::Drag { x, y } => match self.grab {
                    Some(Grab::Move {
                        from,
                        at: PanelPlace::Floating(r),
                    }) => {
                        let moved = Rect::new(r.x + x - from.0, r.y + y - from.1, r.w, r.h);
                        self.place = PanelPlace::Floating(keep_on(moved, screen));
                    }
                    Some(Grab::Move {
                        from,
                        at: PanelPlace::Docked,
                    }) => {
                        if (x - from.0).hypot(y - from.1) >= TEAR_OFF {
                            // Torn off: a window under the pointer, held where the bar was grabbed.
                            let docked = overlay
                                .element_rect(panel)
                                .unwrap_or(Rect::new(0.0, 0.0, DOCK_W, 600.0));
                            let r = float_from(docked, screen);
                            let held = ((from.0 - docked.x).min(r.w - 20.0).max(20.0), from.1 - docked.y);
                            let r = keep_on(Rect::new(x - held.0, y - held.1, r.w, r.h), screen);
                            self.place = PanelPlace::Floating(r);
                            self.grab = Some(Grab::Move {
                                from: (x, y),
                                at: self.place,
                            });
                        }
                    }
                    Some(Grab::Move { .. }) => {}
                    Some(Grab::Size { from, at, edge }) => {
                        let r = resize_rect(at, edge, (x - from.0, y - from.1), (MIN_W, MIN_H), screen);
                        self.place = PanelPlace::Floating(r);
                    }
                    Some(Grab::Width { from, at }) => {
                        let most = screen.map_or(f32::INFINITY, |s| s.w).max(MIN_W);
                        self.dock_w = (at + from - x).round().clamp(MIN_W, most);
                    }
                    None => {}
                },
                EventKind::Release => {
                    self.grab = None;
                    if let Some(h) = self.held.take() {
                        overlay.set_class(h, "held", false);
                    }
                }
                _ => {}
            }
        }
        if let Some(h) = self.held.filter(|_| self.grab.is_some()) {
            overlay.set_class(h, "held", true);
        }
        if let (PanelPlace::Floating(r), None) = (self.place, self.grab) {
            // A window resized smaller keeps the panel's bar within reach.
            self.place = PanelPlace::Floating(keep_on(r, screen));
        }
    }

    /// Writes the panel's place to its style, when it changed.
    fn show(&mut self, overlay: &mut Document, panel: NodeId) {
        let now = (self.place, self.dock_w, self.windows);
        if self.shown == Some(now) {
            return;
        }
        let (class, style) = match self.place {
            PanelPlace::Docked => ("docked", Some(format!("width:{}px", self.dock_w))),
            PanelPlace::Floating(r) => (
                "floating",
                Some(format!("left:{}px;top:{}px;width:{}px;height:{}px", r.x, r.y, r.w, r.h)),
            ),
            PanelPlace::Full => ("full", None),
            PanelPlace::Window => ("window", None),
        };
        overlay.set_attr(panel, "style", style.as_deref());
        overlay.set_attr(panel, "class", Some(class));
        let window = self.place == PanelPlace::Window;
        overlay.set_text(self.window_button, if window { "Into page" } else { "Window" });
        overlay.set_class(self.window_button, "none", !self.windows);
        overlay.set_text(
            self.place_button,
            if matches!(self.place, PanelPlace::Floating(_)) {
                "Dock"
            } else {
                "Float"
            },
        );
        overlay.set_class(self.place_button, "none", window || self.place == PanelPlace::Full);
        overlay.set_text(
            self.full_button,
            if self.place == PanelPlace::Full {
                "Restore"
            } else {
                "Expand"
            },
        );
        overlay.set_class(self.full_button, "none", window);
        self.shown = Some(now);
    }
}

/// A floating window made from the docked panel: as wide, about three quarters as tall, a little in from the
/// right edge.
fn float_from(docked: Rect, screen: Option<Rect>) -> Rect {
    let h = (docked.h * 0.72).clamp(MIN_H, 560.0);
    let r = Rect::new(docked.x - 40.0, 40.0, docked.w.max(MIN_W), h);
    keep_on(r, screen)
}

/// `r` moved so its bar stays on `screen`, with at least [`KEEP`] pixels of it showing across.
fn keep_on(mut r: Rect, screen: Option<Rect>) -> Rect {
    if let Some(s) = screen {
        r.x = r.x.min(s.right() - KEEP).max(s.x + KEEP - r.w);
        r.y = r.y.min(s.bottom() - KEEP).max(s.y);
    }
    r
}

/// The outline of what's picked over the page, for the page's window while the inspector's panel is in a window
/// of its own ([`PanelPlace::Window`]): a transparent document with only the outline, which the host draws over
/// the page as it draws the overlay.
pub struct PageHighlight {
    highlight: NodeId,
    shown: Option<(Option<Rect>, bool)>,
}

impl PageHighlight {
    /// Makes the transparent document and its outline.
    pub fn create() -> (Document, Self) {
        let doc = Document::from_html("ruin-inspector-highlight.html", HIGHLIGHT_HTML);
        let highlight = doc.element_by_id("highlight").expect("the highlight exists");
        (doc, Self { highlight, shown: None })
    }

    /// Moves the outline to where `panel` outlines, after the panel's sync, and keeps the page's time and density.
    pub fn sync(&mut self, doc: &mut Document, panel: &InspectorPanel, page: &Document) {
        let now = (panel.highlight_rect(), panel.highlight_pointed());
        if self.shown != Some(now) {
            let style = match now.0 {
                Some(r) => format!(
                    "display:block;left:{}px;top:{}px;width:{}px;height:{}px",
                    r.x, r.y, r.w, r.h
                ),
                None => "display:none".to_owned(),
            };
            doc.set_attr(self.highlight, "style", Some(&style));
            doc.set_attr(self.highlight, "class", now.1.then_some("pointed"));
            self.shown = Some(now);
        }
        doc.set_screen_density(page.screen_density());
        doc.set_time(page.current().map_or(0.0, |f| f.display_list.time));
    }
}
