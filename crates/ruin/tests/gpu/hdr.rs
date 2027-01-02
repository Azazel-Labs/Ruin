//! An HDR renderer ([`Renderer::hdr`]) draws an ordinary page as the other does, and colors past white as they are; and
//! [`HdrOutput`] blooms them and brings them within what a display shows. What the display is given is checked apart
//! from what the page holds: 8 bits can't say what was past them.

use std::sync::Arc;

use ruin::document::{Damage, Document, Image, User, Viewport};
use ruin::fx::effect::{Effect, Effects, Frame, Inputs, Param};
use ruin::fx::{Fill, Fx, Stroke};
use ruin::gpu::{
    Blend, Bloom, Display, Encoding, HdrOutput, HostDraw, Light, Renderer, headless_renderer_hdr, texture_image, wgpu,
};
use ruin::image::{Format, Image as Picture};
use ruin::style::values::Color;
use ruin::test::PAGES;

use crate::common::*;

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 100.0,
    auto_height: false,
};

fn hdr(blend: Blend) -> Option<Gpu> {
    let (device, queue, renderer) = headless_renderer_hdr(blend)?;
    Some(Gpu {
        device,
        queue,
        renderer,
    })
}

/// Light `v` times white's as an sRGB channel, on past 1.
fn encoded(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

fn half(bits: u16) -> f32 {
    let (sign, exponent, fraction) = (bits >> 15, i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    let v = match exponent {
        0 => fraction * 2f32.powi(-14),
        31 => f32::INFINITY,
        e => (1.0 + fraction) * 2f32.powi(e - 15),
    };
    if sign == 1 { -v } else { v }
}

/// A float image: premultiplied colors, as the target holds them.
struct Drawn {
    width: u32,
    pixels: Vec<[f32; 4]>,
}

impl Drawn {
    fn at(&self, x: u32, y: u32) -> [f32; 4] {
        self.pixels[(y * self.width + x) as usize]
    }

    fn most(&self) -> f32 {
        self.pixels.iter().fold(0.0, |m, p| m.max(p[0]).max(p[1]).max(p[2]))
    }
}

/// The texels of `texture`, `bytes` each.
fn read(gpu: &Gpu, texture: &wgpu::Texture, bytes: u32) -> Vec<u8> {
    let (w, h) = (texture.width(), texture.height());
    let row = (w * bytes).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(h),
            },
        },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    staging.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = staging.slice(..).get_mapped_range().unwrap();
    data.chunks(row as usize)
        .flat_map(|r| r[..(w * bytes) as usize].to_vec())
        .collect()
}

/// What's prepared, drawn into the page texture of `output`.
fn draw(gpu: &mut Gpu, output: &mut HdrOutput, size: (u32, u32)) -> Drawn {
    let page = output.page(&gpu.device, size).clone();
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    gpu.renderer.render(&mut encoder, &page);
    gpu.queue.submit([encoder.finish()]);
    let bytes = read(gpu, page.texture(), 8);
    let channel = |b: &[u8]| half(u16::from_le_bytes([b[0], b[1]]));
    Drawn {
        width: size.0,
        pixels: bytes
            .chunks(8)
            .map(|p| [channel(p), channel(&p[2..]), channel(&p[4..]), channel(&p[6..])])
            .collect(),
    }
}

fn target(gpu: &Gpu, (width, height): (u32, u32), format: wgpu::TextureFormat) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

fn output(gpu: &Gpu) -> HdrOutput {
    HdrOutput::new(&gpu.device, wgpu::TextureFormat::Rgba8Unorm)
}

