//! Tells the bench what the Sprig it's built against has. The harness is laid over earlier releases too
//! (bench/history/overlay.sh), which may not have every API a scene or a library's adapter uses: each is found in
//! the sources by its text and turned on as a cfg, and the code without it either does the same work another way
//! (src/compat.rs) or reports the scene as unavailable for this version, with why. The cfgs:
//!
//! - `sprig_stages`: `Document::update_timings`, an update's time stage by stage.
//! - `sprig_delta`: `Document::record_delta` and `Mirror`, a frame handed from the page thread to the render thread.
//! - `sprig_im`: immediate mode, `sprig::im` (sprig-ui's `im` feature; the overlay leaves the feature out without it).
//! - `sprig_facade`: sprig-ui re-exports the stages (`sprig::paint`, `sprig::style`); before, it was the document alone.
//! - `sprig_users`: `User`, as hover and focus are per user; before, `set_hovered` took the node hovered before.
//! - `sprig_give_back`: `Document::give_back`, a frame's damage ranges handed back to be reused.
//! - `sprig_splice`: `Damage::Splice`, commands cut out and put in, and the GPU renderer's `splice`.
//! - `sprig_scroll`: `Document::scroll_to`, scroll containers.
//! - `sprig_virtual_list`: `VirtualList`, rows only for what's in view.
//! - `sprig_list_edits`: `VirtualList::insert` and `remove`, items added and taken out keeping rows bound.
//! - `sprig_insert_clone`: `Document::insert_clone` and `remove`, elements added and taken out from Rust.
//! - `sprig_element_rect`: `Document::element_rect`, an element's box.
//! - `sprig_input`: `Document::input`, a pointer's events delivered as a host delivers them.
//! - `sprig_cpu_renderer`: `paint::cpu::Renderer`, the CPU renderer that keeps its pixels between frames.
//! - `sprig_cpu_backdrop` and `sprig_gpu_backdrop`: the renderers' `set_backdrop`; before, they drew opaque.
//! - `sprig_gpu_retained`: the GPU renderer's `set_retained`, a frame kept and drawn again only where it changed,
//!   as Sprig's windows draw; before, every frame was drawn whole.
//! - `sprig_gpu_time`: the display list's clock (`DisplayList::time`) and the GPU renderer's `set_time`, which
//!   moves the GPU's own animations; before, the document animated on the CPU and a frame with nothing changed
//!   had nothing to upload.
//! - `sprig_scaled_list`: `ScaledList`, a display list kept at a device scale.
//! - `sprig_patch_scaled`: `DisplayList::patch_scaled`, a scaled list patched in place.
//! - `sprig_events`: `Document::set_event_log` and `animation_events`, the animation events read each frame.
//! - `sprig_drain_events`: `Document::drain_animation_events`, the same events moved into the reader's list.
//! - `sprig_stress_page`: the playground's animation stress page, `examples/stress.html`.
//! - `sprig_hud`: the playground's game HUD sample, `examples/rust/hud_demo.rs`, which the HUD scene runs.
//! - `sprig_effects`: `Document::register_effect`, with effect inputs that transition.
//! - `sprig_parse_sheet`: `sprig::style::parse_sheet` and `sprig::dom`, a sheet parsed alone, with today's
//!   arguments.
//! - `sprig_load_links_with`: `Document::load_links_with`, linked sheets read from the host.
//!
//! And `sprig_overlaid`: the harness is laid over another commit's sources (`../.bench-source` names both), so a
//! scene that panics there is recorded as unavailable instead of failing the run.

use std::path::Path;

/// Every Rust source under `dir`, one after another.
fn read_sources(dir: &Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            read_sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            *out += &std::fs::read_to_string(&path).unwrap_or_default();
        }
    }
}

