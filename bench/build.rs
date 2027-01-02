//! Tells the bench what the Ruin it's built against has. The harness is laid over earlier releases too
//! (bench/history/overlay.sh), which may not have every API a scene or a library's adapter uses: each is found in
//! the sources by its text and turned on as a cfg, and the code without it either does the same work another way
//! (src/compat.rs) or reports the scene as unavailable for this version, with why. The cfgs:
//!
//! - `ruin_stages`: `Document::update_timings`, an update's time stage by stage.
//! - `ruin_delta`: `Document::record_delta` and `Mirror`, a frame handed from the page thread to the render thread.
//! - `ruin_im`: immediate mode, `ruin::im` (the `im` feature; the overlay leaves the feature out without it).
//! - `ruin_facade`: the crate re-exports the stages (`ruin::paint`, `ruin::style`); before, it was the document alone.
//! - `ruin_users`: `User`, as hover and focus are per user; before, `set_hovered` took the node hovered before.
//! - `ruin_give_back`: `Document::give_back`, a frame's damage ranges handed back to be reused.
//! - `ruin_splice`: `Damage::Splice`, commands cut out and put in, and the GPU renderer's `splice`.
//! - `ruin_scroll`: `Document::scroll_to`, scroll containers.
//! - `ruin_content_visibility`: `content-visibility`, content left out while it's away from the view.
//! - `ruin_virtual_list`: `VirtualList`, rows only for what's in view.
//! - `ruin_list_edits`: `VirtualList::insert` and `remove`, items added and taken out keeping rows bound.
//! - `ruin_insert_clone`: `Document::insert_clone` and `remove`, elements added and taken out from Rust.
//! - `ruin_element_rect`: `Document::element_rect`, an element's box.
//! - `ruin_input`: `Document::input`, a pointer's events delivered as a host delivers them.
//! - `ruin_cpu_renderer`: `paint::cpu::Renderer`, the CPU renderer that keeps its pixels between frames.
//! - `ruin_cpu_backdrop` and `ruin_gpu_backdrop`: the renderers' `set_backdrop`; before, they drew opaque.
//! - `ruin_gpu_retained`: the GPU renderer's `set_retained`, a frame kept and drawn again only where it changed,
//!   as Ruin's windows draw; before, every frame was drawn whole.
//! - `ruin_gpu_time`: the display list's clock (`DisplayList::time`) and the GPU renderer's `set_time`, which
//!   moves the GPU's own animations; before, the document animated on the CPU and a frame with nothing changed
//!   had nothing to upload.
//! - `ruin_scaled_list`: `ScaledList`, a display list kept at a device scale.
//! - `ruin_patch_scaled`: `DisplayList::patch_scaled`, a scaled list patched in place.
//! - `ruin_events`: `Document::set_event_log` and `animation_events`, the animation events read each frame.
//! - `ruin_drain_events`: `Document::drain_animation_events`, the same events moved into the reader's list.
//! - `ruin_stress_page`: the playground's animation stress page, `examples/stress.html`.
//! - `ruin_hud`: the playground's game HUD sample, `examples/rust/hud_demo.rs`, which the HUD scene runs.
//! - `ruin_effects`: `Document::register_effect`, with effect inputs that transition.
//! - `ruin_parse_sheet`: `ruin::style::parse_sheet` and `ruin::dom`, a sheet parsed alone, with today's
//!   arguments.
//! - `ruin_pictures`: `ruin::image` and `Document::set_image`, pictures handed over as pixels.
//! - `ruin_bindless`: many pictures' textures bound at once and drawn together, on a device made with what `gpu::wanted_features`
//!   and `wanted_limits` say; before, each picture was a draw, or was packed into an atlas.
//! - `ruin_load_links_with`: `Document::load_links_with`, linked sheets read from the host.
//! - `ruin_change`: setters that answer with a `Change`; before, one that can fail returned a `Result`.
//! - `ruin_gizmos`: `ruin::view3d::gizmo`, handles in a 3D view.
//! - `ruin_layers`: `RenderCore::passes_changed`, which layers draw what they drew, for a host to keep.
//! - `ruin_drawing`: the CPU renderer's commands as the drawing suite makes them by hand (glyph runs with an origin,
//!   gradients on paths), and pages that can turn kerning and optical sizes off.
//! - `ruin_recorder`: `ruin::render::FrameRecorder`, a page's last frames recorded with what each cost.
//! - `ruin_cost_source`: it takes a `CostSource` for where the costs are from; before, a `bool`.
//!
//! And `ruin_overlaid`: the harness is laid over another commit's sources (`../.bench-source` names both), so a
//! scene that panics there is recorded as unavailable instead of failing the run. And `ruin_sprig`: the sources are
//! from before Ruin was one crate, when it was called Sprig (0.181 and earlier), and the samples they have name it
//! `sprig`.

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
    // A user has one crate, `ruin`, with a module for each stage, whose sources are its own or, since 0.214, those of a
    // crate it re-exports (`ruin-css`, `ruin-layout`, `ruin-paint`); before (0.181 and earlier) it was Sprig, a crate for
    // each stage. A stage's sources are read from where the release has them, and Sprig's are read as if renamed,
    // so the texts looked for below are written once.
    let one_crate = crates.join("ruin/src/lib.rs").is_file();
    let renamed = |text: String| {
        text.replace("sprig", "ruin")
            .replace("Sprig", "Ruin")
            .replace("SPRIG", "RUIN")
    };
    let read = |path: &Path| renamed(std::fs::read_to_string(path).unwrap_or_default());
    // One stage's sources, by its name: `paint`, `style`, `document` (`ui` is the crate the user depends on).
    let source = |stage: &str| {
        let mut text = String::new();
        if !one_crate {
            read_sources(&crates.join(format!("sprig-{stage}")).join("src"), &mut text);
        } else if stage == "ui" {
            text = std::fs::read_to_string(crates.join("ruin/src/lib.rs")).unwrap_or_default();
        } else {
            let module = if stage == "wgpu" { "gpu" } else { stage };
            for entry in std::fs::read_dir(crates).into_iter().flatten().flatten() {
                read_sources(&entry.path().join("src").join(module), &mut text);
            }
        }
        renamed(text)
    };
    let mut all = String::new();
    read_sources(crates, &mut all);
    let all = renamed(all);
    let ui_manifest = read(&crates.join(if one_crate {
        "ruin/Cargo.toml"
    } else {
        "sprig-ui/Cargo.toml"
    }));
    let ui = source("ui");
    let paint = source("paint");
    let gpu = source("wgpu");
    let style: String = source("style").split_whitespace().collect();
    // The document's API: the document stage's, or before it was its own crate (0.26), the user's crate's. Other
    // stages have methods of the same names (immediate mode's `animation_events`), so the document's are looked
    // for here.
    let document = source("document") + &ui;
    let doc = |text: &str| document.contains(text);
    let has = |text: &str| all.contains(text);
    // The user's crate re-exports the stages (`ruin::paint`, `ruin::style`, `ruin::dom`): one crate has them as
    // its modules.
    let reexports = |stage: &str| one_crate || ui.contains(&format!("pub use ruin_{stage} as {stage}"));
    // overlay.sh's record.py arguments: flag and value pairs.
    let bench_source = std::fs::read_to_string("../.bench-source").unwrap_or_default();
    let words: Vec<&str> = bench_source.split_whitespace().collect();
    let flag = |name: &str| words.windows(2).find(|w| w[0] == name).map(|w| w[1]);
    let overlaid = flag("--commit").is_some_and(|c| Some(c) != flag("--harness-commit"));

    let cost_source =
        has("pub fn record(&mut self, page: &Document, costs: &FrameCosts, from: CostSource, elements: usize)");

    let cfgs: &[(&str, bool)] = &[
        ("ruin_stages", doc("pub fn update_timings(")),
        ("ruin_delta", doc("pub fn record_delta(")),
        (
            "ruin_im",
            ui_manifest.contains("\nim = [") && (one_crate || crates.join("sprig-im").is_dir()),
        ),
        ("ruin_facade", reexports("paint") && reexports("style")),
        ("ruin_users", doc("pub fn set_hovered(&mut self, user: User")),
        ("ruin_give_back", doc("pub fn give_back(")),
        (
            "ruin_splice",
            doc("pub fn give_back_splice(") && gpu.contains("pub fn splice("),
        ),
        ("ruin_scroll", doc("pub fn scroll_to(")),
        ("ruin_content_visibility", doc("pub fn take_page_shift(")),
        ("ruin_virtual_list", doc("pub struct VirtualList")),
        (
            "ruin_list_edits",
            doc("pub fn insert(&mut self, doc: &mut Document, at: usize, n: usize)")
                && doc("pub fn remove(&mut self, doc: &mut Document, at: usize, n: usize)"),
        ),
        (
            "ruin_insert_clone",
            doc("pub fn insert_clone(") && doc("pub fn remove(&mut self, node: NodeId)"),
        ),
        ("ruin_element_rect", doc("pub fn element_rect(")),
        (
            "ruin_input",
            doc("pub fn input(&mut self, user: User, input: Input") && has("pub fn mouse(x: f32, y: f32)"),
        ),
        ("ruin_cpu_renderer", paint.contains("pub fn image(&self) -> &Image")),
        ("ruin_cpu_backdrop", paint.contains("pub fn set_backdrop(")),
        ("ruin_gpu_backdrop", gpu.contains("pub fn set_backdrop(")),
        ("ruin_gpu_retained", gpu.contains("pub fn set_retained(")),
        (
            "ruin_gpu_time",
            gpu.contains("pub fn set_time(") && paint.contains("pub time: f64"),
        ),
        ("ruin_scaled_list", doc("pub struct ScaledList")),
        ("ruin_patch_scaled", paint.contains("pub fn patch_scaled(")),
        (
            "ruin_events",
            doc("pub fn set_event_log(") && doc("pub fn animation_events("),
        ),
        (
            "ruin_drain_events",
            doc("pub fn set_event_log(") && doc("pub fn drain_animation_events("),
        ),
        ("ruin_stress_page", Path::new("../examples/stress.html").is_file()),
        ("ruin_hud", Path::new("../examples/rust/hud_demo.rs").is_file()),
        (
            "ruin_effects",
            doc("pub fn register_effect(") && has("pub fn with_inputs_at"),
        ),
        (
            "ruin_parse_sheet",
            reexports("style")
                && reexports("dom")
                && style.contains(
                    "pubfnparse_sheet(text:&str,source:SourceId,base:u32,origin:Origin,atoms:&mutAtoms,diags:&mutVec<Diagnostic>,)->StyleSheet",
                ),
        ),
        (
            "ruin_pictures",
            reexports("image") && doc("pub fn set_image(") && has("pub fn from_premultiplied_rgba8("),
        ),
        (
            "ruin_bindless",
            gpu.contains("pub fn wanted_limits(") && gpu.contains("Features::TEXTURE_BINDING_ARRAY"),
        ),
        ("ruin_load_links_with", doc("pub fn load_links_with(")),
        (
            "ruin_change",
            doc("pub fn set_animation(&mut self, src: &str, json: &str) -> Change<"),
        ),
        ("ruin_gizmos", has("pub struct GizmoFrame<")),
        (
            "ruin_layers",
            paint.contains("pub fn patch_scaled(")
                && has("pub fn passes_changed(&mut self) -> &[bool]")
                && has("pub fn patch(&mut self, list: &DisplayList, ranges: &[Range<usize>], engine: &mut dyn GlyphSource) -> bool"),
        ),
        (
            "ruin_recorder",
            has("pub struct FrameRecorder")
                && (cost_source
                    || has("pub fn record(&mut self, page: &Document, costs: &FrameCosts, drawn: bool, elements: usize)"))
                && has("pub fn of_list(list: &DisplayList, engine: &mut dyn GlyphSource)"),
        ),
        ("ruin_cost_source", cost_source),
        (
            "ruin_drawing",
            one_crate
                && paint.contains("pub struct GlyphRun")
                && paint.contains("origin: [f32; 2],")
                && paint.contains("Gradient(Arc<PathGradient>)")
                && paint.contains("pub text_fields: TextFields,")
                && style.contains("\"font-optical-sizing\"")
                && has("pub fn serial() -> Pool"),
        ),
        ("ruin_overlaid", overlaid),
        ("ruin_sprig", !one_crate),
    ];
    // On its own sources the harness finds every API it knows, but for what another took over from: one it misses has
    // moved, and the scenes would quietly do its work the old, slower way.
    let gone = ["ruin_drain_events", "ruin_overlaid", "ruin_sprig"];
    let lost: Vec<_> = cfgs
        .iter()
        .filter(|(n, on)| !on && !gone.contains(n))
        .map(|(n, _)| *n)
        .collect();
    assert!(
        overlaid || lost.is_empty(),
        "bench/build.rs no longer finds these in Ruin's sources: {lost:?}"
    );
    for (name, on) in cfgs {
        println!("cargo::rustc-check-cfg=cfg({name})");
        if *on {
            println!("cargo::rustc-cfg={name}");
        }
    }
}
