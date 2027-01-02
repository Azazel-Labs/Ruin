//! The Draw section: one captured frame, looked at in three ways. Watch it draw ([`watch`]) paints it again step by step,
//! with what to change to make it cheaper and its draws in full. Take it apart ([`apart`])
//! pulls its parts apart in 3D. Record to fix ([`fix`]) records the page in use and starts from its slowest frame, with
//! changes to try on the live page. The host captures when asked
//! ([`crate::reflector::Reflector::take_capture_request`]) and hands the capture over
//! ([`crate::reflector::Reflector::show_capture`]); watching works from the capture alone.

use apart::Apart;
use fix::Fix;
use watch::{Look, Opened, Watch};

use crate::document::{Document, NodeId, Rect, RenderNote};
use crate::reflector::cost::record::Reel;
use crate::render::capture::FrameCapture;
use crate::render::{FrameRecorder, FrameReport, Saves};
use crate::widgets::{Ui, Var, ui};

mod apart;
mod fix;
mod legend;
#[cfg(test)]
mod tests;
mod watch;
mod words;

/// The most draws the list shows at once.
const ROWS: usize = 300;

/// A way of looking at the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
enum View {
    Watch,
    Apart,
    Fix,
}

#[derive(Clone, Debug, PartialEq)]
struct Row {
    draw: usize,
    label: String,
}

#[derive(Clone, Debug, PartialEq)]
struct FindingRow {
    index: usize,
    title: String,
    detail: String,
    draw: Option<usize>,
}

pub(crate) struct FrameView {
    open: Var<bool>,
    want: Var<u64>,
    wanted: u64,
    save: Var<u64>,
    saved: u64,
    view: Var<View>,
    viewed: View,
    watch: Watch,
    apart: Apart,
    fix: Fix,
    by_cost: Var<bool>,
    /// The draw described, and the one the watched step was last gone to for.
    draw: Var<Option<usize>>,
    drawn: Option<usize>,
    status: Var<String>,
    summary: Var<String>,
    findings: Var<Vec<FindingRow>>,
    rows: Var<Vec<Row>>,
    detail: Var<String>,
    pixel_text: Var<String>,
    /// "Select its element" presses, and the outline's selection it sets.
    jump: Var<u64>,
    jumped: u64,
    selected: Var<Option<NodeId>>,
    opened: Option<Opened>,
    /// The draw described and the list's order, as they're shown.
    shown: Option<(Option<usize>, bool)>,
    pixel: Option<(u32, u32)>,
    pixel_shown: Option<(u32, u32)>,
    pub(crate) saves: Saves,
}

impl std::fmt::Debug for FrameView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameView")
            .field("captured", &self.opened.is_some())
            .finish()
    }
}

