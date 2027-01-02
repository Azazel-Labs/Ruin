//! Completed offscreen frames: native Ruin CPU, Ruin GPU, and the official egui GPU backend.
//! Software-adapter measurements are explicitly separate from hardware measurements.

mod app;
mod gpu;
mod imgui;

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Instant;

use app::{EguiApp, RuinApp, Scene};
use gpu::Device;
use imgui::ImguiApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend {
    Cpu,
    RuinGpu,
    /// Ruin's GPU renderer on a device that binds one picture at a time, for the scenes of pictures alone.
    RuinGpuEach,
    Egui,
    Imgui,
}

impl Backend {
    fn name(self) -> &'static str {
        match self {
            Self::Cpu => "ruin-cpu",
            Self::RuinGpu => "ruin-gpu",
            Self::RuinGpuEach => "ruin-gpu-each",
            Self::Egui => "egui-wgpu",
            Self::Imgui => "imgui-wgpu",
        }
    }

    fn ruin(self) -> bool {
        matches!(self, Self::Cpu | Self::RuinGpu | Self::RuinGpuEach)
    }

    /// Whether it has `scene`: the scenes of pictures compare Ruin's ways of drawing them, and nothing else.
    fn has(self, scene: Scene) -> bool {
        match scene.pictures(1.0) {
            Some(_) => self.ruin(),
            None => self != Self::RuinGpuEach,
        }
    }
}

fn value<'a>(args: &'a [String], key: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == key)
        .map(|i| args.get(i + 1).expect("option requires a value").as_str())
}

pub(super) fn run(args: &[String]) {
    let smoke = args.iter().any(|a| a == "--smoke");
    assert!(
        !args.iter().any(|a| a == "--memory"),
        "rendered suite reports per-frame allocations; --memory is preparation-only"
    );
    let software = args.iter().any(|a| a == "--software");
    assert!(
        !(software && args.iter().any(|a| a == "--rendered")),
        "choose --software or --rendered"
    );
    // With --stages, each frame's time stage by stage, and the GPU's where the adapter can time it; Ruin's GPU
    // renderer on the software adapter too, which the timed run leaves out.
    let staged = crate::stages::on();
    let backends: Vec<_> = [
        Backend::Cpu,
        Backend::RuinGpu,
        Backend::RuinGpuEach,
        Backend::Egui,
        Backend::Imgui,
    ]
    .into_iter()
    .filter(|b| value(args, "--library").is_none_or(|v| v == b.name()))
    .filter(|b| !software || staged || !matches!(b, Backend::RuinGpu | Backend::RuinGpuEach))
    .collect();
    assert!(
        !backends.is_empty(),
        "use --library ruin-cpu, ruin-gpu or ruin-gpu-each (--rendered), egui-wgpu, or imgui-wgpu"
    );
    let scenes: Vec<_> = Scene::ALL
        .into_iter()
        .filter(|s| value(args, "--scene").is_none_or(|v| v == s.name()))
        .collect();
    assert!(!scenes.is_empty(), "unknown rendered scene");
    let scale: f32 = value(args, "--scale").unwrap_or("1").parse().expect("numeric scale");
    assert!([1.0, 1.5, 2.0].contains(&scale), "scale must be 1, 1.5 or 2");
    let count: usize = value(args, "--frames").unwrap_or("120").parse().expect("frame count");
    assert!(count > 0, "frames must be positive");
    let (warmup, count) = if smoke { (4, 4) } else { (30, count) };
    // A CPU-only invocation never creates a wgpu Instance or requests an adapter.
    let device = backends
        .iter()
        .any(|b| *b != Backend::Cpu)
        .then(|| Device::new(software, staged, true));
    // The same adapter, without what Ruin draws many pictures at once by.
    let each = (backends.contains(&Backend::RuinGpuEach) && device.as_ref().is_some_and(|d| d.many_pictures))
        .then(|| Device::new(software, staged, false));
    let out = Path::new(value(args, "--out").unwrap_or("rendered-results"));
    std::fs::create_dir_all(out).expect("artifact directory");
    let adapter = device
        .as_ref()
        .map_or("none (native CPU only)".to_owned(), |d| d.description.clone());
    eprintln!("Completed offscreen frames; adapter: {adapter}; scale: {scale}; smoke: {smoke}");
    // The adapter's fields too, for every library drawing through it (all but ruin-cpu, which draws on the CPU).
    let fields = device.as_ref().map_or("", |d| d.environment.as_str());
    std::fs::write(out.join("environment.txt"), format!(
        "adapter: {adapter}\n{fields}software requested: {software}\nscale: {scale}\nsmoke (no clocks): {smoke}\nviewport: 1280x720 logical; resize alternates 960/1280\ncompletion: submission and wait included; capture/presentation excluded\n"
    )).unwrap();
    let mut report = String::from(
        "| Scene | Backend | Update median us | Render median us | Complete median us | Complete p99 us | Allocations/frame | Completed frames |\n|---|---|--:|--:|--:|--:|--:|--:|\n",
    );
    let mut stage_report =
        String::from("| Scene | Backend | Stages (µs per completed frame, thread); GPU µs |\n|---|---|---|\n");
    let mut rows = Vec::new();
    for scene in scenes {
        for &backend in backends.iter().filter(|b| b.has(scene)) {
            // What this version can't run is a row saying why (see [`crate::compat`]).
            let why = match backend {
                Backend::RuinGpuEach if each.is_none() => {
                    Some("no drawing many pictures at once to leave out, on this device or in this version".into())
                }
                _ if backend.ruin() => RuinApp::unavailable(scene, scale),
                _ => None,
            };
            let device = match backend {
                Backend::RuinGpuEach => each.as_ref(),
                _ => device.as_ref(),
            };
            let ran = match why {
                Some(why) => Err(why),
                None => crate::compat::guarded(|| {
                    measure(
                        scene,
                        backend,
                        scale,
                        device,
                        (warmup, count, smoke, staged),
                        out,
                        (&mut report, &mut stage_report),
                    )
                }),
            };
            match ran {
                Ok(row) => rows.push(row),
                Err(why) => {
                    crate::stages::take();
                    // A smoke run's report is its lines on stdout.
                    let line = format!("{} / {}: unavailable, {why}", scene.name(), backend.name());
                    if smoke {
                        println!("{line}");
                    } else {
                        eprintln!("{line}");
                    }
                    rows.push(format!(
                        "{{\"scene\":\"{}\",\"backend\":\"{}\",\"unavailable\":{}}}",
                        scene.name(),
                        backend.name(),
                        crate::json_string(&why)
                    ));
                }
            }
        }
    }
    if !smoke {
        if staged {
            report = stage_report;
        }
        print!("{report}");
        std::fs::write(out.join("results.md"), report).unwrap();
        std::fs::write(out.join("results.json"), format!("[\n{}\n]\n", rows.join(",\n"))).unwrap();
    }
}

