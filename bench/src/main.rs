//! Ruin, and its immediate mode, against Dear ImGui and egui, scene by scene: the same UI built in each, timed frame by frame on the CPU.
//!
//! ```text
//! cargo run --release                  # every scene, a markdown table on stdout
//! cargo run --release -- --json out.json
//! cargo run --release -- --scene hover # one scene
//! cargo run --release -- --library ruin --repeat 10 # one library, ten times the frames (for a profiler)
//! cargo run --release -- --library ruin,ruin-im   # some libraries, separated by commas
//! cargo run --release -- --smoke       # a few frames of each, to check they run; no timings
//! cargo run --release -- --memory      # the heap each library holds in each scene, instead of timings
//! cargo run --release -- --stages --json stages.json # each frame's time stage by stage, and the thread of each
//! cargo run --release -- --drawing --out DIR # drawing alone, on the scenes ThorVG's runner draws too (see drawing)
//! cargo run --release -- --video DIR   # one video of every scene's first frames in Ruin, untimed (needs ffmpeg)
//! ```
//!
//! Timings belong to CI runners: a developer machine's numbers say more about the machine than the code.
//!
//! The harness builds against older releases too (see [`compat`]): a scene a release can't run is a row saying why,
//! `{"scene": ..., "library": ..., "unavailable": "why"}`, in every output.

// A release from before Ruin was one crate has samples that name it `sprig` (build.rs's `ruin_sprig`).
#[cfg(ruin_sprig)]
extern crate ruin as sprig;

mod app_sheet;
mod compat;
#[cfg(ruin_drawing)]
mod drawing;
mod egui_scenes;
#[cfg(ruin_gizmos)]
mod gizmos;
#[cfg(ruin_hud)]
mod hud;
#[cfg(ruin_im)]
mod im_scenes;
mod imgui_scenes;
#[cfg(ruin_layers)]
mod layers;
mod rendered;
mod ruin_scenes;
mod scenes;
mod stages;
mod upload;
mod video;

use std::alloc::{GlobalAlloc, Layout, System};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::time::Instant;

use scenes::{Library, RUIN_ONLY, SCENES, STARTUP_BUDGET_US, Scene};

/// Counts heap allocations, to report them per frame, and with `--memory` the bytes held and the most held.
struct Counting;

static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
/// Whether to keep `LIVE` and `PEAK`: off for timings, which they'd slow (most of all for the libraries that
/// allocate the most).
static TRACK: AtomicBool = AtomicBool::new(false);
/// Smoke and memory runs never sample the clock, even though they use the same frame loop.
static TIMING: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicI64 = AtomicI64::new(0);
static PEAK: AtomicI64 = AtomicI64::new(0);
/// The most held since the scene's renderer was made ([`renderer_made`]), and until then.
static RUNNING: AtomicI64 = AtomicI64::new(0);
static STARTING: AtomicI64 = AtomicI64::new(0);

/// Counts `delta` bytes more held (or fewer).
#[inline]
fn held(delta: i64) {
    if TRACK.load(Ordering::Relaxed) {
        let now = LIVE.fetch_add(delta, Ordering::Relaxed) + delta;
        if delta > 0 {
            PEAK.fetch_max(now, Ordering::Relaxed);
            RUNNING.fetch_max(now, Ordering::Relaxed);
        }
    }
}

/// Counts the most a scene holds from here on, with its renderer made. Making one compiles shaders on several threads
/// at once, and which of them overlap is chance: a quarter more or less from run to run, and more than most scenes need.
pub fn renderer_made() {
    STARTING.store(RUNNING.load(Ordering::Relaxed), Ordering::Relaxed);
    RUNNING.store(LIVE.load(Ordering::Relaxed), Ordering::Relaxed);
}

// SAFETY: forwards to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            held(layout.size() as i64);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            held(layout.size() as i64);
        }
        p
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            held(new_size as i64 - layout.size() as i64);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        held(-(layout.size() as i64));
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// How many frames to run.
#[derive(Clone, Copy, Debug)]
pub struct Frames {
    pub warmup: usize,
    pub timed: usize,
}

