//! The overlay's document: its graph's bars, its lines of numbers and its buttons.

use super::*;
use crate::document::NodeId;

/// The graph's bars: one a frame kept, and two left empty after the newest, so the newest is seen.
const BARS: usize = OVERLAY_FRAMES + 2;
/// A bar's width and the graph's height, in CSS pixels; a bar three budgets tall fills it.
const BAR_W: f32 = 2.0;
const GRAPH_H: f32 = 48.0;

/// What an empty line holds, for it to keep its text node and its height.
const EMPTY: &str = "\u{a0}";

const CSS: &str = r#"
html, body { margin: 0; background: transparent; }
body { pointer-events: none; }
#perf { position: fixed; top: 8px; left: 8px; width: 260px; box-sizing: border-box; padding: 6px 8px 7px;
    background: rgba(12, 14, 20, 0.94); border: 1px solid rgba(255, 255, 255, 0.16); border-radius: 6px;
    color: #e6e8ee; font-family: sans-serif; font-size: 11px; line-height: 15px;
    font-variant-numeric: tabular-nums; pointer-events: auto; }
#perf.top-right { left: auto; right: 8px; }
#perf.bottom-left { top: auto; bottom: 8px; }
#perf.bottom-right { top: auto; left: auto; bottom: 8px; right: 8px; }
#head { color: #ffffff; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#graph { position: relative; height: 48px; margin: 4px 0 2px; background: #1b1e26;
    overflow: hidden; cursor: pointer; }
#graph i { position: absolute; bottom: 0; width: 2px; height: 0; background: #3ecf8e; }
#graph i.slow { background: #f5b942; }
#graph i.hitch { background: #ff5d5d; }
#graph i.idle { background: #5a6070; }
#graph i.rebuilt { min-height: 16px; background: #d66bff; }
#graph i.at { background: #ffffff; }
#line { position: absolute; left: 0; right: 0; bottom: 16px; height: 1px; background: rgba(255, 255, 255, 0.4); }
#legend { color: #9aa1b2; white-space: nowrap; }
#legend b { display: inline-block; width: 7px; height: 7px; margin: 0 3px 0 6px; background: #3ecf8e; }
#legend b.slow { background: #f5b942; }
#legend b.hitch { background: #ff5d5d; }
#legend b.rebuilt { background: #d66bff; }
#rebuild { margin-top: 3px; color: #d9b8ff; }
#costly { margin-top: 3px; color: #9aa1b2; }
.row { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
#controls { display: flex; gap: 4px; margin-top: 5px; }
#controls button { flex: 1 1 0; padding: 1px 0; font-size: 11px; line-height: 15px; color: #e6e8ee;
    background: rgba(255, 255, 255, 0.10); border: 1px solid rgba(255, 255, 255, 0.18); border-radius: 3px; }
#controls button:hover { background: rgba(255, 255, 255, 0.2); }
#status { margin-top: 3px; color: #9aa1b2; }
"#;

/// Its buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Button {
    Freeze,
    BackRebuilt,
    Back,
    Forward,
    ForwardRebuilt,
    Save,
}

const BUTTONS: [(Button, &str, &str); 6] = [
    (Button::Freeze, "freeze", "Freeze"),
    (Button::BackRebuilt, "back-rebuilt", "&lt;&lt;"),
    (Button::Back, "back", "&lt;"),
    (Button::Forward, "forward", "&gt;"),
    (Button::ForwardRebuilt, "forward-rebuilt", "&gt;&gt;"),
    (Button::Save, "save", "Save"),
];

