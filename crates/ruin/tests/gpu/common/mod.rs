//! What the GPU comparison tests share: a headless GPU, and comparing its image with the CPU reference's.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use ruin::document::{Document, Image, Viewport};
use ruin::gpu::{Blend, Renderer, headless_device, headless_renderer_blended, wgpu};

/// Channel differences up to this are rounding: the GPU blends in 8 bits per draw, the CPU in `f32`.
pub const ROUNDING: u8 = 3;
/// The share of pixels allowed to differ by more than rounding (edge pixels where `f32` math lands on the
/// other side of a coverage threshold).
pub const MAX_OFF: f64 = 0.001;
/// For the page of blend modes: `color-dodge` divides by what's left of a channel, and `saturation` stretches the
/// difference between two, so in near blacks one step of the GPU's 8 bits comes out as many.
pub const MAX_OFF_BLEND: f64 = 0.003;
/// For pages with 3D views, which the two renderers draw each their own way (meshes the GPU lights per pixel and
/// the CPU per vertex, edges each smooths with its own samples: the GPU's rotated pattern, the CPU's grid, so a page
/// of thin lines differs along most of their edges): the share of pixels allowed to differ by more than rounding, and
/// the mean difference allowed over the whole page.
pub const MAX_OFF_3D: f64 = 0.06;
pub const MAX_MEAN_3D: f64 = 1.5;
/// For a procedural effect blended in linear light: its glow is many faint layers, which a software adapter's `f32`
/// math (lavapipe's) rounds the other way from the CPU's on about one pixel in a hundred, by half a step on average.
pub const MAX_OFF_FX_LINEAR: f64 = 0.02;
pub const MAX_MEAN_FX_LINEAR: f64 = 1.0;

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub renderer: Renderer,
}

/// One device and one compiled renderer for the whole test binary, which each test's renderer is a sibling of: a
/// software adapter (WARP, lavapipe) compiles the paint shader at its first draw, which takes seconds, so the
/// tests pay that once, not once each.
struct Shared {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: std::sync::Mutex<Renderer>,
}

fn shared() -> Option<&'static Shared> {
    static SHARED: std::sync::OnceLock<Option<Shared>> = std::sync::OnceLock::new();
    SHARED
        .get_or_init(|| {
            let (device, queue) = headless_device()?;
            let renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm).into();
            Some(Shared {
                device,
                queue,
                renderer,
            })
        })
        .as_ref()
}

pub fn gpu() -> Option<Gpu> {
    let Some(shared) = shared() else {
        eprintln!("no GPU adapter: skipping the GPU comparison");
        return None;
    };
    let renderer = shared.renderer.lock().unwrap_or_else(|e| e.into_inner()).sibling();
    Some(Gpu {
        device: shared.device.clone(),
        queue: shared.queue.clone(),
        renderer,
    })
}

/// [`gpu`], with a renderer that blends in linear light, into an sRGB target.
pub fn gpu_linear() -> Option<Gpu> {
    let made = headless_renderer_blended(wgpu::TextureFormat::Rgba8UnormSrgb, Blend::Linear);
    if made.is_none() {
        eprintln!("no GPU adapter: skipping the GPU comparison");
    }
    let (device, queue, renderer) = made?;
    Some(Gpu {
        device,
        queue,
        renderer,
    })
}

/// Checks that a clock tick uploaded the clock (4 bytes) and at most `clips` clip records, the clips whose
/// corners transitions round (the core works their radii out each frame).
pub fn assert_tick_upload(renderer: &Renderer, clips: u64, what: &str) {
    let up = renderer.uploaded();
    assert!(
        up <= 4 + 64 * clips && (up - up.min(4)).is_multiple_of(64),
        "{what}: a tick uploaded {up} bytes, more than the clock and {clips} clip records"
    );
}

pub fn out_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("parity");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub fn compare(name: &str, doc: &mut Document, gpu: &mut Gpu, viewport: Viewport, scale: f32) {
    compare_within(name, doc, gpu, viewport, scale, MAX_OFF);
}

/// [`compare`] with `max_off` of the pixels allowed to differ by more than rounding.
pub fn compare_within(name: &str, doc: &mut Document, gpu: &mut Gpu, viewport: Viewport, scale: f32, max_off: f64) {
    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, scale);
    let list = frame.display_list.scaled(scale);
    let gpu_image = gpu
        .renderer
        .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    check_within(name, &cpu, &gpu_image, scale, max_off, None);
}

