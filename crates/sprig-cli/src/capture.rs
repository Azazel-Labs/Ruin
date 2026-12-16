//! `sprig capture`: captures a page's frame (or opens a saved capture) and says what it cost and why: what the
//! CPU did, the findings, the costliest draws, a draw or a pixel in full, and with `--gpu-time` what the GPU
//! takes to draw it and what each top finding's draws take of that.

use std::path::PathBuf;

use sprig::Document;
use sprig::render::capture::{FrameCapture, NONE};

use crate::{Args, samples, write_png};

/// What `sprig capture` was asked besides the page.
#[derive(Default)]
pub(crate) struct CaptureArgs {
    /// Updates run before the captured one, a 60th of a second apart.
    pub(crate) frames: u32,
    pub(crate) draw: Option<usize>,
    pub(crate) pixel: Option<(u32, u32)>,
    pub(crate) top: usize,
    /// The frame (or with --draw, its replay up to that draw) as a PNG; the overdraw heat map as one.
    pub(crate) png: Option<PathBuf>,
    pub(crate) heat: Option<PathBuf>,
    pub(crate) gpu_time: bool,
}

/// How many times each GPU timing is repeated.
const RUNS: usize = 15;

pub(crate) fn run(args: &Args) -> Result<(), String> {
    let page = args.page.clone().ok_or("capture needs a page or a .sprigcap file")?;
    let c = &args.capture;
    let capture = if page.extension().is_some_and(|e| e == "sprigcap") {
        let capture = FrameCapture::read_file(&page).map_err(|e| format!("can't read {}: {e}", page.display()))?;
        if args.out.is_some() {
            return Err("-o saves a new capture; this one is already a file".into());
        }
        capture
    } else {
        let capture = capture_page(args, &page)?;
        if let Some(out) = &args.out {
            capture
                .write_file(out)
                .map_err(|e| format!("can't write {}: {e}", out.display()))?;
            eprintln!("wrote {}", out.display());
        }
        capture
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
        image.over(sprig::style::values::Color::WHITE);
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

/// Opens the page, runs `--frames` updates (a sample's app with them), and captures the next.
fn capture_page(args: &Args, page: &std::path::Path) -> Result<FrameCapture, String> {
    let name = page.to_string_lossy().into_owned();
    let built = samples::SAMPLES.iter().any(|(n, html)| *n == name && html.is_empty()) && !page.exists();
    let mut doc = if built {
        samples::document(&name, "")
    } else {
        Document::open(page).map_err(|e| format!("can't read {}: {e}", page.display()))?
    };
    doc.set_system_fonts(args.system_fonts);
    doc.set_effects(samples::effects());
    let mut app = built.then(|| samples::app(&name, &mut doc)).flatten();
    let frames = args.capture.frames.max(1);
    for i in 0..frames {
        let time = args.time + f64::from(i) / 60.0;
        if let Some(app) = &mut app {
            app.frame(&mut doc, time);
        }
        doc.set_time(time);
        if i + 1 < frames {
            doc.update(args.viewport);
        }
    }
    Ok(FrameCapture::next_frame(&mut doc, args.viewport, args.scale))
}

/// The GPU's time for `list`, `RUNS` times: sorted.
fn time_list(
    renderer: &mut sprig::gpu::Renderer,
    device: &sprig::gpu::wgpu::Device,
    queue: &sprig::gpu::wgpu::Queue,
    capture: &FrameCapture,
    list: &sprig::DisplayList,
) -> Vec<f64> {
    let mut times = Vec::with_capacity(RUNS);
    // A first run warms up pipelines and the atlas.
    for run in 0..=RUNS {
        renderer.render_image(device, queue, list, &mut capture.page.list.glyphs.clone());
        if let Some(t) = renderer.gpu_time()
            && run > 0
        {
            times.push(t);
        }
    }
    times.sort_by(f64::total_cmp);
    times
}

fn median(t: &[f64]) -> f64 {
    t.get(t.len() / 2).copied().unwrap_or(0.0)
}

/// How far apart the middle half of the runs are: what a difference must beat to be more than noise.
fn spread(t: &[f64]) -> f64 {
    match t.len() {
        0 => 0.0,
        n => t[(3 * n / 4).min(n - 1)] - t[n / 4],
    }
}

/// Times the capture on this machine's GPU, then without each of the top findings' draws.
fn gpu_time(capture: &FrameCapture) -> Result<(), String> {
    let (device, queue) = sprig::gpu::headless_device().ok_or("no GPU adapter for --gpu-time")?;
    let mut renderer = sprig::gpu::Renderer::new(&device, sprig::gpu::wgpu::TextureFormat::Rgba8Unorm);
    if !renderer.set_gpu_timing(&queue, true) {
        return Err("this GPU can't time its work (no timestamp queries)".into());
    }
    let whole = time_list(&mut renderer, &device, &queue, capture, &capture.page.list.list);
    if whole.is_empty() {
        return Err("the GPU reported no times".into());
    }
    let (m, noise) = (median(&whole), spread(&whole));
    println!(
        "\nGPU time: {m:.3} ms, the middle of {} runs ({:.3} to {:.3} ms; middle half within {noise:.3} ms)",
        whole.len(),
        whole[0],
        whole[whole.len() - 1]
    );
    for f in capture.findings().iter().filter(|f| !f.draws.is_empty()).take(3) {
        let mut cmds: Vec<u32> = f
            .draws
            .iter()
            .filter_map(|&d| capture.table.draws.get(d as usize))
            .map(|d| d.cmd)
            .filter(|&c| c != NONE)
            .collect();
        cmds.sort_unstable();
        cmds.dedup();
        let without = time_list(&mut renderer, &device, &queue, capture, &capture.list_without(&cmds));
        let saved = m - median(&without);
        let noise = noise.max(spread(&without));
        if saved.abs() <= noise {
            println!("  without the draws of \"{}\": within noise", f.title);
        } else {
            println!("  without the draws of \"{}\": {:+.3} ms", f.title, -saved);
        }
    }
    Ok(())
}