pub(super) struct View {
    pub(super) doc: Document,
    panel: NodeId,
    graph: NodeId,
    bars: Vec<NodeId>,
    head: NodeId,
    line_ms: NodeId,
    rebuild: NodeId,
    costly: [NodeId; OVERLAY_ELEMENTS + 1],
    buttons: [NodeId; BUTTONS.len()],
    status: NodeId,
    /// How many frames have gone into the graph: the newest is in bar `pushed - 1`, modulo the bars.
    pub(super) pushed: u64,
    /// The bar marked as the frame frozen on.
    marked: Option<usize>,
    /// What the live frames' lines say, to show again when it goes live after being frozen.
    live_head: String,
    live_rebuild: String,
    live_costly: [String; OVERLAY_ELEMENTS + 1],
    /// What it's frozen on, or going live, changed: it's shown at the next sync.
    pub(super) dirty: bool,
}

impl View {
    pub(super) fn new(corner: OverlayCorner, budget: f64) -> View {
        let mut html = format!("<html><head><style>{CSS}</style></head><body><div id=\"perf\">");
        html += "<div id=\"head\">Waiting for a frame</div><div id=\"graph\"><div id=\"line\"></div>";
        for i in 0..BARS {
            html += &format!("<i style=\"left:{}px\"></i>", i as f32 * BAR_W);
        }
        html += "</div><div id=\"legend\"><b></b>ok<b class=\"slow\"></b>slow<b class=\"hitch\"></b>hitch";
        html += "<b class=\"rebuilt\"></b>rebuilt · <span id=\"line-ms\">&nbsp;</span></div>";
        html += "<div id=\"rebuild\">&nbsp;</div><div id=\"costly\">";
        for i in 0..=OVERLAY_ELEMENTS {
            html += &format!("<div class=\"row\" id=\"costly-{i}\">&nbsp;</div>");
        }
        html += "</div><div id=\"controls\">";
        for (_, id, label) in BUTTONS {
            html += &format!("<button id=\"{id}\">{label}</button>");
        }
        html += "</div><div id=\"status\">&nbsp;</div></div></body></html>";
        let mut doc = Document::from_html("ruin-perf-overlay.html", &html);
        // Its own frames aren't what it's showing.
        doc.set_frame_history(false);
        let id = |doc: &Document, id: &str| doc.element_by_id(id).expect("the overlay's markup has it");
        let graph = id(&doc, "graph");
        let bars = doc
            .tree()
            .children(graph)
            .filter(|&c| doc.tree().element(c).is_some())
            .skip(1)
            .collect();
        let mut view = View {
            panel: id(&doc, "perf"),
            graph,
            bars,
            head: id(&doc, "head"),
            line_ms: id(&doc, "line-ms"),
            rebuild: id(&doc, "rebuild"),
            costly: std::array::from_fn(|i| id(&doc, &format!("costly-{i}"))),
            buttons: BUTTONS.map(|(_, name, _)| id(&doc, name)),
            status: id(&doc, "status"),
            doc,
            pushed: 0,
            marked: None,
            live_head: "Waiting for a frame".into(),
            live_rebuild: "Not built again since shown".into(),
            live_costly: std::array::from_fn(|i| if i == 0 { "No costs counted yet" } else { EMPTY }.to_string()),
            dirty: true,
        };
        view.set_corner(corner);
        view.set_budget(budget);
        view
    }

    pub(super) fn set_corner(&mut self, corner: OverlayCorner) {
        let class = (corner != OverlayCorner::TopLeft).then(|| corner.name());
        self.doc.set_attr(self.panel, "class", class);
    }

    pub(super) fn set_budget(&mut self, budget: f64) {
        self.doc.set_text(self.line_ms, &format!("line {:.1} ms", budget * 1e3));
    }

    /// Whether view point (`x`, `y`) is on it.
    pub(super) fn holds(&self, x: f32, y: f32) -> bool {
        self.doc
            .element_rect(self.panel)
            .is_some_and(|r| x >= r.x && y >= r.y && x < r.x + r.w && y < r.y + r.h)
    }

    /// The button `node` is.
    pub(super) fn button(&self, node: NodeId) -> Option<Button> {
        self.buttons.iter().position(|&b| b == node).map(|i| BUTTONS[i].0)
    }