/// The light of a page of `body`.
fn light_of(gpu: &mut Gpu, body: &str) -> Drawn {
    let html =
        format!("<html><head><style>body {{ margin: 0; background: #000 }}</style></head><body>{body}</body></html>");
    let mut doc = Document::from_html("light.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    light_in(gpu, &mut doc)
}

/// The light of `doc`.
fn light_in(gpu: &mut Gpu, doc: &mut Document) -> Drawn {
    let list = doc.frame(VIEW).display_list;
    gpu.renderer.forget_glyphs();
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut output = output(gpu);
    draw(gpu, &mut output, (200, 100))
}

fn near(got: [f32; 4], want: [f32; 4], what: &str) {
    let close = got
        .iter()
        .zip(&want)
        .all(|(a, b)| (a - b).abs() <= 0.004 * b.abs().max(1.0));
    assert!(close, "{what}: {got:?}, not {want:?}");
}

/// Pages with nothing past white: through the HDR renderer and its output, they're what the 8-bit one draws, in one
/// pass more.
#[test]
fn an_ordinary_page_looks_the_same() {
    let (Some(mut plain), Some(mut lit)) = (gpu(), hdr(Blend::Srgb)) else {
        return;
    };
    let mut output = output(&lit);
    let vectors = Document::from_html("vectors.html", crate::parity::VECTORS);
    let whole = Viewport {
        width: 600.0,
        height: 400.0,
        auto_height: true,
    };
    let pages = PAGES.iter().map(|page| (page.name, page.open(), page.viewport()));
    for (name, mut doc, view) in pages.chain([("vectors", vectors, whole)]) {
        let list = doc.frame(view).display_list;
        plain.renderer.forget_glyphs();
        lit.renderer.forget_glyphs();
        let want = plain
            .renderer
            .render_image(&plain.device, &plain.queue, &list, doc.engine_mut());
        lit.renderer.prepare(&lit.device, &lit.queue, &list, doc.engine_mut());
        assert!(!lit.renderer.core().has_light(), "{name}");
        let got = output.capture(&mut lit.renderer, &lit.device, &lit.queue, (want.width, want.height));
        check(&format!("hdr-{name}"), &want, &got, 1.0);
        assert_eq!(output.passes(), 1, "{name}");
    }
}

/// The page's texture holds the light asked for, in every kind of thing that's drawn.
#[test]
fn what_is_past_white_is_kept() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let lit = "color(srgb-linear 4 2 0.5)";
    let want = [encoded(4.0), encoded(2.0), encoded(0.5), 1.0];
    let boxed = |style: &str| format!(r#"<div style="width: 100px; height: 60px; {style}"></div>"#);
    for (what, body) in [
        ("a background", boxed(&format!("background: {lit}"))),
        ("a round box", boxed(&format!("background: {lit}; border-radius: 12px"))),
        (
            "a gradient",
            boxed(&format!("background: linear-gradient({lit}, {lit})")),
        ),
        (
            // Five stops or more are baked into a strip of 16-bit colors, but for these.
            "a gradient of many stops",
            boxed(&format!(
                "background: linear-gradient(90deg, red, {lit} 10%, {lit} 40%, {lit} 60%, {lit} 90%, blue)"
            )),
        ),
        (
            "a repeating gradient",
            boxed(&format!(
                "background: repeating-linear-gradient({lit} 0 4px, {lit} 4px 9px)"
            )),
        ),
        ("an inset shadow", boxed(&format!("box-shadow: inset 0 0 0 40px {lit}"))),
        (
            "a turned box",
            boxed(&format!("background: {lit}; transform: rotate(180deg)")),
        ),
        (
            "a shape",
            format!(r#"<svg width="100" height="60"><path d="M0 0H100V60H0Z" fill="{lit}"/></svg>"#),
        ),
        (
            "a filtered box",
            boxed(&format!("background: {lit}; filter: saturate(1) blur(1px)")),
        ),
        (
            "a layer",
            format!(
                r#"<div style="isolation: isolate; will-change: opacity">{}</div>"#,
                boxed(&format!("background: {lit}"))
            ),
        ),
        (
            "currentcolor",
            boxed(&format!("color: {lit}; background: currentcolor")),
        ),
    ] {
        near(light_of(&mut gpu, &body).at(50, 30), want, what);
    }
    // The sides by it are as they were.
    let sides = format!("width: 20px; height: 20px; border: 20px solid #f00; border-left-color: {lit}");
    let sides = light_of(&mut gpu, &format!(r#"<div style="{sides}"></div>"#));
    near(sides.at(5, 30), want, "one side of a border");
    near(sides.at(55, 30), [1.0, 0.0, 0.0, 1.0], "the side across from it");
    // Half of it over black is half as much, encoded, as any color's half is.
    let half = light_of(&mut gpu, &boxed(&format!("background: {lit}; opacity: 0.5"))).at(50, 30);
    near(
        half,
        [want[0] / 2.0, want[1] / 2.0, want[2] / 2.0, 1.0],
        "half see-through",
    );
    // A filter keeps what's past white, but makes none of its own.
    let white = light_of(&mut gpu, &boxed("background: #fff; filter: brightness(4)")).at(50, 30);
    near(white, [1.0; 4], "white, brightened");
    // A color a 255th opaque takes the palette's place in a record: it's still drawn as that.
    let faint = light_of(&mut gpu, &boxed("background: rgb(255 255 255 / 0.004)")).at(50, 30);
    near(faint, [0.004, 0.004, 0.004, 1.0], "faint");
    // Text.
    let body = format!(r#"<p style="margin: 0; font-size: 80px; color: {lit}">HHH</p>"#);
    assert!((light_of(&mut gpu, &body).most() - want[0]).abs() < 0.01);
}

/// In linear light, for an engine's scene, a color is as many times white as was asked.
#[test]
fn an_engines_scene_gets_linear_light() {
    let Some(mut gpu) = hdr(Blend::Linear) else { return };
    let body = r#"<div style="width: 100px; height: 60px; background: color(srgb-linear 4 2 0.5)"></div>"#;
    near(
        light_of(&mut gpu, body).at(50, 30),
        [4.0, 2.0, 0.5, 1.0],
        "a background",
    );
    let body = r#"<div style="width: 100px; height: 60px; background: color(srgb-linear 4 2 0.5 / 0.5)"></div>"#;
    near(
        light_of(&mut gpu, body).at(50, 30),
        [2.0, 1.0, 0.25, 1.0],
        "half see-through",
    );
}

const LAMP: &str = r##"<html><head><style>
body { margin: 0; background: #101018 }
#lamp { position: absolute; left: 90px; top: 40px; width: 20px; height: 20px; background: color(srgb-linear 0.5 2 8) }
#cover { position: absolute; left: 80px; top: 30px; width: 40px; height: 40px; background: #101018; display: none }
.covered #cover { display: block }
.clipped #lamp { clip-path: inset(100%) }
.dimmed #lamp { opacity: 0.1 }
</style></head><body id="b"><div id="lamp"></div><div id="cover"></div></body></html>"##;

fn lamp(gpu: &mut Gpu, output: &mut HdrOutput, class: &str) -> Image {
    let mut doc = Document::from_html("lamp.html", LAMP);
    let body = doc.element_by_id("b").unwrap();
    doc.set_attr(body, "class", Some(class));
    let list = doc.frame(VIEW).display_list;
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    output.capture(&mut gpu.renderer, &gpu.device, &gpu.queue, (200, 100))
}

fn at(image: &Image, x: u32, y: u32) -> [i32; 3] {
    let i = ((y * image.width + x) * 4) as usize;
    [0, 1, 2].map(|k| i32::from(image.pixels[i + k]))
}

/// What's past white glows, in its own color, less the further away; and only what's seen does.
#[test]
fn light_past_white_blooms_where_it_shows() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let mut output = output(&gpu);
    let ground = [0x10, 0x10, 0x18];
    let glowing = lamp(&mut gpu, &mut output, "");
    assert!(output.passes() > 1);
    let (close, far) = (at(&glowing, 116, 50), at(&glowing, 140, 50));
    assert!(close[2] > far[2] + 10 && far[2] > ground[2] + 2, "{close:?} {far:?}");
    assert!(
        close[2] > close[1] && close[1] > close[0],
        "a blue lamp's glow: {close:?}"
    );
    // The same on every side.
    for p in [at(&glowing, 83, 50), at(&glowing, 100, 33), at(&glowing, 100, 66)] {
        assert!((0..3).all(|k| (p[k] - close[k]).abs() <= 6), "{p:?} {close:?}");
    }
    for hidden in ["covered", "clipped", "dimmed"] {
        let image = lamp(&mut gpu, &mut output, hidden);
        for (x, y) in [(116, 50), (75, 50), (100, 75)] {
            let p = at(&image, x, y);
            assert!(
                (0..3).all(|k| (p[k] - ground[k]).abs() <= 1),
                "{hidden}: {p:?} at {x}, {y}"
            );
        }
    }
    // An engine's bloom is the only one.
    output.set_bloom(Bloom::NONE);
    let image = lamp(&mut gpu, &mut output, "");
    assert_eq!((at(&image, 116, 50), output.passes()), (ground, 1));
}

/// A host's canvas may hold light, which blooms though the page itself has none.
#[test]
fn a_canvas_past_white_blooms() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    const PAGE: &str = "<style>body { margin: 0; background: #000 } canvas { position: absolute; left: 80px; top: 30px; \
                        width: 40px; height: 40px; border-radius: 1px }</style><body><canvas></canvas>";
    let mut doc = Document::from_html("canvas.html", PAGE);
    let list = doc.frame(VIEW).display_list;
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut output = output(&gpu);
    // Its round corners give it a texture of its own, all of which this clears to green light.
    let host = |canvas: &HostDraw<'_>, encoder: &mut wgpu::CommandEncoder| {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: canvas.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 2.0,
                        b: 0.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
    };
    let image = output.capture_with(&mut gpu.renderer, &gpu.device, &gpu.queue, (200, 100), host);
    let (inside, beside) = (at(&image, 100, 50), at(&image, 126, 50));
    assert_eq!(inside[1], 255, "{inside:?}");
    assert!(
        output.passes() > 1 && beside[1] > 10 && beside[0] < beside[1],
        "{beside:?}"
    );
    // One that isn't drawn leaves the page as it is.
    let image = output.capture(&mut gpu.renderer, &gpu.device, &gpu.queue, (200, 100));
    assert_eq!((at(&image, 126, 50), output.passes()), ([0, 0, 0], 1));
}

/// A display gets white where SDR's white goes, and the light past it within what it shows.
#[test]
fn a_display_gets_its_own_encoding() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let html = r#"<html><head><style>body { margin: 0; background: #fff } div { width: 100px; height: 100px;
        background: color(srgb-linear 3 3 3) }</style></head><body><div></div></body></html>"#;
    let mut doc = Document::from_html("white.html", html);
    let list = doc.frame(VIEW).display_list;
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut output = HdrOutput::new(&gpu.device, HdrOutput::PAGE_FORMAT);
    output.set_bloom(Bloom::NONE);
    draw(&mut gpu, &mut output, (200, 100));
    let mut shown = |encoding, headroom| {
        output.set_display(Display { encoding, headroom });
        let texture = target(&gpu, (200, 100), HdrOutput::PAGE_FORMAT);
        let mut encoder = gpu.device.create_command_encoder(&Default::default());
        output.render(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &texture.create_view(&Default::default()),
            Light::PastWhite,
        );
        gpu.queue.submit([encoder.finish()]);
        let bytes = read(&gpu, &texture, 8);
        let red = |x: usize| {
            half(u16::from_le_bytes([
                bytes[(50 * 200 + x) * 8],
                bytes[(50 * 200 + x) * 8 + 1],
            ]))
        };
        // White, and what's three times it.
        (red(150), red(50))
    };
    let close = |a: f32, b: f32| (a - b).abs() < 0.005 * b.max(1.0);
    let (white, bright) = shown(Encoding::ExtendedSrgb, 1000.0);
    assert!(close(white, 1.0) && close(bright, encoded(3.0)), "{white} {bright}");
    // Windows with SDR's white at 200 cd/m², on a display with room to spare, and on one with little.
    let (white, bright) = shown(Encoding::Linear(2.5), 1000.0);
    assert!(close(white, 2.5) && close(bright, 7.5), "{white} {bright}");
    let (white, bright) = shown(Encoding::Linear(2.5), 2.0);
    assert!(close(white, 2.5) && bright > 3.0 && bright < 5.0, "{white} {bright}");
    let (white, bright) = shown(Encoding::Linear(1.0), 1.0);
    assert!(close(white, 1.0) && close(bright, 1.0), "{white} {bright}");
    // BT.2408's reference white is 58% of PQ's signal; 609 cd/m² is 69.8%.
    let (white, bright) = shown(Encoding::Pq(203.0), 1000.0);
    assert!(close(white, 0.5807) && close(bright, 0.6979), "{white} {bright}");
}

/// Patches, splices and the clock draw what a fresh frame does, with colors past white coming, going and moving.
#[test]
fn changes_match_a_fresh_frame() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let html = r##"<html><head><style>
body { margin: 0; background: #000; font-size: 20px; color: #ccc }
div { width: 90px; height: 24px; margin: 4px }
.on { background: color(srgb-linear 6 3 1); color: color(srgb-linear 0 4 4) }
.ring { border: 3px solid color(srgb-linear 1 3 7); border-top-color: #0f0 }
#fade { border-left: 4px solid #400 }
#fade.lit { border-left-color: color(srgb-linear 9 1 1) }
.glow { box-shadow: 0 0 6px 2px color(srgb-linear 5 0 5 / 0.8) }
.ramp { background: linear-gradient(90deg, #000, color(srgb-linear 1 5 1), #00f) }
#fade { background: #222; transition: background-color 1s linear, box-shadow 1s linear, border-left-color 1s linear }
#fade.lit { background: color(srgb-linear 8 8 2); box-shadow: 0 0 10px color(srgb-linear 8 8 2) }
#pulse { background: #333; animation: pulse 2s linear infinite }
@keyframes pulse { 50% { background: color(srgb-linear 2 9 9) } }
</style></head><body><div id="a">Text</div><div id="fade"></div><div id="pulse"></div></body></html>"##;
    let mut doc = Document::from_html("changes.html", html);
    let (a, fade) = (doc.element_by_id("a").unwrap(), doc.element_by_id("fade").unwrap());
    doc.update(VIEW);
    let first = doc.current().unwrap().display_list.scaled(1.0);
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &first, doc.engine_mut());
    let mut fresh: Renderer = gpu.renderer.sibling();
    let mut output = output(&gpu);
    let mut brightest = 0.0f32;
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 14] = [
        ("ring", Box::new(move |d| _ = d.set_class(a, "ring", true))),
        ("ring off", Box::new(move |d| _ = d.set_class(a, "ring", false))),
        ("on", Box::new(move |d| _ = d.set_class(a, "on", true))),
        ("glow", Box::new(move |d| _ = d.set_class(a, "glow", true))),
        ("ramp", Box::new(move |d| _ = d.set_attr(a, "class", Some("ramp")))),
        ("off", Box::new(move |d| _ = d.set_attr(a, "class", Some("")))),
        ("fade starts", Box::new(move |d| _ = d.set_class(fade, "lit", true))),
        ("fading", Box::new(|d| _ = d.set_time(0.3))),
        ("fading on", Box::new(|d| _ = d.set_time(0.6))),
        ("on while it fades", Box::new(move |d| _ = d.set_class(a, "on", true))),
        ("faded", Box::new(|d| _ = d.set_time(1.2))),
        ("hover", Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(a)))),
        ("back", Box::new(move |d| _ = d.set_class(fade, "lit", false))),
        ("fading back", Box::new(|d| _ = d.set_time(1.7))),
    ];
    for (name, step) in steps {
        step(&mut doc);
        let damage = doc.update(VIEW);
        let list = doc.current().unwrap().display_list.scaled(1.0);
        match &damage {
            Damage::None => _ = gpu.renderer.set_time(list.time),
            Damage::Paint(ranges) => {
                gpu.renderer
                    .patch(&gpu.device, &gpu.queue, &list, ranges, doc.engine_mut());
            }
            Damage::Splice(edit) => {
                gpu.renderer
                    .splice(&gpu.device, &gpu.queue, &list, edit, doc.engine_mut());
            }
            _ => gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut()),
        }
        let kept = draw(&mut gpu, &mut output, (200, 100));
        std::mem::swap(&mut gpu.renderer, &mut fresh);
        gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
        let whole = draw(&mut gpu, &mut output, (200, 100));
        std::mem::swap(&mut gpu.renderer, &mut fresh);
        brightest = brightest.max(whole.most());
        for (i, (k, w)) in kept.pixels.iter().zip(&whole.pixels).enumerate() {
            let off = (0..4).any(|c| (k[c] - w[c]).abs() > 0.01);
            assert!(!off, "{name}: {k:?}, not {w:?}, at {}, {}", i % 200, i / 200);
        }
    }
    assert!(brightest > 2.0, "{brightest}");
}

