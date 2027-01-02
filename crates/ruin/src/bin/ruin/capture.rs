//! `ruin capture`: captures a page's frame (or opens a saved capture) and says what it cost and why: what the
//! CPU did, the findings, the costliest draws, a draw or a pixel in full, and with `--gpu-time` what the GPU
//! takes to draw it and what each top finding's draws take of that.

use crate::samples::PageFrom;
use std::path::PathBuf;

use ruin::Document;
use ruin::paint::Cmd;
use ruin::render::capture::{CaptureFile, FindingKind, FrameCapture, NONE};
use ruin::render::{FrameRecorder, FrameReport, Recording};

use crate::gpu_time::GpuClock;
use crate::{Args, samples, write_png};
use ruin::gpu::GpuPass;

/// What `ruin capture` was asked besides the page.
#[derive(Default)]
pub(crate) struct CaptureArgs {
    /// Updates run before the captured one, a 60th of a second apart.
    pub(crate) frames: u32,
    /// The frame of a saved recording to open, by its number.
    pub(crate) frame: Option<u64>,
    pub(crate) draw: Option<usize>,
    pub(crate) pixel: Option<(u32, u32)>,
    pub(crate) top: usize,
    /// The frame (or with --draw, its replay up to that draw) as a PNG; the overdraw heat map as one.
    pub(crate) png: Option<PathBuf>,
    pub(crate) heat: Option<PathBuf>,
    pub(crate) gpu_time: bool,
    /// Camera turns timed after the capture (`--orbit`).
    pub(crate) orbit: Option<crate::orbit3d::Orbit>,
}