/// [`compare`], both blending in linear light: `gpu` is [`gpu_linear`]'s.
pub fn compare_linear(name: &str, doc: &mut Document, gpu: &mut Gpu, viewport: Viewport, scale: f32) {
    compare_linear_within(name, doc, gpu, viewport, scale, MAX_OFF, None);
}

/// [`compare_linear`] within `max_off` and `max_mean`, as [`check_within`] takes them.
pub fn compare_linear_within(
    name: &str,
    doc: &mut Document,
    gpu: &mut Gpu,
    viewport: Viewport,
    scale: f32,
    max_off: f64,
    max_mean: Option<f64>,
) {
    let list = doc.frame(viewport).display_list.scaled(scale);
    let cpu = ruin::paint::cpu::render_blended(&list, doc.engine_mut(), Blend::Linear, &mut |_| None);
    let gpu_image = gpu
        .renderer
        .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    check_linear_within(name, &cpu, &gpu_image, scale, max_off, max_mean);
}

/// [`check`] for images blended in linear light, both opaque. The least coverage of light on dark, which the glyph
/// atlas rounds to 8 bits, is several steps of sRGB: a pixel is off only when it is by its light too.
pub fn check_linear(name: &str, cpu: &Image, gpu_image: &Image, scale: f32) {
    check_linear_within(name, cpu, gpu_image, scale, MAX_OFF, None);
}

/// [`check_linear`] within `max_off` and `max_mean`, as [`check_within`] takes them.
pub fn check_linear_within(
    name: &str,
    cpu: &Image,
    gpu_image: &Image,
    scale: f32,
    max_off: f64,
    max_mean: Option<f64>,
) {
    assert!(
        cpu.pixels.chunks(4).all(|p| p[3] == 255),
        "{name}: a page to compare in linear light is opaque"
    );
    let light = |v: u8| {
        let v = f32::from(v) / 255.0;
        let l = if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        (l * 255.0).round() as u8
    };
    let near = |a: &[u8], b: &[u8]| a[3] == b[3] && (0..3).all(|k| light(a[k]).abs_diff(light(b[k])) <= 1);
    // What's as near as light goes counts as the same.
    let mut drawn = gpu_image.clone();
    for (d, c) in drawn.pixels.chunks_mut(4).zip(cpu.pixels.chunks(4)) {
        if near(d, c) {
            d.copy_from_slice(c);
        }
    }
    check_within(&format!("{name}-linear"), cpu, &drawn, scale, max_off, max_mean);
}

/// [`compare`] for a page with 3D views: within [`MAX_OFF_3D`] and [`MAX_MEAN_3D`].
pub fn compare3d(name: &str, doc: &mut Document, gpu: &mut Gpu, viewport: Viewport, scale: f32) {
    let frame = doc.frame(viewport);
    let cpu = doc.render(&frame, scale);
    let list = frame.display_list.scaled(scale);
    let gpu_image = gpu
        .renderer
        .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    check_within(name, &cpu, &gpu_image, scale, MAX_OFF_3D, Some(MAX_MEAN_3D));
}

pub fn check(name: &str, cpu: &Image, gpu_image: &Image, scale: f32) {
    check_within(name, cpu, gpu_image, scale, MAX_OFF, None);
}

/// Fails when more than `max_off` of the pixels differ by more than rounding, or, given `max_mean`, when the
/// mean difference is more than it.
pub fn check_within(name: &str, cpu: &Image, gpu_image: &Image, scale: f32, max_off: f64, max_mean: Option<f64>) {
    assert_eq!(
        (cpu.width, cpu.height),
        (gpu_image.width, gpu_image.height),
        "{name}: size"
    );
    let mut off = 0usize;
    let mut worst = 0u8;
    let mut sum = 0u64;
    let mut diff = vec![0u8; cpu.pixels.len()];
    for (i, (a, b)) in cpu.pixels.chunks(4).zip(gpu_image.pixels.chunks(4)).enumerate() {
        let d = composited_difference(a, b);
        worst = worst.max(d);
        sum += u64::from(d);
        if d > ROUNDING {
            off += 1;
        }
        let v = (u32::from(d) * 16).min(255) as u8;
        diff[i * 4..i * 4 + 4].copy_from_slice(&[v, v, v, 255]);
    }
    let total = (cpu.width * cpu.height) as usize;
    let share = off as f64 / total as f64;
    let mean = sum as f64 / total as f64;
    eprintln!(
        "{name} @{scale}x: {}x{}, {off} of {total} pixels off by more than {ROUNDING} ({:.4}%), worst {worst}, mean {mean:.3}",
        cpu.width,
        cpu.height,
        share * 100.0
    );
    let failed = share > max_off || max_mean.is_some_and(|m| mean > m);
    // RUIN_PARITY_IMAGES=1 keeps the images of passing pages too.
    if failed || std::env::var_os("RUIN_PARITY_IMAGES").is_some() {
        let dir = out_dir();
        save(&dir.join(format!("{name}-{scale}x-cpu.png")), cpu);
        save(&dir.join(format!("{name}-{scale}x-gpu.png")), gpu_image);
        save(
            &dir.join(format!("{name}-{scale}x-diff.png")),
            &Image {
                width: cpu.width,
                height: cpu.height,
                pixels: diff,
            },
        );
    }
    if failed {
        panic!(
            "{name}: {:.3}% of pixels differ from the CPU reference, by {mean:.3} on average (images in {})",
            share * 100.0,
            out_dir().display()
        );
    }
}

