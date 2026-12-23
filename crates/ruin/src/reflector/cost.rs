//! The Cost section: what each element costs the GPU in a frame (its part of the fragments shaded, the instances
//! drawn and the layer textures held, with the CSS that draws it), and why frames were built again, naming the
//! element. The host counts the costs when the section asks ([`crate::reflector::Reflector::costs_wanted`]) and
//! hands them over ([`crate::reflector::Reflector::show_costs`]); why a frame was built again comes from the page's
//! frame history, which the host fills in with [`Document::note_render`].

use crate::document::{Document, FrameRecord, NodeId};
use crate::render::{FrameReport, Rebuild, ReportedElement, why_rebuilt};
use crate::widgets::{Ui, Var, ui};

#[cfg(test)]
mod tests;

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
    /// The panel's updates since the costs were last counted, and whether they ever were.
    ticks: u32,
    counted: bool,
    report: Option<FrameReport>,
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
        ui! { ui, panel, root; [live, want, status, rows, rebuilt, rebuilds, selected]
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
                        button.rf-finding.ru-button(class:on = row.get().node.is_some() && selected.get() == row.get().node) {
                            span.rf-name { text("{}", row.get().title) }
                            span.rf-src { text("{}", row.get().detail) }
                        } => if let Some(n) = row.peek().node { selected.set(Some(n)) }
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
            ticks: 0,
            counted: false,
            report: None,
        }
    }

    /// Whether the host should count the costs for [`CostView::show`] now: the section is shown, and it never
    /// counted them, Count again was pressed, or Live is on and they're due. Call it once a frame.
    pub(crate) fn wanted(&mut self) -> bool {
        let pressed = self.want.peek() != self.wanted;
        self.wanted = self.want.peek();
        if !self.open.peek() {
            return false;
        }
        self.ticks = self.ticks.saturating_add(1);
        let due = !self.counted || pressed || (self.live.peek() && self.ticks >= EVERY);
        if due {
            self.ticks = 0;
        }
        due
    }

    /// Whether the section is shown.
    pub(crate) fn is_open(&self) -> bool {
        self.open.peek()
    }

    /// Shows `report`, of `page`'s live frame or of one kept from before, and keeps it.
    pub(crate) fn show(&mut self, page: &Document, report: FrameReport) {
        self.counted = true;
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
        self.status.set(status(&report));
        self.report = Some(report);
        self.read_history(page);
    }

    /// The report the section shows, if it has counted one.
    pub(crate) fn report(&self) -> Option<&FrameReport> {
        self.report.as_ref()
    }

    /// Lists the frames of `page`'s history that were built again, newest first, with why and the element.
    pub(crate) fn read_history(&mut self, page: &Document) {
        let history: Vec<&FrameRecord> = page.frame_history().collect();
        let rebuilt: Vec<&FrameRecord> = history
            .iter()
            .rev()
            .copied()
            .filter(|r| why_rebuilt(r).is_some())
            .collect();
        let noted = history.iter().any(|r| r.render.is_some());
        let said = match (rebuilt.len(), noted) {
            (0, false) => "Why frames were built again shows once the host notes what its renderer did.".to_owned(),
            (0, true) => format!(
                "Why it rebuilt: none of the last {} frames was built again.",
                history.len()
            ),
            (n, _) => format!(
                "Why it rebuilt: {n} of the last {} frames, newest first.",
                history.len()
            ),
        };
        let rows: Vec<Row> = rebuilt
            .iter()
            .take(REBUILDS)
            .enumerate()
            .map(|(index, r)| rebuild_row(page, index, r))
            .collect();
        // Read after each of the page's updates: what's set the same changes nothing.
        self.rebuilt.set(said);
        self.rebuilds.set(rows);
    }
}

fn rebuild_row(page: &Document, index: usize, r: &FrameRecord) -> Row {
    let node = r
        .render
        .and_then(|n| n.element)
        .filter(|&n| page.tree().element(n).is_some());
    let mut title = format!("frame {}", r.frame);
    let detail = why_rebuilt(r).map(|why| rebuild_words(&mut title, &why));
    if let Some(n) = node {
        title += &format!(" · {}", page.selector(n));
    }
    Row {
        index,
        node,
        title,
        detail: detail.unwrap_or_default(),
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
    let t = &report.total;
    let mut out = format!(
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
    );
    if let Some(r) = report.record.as_ref().filter(|r| !r.timings.total.is_zero()) {
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
        let u = &r.timings;
        out += &format!(
            " Its update took {:.2} ms (style {:.2}, layout {:.2}, paint {:.2}).",
            ms(u.total),
            ms(u.style),
            ms(u.layout),
            ms(u.paint)
        );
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
    out + " Costliest first; the cost is fragments weighed by what the shader does for each."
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
