//! Renderer-neutral inspector panel shared by native and foreign hosts.

use crate::Reflector;
use sprig_document::{Document, NodeId, Rect};

const HTML: &str = r#"<html><head><style>
html, body { margin:0; background:transparent; }
#highlight { position:fixed; pointer-events:none; border:2px solid #48bdff;
    background:rgba(72,189,255,0.12); display:none; box-sizing:border-box; }
#inspector { position:fixed; right:0; top:0; width:380px; max-width:100%; height:100vh;
    box-sizing:border-box; background:#20242c; color:#e7ebf2; border-left:1px solid #596273;
    padding:8px; overflow:auto; font-size:12px; }
#inspector h2 { margin:0 0 4px; font-size:15px; }
#inspector p { margin:0 0 6px; color:#bbc5d5; }
</style></head><body><div id="highlight"></div><section id="inspector">
<h2>Sprig widget inspector</h2><p>Ctrl+Shift+W or Escape closes. Pick selects a page element.</p>
<div id="reflector"></div></section></body></html>"#;

/// The inspector's widgets and highlight, in a separate document owned by the host.
/// Keep the document returned by `create` paired with this panel.
pub struct InspectorPanel {
    pub(super) reflector: Reflector,
    panel: NodeId,
    highlight: NodeId,
    highlight_rect: Option<Rect>,
    dirty: bool,
    /// The picked element whose outline line was last scrolled into view.
    revealed: Option<NodeId>,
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
            dirty: true,
            revealed: None,
        };
        panel.reflector.observe_events(page);
        (doc, panel)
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
        let rect = self.reflector.highlight(page).map(|mut r| {
            r.y -= scroll;
            r
        });
        if rect != self.highlight_rect {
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
            self.highlight_rect = rect;
        }
        overlay.set_screen_density(page.screen_density());
        overlay.set_time(page.current().map_or(0.0, |f| f.display_list.time));
    }
}