/// One library's result in one scene.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub median_us: f64,
    pub p99_us: f64,
    pub allocations: f64,
    /// Bytes of geometry the frame produced for the GPU: vertices and indices, or what Ruin uploaded.
    pub bytes: f64,
    /// With `--memory`, the heap bytes held after the timed frames, and the most held while they ran, both counted
    /// from before the scene was set up (see [`main`]).
    pub held: i64,
    pub peak: i64,
    /// The most held while the scene's renderer was made, and from then on ([`renderer_made`]).
    pub starting: i64,
    pub running: i64,
}

/// Runs `frame` for `frames` and summarizes it. `frame` gets the frame number and returns the bytes it produced.
/// The immediate mode libraries' uploads are submitted after each frame, as Ruin's are.
pub fn measure(frames: Frames, frame: impl FnMut(usize) -> u64) -> Stats {
    measure_with(frames, frame, upload::submit)
}

/// [`measure`] for starts: each frame uploads with no staging memory or buffers yet, as Ruin's starts do with a
/// new renderer each.
pub fn measure_cold(frames: Frames, frame: impl FnMut(usize) -> u64) -> Stats {
    measure_with(frames, frame, || {
        upload::submit();
        upload::fresh();
    })
}

/// [`measure`], calling `after` after each frame, untimed and uncounted: the host's part of a frame, such as
/// submitting to the GPU.
pub fn measure_with(frames: Frames, mut frame: impl FnMut(usize) -> u64, mut after: impl FnMut()) -> Stats {
    for i in 0..frames.warmup {
        frame(i);
        after();
    }
    let mut times = Vec::with_capacity(frames.timed);
    let mut bytes = 0u64;
    let mut allocations = 0;
    for i in 0..frames.timed {
        let before = ALLOCATIONS.load(Ordering::Relaxed);
        let start = TIMING.load(Ordering::Relaxed).then(Instant::now);
        stages::begin();
        bytes += frame(frames.warmup + i);
        times.push(start.map_or(0.0, |start| start.elapsed().as_secs_f64() * 1e6));
        allocations += ALLOCATIONS.load(Ordering::Relaxed) - before;
        // With --stages, what the frame didn't charge to a stage is its last stage's. The host's submission
        // (`after`) is left out, as it is of the frame's time, so the stages add up to the frame.
        stages::end("upload");
        after();
        if video::recording() {
            video::commit();
        }
    }
    let (held, peak) = (LIVE.load(Ordering::Relaxed), PEAK.load(Ordering::Relaxed));
    times.sort_by(f64::total_cmp);
    let n = times.len().max(1);
    Stats {
        held,
        peak,
        starting: STARTING.load(Ordering::Relaxed),
        running: RUNNING.load(Ordering::Relaxed),
        median_us: times.get(n / 2).copied().unwrap_or(0.0),
        p99_us: times.get((n * 99 / 100).min(n - 1)).copied().unwrap_or(0.0),
        allocations: allocations as f64 / n as f64,
        bytes: bytes as f64 / n as f64,
    }
}

fn main() {
    // Windows gives the main thread 1 MB of stack, less than an unoptimized build needs: it keeps room for all that a
    // function's branches hold. Only there: elsewhere another thread would allocate from another heap than the main one.
    if cfg!(all(windows, debug_assertions)) {
        let all = std::thread::Builder::new().stack_size(8 << 20).spawn(run);
        if let Err(panic) = all.expect("a thread to run the scenes on").join() {
            std::panic::resume_unwind(panic);
        }
        return;
    }
    run();
}

fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let smoke = args.iter().any(|a| a == "--smoke");
    let json = args
        .iter()
        .position(|a| a == "--json")
        .and_then(|i| args.get(i + 1).cloned());
    let value = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1).cloned())
    };
    let only = value("--scene");
    let library_only = value("--library");
    let repeat: usize = value("--repeat").and_then(|r| r.parse().ok()).unwrap_or(1).max(1);
    let memory = args.iter().any(|a| a == "--memory");
    if args.iter().any(|a| a == "--stages") {
        stages::enable();
    }
    let video_dir = value("--video").map(std::path::PathBuf::from);
    // --local: timings on this machine, asked for by whoever runs bench/local.py on it.
    let local = args.iter().any(|a| a == "--local");
    assert!(
        smoke
            || memory
            || local
            || video_dir.is_some()
            || args.iter().any(|a| a == "--drawing-pictures")
            || std::env::var_os("CI").is_some(),
        "timings run in cloud CI or through bench/local.py; use --smoke, --memory or --video otherwise"
    );
    if args.iter().any(|a| a.starts_with("--drawing")) {
        #[cfg(ruin_drawing)]
        drawing::run(&args);
        #[cfg(not(ruin_drawing))]
        eprintln!("Drawing alone: unavailable, no display list to make by hand with today's commands");
        return;
    }
    TRACK.store(memory, Ordering::Relaxed);
    TIMING.store(!smoke && !memory && video_dir.is_none(), Ordering::Relaxed);
    // Configure the allocator before any ImGui context, including completed-render comparisons.
    imgui_scenes::route_allocations();
    if args.iter().any(|a| a == "--software" || a == "--rendered") {
        rendered::run(&args);
        return;
    }

    let gpu = ruin_wgpu::headless_device();
    upload::init(gpu.clone());
    eprintln!(
        "Every library's frames {} its GPU upload",
        if upload::enabled() {
            "include"
        } else {
            "don't include (no GPU adapter)"
        }
    );
    let mut ruin = ruin_scenes::Ruin::new(gpu);
    if let Some(dir) = &video_dir {
        video::start(dir);
    }

    let mut results: Vec<(Scene, Library, Stats)> = Vec::new();
    let mut unavailable: Vec<Unavailable> = Vec::new();
    let mut staged: Vec<Staged> = Vec::new();
    for &scene in SCENES.iter().chain(RUIN_ONLY) {
        let ruin_only = RUIN_ONLY.contains(&scene);
        if only.as_deref().map_or(ruin_only, |o| o != scene.key()) {
            continue;
        }
        let frames = if video_dir.is_some() {
            Frames {
                warmup: 0,
                timed: scene.video_plan().0,
            }
        } else if smoke {
            Frames { warmup: 1, timed: 3 }
        } else {
            let f = scene.frames();
            Frames {
                warmup: f.warmup,
                timed: f.timed * repeat,
            }
        };
        for library in Library::ALL {
            if library_only
                .as_deref()
                .is_some_and(|o| !o.split(',').any(|k| k == library.key()))
                || ruin_only && library != Library::Ruin
            {
                continue;
            }
            // What this version can't run is a row saying why, found before anything is counted.
            if let Some(why) = availability(scene, library) {
                eprintln!("{} / {}: unavailable, {why}", scene.title(), library.title());
                unavailable.push((scene, library, why));
                continue;
            }
            if let Some(how) = compat::adapted(scene, library) {
                eprintln!("{} / {}: {how}", scene.title(), library.title());
            }
            // Each starts without the upload memory the last one left, and counts what it holds from here.
            upload::fresh();
            if video_dir.is_some() {
                // The video shows what each scene draws, in Ruin.
                if library != Library::Ruin {
                    continue;
                }
                video::begin(
                    "prepare",
                    scene.key(),
                    scene.title(),
                    scenes::WIDTH as u32,
                    scene.video_plan().1,
                );
            }
            let base = LIVE.load(Ordering::Relaxed);
            for most in [&PEAK, &STARTING, &RUNNING] {
                most.store(base, Ordering::Relaxed);
            }
            let run = compat::guarded(|| match library {
                Library::Ruin => ruin.run(scene, frames),
                #[cfg(ruin_im)]
                Library::RuinIm => ruin.run_im(scene, frames),
                #[cfg(not(ruin_im))]
                Library::RuinIm => unreachable!("availability turns it away"),
                Library::DearImGui => imgui_scenes::run(scene, frames),
                Library::Egui => egui_scenes::run(scene, frames),
            });
            let mut stats = match run {
                Ok(stats) => stats,
                Err(why) => {
                    eprintln!("{} / {}: unavailable, {why}", scene.title(), library.title());
                    stages::take();
                    if video_dir.is_some() {
                        video::end();
                    }
                    unavailable.push((scene, library, why));
                    continue;
                }
            };
            for held in [
                &mut stats.held,
                &mut stats.peak,
                &mut stats.starting,
                &mut stats.running,
            ] {
                *held -= base;
            }
            if video_dir.is_some() {
                let frames = video::end();
                eprintln!("{}: {frames} video frames", scene.title());
                continue;
            }
            eprintln!("{} / {}: done", scene.title(), library.title());
            if stages::on() {
                eprint!("{}", stages::slowest());
                staged.push((scene, library, stages::take()));
            }
            results.push((scene, library, stats));
        }
    }
    // The device goes before the thread's other storage, as Ruin's does.
    upload::init(None);

    if video_dir.is_some() {
        rendered::record_video();
        video::finish();
        return;
    }
    let missing = unavailable_table(&unavailable);
    let with_missing = |rows: String| join_json(rows, &unavailable_json(&unavailable));
    if stages::on() {
        print!("{}{missing}", stages_table(&staged));
        if let Some(path) = json {
            std::fs::write(&path, with_missing(stages_json(&results, &staged))).expect("the JSON file is written");
        }
        return;
    }
    if memory {
        print!("{}{missing}", memory_table(&results));
        if let Some(path) = json {
            std::fs::write(&path, with_missing(to_json(&results, true))).expect("the JSON file is written");
        }
        return;
    }
    if smoke {
        // Allocations and bytes depend on the code, not the machine, so they're worth a look here.
        println!("| Scene | Library | Allocations | Bytes |\n|---|---|--:|--:|");
        for (scene, library, s) in &results {
            println!(
                "| {} | {} | {:.0} | {:.0} |",
                scene.title(),
                library.title(),
                s.allocations,
                s.bytes
            );
        }
        print!("{missing}");
        return;
    }
    print!("{}{missing}", table(&results));
    // A start is held to a budget, not raced.
    for (_, library, s) in results.iter().filter(|(scene, ..)| *scene == Scene::Startup) {
        let verdict = if s.median_us <= STARTUP_BUDGET_US {
            "within"
        } else {
            "OVER"
        };
        println!();
        println!(
            "Startup, {}: {:.1} ms, {verdict} the {:.0} ms budget",
            library.title(),
            s.median_us / 1000.0,
            STARTUP_BUDGET_US / 1000.0
        );
    }
    if let Some(path) = json {
        std::fs::write(&path, with_missing(to_json(&results, false))).expect("the JSON file is written");
    }
}

