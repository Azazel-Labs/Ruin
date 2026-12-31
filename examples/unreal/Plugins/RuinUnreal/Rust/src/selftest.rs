//! The selftest: Ruin's test pages drawn by Unreal's GPU, through the plugin's render-graph backend, and compared
//! pixel by pixel with Ruin's CPU renderer, the reference every renderer is held to: by [`ruin::test`], as Ruin's own
//! wgpu renderer is. 3D views are smoothed another way, so more pixels along their edges may differ.

use std::fmt::Write as _;

use ruin::test::{Comparison, Drawing, PAGES, ROUNDING, TestPage};
use ruin::{Document, Image, Viewport};

mod canvases;
mod effects;
mod pictures;
mod views;

use crate::ViewBase;
use crate::frame::Surface;

/// The render-target slots the selftest draws in; slot 0 is the page on screen.
const FIRST_SLOT: i32 = 100;

/// One frame compared: its name, how far it was off (nothing when there was no frame), and what it uploaded.
struct Outcome {
    name: String,
    compared: Option<Comparison>,
    /// The share of pixels that may be off and how large their mean difference may be, for what's smoothed another way.
    within: Option<(f64, f64)>,
    upload: u64,
}

impl Outcome {
    fn passed(&self) -> bool {
        self.compared.as_ref().is_some_and(|c| match self.within {
            Some((off, mean)) => c.within(off, mean),
            None => c.matches(),
        })
    }
}

/// Runs the selftest on `base`'s GPU, and compares `live` (the page on screen, its surface, size and scale) too
/// when there is one. Returns one line, `PASS ...` or `FAIL ...`, with each frame's numbers.
pub fn run(base: &impl ViewBase, live: Option<(&mut Document, &mut Surface, (u32, u32), f32)>) -> String {
    let mut outcomes = Vec::new();
    let mut slot = FIRST_SLOT;
    for page in PAGES {
        for scale in [1.0, 1.5] {
            outcomes.extend(shared(base, slot, page, scale));
            base.release_slot(slot);
            slot += 1;
        }
    }
    outcomes.extend(effects::run(base, slot));
    outcomes.extend(canvases::run(base));
    outcomes.extend(pictures::run(base, slot + 1));
    outcomes.extend(views::run(base, slot + 3));
    if let Some((doc, surface, size, scale)) = live {
        outcomes.push(live_frame(base, doc, surface, size, scale));
    }

    let failed: Vec<&Outcome> = outcomes.iter().filter(|o| !o.passed()).collect();
    let mut line = String::from(if failed.is_empty() { "PASS" } else { "FAIL" });
    let compared = || outcomes.iter().filter_map(|o| o.compared.as_ref());
    let worst = compared().map(|c| c.worst).max().unwrap_or(0);
    let off: u64 = compared().map(|c| c.off).sum();
    let _ = write!(
        line,
        " {} frames, {} failed; worst channel difference {worst}, {off} pixels off by more than {ROUNDING} in all:",
        outcomes.len(),
        failed.len()
    );
    for o in &outcomes {
        let _ = match &o.compared {
            Some(c) => write!(line, " {} {c}, upload {}B", o.name, o.upload),
            None => write!(line, " {}", o.name),
        };
        line.push_str(if o.passed() { ";" } else { " FAILED;" });
    }
    line
}

/// Brings `doc` up to date, draws it into `slot` and compares it with the CPU's drawing.
fn frame(
    base: &impl ViewBase,
    slot: i32,
    name: &str,
    doc: &mut Document,
    surface: &mut Surface,
    viewport: Viewport,
    scale: f32,
) -> Outcome {
    let damage = doc.update(viewport);
    let Some(cpu) = cpu_image(doc, scale) else {
        return failure(name);
    };
    let size = (cpu.width, cpu.height);
    surface.follow(doc, damage, scale, size);
    compare(base, slot, name, surface, &cpu)
}

/// Draws what `surface` holds into `slot` and compares it with `cpu`.
fn compare(base: &impl ViewBase, slot: i32, name: &str, surface: &mut Surface, cpu: &Image) -> Outcome {
    let size = (cpu.width, cpu.height);
    surface.send(base, slot, size);
    let upload = surface.last_upload;
    let gpu = base.read_pixels(slot);
    if !base.check_surface(slot) {
        return failure(&format!("{name} (native surface placement)"));
    }
    Outcome {
        name: name.to_string(),
        compared: Some(Drawing::premultiplied(size.0, size.1, &gpu).compare(cpu)),
        within: None,
        upload,
    }
}

/// The CPU's drawing of `doc`'s current frame at `scale`: straight-alpha RGBA.
fn cpu_image(doc: &mut Document, scale: f32) -> Option<Image> {
    canvases::cpu_image(doc, scale)
}

fn failure(name: &str) -> Outcome {
    Outcome {
        name: format!("{name} (no frame)"),
        compared: None,
        within: None,
        upload: 0,
    }
}

/// `page` as it opens and after each of its changes, drawn by patching what the GPU holds.
fn shared(base: &impl ViewBase, slot: i32, page: &TestPage, scale: f32) -> Vec<Outcome> {
    let mut doc = page.open();
    let mut surface = Surface::new();
    let mut out = Vec::new();
    let mut draw = |doc: &mut Document, step: &str| {
        let name = format!("{}@{scale}x{step}", page.name);
        out.push(frame(base, slot, &name, doc, &mut surface, page.viewport(), scale));
        surface.atlas_layers()
    };
    let before = draw(&mut doc, "");
    let mut layers = before;
    for step in page.steps {
        let name = step.change(&mut doc);
        layers = layers.max(draw(&mut doc, &format!("-{name}")));
    }
    if page.name == "growing" && layers <= before {
        out.push(failure("growing (the atlas didn't)"));
    }
    out
}

/// The page on screen, drawn once more as it is now, and compared.
fn live_frame(
    base: &impl ViewBase,
    doc: &mut Document,
    surface: &mut Surface,
    size: (u32, u32),
    scale: f32,
) -> Outcome {
    let damage = doc.update(Viewport {
        width: size.0 as f32 / scale,
        height: size.1 as f32 / scale,
        auto_height: false,
    });
    let Some(cpu) = cpu_image(doc, scale) else {
        return failure("live");
    };
    // The view's own slot: its renderer holds what the surface sent before. The CPU draws the page's own size,
    // which a fractional scale may round from the view's.
    surface.follow(doc, damage, scale, (cpu.width, cpu.height));
    compare(base, crate::SHOWN, "live", surface, &cpu)
}