/// A transition into light goes through what's between, past white, where the clock says.
#[test]
fn transitions_go_past_white() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let html = r##"<html><head><style>body { margin: 0; background: #000 }
#x { width: 100px; height: 60px; background: #000; transition: background-color 1s linear }
#x.lit { background: color(srgb 3 2 1) }</style></head><body><div id="x"></div></body></html>"##;
    let mut doc = Document::from_html("fade.html", html);
    let x = doc.element_by_id("x").unwrap();
    doc.update(VIEW);
    doc.set_class(x, "lit", true);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.scaled(1.0);
    assert!(!list.tracks.is_empty(), "the renderer runs it");
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut output = output(&gpu);
    for t in [0.0f32, 0.25, 0.5, 1.0] {
        gpu.renderer.set_time(f64::from(t));
        let got = draw(&mut gpu, &mut output, (200, 100)).at(50, 30);
        near(got, [3.0 * t, 2.0 * t, t, 1.0], &format!("at {t}"));
    }
}

/// Blend modes mix what's up to white as they always do, and keep the light past it.
#[test]
fn blend_modes_keep_light() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let mut blended = |under: &str, mode: &str, over: &str| {
        let style = "position: absolute; left: 0; top: 0; width: 100px; height: 60px";
        let body = format!(
            r#"<div style="{style}; background: {under}"></div>
            <div style="{style}; background: {over}; mix-blend-mode: {mode}"></div>"#
        );
        light_of(&mut gpu, &body).at(50, 30)[0]
    };
    let (lamp, gray) = ("color(srgb 3 3 3)", "color(srgb 0.6 0.6 0.6)");
    for (under, mode, over, want) in [
        // Up to white they're CSS's.
        (gray, "multiply", gray, 0.36),
        (gray, "screen", gray, 0.84),
        (lamp, "multiply", gray, 1.8),
        (gray, "multiply", lamp, 1.8),
        (lamp, "darken", gray, 0.6),
        (lamp, "lighten", gray, 3.0),
        (lamp, "difference", gray, 2.4),
        (lamp, "screen", gray, 3.0),
        (gray, "screen", lamp, 3.0),
        (lamp, "overlay", gray, 3.0),
        (lamp, "color-dodge", gray, 3.0),
        (lamp, "color-burn", gray, 3.0),
        (gray, "color-burn", lamp, 0.6),
        (lamp, "luminosity", gray, 0.6),
        (gray, "luminosity", lamp, 3.0),
        (lamp, "color", gray, 3.0),
    ] {
        let got = blended(under, mode, over);
        assert!((got - want).abs() < 0.012, "{under} {mode} {over}: {got}, not {want}");
    }
}