/// A scene and library this version can't run, and why.
type Unavailable = (Scene, Library, String);

/// Why `library` can't run `scene` in the Ruin this harness was built against, if it can't.
fn availability(scene: Scene, library: Library) -> Option<String> {
    match library {
        Library::Ruin => ruin_scenes::unavailable(scene),
        _ => compat::missing(scene, library).map(Into::into),
    }
}

/// What wasn't run, as a markdown table after the others; nothing when everything ran.
fn unavailable_table(unavailable: &[Unavailable]) -> String {
    if unavailable.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n| Scene | Library | Unavailable in this version |\n|---|---|---|\n");
    for (scene, library, why) in unavailable {
        let _ = writeln!(out, "| {} | {} | {why} |", scene.title(), library.title());
    }
    out
}

/// What wasn't run, as JSON rows: `{"scene", "library", "unavailable": why}`.
fn unavailable_json(unavailable: &[Unavailable]) -> Vec<String> {
    unavailable
        .iter()
        .map(|(scene, library, why)| {
            format!(
                "{{\"scene\":\"{}\",\"library\":\"{}\",\"unavailable\":{}}}",
                scene.key(),
                library.key(),
                json_string(why)
            )
        })
        .collect()
}

/// A JSON array of rows (as [`to_json`] writes it) with `more` rows after.
pub fn join_json(rows: String, more: &[String]) -> String {
    if more.is_empty() {
        return rows;
    }
    let body = rows.trim_end().trim_start_matches('[').trim_end_matches(']').trim();
    let all: Vec<&str> = (!body.is_empty())
        .then_some(body)
        .into_iter()
        .chain(more.iter().map(String::as_str))
        .collect();
    format!("[\n  {}\n]\n", all.join(",\n  "))
}

