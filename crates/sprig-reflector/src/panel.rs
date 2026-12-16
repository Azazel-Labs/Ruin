//! Renderer-neutral inspector panel shared by native and foreign hosts.

use crate::Reflector;
use sprig_document::{Document, EventCursor, EventKind, NodeId, Rect};

const HTML: &str = r#"<html><head><style>
html, body { margin:0; background:transparent; }
#screen { position:fixed; left:0; top:0; right:0; bottom:0; pointer-events:none; }
#highlight { position:fixed; pointer-events:none; border:2px solid #48bdff;
    background:rgba(72,189,255,0.12); display:none; box-sizing:border-box; }
#highlight.pointed { border:2px dashed #ffd166; background:rgba(255,209,102,0.10); }
#inspector { position:fixed; right:0; top:0; width:380px; max-width:100%; height:100vh;
    box-sizing:border-box; background:#20242c; color:#e7ebf2; border-left:1px solid #596273;
    display:flex; flex-direction:column; font-size:12px; }
#inspector.floating { border:1px solid #6b7588; border-radius:8px; overflow:hidden;
    box-shadow:0 14px 40px rgba(0,0,0,0.5); }
#inspector-bar { display:flex; align-items:center; gap:8px; flex-shrink:0; padding:6px 6px 6px 10px;
    background:#2a303b; border-bottom:1px solid #3b4352; cursor:move; user-select:none; }
#inspector-bar h2 { margin:0; font-size:13px; flex:1; white-space:nowrap; overflow:hidden; user-select:none; }
#inspector-bar button { font-size:11px; padding:2px 8px; min-height:0; border-radius:4px; border:1px solid #596273;
    background:#323946; color:#e7ebf2; cursor:pointer; }
#inspector-bar button:hover { background:#48bdff; color:#10151c; }
#inspector-body { flex:1; overflow:auto; padding:8px; }
#inspector-body > p { margin:0 0 6px; color:#bbc5d5; user-select:none; }
#inspector-grip { display:none; position:absolute; right:0; bottom:0; width:14px; height:14px;
    cursor:nwse-resize; border-right:3px solid #6b7588; border-bottom:3px solid #6b7588;
    border-bottom-right-radius:8px; box-sizing:border-box; }
#inspector.floating #inspector-grip { display:block; }
</style></head><body><div id="screen"></div><div id="highlight"></div><section id="inspector">
<div id="inspector-bar"><h2>Sprig widget inspector</h2><button id="inspector-place">Float</button>
<button id="inspector-close">Close</button></div>
<div id="inspector-body"><p>Ctrl+Shift+W or Escape closes. Pick selects a page element. Drag the title bar to
float the panel as a window.</p><div id="reflector"></div></div><div id="inspector-grip"></div></section></body></html>"#;

/// Where the panel is: docked down the right edge, or floating as a window at a place and size of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelPlace {
    Docked,
    Floating(Rect),
}

/// What a press on the panel's chrome is doing.
#[derive(Clone, Copy)]
enum Grab {
    /// Moving the panel by its bar, from where the press began and where the panel was.
    Move { from: (f32, f32), at: PanelPlace },
    /// Sizing a floating panel by its corner.
    Size { from: (f32, f32), at: Rect },
}

/// How far a docked panel's bar is dragged before it comes off as a window.
const TEAR_OFF: f32 = 6.0;
/// The smallest a floating panel gets, and how much of it stays on screen.
const MIN_W: f32 = 260.0;
const MIN_H: f32 = 180.0;
const KEEP: f32 = 48.0;

/// The inspector's widgets and highlight, in a separate document owned by the host.
/// Keep the document returned by `create` paired with this panel.
pub struct InspectorPanel {
    pub(super) reflector: Reflector,
    panel: NodeId,
    highlight: NodeId,
    highlight_rect: Option<Rect>,
    highlight_pointed: bool,
    dirty: bool,
    /// The picked element whose outline line was last scrolled into view.
    revealed: Option<NodeId>,
    chrome: Chrome,
}

/// The window chrome around the inspector: its bar, buttons and grip, and where it is.
struct Chrome {
    screen: NodeId,
    bar: NodeId,
    place_button: NodeId,
    close_button: NodeId,
    grip: NodeId,
    events: EventCursor,
    place: PanelPlace,
    /// The place last written to the panel's style.
    shown: PanelPlace,
    grab: Option<Grab>,
    close: bool,
}

