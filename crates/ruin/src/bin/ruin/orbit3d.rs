//! `ruin capture --orbit DEG`: after the page's warm-up frames, stops its app and turns every 3D view's camera
//! `DEG` degrees round its target each update, timing what a window does for each frame: the document's update,
//! the GPU renderer's prepare and its draw (submitted and waited for), and with `--cpu` the CPU renderer's.
//! `--orbit-change` keeps the cameras still and changes the first view's shapes instead, to time what one shape
//! changing costs.

use std::time::Instant;

use ruin::gpu::wgpu;

use ruin::view3d::{Camera, Color, Geometry, Shape3d};
use ruin::{Document, ListChange, ScaledList, Viewport};

/// What `--orbit` was asked.
#[derive(Clone, Copy)]
pub(crate) struct Orbit {
    pub(crate) degrees: f32,
    pub(crate) frames: u32,
    pub(crate) cpu: bool,
    /// Change the first view's shapes each frame instead of turning the cameras.
    pub(crate) change: Option<Change>,
}

impl Default for Orbit {
    fn default() -> Orbit {
        Orbit {
            degrees: 1.0,
            frames: 120,
            cpu: false,
            change: None,
        }
    }
}

/// How `--orbit-change` changes the first view's shapes each frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Change {
    /// Recorded again, the same.
    Same,
    /// One moved a little, back and forth.
    Moved,
    /// One given another color, back and forth.
    Recolored,
    /// One more added.
    Added,
}

impl Change {
    pub(crate) fn parse(s: &str) -> Option<Change> {
        Some(match s {
            "same" => Change::Same,
            "moved" => Change::Moved,
            "recolored" => Change::Recolored,
            "added" => Change::Added,
            _ => return None,
        })
    }

    /// `shapes` as they are at frame `i`, from `base`, the shapes the view had.
    fn apply(self, base: &[Shape3d], i: u32) -> Vec<Shape3d> {
        let mut shapes = base.to_vec();
        // The shape that changes: the first solid, else the first.
        let at = shapes
            .iter()
            .position(|s| {
                matches!(
                    s.geometry,
                    Geometry::Sphere { .. } | Geometry::Capsule { .. } | Geometry::Block { .. }
                )
            })
            .unwrap_or(0);
        let odd = i % 2 == 1;
        match self {
            Change::Same => {}
            Change::Moved => {
                if let Some(s) = shapes.get_mut(at) {
                    moved(&mut s.geometry, if odd { 0.01 } else { 0.0 });
                }
            }
            Change::Recolored => {
                if let (Some(s), true) = (shapes.get_mut(at), odd) {
                    s.fill = s.fill.map(|c| Color { r: 1.0 - c.r, ..c });
                }
            }
            Change::Added => {
                if let Some(s) = shapes.get(at).cloned() {
                    for k in 0..i {
                        let mut s = s.clone();
                        if let Geometry::Sphere { center, .. } | Geometry::Block { center, .. } = &mut s.geometry {
                            center[1] += 0.001 * (k + 1) as f32;
                        }
                        shapes.push(s);
                    }
                }
            }
        }
        shapes
    }
}

/// `geometry` moved `d` along x, whatever shape it is.
fn moved(geometry: &mut Geometry, d: f32) {
    match geometry {
        Geometry::Sphere { center, .. } | Geometry::Block { center, .. } => center[0] += d,
        Geometry::Capsule { ends, .. } | Geometry::Segment(ends) | Geometry::Arrow { ends, .. } => {
            ends[0][0] += d;
            ends[1][0] += d;
        }
        Geometry::Ring(r) | Geometry::Disc(r) => r.center[0] += d,
        Geometry::Grid { origin, .. } => origin[0] += d,
        Geometry::Flat { at, .. } => at[0] += d,
        Geometry::Model { place, .. } => place.at[0] += d,
        Geometry::Mesh { .. } => {}
        Geometry::Polyline { points, .. } => {
            *points = points.iter().map(|p| [p[0] + d, p[1], p[2]]).collect();
        }
    }
}

/// `camera` turned `degrees` round its target's vertical axis.
fn turned(camera: Camera, degrees: f32) -> Camera {
    let (s, c) = degrees.to_radians().sin_cos();
    let d = [
        camera.eye[0] - camera.target[0],
        camera.eye[1] - camera.target[1],
        camera.eye[2] - camera.target[2],
    ];
    let eye = [
        camera.target[0] + d[0] * c + d[2] * s,
        camera.eye[1],
        camera.target[2] - d[0] * s + d[2] * c,
    ];
    Camera { eye, ..camera }
}