impl FrameView {
    pub(crate) fn mount(
        ui: &mut Ui,
        panel: &mut Document,
        root: NodeId,
        selected: Var<Option<NodeId>>,
        open: Var<bool>,
        reel: Reel,
    ) -> Self {
        let view = ui.var(View::Watch);
        let want = ui.var(0u64);
        let save = ui.var(0u64);
        let by_cost = ui.var(false);
        let draw = ui.var(None::<usize>);
        let status = ui.var("Capture a frame to watch it being painted, and see what it cost and why.".to_owned());
        let summary = ui.var(String::new());
        let findings = ui.var(Vec::<FindingRow>::new());
        let rows = ui.var(Vec::<Row>::new());
        let detail = ui.var(String::new());
        let pixel_text = ui.var(String::new());
        let jump = ui.var(0u64);
        let details = ui.var(false);
        ui! { ui, panel, root; [want, save, draw, status, summary, findings, jump, view]
            section @ div.rf-frame {
                div.rf-bar {
                    button("Capture frame") => want.update(|n| *n = n.wrapping_add(1))
                    button.ru-button(class:none = summary.with(String::is_empty)) { "Save" } => save.update(|n| *n = n.wrapping_add(1))
                    button.ru-button(class:none = draw.get().is_none() || view.get() != View::Watch, title = "Select what the step paints in the page's outline") { "Select its element" } => jump.update(|n| *n = n.wrapping_add(1))
                }
                div.rf-bar.rf-views {
                    button.ru-button.rf-mode(class:on = view.get() == View::Watch, title = "Play the frame step by step, with what each costs") { "Watch it draw" }
                        => view.set(View::Watch)
                    button.ru-button.rf-mode(class:on = view.get() == View::Apart, title = "Pull the frame's layers apart in 3D, to see how it's built and what each part costs") { "Take it apart" }
                        => view.set(View::Apart)
                    button.ru-button.rf-mode(class:on = view.get() == View::Fix, title = "Record the page in use, and be told what made it slow and what to change") { "Record to fix" }
                        => view.set(View::Fix)
                }
            }
        }
        ui! { ui, panel, section; [view, status]
            watching @ div.rf-view(class:none = view.get() != View::Watch) {
                text("{}", status.get())
            }
        }
        let watch = Watch::mount(ui, panel, watching);
        ui! { ui, panel, section; [view, summary, status]
            parting @ div.rf-view(class:none = view.get() != View::Apart) {
                div.rf-bar(class:none = !summary.with(String::is_empty)) { text("{}", status.get()) }
            }
        }
        let apart = Apart::mount(ui, panel, parting);
        ui! { ui, panel, section; [view]
            fixing @ div.rf-view(class:none = view.get() != View::Fix) {}
        }
        let fix = Fix::mount(ui, panel, fixing, reel, watch.image.clone());
        ui! { ui, panel, watching; [by_cost, draw, summary, findings, rows, detail, pixel_text, details]
            div.rf-findings {
                for f in findings by f.index {
                    button.rf-finding.ru-button(class:on = f.get().draw.is_some() && draw.get() == f.get().draw) {
                        span.rf-name { text("{}", f.get().title) }
                        span.rf-src { text("{}", f.get().detail) }
                    } => if let Some(d) = f.peek().draw { draw.set(Some(d)) }
                }
            }
            // The details wait for a capture.
            div.rf-playback(class:none = summary.with(String::is_empty)) {
                collapse("Every draw, in full", details) {
                    pre.rf-props { text("{}", summary.get()) }
                    pre.rf-props { text("{}", detail.get()) }
                    pre.rf-props { text("{}", pixel_text.get()) }
                    div.rf-bar {
                        button.ru-button.rf-mode(class:on = by_cost.get()) { "By cost" } => by_cost.update(|c| *c = !*c)
                    }
                    div.rf-event-list {
                        for row in rows by row.draw {
                            button.rf-event.ru-button(class:on = draw.get() == Some(row.get().draw)) {
                                text("{}", row.get().label)
                            } => draw.set(Some(row.get().draw))
                        }
                    }
                }
            }
        }
        FrameView {
            open,
            want,
            wanted: 0,
            save,
            saved: 0,
            view,
            viewed: View::Watch,
            watch,
            apart,
            fix,
            by_cost,
            draw,
            drawn: None,
            status,
            summary,
            findings,
            rows,
            detail,
            pixel_text,
            jump,
            jumped: 0,
            selected,
            opened: None,
            shown: None,
            pixel: None,
            pixel_shown: None,
            saves: Saves::default(),
        }
    }

    /// Whether Capture frame was pressed since this was last asked.
    pub(crate) fn take_request(&mut self) -> bool {
        let n = self.want.peek();
        std::mem::replace(&mut self.wanted, n) != n
    }

    /// Whether the section is open, so a host knows to keep its capture current.
    pub(crate) fn is_open(&self) -> bool {
        self.open.peek()
    }