fn main() {
    let crates = Path::new("../crates");
    println!("cargo::rerun-if-changed={}", crates.display());
    println!("cargo::rerun-if-changed=../examples/stress.html");
    println!("cargo::rerun-if-changed=../examples/rust");
    println!("cargo::rerun-if-changed=../.bench-source");
    // One crate's sources, by its directory's name.
    let source = |name: &str| {
        let mut text = String::new();
        read_sources(&crates.join(name).join("src"), &mut text);
        text
    };
    let mut all = String::new();
    read_sources(crates, &mut all);
    let ui_manifest = std::fs::read_to_string(crates.join("sprig-ui/Cargo.toml")).unwrap_or_default();
    let ui = source("sprig-ui");
    let paint = source("sprig-paint");
    let gpu = source("sprig-wgpu");
    let style: String = source("sprig-style").split_whitespace().collect();
    // The document's API: sprig-document's, or before it was its own crate (0.26), sprig-ui's. Other crates have
    // methods of the same names (immediate mode's `animation_events`), so the document's are looked for here.
    let document = source("sprig-document") + &ui;
    let doc = |text: &str| document.contains(text);
    let has = |text: &str| all.contains(text);
    // overlay.sh's record.py arguments: flag and value pairs.
    let bench_source = std::fs::read_to_string("../.bench-source").unwrap_or_default();
    let words: Vec<&str> = bench_source.split_whitespace().collect();
    let flag = |name: &str| words.windows(2).find(|w| w[0] == name).map(|w| w[1]);
    let overlaid = flag("--commit").is_some_and(|c| Some(c) != flag("--harness-commit"));

    let cfgs: &[(&str, bool)] = &[
        ("sprig_stages", doc("pub fn update_timings(")),
        ("sprig_delta", doc("pub fn record_delta(")),
        (
            "sprig_im",
            ui_manifest.contains("\nim = [") && crates.join("sprig-im").is_dir(),
        ),
        (
            "sprig_facade",
            ui.contains("pub use sprig_paint as paint") && ui.contains("pub use sprig_style as style"),
        ),
        ("sprig_users", doc("pub fn set_hovered(&mut self, user: User")),
        ("sprig_give_back", doc("pub fn give_back(")),
        (
            "sprig_splice",
            doc("pub fn give_back_splice(") && gpu.contains("pub fn splice("),
        ),
        ("sprig_scroll", doc("pub fn scroll_to(")),
        ("sprig_virtual_list", doc("pub struct VirtualList")),
        (
            "sprig_list_edits",
            doc("pub fn insert(&mut self, doc: &mut Document, at: usize, n: usize)")
                && doc("pub fn remove(&mut self, doc: &mut Document, at: usize, n: usize)"),
        ),
        (
            "sprig_insert_clone",
            doc("pub fn insert_clone(") && doc("pub fn remove(&mut self, node: NodeId)"),
        ),
        ("sprig_element_rect", doc("pub fn element_rect(")),
        (
            "sprig_input",
            doc("pub fn input(&mut self, user: User, input: Input") && has("pub fn mouse(x: f32, y: f32)"),
        ),
        ("sprig_cpu_renderer", paint.contains("pub fn image(&self) -> &Image")),
        ("sprig_cpu_backdrop", paint.contains("pub fn set_backdrop(")),
        ("sprig_gpu_backdrop", gpu.contains("pub fn set_backdrop(")),
        ("sprig_gpu_retained", gpu.contains("pub fn set_retained(")),
        (
            "sprig_gpu_time",
            gpu.contains("pub fn set_time(") && paint.contains("pub time: f64"),
        ),
        ("sprig_scaled_list", doc("pub struct ScaledList")),
        ("sprig_patch_scaled", paint.contains("pub fn patch_scaled(")),
        (
            "sprig_events",
            doc("pub fn set_event_log(") && doc("pub fn animation_events("),
        ),
        (
            "sprig_drain_events",
            doc("pub fn set_event_log(") && doc("pub fn drain_animation_events("),
        ),
        ("sprig_stress_page", Path::new("../examples/stress.html").is_file()),
        ("sprig_hud", Path::new("../examples/rust/hud_demo.rs").is_file()),
        (
            "sprig_effects",
            doc("pub fn register_effect(") && has("pub fn with_inputs_at"),
        ),
        (
            "sprig_parse_sheet",
            ui.contains("pub use sprig_style as style")
                && ui.contains("pub use sprig_dom as dom")
                && style.contains(
                    "pubfnparse_sheet(text:&str,source:SourceId,base:u32,origin:Origin,atoms:&mutAtoms,diags:&mutVec<Diagnostic>,)->StyleSheet",
                ),
        ),
        ("sprig_load_links_with", doc("pub fn load_links_with(")),
        ("sprig_overlaid", overlaid),
    ];
    for (name, on) in cfgs {
        println!("cargo::rustc-check-cfg=cfg({name})");
        if *on {
            println!("cargo::rustc-cfg={name}");
        }
    }
}