pub(crate) fn run(args: &Args) -> Result<(), String> {
    let c = &args.capture;
    if c.frame.is_some()
        && args
            .page
            .as_ref()
            .is_none_or(|p| p.extension().is_none_or(|e| e != "ruincap"))
    {
        return Err("--frame opens a frame of a saved recording, a .ruincap file".into());
    }
    let capture = match (&args.from, &args.page) {
        (Some(_), Some(page)) => {
            return Err(format!(
                "--from captures a page the device shows, not `{}`; --page picks one by its name",
                page.display()
            ));
        }
        (Some(address), None) => {
            let capture = crate::inspect::capture(address, args)?;
            save(&capture, args)?;
            capture
        }
        (None, Some(page)) if page.extension().is_some_and(|e| e == "ruincap") => {
            let file = CaptureFile::read_file(page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
            if args.out.is_some() {
                return Err("-o saves a new capture; this one is already a file".into());
            }
            match file {
                CaptureFile::Recording(recording) => match c.frame {
                    Some(n) => recorded_frame(&recording, n, args.scale)?,
                    None => {
                        print!("{}", describe_recording(recording, c.top));
                        return Ok(());
                    }
                },
                CaptureFile::Frame(_) if c.frame.is_some() => {
                    return Err("--frame opens a frame of a recording; this file is one frame".into());
                }
                CaptureFile::Frame(capture) => *capture,
            }
        }
        (None, Some(page)) => {
            let (capture, doc) = capture_page(args, page)?;
            if let (Some(orbit), Some(mut doc)) = (c.orbit, doc) {
                let time = args.time + f64::from(c.frames.max(1)) / 60.0;
                crate::orbit3d::run(&mut doc, args.viewport, args.scale, orbit, time);
            }
            save(&capture, args)?;
            capture
        }
        (None, None) => return Err("capture needs a page, a .ruincap file, or --from a device's address".into()),
    };
    print!("{}", capture.summary());
    println!("\nFindings:");
    print!("{}", capture.describe_findings());
    println!("\nCostliest draws (of {}):", capture.table.draws.len());
    for d in capture.table.by_cost().into_iter().take(c.top) {
        println!("  {}", capture.draw_line(d));
    }
    if let Some(d) = c.draw {
        println!();
        print!("{}", capture.describe_draw(d));
    }
    if let Some((x, y)) = c.pixel {
        println!();
        print!("{}", capture.describe_pixel(x, y));
    }
    if let Some(png) = &c.png {
        let mut image = match c.draw {
            Some(d) => capture.replay_marked(d),
            None => capture.render(),
        };
        image.over(ruin::style::values::Color::WHITE);
        write_png(png, image.width, image.height, &image.pixels)?;
        eprintln!("wrote {}", png.display());
    }
    if let Some(heat) = &c.heat {
        let over = capture.overdraw();
        write_png(heat, over.size.0, over.size.1, &over.heat_map())?;
        eprintln!("wrote {} (most shaded pixel: {} times)", heat.display(), over.max());
    }
    if c.gpu_time {
        gpu_time(&capture)?;
    }
    Ok(())
}

/// Saves a new capture where `-o` says.
fn save(capture: &FrameCapture, args: &Args) -> Result<(), String> {
    let Some(out) = &args.out else { return Ok(()) };
    capture
        .write_file(out)
        .map_err(|e| format!("can't write {}: {e}", out.display()))?;
    eprintln!("wrote {}", out.display());
    Ok(())
}

/// The frame `recording` lists as frame `n`.
fn recorded_frame(recording: &Recording, n: u64, scale: f32) -> Result<FrameCapture, String> {
    let frames = recording.frames();
    let at = frames.iter().position(|f| f.frame == n).ok_or_else(|| match frames {
        [first, .., last] => format!(
            "the recording has no frame {n}: it has {} to {}",
            first.frame, last.frame
        ),
        [only] => format!("the recording has no frame {n}: it has {} alone", only.frame),
        [] => "the recording has no frames".to_owned(),
    })?;
    recording
        .capture(at, scale)
        .ok_or_else(|| format!("the recording doesn't have what frame {n} drew, only what it cost"))
}

/// A recording's frames, a line each (`!` before those built again), then the `top` costliest elements of each
/// frame built again.
fn describe_recording(recording: Recording, top: usize) -> String {
    // The costs of a frame nobody looked at weren't counted.
    let counted = |(i, f): (usize, &FrameReport)| {
        let count = f.rebuilt.is_some() && f.elements.is_empty();
        let capture = count.then(|| recording.capture(i, 1.0)).flatten()?;
        Some((f.frame, FrameReport::of_capture(&capture.page, top)))
    };
    let counted: Vec<(u64, FrameReport)> = recording.frames().iter().enumerate().filter_map(counted).collect();
    let mut recorder = FrameRecorder::default();
    recorder.open(recording);
    let frames = recorder.frames();
    let rebuilt = frames.iter().filter(|f| f.rebuilt.is_some()).count();
    let mut out = format!("{} frames recorded, {rebuilt} built again (marked !):\n", frames.len());
    for (i, f) in frames.iter().enumerate() {
        let mark = if f.rebuilt.is_some() { '!' } else { ' ' };
        out += &format!("{mark} {}\n", recorder.describe(i));
    }
    for f in frames.iter().filter(|f| f.rebuilt.is_some()) {
        out += &format!("\nFrame {}, costliest elements:\n", f.frame);
        let f = counted.iter().find(|(n, _)| *n == f.frame).map_or(f, |(_, r)| r);
        for e in f.elements.iter().take(top) {
            let label = e.element.as_ref().map_or("(the canvas)", |e| e.label.as_str());
            out += &format!(
                "  {:5.1}%  {label} · {}\n",
                f.share(&e.cost).cost * 100.0,
                e.cost.kind_name()
            );
        }
    }
    out
}

/// Opens the page, runs `--frames` updates (a sample's app with them), and captures the next.
fn capture_page(args: &Args, page: &std::path::Path) -> Result<(FrameCapture, Option<Document>), String> {
    let name = page.to_string_lossy().into_owned();
    let built = samples::SAMPLES.iter().any(|(n, html)| *n == name && html.is_empty()) && !page.exists();
    let mut app: Option<Box<dyn samples::App>> = None;
    let mut doc = if built {
        samples::document(&name, "")
    } else if crate::rnx::is_one(page) {
        let (doc, page) = args.rnx.open(page)?;
        app = Some(Box::new(page));
        doc
    } else {
        Document::open(page).map_err(|e| format!("can't read {}: {e}", page.display()))?
    };
    doc.set_system_fonts(args.system_fonts);
    args.look.apply(&mut doc, args.scale);
    samples::add_fallback_fonts(&mut doc);
    doc.set_effects(samples::effects());
    doc.set_layouts(samples::layouts());
    if app.is_none() {
        app = samples::app_name(page, PageFrom::when(built)).and_then(|n| samples::app(&n, &mut doc));
    }
    // An app that draws canvases changes the page for them (a game's world drops the still backdrop it covers),
    // as it does in a window: the capture is of the page it draws over. The canvases themselves are the app's
    // drawing, not Ruin's, and stay empty.
    if let Some(app) = &mut app
        && app.canvases(&mut doc).is_some()
    {
        eprintln!("the app draws canvases: they're left empty (the capture is Ruin's drawing over them)");
    }
    let frames = args.capture.frames.max(1);
    for i in 0..frames {
        let time = args.time + f64::from(i) / 60.0;
        if let Some(app) = &mut app {
            doc.set_viewport(args.viewport);
            app.frame(&mut doc, time);
        }
        doc.set_time(time);
        if i + 1 < frames {
            doc.update(args.viewport);
        }
    }
    let capture = FrameCapture::next_frame(&mut doc, args.viewport, args.scale);
    Ok((capture, args.capture.orbit.is_some().then_some(doc)))
}

/// The commands `draws` (indices into the capture's draws) are drawn for, each once.
fn cmds_of(capture: &FrameCapture, draws: impl IntoIterator<Item = usize>) -> Vec<u32> {
    let mut cmds: Vec<u32> = draws
        .into_iter()
        .filter_map(|d| capture.table.draws.get(d))
        .map(|d| d.cmd)
        .filter(|&c| c != NONE)
        .collect();
    cmds.sort_unstable();
    cmds.dedup();
    cmds
}

/// Times the capture on this machine's GPU, then without each kind of draw and without each of the top findings'
/// draws.
fn gpu_time(capture: &FrameCapture) -> Result<(), String> {
    let mut clock = GpuClock::new(capture)?;
    let info = clock.device.adapter_info();
    let t = clock.frame();
    println!(
        "\nGPU time on {} ({:?}): {:.3} ms at the fastest clock seen ({:.3} ms the middle of {} runs as they came); \
         {:.2}x a fixed reference drawn with each run, which compares between runs and machines' clocks. Drawn again \
         as it is, so layers the renderer keeps aren't drawn; what follows is at the fastest clock, each part timed \
         against the whole by turns.",
        info.name, info.backend, t.fastest, t.middle, t.runs, t.references
    );
    if t.passes.len() > 1 {
        println!("  by render pass:");
        for &(what, ms) in &t.passes {
            println!("    {ms:>7.3} ms  {}", pass_label(capture, what));
        }
    }
    let fastest = t.fastest;
    let cost = capture.table.cost();
    if cost > 0.0 {
        println!(
            "  {:.3} ns a plain fill fragment on this GPU, at the frame's estimated cost of {cost:.0}",
            fastest * 1e6 / cost
        );
    }
    // What each kind of draw takes: its draws taken out. A draw that composites a group (a filter's, a layer's,
    // a mask's) can't go without what's in the group; its render pass above times it instead.
    struct Kind {
        kind: usize,
        draws: Vec<usize>,
        fixed: usize,
        fragments: u64,
        estimate: f64,
    }
    let mut kinds: Vec<Kind> = Vec::new();
    for (i, d) in capture.table.draws.iter().enumerate().filter(|(_, d)| d.drawn()) {
        let at = match kinds.iter().position(|e| e.kind == d.kind as usize) {
            Some(at) => at,
            None => {
                kinds.push(Kind {
                    kind: d.kind as usize,
                    draws: Vec::new(),
                    fixed: 0,
                    fragments: 0,
                    estimate: 0.0,
                });
                kinds.len() - 1
            }
        };
        let k = &mut kinds[at];
        k.estimate += d.cost();
        if d.cmd != NONE && capture.can_take_out(d.cmd) {
            k.draws.push(i);
            k.fragments += d.fragments;
        } else {
            k.fixed += 1;
        }
    }
    kinds.sort_by(|a, b| b.estimate.total_cmp(&a.estimate));
    println!("  by kind, what taking its draws out saves:");
    for k in &kinds {
        let name = ruin::render::KIND_NAMES.get(k.kind).copied().unwrap_or("?");
        let share = k.estimate / cost.max(1.0) * 100.0;
        let fixed = match k.fixed {
            0 => String::new(),
            n if k.draws.is_empty() => format!(
                "{n} draws, estimated {share:.0}% of the frame: they composite groups (filters, layers, masks) \
                 and can't be taken out alone; see the render passes"
            ),
            n => format!("; {n} more composite groups and stay"),
        };
        if k.draws.is_empty() {
            println!("    {name:<7} not timed: {fixed}");
            continue;
        }
        let saving = clock.without(&cmds_of(capture, k.draws.iter().copied()));
        let rate = if k.fragments > 0 && saving.ms > saving.noise {
            format!(", {:.2} ns a fragment", saving.ms * 1e6 / k.fragments as f64)
        } else {
            String::new()
        };
        println!(
            "    {name:<7} {saving}: {} draws, {} fragments, estimated {share:.0}% of the frame{rate}{fixed}",
            k.draws.len(),
            k.fragments,
        );
    }
    // What draws without an instance the table lists: an effect's shapes, drawn by a pipeline of their own; a
    // canvas, which the host draws in; a backdrop, its copy and filter passes. Each kind timed as one, so the
    // kinds account for the whole frame.
    for (name, cmds, pixels) in drawn_apart(capture) {
        let saving = clock.without(&cmds);
        let area = if pixels > 0.0 {
            format!(" within {pixels:.0} pixels")
        } else {
            String::new()
        };
        let what = match name {
            "effect" => "effects, their shapes drawn by the effect pipeline",
            "canvas" => "canvases the host draws in",
            _ => "backdrops, each copied and filtered in passes of its own",
        };
        println!("    {name:<7} {saving}: {} {what}{area}", cmds.len());
    }
    // Overdraw's fix thins its draws out rather than taking them all away (the page's background among them),
    // so taking them out would say more than the fix saves.
    let (overdraw, findings): (Vec<_>, Vec<_>) = capture
        .findings()
        .into_iter()
        .filter(|f| !f.draws.is_empty() && f.gpu > 0.0)
        .partition(|f| f.kind == FindingKind::Overdraw);
    let findings: Vec<_> = findings.into_iter().take(3).collect();
    if !findings.is_empty() {
        println!("  by finding, what taking its draws out saves:");
    }
    if !overdraw.is_empty() {
        println!(
            "  ({} overdraw findings aren't timed: thinning their draws out saves less than taking them all away)",
            overdraw.len()
        );
    }
    for f in findings {
        let saving = clock.without(&cmds_of(capture, f.draws.iter().map(|&d| d as usize)));
        println!("    {saving}: \"{}\"", f.title);
    }
    Ok(())
}

/// The commands that draw with no instance in the capture's table, by kind (`effect`, `canvas`, `backdrop`):
/// each kind's commands, and the page pixels they may draw in (an effect's bounds, a canvas's box).
fn drawn_apart(capture: &FrameCapture) -> Vec<(&'static str, Vec<u32>, f64)> {
    let mut kinds: Vec<(&'static str, Vec<u32>, f64)> = Vec::new();
    let area = |b: [f32; 4]| f64::from((b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0));
    for (c, cmd) in capture.page.list.list.cmds.iter().enumerate() {
        let c = c as u32;
        if capture.table.draws_of(c).next().is_some() || !capture.can_take_out(c) {
            continue;
        }
        let (name, pixels) = match cmd {
            Cmd::Effect { shape, call, .. } => ("effect", area(call.bounds(shape))),
            Cmd::Host { shape, .. } => {
                let r = shape.rect;
                ("canvas", area([r.x, r.y, r.x + r.w, r.y + r.h]))
            }
            Cmd::Backdrop { .. } => ("backdrop", 0.0),
            _ => continue,
        };
        match kinds.iter_mut().find(|k| k.0 == name) {
            Some(k) => {
                k.1.push(c);
                k.2 += pixels;
            }
            None => kinds.push((name, vec![c], pixels)),
        }
    }
    kinds
}

/// What a timed render pass draws, in words: its target or backdrop pass, and the elements whose layers or
/// filters it's for.
fn pass_label(capture: &FrameCapture, what: GpuPass) -> String {
    let table = &capture.table;
    let element = |pass: u32| -> Option<String> {
        // The draw that composites the pass, or else the first drawn in it.
        let d =
            (table.draws.iter().find(|d| d.source == pass)).or_else(|| table.draws.iter().find(|d| d.pass == pass))?;
        capture.element_of_draw(d).map(|e| format!("`{}`", e.label))
    };
    match what {
        GpuPass::Target(0) => "the frame's target".into(),
        GpuPass::Target(t) => {
            let passes: Vec<u32> = (table.passes.iter())
                .filter(|p| p.target as usize == t && !p.late)
                .map(|p| p.index)
                .collect();
            let mut who: Vec<String> = passes.iter().filter_map(|&p| element(p)).collect();
            who.dedup();
            format!("layer target {t} (passes {passes:?}) for {}", who.join(", "))
        }
        GpuPass::Backdrop(i) => {
            let blur = (table.draws.iter())
                .find(|d| d.pass == i as u32 && d.taps > 0)
                .map(|d| format!(", a blur of {} taps a pixel", d.taps))
                .unwrap_or_default();
            format!(
                "backdrop filter pass {i} for {}{blur}",
                element(i as u32).unwrap_or_else(|| "(no element)".into())
            )
        }
        GpuPass::Uploads => "uploads to the GPU's buffers and atlases".into(),
        GpuPass::BackdropCopy(k) => format!("backdrop {k}'s copy of what's under it"),
        GpuPass::KeptCopy => "the kept frame copied into the target".into(),
        GpuPass::View3d => "a 3D view".into(),
        other => format!("{other:?}"),
    }
}