/// Times `orbit.frames` updates of `doc`, each after turning its views' cameras, and prints them.
pub(crate) fn run(doc: &mut Document, viewport: Viewport, scale: f32, orbit: Orbit, time: f64) {
    let views: Vec<_> = doc.views3d().collect();
    if views.is_empty() {
        println!("\n--orbit: the page has no 3D views");
        return;
    }
    let mut gpu = ruin::gpu::headless_renderer(wgpu::TextureFormat::Rgba8Unorm);
    let mut list = ScaledList::new();
    let mut cpu = orbit.cpu.then(ruin::paint::cpu::Renderer::new);
    let mut target = None;
    let (mut update, mut prepare, mut draw, mut software) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut cmds = 0;
    let base: Vec<Shape3d> = doc.view3d(views[0]).map(|v| v.shapes().to_vec()).unwrap_or_default();
    // A first frame drawn whole, untimed, as a window's first.
    for i in 0..=orbit.frames {
        match orbit.change {
            Some(change) => {
                doc.set_shapes3d(views[0], change.apply(&base, i));
            }
            None => {
                for &v in &views {
                    if let Some(camera) = doc.view3d(v).map(|v| v.camera) {
                        doc.set_camera3d(v, turned(camera, orbit.degrees));
                    }
                }
            }
        }
        doc.set_time(time + f64::from(i) / 60.0);
        let start = Instant::now();
        let damage = doc.update(viewport);
        let updated = start.elapsed();
        let frame = doc.current().expect("a frame after an update");
        let change = list.update(&frame.display_list, &damage, scale);
        let changed: Option<Vec<std::ops::Range<usize>>> = match &change {
            ListChange::Patch(_, ranges) => Some(ranges.to_vec()),
            ListChange::Time(_) => Some(Vec::new()),
            _ => None,
        };
        let start = Instant::now();
        let (prepared, drawn) = match gpu.as_mut() {
            Some((device, queue, renderer)) => {
                let engine = doc.engine_mut();
                match change {
                    ListChange::Time(t) => _ = renderer.set_time(t),
                    ListChange::Full(l) => renderer.prepare(device, queue, l, engine),
                    ListChange::Patch(l, ranges) => {
                        renderer.patch(device, queue, l, ranges, engine);
                        renderer.set_time(l.time);
                    }
                    ListChange::Splice(l, edit) => {
                        renderer.splice(device, queue, l, edit, engine);
                        renderer.set_time(l.time);
                    }
                }
                let prepared = start.elapsed();
                let (l, _) = list.get().expect("a prepared list");
                let size = (l.size.0.max(1.0) as u32, l.size.1.max(1.0) as u32);
                let view = target.get_or_insert_with(|| target_view(device, size));
                renderer.set_view(size, (0.0, 0.0));
                let start = Instant::now();
                let mut encoder = device.create_command_encoder(&Default::default());
                renderer.render(&mut encoder, view);
                queue.submit([encoder.finish()]);
                let _ = device.poll(wgpu::PollType::wait_indefinitely());
                (prepared, start.elapsed())
            }
            None => (start.elapsed(), std::time::Duration::ZERO),
        };
        let (l, _) = list.get().expect("a prepared list");
        cmds = l.cmds.len();
        let soft = cpu.as_mut().map(|r| {
            let start = Instant::now();
            r.render(l, doc.engine_mut(), changed.as_deref());
            start.elapsed()
        });
        if i == 0 {
            continue;
        }
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1e3;
        update.push(ms(updated));
        prepare.push(ms(prepared));
        draw.push(ms(drawn));
        if let Some(s) = soft {
            software.push(ms(s));
        }
    }
    match orbit.change {
        Some(change) => println!(
            "\n--orbit-change {change:?}: the first of {} views, {} shapes, for {} frames; the list has {cmds} commands",
            views.len(),
            base.len(),
            orbit.frames
        ),
        None => println!(
            "\n--orbit: {} views turned {}° a frame for {} frames; the list has {cmds} commands",
            views.len(),
            orbit.degrees,
            orbit.frames
        ),
    }
    let line = |name: &str, t: &mut Vec<f64>| {
        if t.is_empty() {
            return;
        }
        t.sort_by(f64::total_cmp);
        let mean = t.iter().sum::<f64>() / t.len() as f64;
        println!(
            "  {name:<22} median {:>8.3} ms  mean {mean:>8.3} ms  p90 {:>8.3} ms",
            t[t.len() / 2],
            t[t.len() * 9 / 10]
        );
    };
    line("update", &mut update);
    if gpu.is_some() {
        line("GPU prepare", &mut prepare);
        line("GPU draw (waited for)", &mut draw);
    } else {
        println!("  (no GPU adapter: only the update is timed)");
    }
    line("CPU render", &mut software);
}

fn target_view(device: &wgpu::Device, (width, height): (u32, u32)) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("ruin orbit target"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&Default::default())
}