/// Runs `scene` with `backend` and returns its JSON row, adding to the markdown reports.
fn measure(
    scene: Scene,
    backend: Backend,
    scale: f32,
    device: Option<&Device>,
    (warmup, count, smoke, staged): (usize, usize, bool, bool),
    out: &Path,
    (report, stage_report): (&mut String, &mut String),
) -> String {
    {
        {
            let adapted = backend
                .ruin()
                .then(|| crate::compat::rendered_adapted(backend == Backend::Cpu, scale != 1.0))
                .flatten();
            if let Some(how) = adapted {
                eprintln!("{} / {}: {how}", scene.name(), backend.name());
            }
            let mut runner = Runner::new(backend, scene, scale, device);
            for i in 0..warmup {
                runner.tick(i, false);
            }
            // The warmup's stages aren't kept.
            crate::stages::take();
            let mut samples = Vec::with_capacity(count);
            let mut gpu_times = Vec::with_capacity(count);
            let mut allocations = 0;
            let mut completed = 0;
            for i in warmup..warmup + count {
                let before = crate::ALLOCATIONS.load(Ordering::Relaxed);
                let sample = runner.tick(i, !smoke);
                allocations += crate::ALLOCATIONS.load(Ordering::Relaxed) - before;
                if staged
                    && sample.completed
                    && let Some(us) = device.filter(|_| backend != Backend::Cpu).and_then(Device::gpu_us)
                {
                    gpu_times.push(us);
                }
                completed += usize::from(sample.completed);
                samples.push(sample);
                if smoke {
                    runner.verify_layout();
                }
            }
            // Check output and write captures outside every measured interval.
            let image = runner.capture();
            assert!(
                image
                    .pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[..3] != [244, 245, 247]),
                "blank output"
            );
            save_bmp(&out.join(format!("{}-{}.bmp", scene.name(), backend.name())), &image);
            runner.verify();
            let stat = |f: fn(&Sample) -> f64, percentile: usize| {
                let mut times: Vec<_> = samples.iter().map(f).collect();
                times.sort_by(f64::total_cmp);
                times[(times.len() * percentile / 100).min(times.len() - 1)]
            };
            let update = stat(|s| s.update, 50);
            let render = stat(|s| s.render, 50);
            let total = stat(|s| s.total, 50);
            let p99 = stat(|s| s.total, 99);
            let allocs = allocations as f64 / count as f64;
            if smoke {
                println!(
                    "{} / {}: {completed}/{count} frames completed; {allocs:.1} allocations/frame; image checked",
                    scene.name(),
                    backend.name()
                );
            } else {
                writeln!(report, "| {} | {} | {update:.1} | {render:.1} | {total:.1} | {p99:.1} | {allocs:.1} | {completed}/{count} |", scene.name(), backend.name()).unwrap();
            }
            let mut extra = String::new();
            if staged {
                let stages = crate::stages::take();
                let thread = |stage: &str| match backend.ruin() {
                    true => crate::stages::ruin_thread(stage),
                    false => "app",
                };
                let times: Vec<String> = stages.iter().map(|(n, us)| format!("\"{n}\":{us:.3}")).collect();
                let threads: Vec<String> = stages
                    .iter()
                    .map(|(n, _)| format!("\"{n}\":\"{}\"", thread(n)))
                    .collect();
                write!(
                    extra,
                    ",\"stages\":{{{}}},\"threads\":{{{}}}",
                    times.join(","),
                    threads.join(",")
                )
                .unwrap();
                if !gpu_times.is_empty() {
                    gpu_times.sort_by(f64::total_cmp);
                    let kind = device.map_or("gpu", |d| d.gpu_kind);
                    write!(
                        extra,
                        ",\"gpu_us\":{:.3},\"gpu_kind\":\"{kind}\"",
                        gpu_times[gpu_times.len() / 2]
                    )
                    .unwrap();
                }
                if !smoke {
                    let cells: Vec<String> = stages
                        .iter()
                        .map(|(n, us)| format!("{n} {us:.1} ({})", thread(n)))
                        .collect();
                    let gpu = gpu_times
                        .get(gpu_times.len() / 2)
                        .map_or(String::new(), |us| format!("; GPU {us:.1}"));
                    writeln!(
                        stage_report,
                        "| {} | {} | {}{gpu} |",
                        scene.name(),
                        backend.name(),
                        cells.join(", ")
                    )
                    .unwrap();
                }
            }
            if let Some(how) = adapted {
                write!(extra, ",\"adapted\":{}", crate::json_string(how)).unwrap();
            }
            format!(
                "{{\"scene\":\"{}\",\"backend\":\"{}\",\"update_us\":{update:.3},\"render_us\":{render:.3},\"complete_us\":{total:.3},\"p99_us\":{p99:.3},\"allocations\":{allocs:.3},\"completed\":{completed},\"frames\":{count}{extra}}}",
                scene.name(),
                backend.name()
            )
        }
    }
}