    /// Shows `capture`, whole.
    pub(crate) fn show(&mut self, capture: FrameCapture) {
        let findings = capture.findings();
        self.summary.set(capture.summary());
        self.findings.set(
            findings
                .iter()
                .enumerate()
                .map(|(index, f)| FindingRow {
                    index,
                    title: format!("{} (~{:.1} us)", f.title, f.estimate_us()),
                    detail: f.detail.clone(),
                    draw: f.draws.first().map(|&d| d as usize),
                })
                .collect(),
        );
        self.status.set(format!(
            "{} draws, {} findings. Pick a pixel of the page to see what shaded it.",
            capture.table.draws.len(),
            findings.len()
        ));
        let opened = Opened::new(capture);
        self.watch.open(&opened);
        self.apart.open();
        self.fix.show(&opened);
        self.opened = Some(opened);
        self.shown = None;
        self.pixel_shown = None;
        self.draw.set(None);
        self.drawn = None;
    }

    /// Shows a recorded frame, or what its `report` has when its drawing is gone.
    pub(crate) fn show_recorded(&mut self, capture: Option<FrameCapture>, report: Option<&FrameReport>) {
        match capture {
            Some(capture) => self.show(capture),
            None => {
                self.fix.show_undrawn(report);
                self.status
                    .set("What that recorded frame drew wasn't kept. This is the one captured before it.".to_owned());
            }
        }
    }

    /// The recorded frame to open now, while the section is shown.
    pub(crate) fn take_open(&mut self) -> Option<u64> {
        if self.is_open() { self.fix.take_open() } else { None }
    }

    /// Hears what the person does on `page` while it's recorded.
    pub(crate) fn listen(&mut self, page: &mut Document) {
        self.fix.listen(page);
    }

    /// Tries what was asked for on `page`. Returns whether there's something new to show.
    pub(crate) fn work(&mut self, page: &mut Document, scale: f32) -> bool {
        self.fix.work(page, scale)
    }

    /// Whether it needs the page's next frame: it plays, or a change was made to the page to weigh.
    pub(crate) fn wants_frame(&self) -> bool {
        self.is_open() && (self.watch.plays() || self.fix.waits())
    }

    /// Whether the page is being recorded from here.
    pub(crate) fn recording(&self) -> bool {
        self.fix.recording()
    }

    /// The page is another one now.
    pub(crate) fn new_page(&mut self) {
        self.fix.new_page();
    }

    /// The recorder has a file's frames now.
    pub(crate) fn new_file(&mut self) {
        self.fix.new_file();
    }

    /// Goes to Record to fix, and starts recording or stops.
    pub(crate) fn record_to_fix(&mut self, on: bool) {
        self.view.set(View::Fix);
        self.fix.record(on);
    }

    /// Adds what the renderer did with the page's update `frame` to the capture of it shown, when it was captured
    /// before the renderer said. Returns whether it did.
    pub(crate) fn note_render(&mut self, frame: u64, note: RenderNote) -> bool {
        let Some(c) = self.opened.as_mut().map(|o| &mut o.capture) else {
            return false;
        };
        let Some(record) = c
            .page
            .history
            .last_mut()
            .filter(|r| r.frame == frame && r.render.is_none())
        else {
            return false;
        };
        record.render = Some(note);
        self.summary.set(c.summary());
        true
    }

    pub(crate) fn capture(&self) -> Option<&FrameCapture> {
        self.opened.as_ref().map(|o| &o.capture)
    }

    /// Takes a pick at (`x`, `y`) in page pixels as the pixel to inspect.
    pub(crate) fn pick(&mut self, x: f32, y: f32) {
        if let Some(c) = self.capture() {
            let s = c.page.scale;
            self.pixel = Some(((x * s).max(0.0) as u32, (y * s).max(0.0) as u32));
        }
    }

    /// The selected draw's quad, in page pixels, for the host to outline.
    pub(crate) fn highlight(&self) -> Option<Rect> {
        let o = self.opened.as_ref()?;
        if self.view.peek() == View::Fix {
            return self.fix.highlight(o);
        }
        let c = &o.capture;
        if self.view.peek() == View::Apart {
            return self.apart.highlight(c.page.scale);
        }
        let d = c.table.draws.get(self.draw.peek()?)?;
        let s = c.page.scale;
        let q = d.quad;
        Some(Rect {
            x: q[0] / s,
            y: q[1] / s,
            w: (q[2] - q[0]) / s,
            h: (q[3] - q[1]) / s,
        })
    }