/// An effect's shapes keep a color past white, as they ease to it too, and say that there's something to bloom.
#[test]
fn effects_keep_light() {
    struct Dot;
    impl Effect for Dot {
        fn params(&self) -> Vec<Param> {
            vec![Param::color("color", Color::WHITE)]
        }
        fn reach(&self, _: &Inputs<'_>) -> f32 {
            0.0
        }
        fn paint(&self, fx: &mut Fx, frame: &Frame<'_>) {
            let r = frame.shape.rect;
            let color = frame.inputs.color("color");
            let line = Stroke::new(20.0, Color::BLACK).gradient(color);
            fx.disc([r.x + 30.0, r.y + 30.0], 20.0, &Fill::new(color));
            fx.line([r.x + 60.0, r.y + 30.0], [r.x + 160.0, r.y + 30.0], &line);
        }
    }
    for blend in [Blend::Srgb, Blend::Linear] {
        let Some(mut gpu) = hdr(blend) else { return };
        for (color, lit) in [
            ("color(srgb-linear 4 2 0.5)", true),
            ("color(srgb-linear 1 0.5 0)", false),
        ] {
            let html = format!(
                r#"<html><head><style>body {{ margin: 0; background: #000 }}
                div {{ width: 180px; height: 60px; effect: dot; --dot-color: {color} }}</style></head>
                <body><div></div></body></html>"#
            );
            let mut doc = Document::from_html("dot.html", &html);
            let mut effects = Effects::new();
            effects.register("dot", Dot);
            doc.set_effects(effects);
            let light = light_in(&mut gpu, &mut doc);
            assert_eq!(gpu.renderer.has_light(), lit);
            let held = |v: f32| if blend == Blend::Srgb { encoded(v) } else { v };
            let want = if lit { [4.0, 2.0, 0.5] } else { [1.0, 0.5, 0.0] }.map(held);
            let dot = light.at(30, 30);
            for k in 0..3 {
                // The bytes under it are 255ths of the brightest.
                assert!(
                    (dot[k] - want[k]).abs() < 0.012 * want[0],
                    "{blend:?} {color}: {dot:?}, not {want:?}"
                );
            }
            // Half way along the line it's half of it, encoded.
            let half = light.at(110, 30)[0];
            let color = if lit { 4.0 } else { 1.0 };
            let half_encoded = encoded(color) / 2.0;
            let want = if blend == Blend::Srgb {
                half_encoded
            } else {
                ((half_encoded + 0.055) / 1.055).powf(2.4)
            };
            assert!((half - want).abs() < 0.03 * color, "{blend:?}: {half}, not {want}");
        }
    }
}

