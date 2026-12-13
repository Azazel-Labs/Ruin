//! Completed offscreen frames: native Sprig CPU, Sprig GPU, and the official egui GPU backend.
//! Software-adapter measurements are explicitly separate from hardware measurements.

mod app;
mod gpu;
mod imgui;

use std::fmt::Write as _;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::time::Instant;

use app::{EguiApp, Scene, SprigApp};
use gpu::Device;
use imgui::ImguiApp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Backend {
    Cpu,
    SprigGpu,
    Egui,
    Imgui,
}

impl Backend {
    fn name(self) -> &'static str {
        match self {
            Self::Cpu => "sprig-cpu",
            Self::SprigGpu => "sprig-gpu",
            Self::Egui => "egui-wgpu",
            Self::Imgui => "imgui-wgpu",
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
    let backends: Vec<_> = [Backend::Cpu, Backend::SprigGpu, Backend::Egui, Backend::Imgui]
        .into_iter()
        .filter(|b| value(args, "--library").is_none_or(|v| v == b.name()))
        .filter(|b| !software || *b != Backend::SprigGpu)
        .collect();
    assert!(
        !backends.is_empty(),
        "use --library sprig-cpu, sprig-gpu (--rendered), egui-wgpu, or imgui-wgpu"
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
        .then(|| Device::new(software));
    if let Some(dir) = value(args, "--clips") {
        let suite = if software { "software" } else { "hardware" };
        record(&Path::new(dir).join(suite), &scenes, &backends, scale, device.as_ref());
        return;
    }
    let out = Path::new(value(args, "--out").unwrap_or("rendered-results"));
    std::fs::create_dir_all(out).expect("artifact directory");
    let adapter = device
        .as_ref()
        .map_or("none (native CPU only)".to_owned(), |d| d.description.clone());
    eprintln!("Completed offscreen frames; adapter: {adapter}; scale: {scale}; smoke: {smoke}");
    std::fs::write(out.join("environment.txt"), format!(
        "adapter: {adapter}\nsoftware requested: {software}\nscale: {scale}\nsmoke (no clocks): {smoke}\nviewport: 1280x720 logical; resize alternates 960/1280\ncompletion: submission and wait included; capture/presentation excluded\n"
    )).unwrap();
    let mut report = String::from(
        "| Scene | Backend | Update median us | Render median us | Complete median us | Complete p99 us | Allocations/frame | Completed frames |\n|---|---|--:|--:|--:|--:|--:|--:|\n",
    );
    let mut rows = Vec::new();
    for scene in scenes {
        for &backend in &backends {
            let mut runner = Runner::new(backend, scene, scale, device.as_ref());
            for i in 0..warmup {
                runner.tick(i, false);
            }
            let mut samples = Vec::with_capacity(count);
            let mut allocations = 0;
            let mut completed = 0;
            for i in warmup..warmup + count {
                let before = crate::ALLOCATIONS.load(Ordering::Relaxed);
                let sample = runner.tick(i, !smoke);
                allocations += crate::ALLOCATIONS.load(Ordering::Relaxed) - before;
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
            rows.push(format!("{{\"scene\":\"{}\",\"backend\":\"{}\",\"update_us\":{update:.3},\"render_us\":{render:.3},\"complete_us\":{total:.3},\"p99_us\":{p99:.3},\"allocations\":{allocs:.3},\"completed\":{completed},\"frames\":{count}}}", scene.name(), backend.name()));
        }
    }
    if !smoke {
        print!("{report}");
        std::fs::write(out.join("results.md"), report).unwrap();
        std::fs::write(out.join("results.json"), format!("[\n{}\n]\n", rows.join(",\n"))).unwrap();
    }
}

/// Records each scene's first frames for each backend as an animated WebP in `dir`, untimed: every frame is
/// read back and handed to `ffmpeg` (see [`crate::clips`]).
fn record(dir: &Path, scenes: &[Scene], backends: &[Backend], scale: f32, device: Option<&Device>) {
    for &scene in scenes {
        // Enough frames to see what changes, slow enough to follow: the widths that switch every frame at two
        // a second.
        let (frames, fps) = match scene {
            Scene::Idle | Scene::Redraw => (1, 1),
            Scene::Resize => (4, 2),
            Scene::Numbers => (6, 3),
            Scene::Hover | Scene::Scroll => (60, 30),
        };
        let size = app::pixels(1280.0, scale);
        for &backend in backends {
            let mut runner = Runner::new(backend, scene, scale, device);
            let path = dir.join(scene.name()).join(format!("{}.webp", backend.name()));
            let mut clip = crate::clips::Clip::start(&path, (size[0], size[1]), fps);
            for i in 0..frames {
                runner.tick(i, false);
                let image = runner.capture();
                clip.push(&image.pixels, image.width, image.height);
            }
            let frames = clip.finish();
            eprintln!("{} / {}: {frames} frames recorded", scene.name(), backend.name());
        }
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
    Sprig(Box<SprigApp>),
    Egui(Box<EguiApp>),
    Imgui(Box<ImguiApp>),
}

impl Runner {
    fn new(backend: Backend, scene: Scene, scale: f32, device: Option<&Device>) -> Self {
        match backend {
            Backend::Cpu => Self::Sprig(Box::new(SprigApp::new(scene, scale, None))),
            Backend::SprigGpu => Self::Sprig(Box::new(SprigApp::new(scene, scale, device))),
            Backend::Egui => Self::Egui(Box::new(EguiApp::new(scene, scale, device.expect("egui device")))),
            Backend::Imgui => Self::Imgui(Box::new(ImguiApp::new(scene, scale, device.expect("imgui device")))),
        }
    }
    fn tick(&mut self, frame: usize, timing: bool) -> Sample {
        let start = timing.then(Instant::now);
        let changed = match self {
            Self::Sprig(app) => app.update(frame),
            Self::Egui(app) => app.update(frame),
            Self::Imgui(app) => app.update(frame),
        };
        let update = elapsed(start);
        if changed {
            match self {
                Self::Sprig(app) => app.draw(),
                Self::Egui(app) => app.draw(),
                Self::Imgui(app) => app.draw(),
            }
        }
        let total = elapsed(start);
        Sample {
            update,
            render: total - update,
            total,
            completed: changed,
        }
    }
    fn capture(&mut self) -> sprig::Image {
        match self {
            Self::Sprig(app) => app.capture(),
            Self::Egui(app) => app.capture(),
            Self::Imgui(app) => app.capture(),
        }
    }
    fn verify_layout(&self) {
        match self {
            Self::Sprig(app) => app.verify_layout(),
            Self::Egui(app) => app.verify(),
            Self::Imgui(app) => app.verify(),
        }
    }
    fn verify(&mut self) {
        match self {
            Self::Sprig(app) => app.verify(),
            Self::Egui(app) => app.verify(),
            Self::Imgui(app) => app.verify(),
        }
    }
}

fn elapsed(start: Option<Instant>) -> f64 {
    start.map_or(0.0, |s| s.elapsed().as_secs_f64() * 1e6)
}

/// Simple opaque BMP artifacts, with no additional image-encoder dependency.
fn save_bmp(path: &Path, image: &sprig::Image) {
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