    /// Brings what the section shows in step with its controls: once a frame, after the panel took its input.
    /// Returns whether it changed anything the panel shows.
    pub(crate) fn step(&mut self, panel: &mut Document, recorder: &FrameRecorder, reads: u64) -> bool {
        let fix = self.fix.step(recorder, reads, self.opened.as_ref());
        if fix.select.is_some() {
            self.selected.set(fix.select);
        }
        if fix.watch {
            self.view.set(View::Watch);
        }
        let Some(o) = &mut self.opened else { return fix.changed };
        let view = self.view.peek();
        if view != std::mem::replace(&mut self.viewed, view) && view == View::Fix {
            // Its picture is of the whole frame.
            self.watch.look.set(Look::Picture);
            self.watch.open(o);
            self.draw.set(None);
        }
        if fix.watch {
            self.watch.play();
        }
        let mut parted = false;
        if view == View::Apart {
            let (changed, step) = self.apart.step(panel, o);
            parted = changed;
            if let Some(step) = step {
                self.view.set(View::Watch);
                self.watch.go(step);
            }
        }
        // A draw picked in a list goes to its step; a step gone to picks its costliest draw.
        let picked = self
            .draw
            .peek()
            .map(|d| d.min(o.capture.table.draws.len().saturating_sub(1)));
        if picked != self.drawn
            && let Some(step) = picked.and_then(|d| o.step_of_draw(d))
        {
            self.watch.go(step);
        }
        let mut changed = self.watch.step(panel, o) || fix.changed || parted;
        if !self.watch.settled() {
            self.draw.set(None);
        } else if let Some(s) = o.steps.get(self.watch.at.peek()) {
            let cost = |d: &u32| o.capture.table.draws[*d as usize].cost();
            let own = picked.filter(|&d| s.draws.contains(&(d as u32)));
            let costliest = s.draws.iter().max_by(|a, b| cost(a).total_cmp(&cost(b)));
            self.draw.set(own.or(costliest.map(|&d| d as usize)));
        }
        let draw = self.draw.peek();
        self.drawn = draw;
        let c = &o.capture;
        let jump = self.jump.peek();
        if jump != self.jumped {
            self.jumped = jump;
            let node = draw
                .and_then(|d| c.element_of_draw(&c.table.draws[d]))
                .and_then(|e| NodeId::from_bits(e.node));
            if node.is_some() {
                self.selected.set(node);
            }
        }
        let by_cost = self.by_cost.peek();
        if self.shown.map(|s| s.1) != Some(by_cost) {
            let order = match by_cost {
                true => c.table.by_cost(),
                false => (0..c.table.draws.len()).collect(),
            };
            let row = |d: usize| Row {
                draw: d,
                label: c.draw_line(d),
            };
            self.rows.set(order.into_iter().take(ROWS).map(row).collect());
            changed = true;
        }
        if self.shown != Some((draw, by_cost)) {
            self.detail.set(match draw {
                Some(d) => c.describe_draw(d),
                None => String::new(),
            });
            self.shown = Some((draw, by_cost));
            changed = true;
        }
        if self.pixel != self.pixel_shown
            && let Some((x, y)) = self.pixel
        {
            self.pixel_text.set(c.describe_pixel(x, y));
            self.pixel_shown = self.pixel;
            changed = true;
        }
        let save = self.save.peek();
        if save != self.saved {
            self.saved = save;
            let frame = c.page.record().map_or(0, |r| r.frame);
            let name = format!("ruin-frame-{frame}.ruincap");
            self.status.set(match self.saves.save(name, c.save()) {
                Ok(path) => format!(
                    "Saved to {} (open it with `ruin capture {}`)",
                    path.display(),
                    path.display()
                ),
                Err(e) => e.to_string(),
            });
            changed = true;
        }
        changed
    }
}