    /// The frame whose bar is at view point (`x`, `y`), as an index into `recorder`'s frames.
    pub(super) fn graph_frame(&self, x: f32, y: f32, recorder: &FrameRecorder) -> Option<usize> {
        let r = self.doc.element_rect(self.graph)?;
        if x < r.x || y < r.y || x >= r.x + r.w || y >= r.y + r.h {
            return None;
        }
        let slot = (((x - r.x) / BAR_W) as usize).min(BARS - 1);
        let newest = self.pushed.checked_sub(1)?;
        let back = (newest as usize % BARS + BARS - slot) % BARS;
        let len = recorder.frames().len();
        (back < len).then(|| len - 1 - back)
    }

    /// The bar of the frame `back` frames before the newest.
    fn slot(&self, back: usize) -> usize {
        (self.pushed as usize + BARS * 2 - 1 - back) % BARS
    }

    /// The bar of the recorder's frame `i`, of `len`.
    pub(super) fn slot_of(&self, i: usize, len: usize) -> usize {
        self.slot(len - 1 - i)
    }

    /// The newest frame's bar: `class`, and `height` the part of the graph it fills; the bars after it emptied.
    pub(super) fn push_bar(&mut self, class: &str, height: f64) {
        let slot = self.pushed as usize % BARS;
        self.pushed += 1;
        let h = (height.clamp(0.0, 1.0) as f32 * GRAPH_H).max(1.0).round();
        self.bar(slot, class, h);
        for empty in 1..BARS - OVERLAY_FRAMES + 1 {
            self.bar((slot + empty) % BARS, "", 0.0);
        }
    }

    fn bar(&mut self, slot: usize, class: &str, height: f32) {
        let bar = self.bars[slot];
        let style = format!("left:{}px;height:{height}px", slot as f32 * BAR_W);
        self.doc.set_attr(bar, "style", Some(&style));
        self.doc.set_attr(bar, "class", (!class.is_empty()).then_some(class));
    }

    /// Marks bar `slot` as a frame built again, learned of after it was drawn.
    pub(super) fn mark_rebuilt(&mut self, slot: usize) {
        let bar = self.bars[slot];
        for class in ["slow", "hitch", "idle"] {
            self.doc.set_class(bar, class, false);
        }
        self.doc.set_class(bar, "rebuilt", true);
    }

    /// Marks bar `slot` as the frame frozen on, or none.
    pub(super) fn mark(&mut self, slot: Option<usize>) {
        if let Some(old) = self.marked.take() {
            self.doc.set_class(self.bars[old], "at", false);
        }
        if let Some(s) = slot {
            self.doc.set_class(self.bars[s], "at", true);
        }
        self.marked = slot;
    }

    /// The live numbers: frames a second, their mean and longest time, their updates' mean, over `w`; and when
    /// the page was last built again, and why.
    pub(super) fn show_numbers(&mut self, w: &Window, now: f64, rebuilt: Option<&(u64, f64, String)>) {
        let span = now - w.start.unwrap_or(now);
        self.live_head = if w.gapped > 0 && span > 0.0 {
            format!(
                "{:.0} fps · {:.1} ms · worst {:.1} · update {:.2} ms",
                f64::from(w.frames) / span,
                w.gaps / f64::from(w.gapped) * 1e3,
                w.worst * 1e3,
                w.update / f64::from(w.frames.max(1)) * 1e3
            )
        } else {
            format!("update {:.2} ms", w.update / f64::from(w.frames.max(1)) * 1e3)
        };
        self.live_rebuild = match rebuilt {
            Some((frame, at, why)) => format!("Rebuilt {:.1} s ago (frame {frame}): {why}", (now - at).max(0.0)),
            None => "Not built again since shown".into(),
        };
        if self.marked.is_none() {
            self.doc.set_text(self.head, &self.live_head);
            self.doc.set_text(self.rebuild, &self.live_rebuild);
        }
    }