/// A float texture of the engine's is drawn as bright as it is, and says that there's something to bloom.
#[test]
fn an_engines_float_texture_keeps_its_light() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 4,
            height: 4,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba16Float,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    // Six times white's red, three times its green and none of its blue.
    let texel: [u16; 4] = [0x4600, 0x4200, 0, 0x3c00];
    let texels: Vec<u8> = (0..16).flat_map(|_| texel).flat_map(u16::to_le_bytes).collect();
    gpu.queue.write_texture(
        texture.as_image_copy(),
        &texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(32),
            rows_per_image: None,
        },
        texture.size(),
    );
    let mut doc = Document::from_html(
        "scene.html",
        r#"<html><head><style>body { margin: 0; background: #000 } img { display: block; width: 100px; height: 60px }
        </style></head><body><img src="scene"></body></html>"#,
    );
    doc.set_image("scene", Arc::new(texture_image(&texture, 7).unwrap()));
    gpu.renderer.set_texture(&gpu.queue, 7, Some(texture)).unwrap();
    let got = light_in(&mut gpu, &mut doc).at(50, 30);
    near(got, [encoded(6.0), encoded(3.0), 0.0, 1.0], "the texture");
    assert!(gpu.renderer.has_light());
    assert!(!gpu.renderer.core().has_light(), "no color of the page's is");
}