/// Asserts two GPU images agree to within rounding at every pixel: for a retained renderer against a fresh one
/// prepared at a different time, whose clocks count from different bases and so differ by an `f32` ulp or two.
pub fn assert_within_rounding(name: &str, expected: &Image, actual: &Image) {
    assert_eq!(
        (expected.width, expected.height),
        (actual.width, actual.height),
        "{name}: size"
    );
    let diffs: Vec<u8> = expected
        .pixels
        .chunks(4)
        .zip(actual.pixels.chunks(4))
        .map(|(a, b)| composited_difference(a, b))
        .collect();
    let worst = diffs.iter().copied().max().unwrap_or(0);
    if worst <= ROUNDING {
        return;
    }
    // Keep both images, and say where and how many, so a failure seen once can be looked into.
    let off = diffs.iter().filter(|&&d| d > ROUNDING).count();
    let at = diffs.iter().position(|&d| d == worst).unwrap_or(0);
    let (x, y) = (at as u32 % expected.width, at as u32 / expected.width);
    let (e, a) = (&expected.pixels[at * 4..at * 4 + 4], &actual.pixels[at * 4..at * 4 + 4]);
    let file: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let dir = out_dir();
    save(&dir.join(format!("{file}-expected.png")), expected);
    save(&dir.join(format!("{file}-actual.png")), actual);
    panic!(
        "{name}: a pixel differs by {worst}: {off} pixels off, the worst at ({x}, {y}), {e:?} expected, {a:?} drawn \
         (images in {})",
        dir.display()
    );
}

pub fn save(path: &Path, image: &Image) {
    let file = std::fs::File::create(path).unwrap();
    let mut enc = png_encoder(file, image);
    enc.write_image_data(&image.pixels).unwrap();
}

pub fn png_encoder(file: std::fs::File, image: &Image) -> png::Writer<std::io::BufWriter<std::fs::File>> {
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap()
}

/// Compare observable colour over both extreme backgrounds, plus alpha itself. Straight RGB
/// magnifies an 8-bit premultiplied rounding error by 255/alpha near transparent edges.
/// Black and white bound the error over every background without changing ROUNDING.
pub fn composited_difference(a: &[u8], b: &[u8]) -> u8 {
    let over = |p: &[u8], c: usize, background: u32| {
        ((u32::from(p[c]) * u32::from(p[3]) + background * (255 - u32::from(p[3])) + 127) / 255) as u8
    };
    let mut worst = a[3].abs_diff(b[3]);
    for background in [0, 255] {
        for c in 0..3 {
            worst = worst.max(over(a, c, background).abs_diff(over(b, c, background)));
        }
    }
    worst
}

#[test]
fn parity_measures_transparent_edges_in_composited_colour() {
    assert_eq!(composited_difference(&[23, 32, 43, 21], &[24, 36, 36, 21]), 1);
    assert_eq!(composited_difference(&[255, 0, 0, 0], &[0, 255, 255, 0]), 0);
    assert_eq!(composited_difference(&[23, 32, 43, 255], &[24, 36, 36, 255]), 7);
    // A lost translucent mark remains a real error, including black marks on white.
    assert_eq!(composited_difference(&[0, 0, 0, 21], &[0, 0, 0, 0]), 21);
    assert_eq!(composited_difference(&[255, 255, 255, 21], &[0, 0, 0, 0]), 21);
    assert!(composited_difference(&[255, 0, 0, 21], &[0, 255, 0, 21]) > ROUNDING);
    // Black alone would allow this: alpha and premultiplied colour each differ by three.
    assert_eq!(composited_difference(&[77, 77, 77, 10], &[0, 0, 0, 13]), 6);
}