    /// `report`'s costliest elements; `instead_of`, the frame frozen on, when its costs weren't counted and these
    /// are the nearest counted before it.
    pub(super) fn show_costs(&mut self, report: &FrameReport, instead_of: Option<u64>) {
        let mut lines: [String; OVERLAY_ELEMENTS + 1] = std::array::from_fn(|_| EMPTY.to_string());
        lines[0] = match instead_of {
            Some(_) => format!("Costliest as of frame {}, before it", report.frame),
            None => format!("Costliest at frame {}", report.frame),
        };
        for (line, e) in lines[1..].iter_mut().zip(&report.elements) {
            let label = e.element.as_ref().map_or("the canvas", |el| el.label.as_str());
            let what = match &e.css {
                Some(d) => d.text.clone(),
                None => KIND_NAMES
                    .get(usize::from(e.cost.kind))
                    .copied()
                    .unwrap_or("draws")
                    .to_string(),
            };
            *line = format!("{:>3.0}%  {label}  {what}", report.share(&e.cost).cost * 100.0);
        }
        for (node, line) in self.costly.iter().zip(&lines) {
            self.doc.set_text(*node, line);
        }
        if self.marked.is_none() && instead_of.is_none() {
            self.live_costly = lines;
        }
    }

    pub(super) fn show_uncounted(&mut self) {
        for (i, node) in self.costly.iter().enumerate() {
            self.doc.set_text(
                *node,
                if i == 0 {
                    "No frame's costs counted before it"
                } else {
                    EMPTY
                },
            );
        }
    }

    /// Frozen on frame `f`, the `i`th of `len`, `gap` after the one before it.
    pub(super) fn show_frame(&mut self, f: &FrameReport, gap: Option<f64>, i: usize, len: usize, said: Option<&str>) {
        let mut head = format!("Frame {}", f.frame);
        if let Some(g) = gap {
            head += &format!(" · {:.1} ms", g * 1e3);
        }
        if let Some(r) = &f.record {
            head += &format!(" · update {:.2} ms", r.timings.total.as_secs_f64() * 1e3);
        }
        self.doc.set_text(self.head, &head);
        let rebuild = match (&f.rebuilt, &f.record) {
            (Some(why), _) => format!("Built again: {}", rebuild_text(why)),
            (None, Some(r)) if r.path == crate::document::PaintPath::None => "Nothing changed".into(),
            (None, Some(r)) => format!("Not built again: paint {}", r.path.name()),
            (None, None) => EMPTY.into(),
        };
        self.doc.set_text(self.rebuild, &rebuild);
        self.doc.set_text(self.buttons[0], "Live");
        let at = format!("Frozen on {} of {len}: click a bar for another", i + 1);
        self.doc.set_text(self.status, said.unwrap_or(&at));
    }

    pub(super) fn show_live(&mut self, said: Option<&str>) {
        self.doc.set_text(self.head, &self.live_head);
        self.doc.set_text(self.rebuild, &self.live_rebuild);
        for (node, line) in self.costly.iter().zip(&self.live_costly) {
            self.doc.set_text(*node, line);
        }
        self.doc.set_text(self.buttons[0], "Freeze");
        self.doc.set_text(self.status, said.unwrap_or(EMPTY));
    }
}

/// Why a frame was built again, in words: the renderer's reason, paint's, and the element that was why.
pub(super) fn rebuild_text(why: &Rebuild) -> String {
    let mut parts = Vec::new();
    if let Some(r) = why.render {
        parts.push(r.why().to_string());
    }
    if let Some((path, f)) = why.paint {
        parts.push(format!("paint {} ({})", path.name(), f.why()));
    }
    let mut text = parts.join("; ");
    if let Some(e) = &why.element {
        text += &format!(", for {}", e.label);
    }
    text
}