/// Adds each scene's first frames, drawn by Ruin's CPU backend at 1x, to the video (see [`crate::video`]),
/// untimed.
pub(super) fn record_video() {
    for scene in Scene::ALL {
        // Enough frames to see what changes, slow enough to follow: the widths that switch every frame at two
        // a second.
        let (frames, fps) = match scene {
            Scene::Idle | Scene::Redraw | Scene::Photo | Scene::Thumbnails | Scene::Covers => (1, 1),
            Scene::Resize => (4, 2),
            Scene::Counter | Scene::Column | Scene::Numbers => (6, 3),
            Scene::Hover | Scene::Scroll | Scene::Spinners => (60, 30),
        };
        if RuinApp::unavailable(scene, 1.0).is_some() {
            continue;
        }
        let mut runner = Runner::new(Backend::Cpu, scene, 1.0, None);
        crate::video::begin(
            "software",
            scene.name(),
            scene.title(),
            app::pixels(1280.0, 1.0)[0],
            fps,
        );
        for i in 0..frames {
            runner.tick(i, false);
            crate::video::frame(&runner.capture());
        }
        let frames = crate::video::end();
        eprintln!("Completed frames / {}: {frames} video frames", scene.title());
    }
}

#[derive(Default)]
struct Sample {
    update: f64,
    render: f64,
    total: f64,
    completed: bool,
}

