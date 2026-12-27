//! What the GPU comparison tests share: a headless GPU, and comparing its image with the CPU reference's.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use ruin::document::{Document, Image, Viewport};
use ruin::gpu::{Blend, Renderer, headless_device, headless_renderer_blended, wgpu};
pub use ruin::test::{Drawing, MAX_OFF, ROUNDING};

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
    let drawing = Drawing::from(gpu_image);
    let compared = drawing.compare(cpu);
    eprintln!("{name} @{scale}x: {compared}");
    let failed = !compared.within(max_off, max_mean.unwrap_or(f64::INFINITY));
    // RUIN_PARITY_IMAGES=1 keeps the images of passing pages too.
    if failed || std::env::var_os("RUIN_PARITY_IMAGES").is_some() {
        drawing.save(cpu, out_dir(), &format!("{name}-{scale}x")).unwrap();
    }
    if failed {
        panic!(
            "{name} isn't what the CPU reference draws: {compared} (images in {})",
            out_dir().display()
        );
    }
}

/// Asserts two GPU images agree to within rounding at every pixel: for a retained renderer against a fresh one
/// prepared at a different time, whose clocks count from different bases and so differ by an `f32` ulp or two.
pub fn assert_within_rounding(name: &str, expected: &Image, actual: &Image) {
    let drawing = Drawing::from(actual);
    let compared = drawing.compare(expected);
    if compared.size == compared.drawn_size && compared.worst <= ROUNDING {
        return;
    }
    // Keep both images, so a failure seen once can be looked into: the expected one is saved as the CPU's.
    drawing.save(expected, out_dir(), name).unwrap();
    panic!("{name}: {compared} (images in {})", out_dir().display());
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
