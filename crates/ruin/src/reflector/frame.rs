//! The Frame section: a captured frame's costs and why, its findings, its draws played back one by one, and the
//! stack of draws under a picked pixel. The host captures when asked ([`crate::reflector::Reflector::take_capture_request`])
//! and hands the capture over ([`crate::reflector::Reflector::show_capture`]); the rest works from the capture alone.

use std::sync::Arc;

use crate::document::image::Image;
use crate::document::{Document, NodeId, Rect, RenderNote};
use crate::render::Saves;
use crate::render::capture::FrameCapture;
use crate::widgets::{Ui, Var, ui};

#[cfg(test)]
mod tests;

/// The most draws the list shows at once.
const ROWS: usize = 300;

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
    by_cost: Var<bool>,
    heat: Var<bool>,
    scrub: Var<f32>,
    scrubbed: f32,
    draw: Var<Option<usize>>,
    status: Var<String>,
    summary: Var<String>,
    findings: Var<Vec<FindingRow>>,
    rows: Var<Vec<Row>>,
    detail: Var<String>,
    pixel_text: Var<String>,
    image: Var<String>,
    /// "Select its element" presses, and the outline's selection it sets.
    jump: Var<u64>,
    jumped: u64,
    selected: Var<Option<NodeId>>,
    capture: Option<FrameCapture>,
    /// What the image and the list show: the draw, the heat map, the order.
    shown: Option<(Option<usize>, bool, bool)>,
    pixel: Option<(u32, u32)>,
    pixel_shown: Option<(u32, u32)>,
    generation: u64,
    pub(crate) saves: Saves,
}