enum Runner {
    Ruin(Box<RuinApp>),
    Egui(Box<EguiApp>),
    Imgui(Box<ImguiApp>),
}

impl Runner {
    fn new(backend: Backend, scene: Scene, scale: f32, device: Option<&Device>) -> Self {
        match backend {
            Backend::Cpu => Self::Ruin(Box::new(RuinApp::new(scene, scale, None))),
            Backend::RuinGpu | Backend::RuinGpuEach => Self::Ruin(Box::new(RuinApp::new(scene, scale, device))),
            Backend::Egui => Self::Egui(Box::new(EguiApp::new(scene, scale, device.expect("egui device")))),
            Backend::Imgui => Self::Imgui(Box::new(ImguiApp::new(scene, scale, device.expect("imgui device")))),
        }
    }
    fn tick(&mut self, frame: usize, timing: bool) -> Sample {
        let start = timing.then(Instant::now);
        crate::stages::begin();
        let changed = match self {
            Self::Ruin(app) => app.update(frame),
            Self::Egui(app) => app.update(frame),
            Self::Imgui(app) => app.update(frame),
        };
        let update = elapsed(start);
        if changed {
            match self {
                Self::Ruin(app) => app.draw(),
                Self::Egui(app) => app.draw(),
                Self::Imgui(app) => app.draw(),
            }
        }
        let total = elapsed(start);
        if changed {
            // Submitting, and waiting until the frame is complete: on a GPU, the GPU's time shows here.
            crate::stages::end("submit + wait");
        } else {
            crate::stages::skip();
        }
        Sample {
            update,
            render: total - update,
            total,
            completed: changed,
        }
    }
    fn capture(&mut self) -> ruin::Image {
        match self {
            Self::Ruin(app) => app.capture(),
            Self::Egui(app) => app.capture(),
            Self::Imgui(app) => app.capture(),
        }
    }
    fn verify_layout(&self) {
        match self {
            Self::Ruin(app) => app.verify_layout(),
            Self::Egui(app) => app.verify(),
            Self::Imgui(app) => app.verify(),
        }
    }
    fn verify(&mut self) {
        match self {
            Self::Ruin(app) => app.verify(),
            Self::Egui(app) => app.verify(),
            Self::Imgui(app) => app.verify(),
        }
    }
}

fn elapsed(start: Option<Instant>) -> f64 {
    start.map_or(0.0, |s| s.elapsed().as_secs_f64() * 1e6)
}

/// Simple opaque BMP artifacts, with no additional image-encoder dependency.
pub(crate) fn save_bmp(path: &Path, image: &ruin::Image) {
    use std::io::Write;
    let stride = (image.width * 3).next_multiple_of(4);
    let size = stride * image.height;
    let mut header = [0u8; 54];
    header[..2].copy_from_slice(b"BM");
    header[2..6].copy_from_slice(&(54 + size).to_le_bytes());
    header[10..14].copy_from_slice(&54u32.to_le_bytes());
    header[14..18].copy_from_slice(&40u32.to_le_bytes());
    header[18..22].copy_from_slice(&image.width.to_le_bytes());
    header[22..26].copy_from_slice(&image.height.to_le_bytes());
    header[26..28].copy_from_slice(&1u16.to_le_bytes());
    header[28..30].copy_from_slice(&24u16.to_le_bytes());
    header[34..38].copy_from_slice(&size.to_le_bytes());
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    file.write_all(&header).unwrap();
    let mut row = vec![0; stride as usize];
    for y in (0..image.height as usize).rev() {
        for x in 0..image.width as usize {
            let p = &image.pixels[(y * image.width as usize + x) * 4..][..4];
            assert_eq!(p[3], 255, "benchmark output must be opaque");
            row[x * 3..x * 3 + 3].copy_from_slice(&[p[2], p[1], p[0]]);
        }
        file.write_all(&row).unwrap();
    }
}