/// A picture of `size`, 4, 2 and half times white, with `alpha`.
fn bright((width, height): (u32, u32), alpha: f32) -> Arc<Picture> {
    let pixels = vec![[4.0, 2.0, 0.5, alpha]; (width * height) as usize];
    Arc::new(Picture::from_light(width, height, &pixels).unwrap())
}

/// An ordinary picture of `size`.
fn plain((width, height): (u32, u32)) -> Arc<Picture> {
    let pixels = [100, 150, 200, 255].repeat((width * height) as usize);
    Arc::new(Picture::from_rgba8(width, height, pixels).unwrap())
}

/// A picture brighter than white is drawn as bright as it is, however small, faded, filtered or blended, from any mip
/// level, and beside ordinary ones; it says there's something to bloom while it's drawn, and no longer.
#[test]
fn a_picture_keeps_its_light() {
    const PAGE: &str = r#"<html><head><style>body { margin: 0; background: #000 } img { position: absolute; top: 0 }
        #big { left: 0; width: 80px; height: 40px } #small { left: 100px; width: 8px; height: 8px }
        #half { left: 120px; width: 20px; height: 20px } #faded { left: 150px; width: 20px; height: 20px; opacity: 0.5 }
        #back { position: absolute; left: 0; top: 50px; width: 40px; height: 40px; background: url(big) 0 0 / 80px 40px }
        #plain { left: 60px; top: 50px; width: 20px; height: 20px }
        </style></head><body><img id="big" src="big"><img id="small" src="small"><img id="half" src="half">
        <img id="faded" src="small"><div id="back"></div><img id="plain" src="plain"></body></html>"#;
    let linear = [4.0, 2.0, 0.5];
    let page = |light: bool| {
        let mut doc = Document::from_html("pictures.html", PAGE);
        doc.set_image(
            "big",
            if light {
                bright((320, 160), 1.0)
            } else {
                plain((320, 160))
            },
        );
        doc.set_image("small", if light { bright((8, 8), 1.0) } else { plain((8, 8)) });
        doc.set_image("half", if light { bright((20, 20), 0.5) } else { plain((20, 20)) });
        doc.set_image("plain", plain((20, 20)));
        doc
    };
    let lit = linear.map(encoded);
    for blend in [Blend::Srgb, Blend::Linear] {
        let Some(mut gpu) = hdr(blend) else { return };
        let got = light_in(&mut gpu, &mut page(true));
        let is = |v: [f32; 3]| match blend {
            Blend::Srgb => [v[0], v[1], v[2], 1.0],
            Blend::Linear => {
                let light = |v: f32| {
                    if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    }
                };
                [light(v[0]), light(v[1]), light(v[2]), 1.0]
            }
        };
        near(got.at(40, 20), is(lit), "a big one, drawn from a smaller mip level");
        near(got.at(104, 4), is(lit), "one as small as an icon");
        near(got.at(20, 70), is(lit), "a background");
        near(
            got.at(70, 60),
            is([100.0, 150.0, 200.0].map(|v| v / 255.0)),
            "an ordinary one",
        );
        if blend == Blend::Srgb {
            near(got.at(130, 10), is(lit.map(|v| v * 0.5)), "half transparent");
            near(got.at(160, 10), is(lit.map(|v| v * 0.5)), "faded");
        }
        let core = gpu.renderer.core();
        assert!(gpu.renderer.has_light() && core.has_light());
        // The ordinary one is an icon in the atlas; the others have textures, of 8 bytes a texel.
        let stats = core.image_stats();
        assert_eq!((stats.textures, stats.bytes), (3, (80 * 40 + 8 * 8 + 20 * 20) * 8));

        // The pictures swapped for ordinary ones, in the page as it is.
        light_in(&mut gpu, &mut page(false));
        assert!(!gpu.renderer.has_light(), "nothing's bright any more");
    }

    // Any other renderer clips it, and has nothing more to upload than for an ordinary one.
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page(true);
    let frame = doc.frame(VIEW);
    let (list, renderer) = (&frame.display_list, &mut gpu.renderer);
    let on_gpu = renderer.render_image(&gpu.device, &gpu.queue, list, doc.engine_mut());
    let on_cpu = doc.render(&frame, 1.0);
    for (x, y) in [(40, 20), (104, 4), (20, 70), (130, 10), (70, 60)] {
        assert_eq!(at(&on_gpu, x, y), at(&on_cpu, x, y), "at {x}, {y}");
    }
    assert_eq!(at(&on_gpu, 40, 20), [255, 255, 188]);
    let stats = gpu.renderer.core().image_stats();
    assert_eq!((stats.textures, stats.bytes), (1, 80 * 40 * 4));
}

