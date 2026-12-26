//! A window whose GPU is lost, twice in a row: it opens the GPU again at once the first time, and draws on the CPU for a
//! while the second. A process has one event loop, so each test needs a run of its own.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::document::Document;
use crate::window::{AppFrame, FrameFn, Options, Renderer, run_app};

/// What the app saw: whether each frame had a GPU, and how many devices there were.
#[derive(Default)]
struct Seen {
    on_cpu: usize,
    devices: Vec<wgpu::Device>,
    late: bool,
}

fn loses_its_gpu(threads: bool) {
    let page = "<style>div { width: 90px; height: 90px; background: #0a0; animation: go 1s linear infinite alternate }
        @keyframes go { to { transform: translateX(200px) } }</style><div></div>";
    let seen = Arc::new(Mutex::new(Seen::default()));
    let told = seen.clone();
    let options = Options {
        // The runners have only a CPU standing in for a GPU.
        renderer: Renderer::Gpu,
        size: (320.0, 200.0),
        threads,
        perf_overlay: true,
        ..Options::default()
    };
    let ended = run_app(
        "lost",
        Document::from_html("lost.html", page),
        options,
        Box::new(move |_: &mut Document, _: &mut AppFrame<'_>| {
            let (mut frames, begun) = (0, Instant::now());
            Box::new(move |_: &mut Document, frame: &mut AppFrame<'_>| {
                let mut seen = told.lock().unwrap();
                let Some(gpu) = frame.gpu() else {
                    seen.on_cpu += 1;
                    frames = 0;
                    return;
                };
                if seen.devices.last() != Some(&gpu.device) {
                    seen.devices.push(gpu.device.clone());
                    frames = 0;
                }
                frames += 1;
                seen.late = begun.elapsed() > Duration::from_secs(90);
                if seen.late || (frames == 3 && seen.devices.len() == 3) {
                    frame.close();
                } else if frames == 3 {
                    gpu.device.destroy();
                }
            }) as FrameFn
        }),
    );
    assert_eq!(ended, Ok(()));
    let seen = seen.lock().unwrap();
    assert!(
        !seen.late,
        "{} GPUs, {} frames on the CPU",
        seen.devices.len(),
        seen.on_cpu
    );
    assert_eq!(seen.devices.len(), 3);
    assert!(seen.on_cpu > 0, "{} frames on the CPU", seen.on_cpu);
}

#[test]
#[ignore = "requires a native window system and a GPU, or a CPU standing in for one"]
fn a_lost_gpu_comes_back_to_a_window_on_threads() {
    loses_its_gpu(true);
}

#[test]
#[ignore = "requires a native window system and a GPU, or a CPU standing in for one"]
fn a_lost_gpu_comes_back_to_a_window_on_one_thread() {
    loses_its_gpu(false);
}