/// `text` as a JSON string.
pub fn json_string(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Results as a markdown table: one row per scene and library.
fn table(results: &[(Scene, Library, Stats)]) -> String {
    let mut out =
        String::from("| Scene | Library | Median µs | p99 µs | Allocations | Bytes |\n|---|---|--:|--:|--:|--:|\n");
    for (scene, library, s) in results {
        let _ = writeln!(
            out,
            "| {} | {} | {:.1} | {:.1} | {:.0} | {:.0} |",
            scene.title(),
            library.title(),
            s.median_us,
            s.p99_us,
            s.allocations,
            s.bytes
        );
    }
    out
}

/// What each library holds on the heap in each scene, as a markdown table. A start makes everything again each
/// frame, so what it holds after says nothing of a running UI: it's left out.
fn memory_table(results: &[(Scene, Library, Stats)]) -> String {
    let mut out = String::from("| Scene | Library | Held KB | Peak KB |\n|---|---|--:|--:|\n");
    for (scene, library, s) in results.iter().filter(|(scene, ..)| *scene != Scene::Startup) {
        let _ = writeln!(
            out,
            "| {} | {} | {:.0} | {:.0} |",
            scene.title(),
            library.title(),
            s.held as f64 / 1024.0,
            s.peak as f64 / 1024.0
        );
    }
    out
}

/// A scene's and library's stages with `--stages`: each stage's mean µs per frame, in the order they ran.
type Staged = (Scene, Library, Vec<(&'static str, f64)>);

/// Each scene's and library's stages, as a markdown table: mean µs per frame, and the thread each runs on.
fn stages_table(staged: &[Staged]) -> String {
    let mut out = String::from("| Scene | Library | Stages (µs per frame, thread) | Sum µs |\n|---|---|---|--:|\n");
    for (scene, library, stages) in staged {
        let cells: Vec<String> = stages
            .iter()
            .map(|(name, us)| format!("{name} {us:.1} ({})", stages::thread(*library, name)))
            .collect();
        let sum: f64 = stages.iter().map(|(_, us)| us).sum();
        let _ = writeln!(
            out,
            "| {} | {} | {} | {sum:.1} |",
            scene.title(),
            library.title(),
            cells.join(", ")
        );
    }
    out
}

/// The stages run as JSON: per scene and library, the frame's median (with the clock read between stages), each
/// stage's mean µs per frame in the order they run, and the thread each runs on in a threaded host.
fn stages_json(results: &[(Scene, Library, Stats)], staged: &[Staged]) -> String {
    let rows: Vec<String> = staged
        .iter()
        .zip(results)
        .map(|((scene, library, stages), (_, _, s))| {
            let times: Vec<String> = stages.iter().map(|(n, us)| format!("\"{n}\":{us:.3}")).collect();
            let threads: Vec<String> = stages
                .iter()
                .map(|(n, _)| format!("\"{n}\":\"{}\"", stages::thread(*library, n)))
                .collect();
            format!(
                "{{\"scene\":\"{}\",\"library\":\"{}\",\"median_us\":{:.3},\"stages\":{{{}}},\"threads\":{{{}}}}}",
                scene.key(),
                library.key(),
                s.median_us,
                times.join(","),
                threads.join(",")
            )
        })
        .collect();
    format!("[\n  {}\n]\n", rows.join(",\n  "))
}

/// Results as JSON: one object per scene and library, with timings, or with `memory`, the bytes held (a start's
/// are left out, as in [`memory_table`]).
fn to_json(results: &[(Scene, Library, Stats)], memory: bool) -> String {
    let rows: Vec<String> = results
        .iter()
        .filter(|(scene, ..)| !memory || *scene != Scene::Startup)
        .map(|(scene, library, s)| {
            if memory {
                return format!(
                    "{{\"scene\":\"{}\",\"library\":\"{}\",\"held\":{},\"peak\":{},\"starting\":{},\"running\":{}}}",
                    scene.key(),
                    library.key(),
                    s.held,
                    s.peak,
                    s.starting,
                    s.running
                );
            }
            // A scene this version does another way says so (see [`compat::adapted`]).
            let adapted = compat::adapted(*scene, *library).map_or(String::new(), |how| {
                format!(",\"adapted\":{}", json_string(how))
            });
            format!(
                "{{\"scene\":\"{}\",\"library\":\"{}\",\"median_us\":{:.3},\"p99_us\":{:.3},\"allocations\":{:.1},\"bytes\":{:.0}{adapted}}}",
                scene.key(),
                library.key(),
                s.median_us,
                s.p99_us,
                s.allocations,
                s.bytes
            )
        })
        .collect();
    format!("[\n  {}\n]\n", rows.join(",\n  "))
}