/// A picture of BC6H blocks, which the GPU reads as they are, is as bright as the same one decoded.
#[test]
fn a_bc6h_picture_keeps_its_light() {
    let Some(mut gpu) = hdr(Blend::Srgb) else { return };
    // Mode 11 has its endpoints as they are, 10 bits each: both the same, so the whole picture is one color.
    let mut block = 3u128;
    for (k, v) in [600, 540, 300, 600, 540, 300].into_iter().enumerate() {
        block |= v << (5 + 10 * k);
    }
    let blocks = block.to_le_bytes().repeat(20 * 10);
    let picture = Picture::from_blocks(80, 40, Format::Bc6h, vec![blocks], ruin::image::Alpha::Straight).unwrap();
    let texels = picture.light(0).unwrap().into_owned();
    let channel = |k: usize| half(u16::from_ne_bytes([texels[k * 2], texels[k * 2 + 1]]));
    let want = [channel(0), channel(1), channel(2), 1.0];
    assert!(want[0] > 1.5 && want[2] < 1.0, "{want:?}");
    let mut doc = Document::from_html(
        "blocks.html",
        r#"<style>body { margin: 0; background: #000 } img { display: block }</style><body><img src="sky">
        <img src="sky" style="width: 20px; height: 10px">"#,
    );
    doc.set_image("sky", Arc::new(picture));
    let got = light_in(&mut gpu, &mut doc);
    near(got.at(40, 20), want, "from its blocks");
    near(got.at(10, 45), want, "smaller than any level its file has");
    assert!(gpu.renderer.has_light());
}