impl InspectorPanel {
    /// Make a transparent overlay document and mount its inspector widgets.
    pub fn create(page: &mut Document) -> (Document, Self) {
        let mut doc = Document::from_html("sprig-inspector.html", HTML);
        let root = doc.element_by_id("reflector").unwrap();
        let mut panel = Self {
            reflector: Reflector::mount(&mut doc, root).expect("the inspector root exists"),
            panel: doc.element_by_id("inspector").unwrap(),
            highlight: doc.element_by_id("highlight").unwrap(),
            highlight_rect: None,
            highlight_pointed: false,
            dirty: true,
            revealed: None,
            chrome: Chrome {
                screen: doc.element_by_id("screen").unwrap(),
                bar: doc.element_by_id("inspector-bar").unwrap(),
                place_button: doc.element_by_id("inspector-place").unwrap(),
                close_button: doc.element_by_id("inspector-close").unwrap(),
                grip: doc.element_by_id("inspector-grip").unwrap(),
                events: EventCursor::default(),
                place: PanelPlace::Docked,
                shown: PanelPlace::Docked,
                grab: None,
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

    /// Dock the panel, or float it as a window (kept on screen at the next sync).
    pub fn set_place(&mut self, place: PanelPlace) {
        self.chrome.place = place;
        self.chrome.grab = None;
    }

    /// Whether the panel's Close button was pressed since the host last asked: the host closes the inspector
    /// as it does for Ctrl+Shift+W.
    pub fn take_close_request(&mut self) -> bool {
        std::mem::take(&mut self.chrome.close)
    }

    /// The code or markup line clicked in the details since the host last asked, for the host to open in the
    /// developer's editor: see [`crate::open_in_editor`].
    pub fn take_open_request(&mut self) -> Option<sprig_document::CodeSite> {
        self.reflector.take_open_request()
    }

    /// Whether the Frame section's Capture frame was pressed since the host last asked: see
    /// [`crate::Reflector::take_capture_request`].
    pub fn take_capture_request(&mut self) -> bool {
        self.reflector.take_capture_request()
    }

    /// Shows a captured frame in the Frame section.
    pub fn show_capture(&mut self, capture: sprig_render::capture::FrameCapture) {
        self.reflector.show_capture(capture);
        self.dirty = true;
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
    /// ([`crate::Reflector::hover`]). The host keeps the move from the page.
    pub fn hover(&mut self, page: &Document, x: f32, y: f32) {
        if self.reflector.hover(page, x, y) {
            self.dirty = true;
        }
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

    /// Whether an overlay-coordinate pointer is over the inspector panel.
    pub fn contains(&self, overlay: &Document, x: f32, y: f32) -> bool {
        // Until the first frame establishes hit regions, an opening overlay owns
        // pointer input. Queued clicks must not reach the page behind it.
        if overlay.current().is_none() {
            return true;
        }
        overlay
            .element_rect(self.panel)
            .is_some_and(|r| x >= r.x && y >= r.y && x < r.right() && y < r.bottom())
    }

    /// Apply panel events and refresh inspected data before updating the overlay.
    /// `scroll` is the host's vertical translation of the entire inspected page.
    pub fn sync(&mut self, overlay: &mut Document, page: &Document, changed: bool, scroll: f32) {
        self.chrome.handle(overlay, self.panel);
        let old = self.reflector.selected();
        self.reflector.update(overlay);
        if changed || self.dirty || old != self.reflector.selected() {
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
            .map_or_else(|| self.reflector.highlight(page), |n| page.element_rect(n))
            .map(|mut r| {
                r.y -= scroll;
                r
            });
        if rect != self.highlight_rect || pointed.is_some() != self.highlight_pointed {
            if let Some(r) = rect {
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
        }
        self.chrome.show(overlay, self.panel);
        overlay.set_screen_density(page.screen_density());
        overlay.set_time(page.current().map_or(0.0, |f| f.display_list.time));
    }
}

impl Chrome {
    /// Moves, sizes, floats, docks or closes the panel for what was done to its chrome since the last sync.
    fn handle(&mut self, overlay: &Document, panel: NodeId) {
        let tree = overlay.tree();
        let screen = overlay.element_rect(self.screen);
        for e in self.events.read(overlay) {
            let on = |part: NodeId| tree.is_inside(e.node, part);
            match e.kind {
                EventKind::Activated if on(self.close_button) => self.close = true,
                EventKind::Activated if on(self.place_button) => {
                    self.grab = None;
                    self.place = match self.place {
                        PanelPlace::Floating(_) => PanelPlace::Docked,
                        PanelPlace::Docked => {
                            let docked = overlay.element_rect(panel).unwrap_or(Rect::new(0.0, 0.0, 380.0, 600.0));
                            PanelPlace::Floating(float_from(docked, screen))
                        }
                    };
                }
                EventKind::Press { x, y } if on(self.grip) => {
                    if let PanelPlace::Floating(at) = self.place {
                        self.grab = Some(Grab::Size { from: (x, y), at });
                    }
                }
                EventKind::Press { x, y } if on(self.bar) && !on(self.place_button) && !on(self.close_button) => {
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
                            let docked = overlay.element_rect(panel).unwrap_or(Rect::new(0.0, 0.0, 380.0, 600.0));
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
                    Some(Grab::Size { from, at }) => {
                        let mut r = at;
                        r.w = (at.w + x - from.0).max(MIN_W);
                        r.h = (at.h + y - from.1).max(MIN_H);
                        if let Some(s) = screen {
                            r.w = r.w.min(s.right() - r.x).max(MIN_W);
                            r.h = r.h.min(s.bottom() - r.y).max(MIN_H);
                        }
                        self.place = PanelPlace::Floating(r);
                    }
                    None => {}
                },
                EventKind::Release => self.grab = None,
                _ => {}
            }
        }
        if let (PanelPlace::Floating(r), None) = (self.place, self.grab) {
            // A window resized smaller keeps the panel's bar within reach.
            self.place = PanelPlace::Floating(keep_on(r, screen));
        }
    }

    /// Writes the panel's place to its style, when it changed.
    fn show(&mut self, overlay: &mut Document, panel: NodeId) {
        if self.place == self.shown {
            return;
        }
        match self.place {
            PanelPlace::Docked => {
                overlay.set_attr(panel, "style", None);
                overlay.set_class(panel, "floating", false);
                overlay.set_text(self.place_button, "Float");
            }
            PanelPlace::Floating(r) => {
                let style = format!("left:{}px;top:{}px;width:{}px;height:{}px", r.x, r.y, r.w, r.h);
                overlay.set_attr(panel, "style", Some(&style));
                overlay.set_class(panel, "floating", true);
                overlay.set_text(self.place_button, "Dock");
            }
        }
        self.shown = self.place;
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