impl std::fmt::Debug for FrameView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrameView")
            .field("captured", &self.capture.is_some())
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
    ) -> Self {
        let want = ui.var(0u64);
        let save = ui.var(0u64);
        let by_cost = ui.var(false);
        let heat = ui.var(false);
        let scrub = ui.var(1.0f32);
        let draw = ui.var(None::<usize>);
        let status = ui.var("Capture a frame to see what it cost and why.".to_owned());
        let summary = ui.var(String::new());
        let findings = ui.var(Vec::<FindingRow>::new());
        let rows = ui.var(Vec::<Row>::new());
        let detail = ui.var(String::new());
        let pixel_text = ui.var(String::new());
        let image = ui.var(String::new());
        let jump = ui.var(0u64);
        ui! { ui, panel, root; [want, save, by_cost, heat, scrub, draw, status, summary, findings, rows, detail, pixel_text, image, jump]
            div.rf-frame {
                div.rf-bar {
                    button("Capture frame") => want.update(|n| *n = n.wrapping_add(1))
                    button.ru-button(class:none = summary.with(String::is_empty)) { "Save" } => save.update(|n| *n = n.wrapping_add(1))
                    button.ru-button.rf-mode(class:on = heat.get()) { "Overdraw" } => heat.update(|h| *h = !*h)
                }
                text("{}", status.get())
                pre.rf-props(class:none = summary.with(String::is_empty)) { text("{}", summary.get()) }
                div.rf-findings {
                    for f in findings by f.index {
                        button.rf-finding.ru-button(class:on = f.get().draw.is_some() && draw.get() == f.get().draw) {
                            span.rf-name { text("{}", f.get().title) }
                            span.rf-src { text("{}", f.get().detail) }
                        } => if let Some(d) = f.peek().draw { draw.set(Some(d)) }
                    }
                }
                // Playback waits for a capture to play.
                div.rf-playback(class:none = summary.with(String::is_empty)) {
                    img.rf-replay(src = image.get(), class:none = image.with(String::is_empty))
                    slider("Played back to", scrub, 0.0..=1.0)
                    div.rf-bar {
                        button("Previous") => draw.update(|d| *d = Some(d.map_or(0, |n| n.saturating_sub(1))))
                        button("Next") => draw.update(|d| *d = Some(d.map_or(0, |n| n + 1)))
                        button("Whole frame") => draw.set(None)
                        button.ru-button.rf-mode(class:on = by_cost.get()) { "By cost" } => by_cost.update(|c| *c = !*c)
                        button("Select its element") => jump.update(|n| *n = n.wrapping_add(1))
                    }
                    pre.rf-props { text("{}", detail.get()) }
                    pre.rf-props { text("{}", pixel_text.get()) }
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
            by_cost,
            heat,
            scrub,
            scrubbed: 1.0,
            draw,
            status,
            summary,
            findings,
            rows,
            detail,
            pixel_text,
            image,
            jump,
            jumped: 0,
            selected,
            capture: None,
            shown: None,
            pixel: None,
            pixel_shown: None,
            generation: 0,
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

    /// Shows `capture`, from its first finding's draw.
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
        self.capture = Some(capture);
        self.shown = None;
        self.pixel_shown = None;
        self.draw.set(None);
        self.scrub.set(1.0);
        self.scrubbed = 1.0;
    }

    /// Adds what the renderer did with the page's update `frame` to the capture of it shown, when it was captured
    /// before the renderer said. Returns whether it did.
    pub(crate) fn note_render(&mut self, frame: u64, note: RenderNote) -> bool {
        let Some(c) = &mut self.capture else { return false };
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
        self.capture.as_ref()
    }

    /// Takes a pick at (`x`, `y`) in page pixels as the pixel to inspect.
    pub(crate) fn pick(&mut self, x: f32, y: f32) {
        if let Some(c) = &self.capture {
            let s = c.page.scale;
            self.pixel = Some(((x * s).max(0.0) as u32, (y * s).max(0.0) as u32));
        }
    }

    /// The selected draw's quad, in page pixels, for the host to outline.
    pub(crate) fn highlight(&self) -> Option<Rect> {
        let c = self.capture.as_ref()?;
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
    pub(crate) fn step(&mut self, panel: &mut Document) -> bool {
        let Some(c) = &self.capture else { return false };
        let n = c.table.draws.len();
        let mut changed = false;
        // The slider plays back to a draw; the buttons and lists pick one.
        let scrub = self.scrub.peek();
        if scrub != self.scrubbed {
            self.scrubbed = scrub;
            let at = (f64::from(scrub) * n.saturating_sub(1) as f64).round() as usize;
            self.draw.set((n > 0).then_some(at));
        }
        let draw = self.draw.peek().map(|d| d.min(n.saturating_sub(1)));
        if draw != self.draw.peek() {
            self.draw.set(draw);
        }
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
        let (heat, by_cost) = (self.heat.peek(), self.by_cost.peek());
        if self.shown != Some((draw, heat, by_cost)) {
            let order: Vec<usize> = if by_cost { c.table.by_cost() } else { (0..n).collect() };
            self.rows.set(
                order
                    .into_iter()
                    .take(ROWS)
                    .map(|d| Row {
                        draw: d,
                        label: c.draw_line(d),
                    })
                    .collect(),
            );
            self.detail.set(match draw {
                Some(d) => c.describe_draw(d),
                None => "The whole frame. Pick a draw, or play back with the slider.".to_owned(),
            });
            let image = if heat {
                let over = c.overdraw();
                Image::from_rgba8(over.size.0, over.size.1, over.heat_map())
            } else {
                let frame = match draw {
                    Some(d) => c.replay_marked(d),
                    None => c.render(),
                };
                Image::from_rgba8(frame.width, frame.height, frame.pixels)
            };
            if let Ok(image) = image {
                let old = self.image.peek();
                self.generation += 1;
                let src = format!("ruin-frame:{}", self.generation);
                panel.set_image(&src, Arc::new(image));
                if !old.is_empty() {
                    panel.remove_image(&old);
                }
                self.image.set(src);
            }
            self.shown = Some((draw, heat, by_cost));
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
