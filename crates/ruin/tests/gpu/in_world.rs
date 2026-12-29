//! A page drawn straight into a 3D scene ([`Renderer::render_in_world`]): seen head-on from its own `perspective` away it's
//! the page drawn flat, layers off it and all, and turned it's the page with a CSS transform that turns it so. What's in front
//! hides it, and what it reads of the scene is what's behind it.

use ruin::document::{Document, FallbackFont, Image, Viewport};
use ruin::gpu::{WorldPipelines, WorldScene, wgpu};
use ruin::render::{Bend, SceneDepth, WorldPanel, WorldPointer, WorldView};

use crate::common::*;

const WIDTH: u32 = 480;
const HEIGHT: u32 = 360;
const SIZE: [f32; 2] = [WIDTH as f32, HEIGHT as f32];
const VIEW: Viewport = Viewport {
    width: SIZE[0],
    height: SIZE[1],
    auto_height: false,
};
/// How far away the page's reader is, which is its `perspective` when it's drawn flat, and the near plane.
const FAR: f32 = 1000.0;
const NEAR: f32 = 1.0;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// What draws into the scene, made once, as it takes seconds on a software adapter.
fn pipelines(gpu: &Gpu) -> &'static WorldPipelines {
    static MADE: std::sync::OnceLock<WorldPipelines> = std::sync::OnceLock::new();
    MADE.get_or_init(|| {
        let made = WorldPipelines::new(&gpu.renderer, FORMAT);
        made.compile_all();
        made
    })
}

/// The view of a panel turned `degrees` about its upright axis, as CSS `rotateY` turns it, from [`FAR`] away.
fn turned(degrees: f32) -> WorldView {
    away(degrees, FAR)
}

/// The same from `far` away, where the panel is as much smaller.
fn away(degrees: f32, far: f32) -> WorldView {
    zoomed(degrees, far, 1.0)
}

/// The same through a lens that shows the middle of it `times` as big.
fn zoomed(degrees: f32, far: f32, times: f32) -> WorldView {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (sx, sy) = (2.0 * FAR * times / SIZE[0], 2.0 * FAR * times / SIZE[1]);
    // rotateY takes x to (cos x, -sin x) in x and z, and z to (sin z, cos z).
    let columns = [
        [sx * cos, 0.0, 0.0, sin],
        [0.0, -sy, 0.0, 0.0],
        [sx * sin, 0.0, 0.0, -cos],
        [0.0, 0.0, NEAR, far],
    ];
    let port = [0.0, 0.0, SIZE[0], SIZE[1]];
    WorldView {
        near: NEAR,
        ..WorldView::new(columns, port, SIZE, SceneDepth::reversed(port, NEAR))
    }
}

/// A scene: its frame, holding `under` (straight alpha, opaque), and its depth, `depth` everywhere, with `samples` a pixel.
struct Scene {
    color: wgpu::TextureView,
    depth: wgpu::TextureView,
}

fn scene(gpu: &Gpu, under: &Image, depth: f32, samples: u32) -> Scene {
    let texture = |label, format, sample_count, usage| {
        gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            #[cfg(feature = "wgpu")]
            texture_binding_view_dimension: None,
        })
    };
    let color = texture(
        "scene",
        FORMAT,
        1,
        wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
    );
    gpu.queue.write_texture(
        color.as_image_copy(),
        &under.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(WIDTH * 4),
            rows_per_image: None,
        },
        color.size(),
    );
    let far = texture(
        "scene depth",
        wgpu::TextureFormat::Depth32Float,
        samples,
        wgpu::TextureUsages::empty(),
    )
    .create_view(&Default::default());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &far,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(depth),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    }));
    gpu.queue.submit([encoder.finish()]);
    Scene {
        color: color.create_view(&Default::default()),
        depth: far,
    }
}

fn plain(color: [u8; 3]) -> Image {
    let [r, g, b] = color;
    Image {
        width: WIDTH,
        height: HEIGHT,
        pixels: [r, g, b, 255].repeat((WIDTH * HEIGHT) as usize),
    }
}

/// `html` in the scene, where `view` has it.
fn drawn(gpu: &mut Gpu, html: &str, scene: &Scene, view: &WorldView) -> Image {
    drawn_of(gpu, Document::from_html("in-world.html", html), scene, view)
}

fn drawn_of(gpu: &mut Gpu, mut doc: Document, scene: &Scene, view: &WorldView) -> Image {
    let pipelines = pipelines(gpu);
    doc.set_in_world(true);
    let list = doc.frame(VIEW).display_list;
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    let into = WorldScene {
        color: &scene.color,
        depth: &scene.depth,
    };
    gpu.renderer.render_in_world(&mut encoder, pipelines, into, view);
    let image = read(gpu, encoder, scene.color.texture());
    // Two frames that are both empty are alike, so a test that compares them would pass.
    let empty = image.pixels.chunks(4).filter(|p| p[3] == 0).count();
    assert_eq!(
        empty, 0,
        "the scene is opaque, and the GPU left pixels of it empty: it may have stopped"
    );
    image
}

fn read(gpu: &Gpu, mut encoder: wgpu::CommandEncoder, texture: &wgpu::Texture) -> Image {
    let row = (WIDTH * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * HEIGHT),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &staging,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    gpu.queue.submit([encoder.finish()]);
    staging.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
    gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let data = staging.slice(..).get_mapped_range().unwrap();
    let rows = data.chunks(row as usize).flat_map(|r| &r[..WIDTH as usize * 4]);
    Image {
        width: WIDTH,
        height: HEIGHT,
        pixels: rows.copied().collect(),
    }
}

/// `html` drawn as a page over `under`, blended in linear light, or in sRGB for what blurs what's under it: a page in a
/// scene does that in its own colors.
fn flat(html: &str, under: &Image, linear: bool) -> Option<Image> {
    flat_of(Document::from_html("flat.html", html), under, linear)
}

fn flat_of(mut doc: Document, under: &Image, linear: bool) -> Option<Image> {
    let mut gpu = if linear { gpu_linear() } else { gpu() }?;
    let list = doc.frame(VIEW).display_list;
    let texture = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("flat"),
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: if linear { FORMAT } else { FORMAT.remove_srgb_suffix() },
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        #[cfg(feature = "wgpu")]
        texture_binding_view_dimension: None,
    });
    gpu.queue.write_texture(
        texture.as_image_copy(),
        &under.pixels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(WIDTH * 4),
            rows_per_image: None,
        },
        texture.size(),
    );
    gpu.renderer.prepare(&gpu.device, &gpu.queue, &list, doc.engine_mut());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    gpu.renderer
        .render(&mut encoder, &texture.create_view(&Default::default()));
    Some(read(&gpu, encoder, &texture))
}

/// Everything a page draws, some of it off the page. `#panel` is the page: turned with a transform of its own in the page
/// that's compared.
const PAGE: &str = r##"<html><head><style>
    body { margin: 0; width: 480px; height: 360px; perspective: 1000px; font-size: 26px; font-weight: 700; color: #fff }
    #panel { position: relative; width: 480px; height: 360px; background: #1d3557; TRANSFORM transform-style: preserve-3d }
    #panel > * { position: absolute; width: 90px; height: 70px }
    #round { left: 20px; top: 20px; background: linear-gradient(90deg, #e63946, #ffd166); border-radius: 20px 6px }
    #ring { left: 130px; top: 20px; border: 6px solid #a8dadc; box-sizing: border-box; border-radius: 16px }
    #shadow { left: 250px; top: 24px; width: 70px; height: 50px; background: #457b9d; box-shadow: 0 6px 14px #000a }
    #text { left: 350px; top: 20px; width: 120px }
    #cut { left: 20px; top: 110px; background: #2a9d8f; clip-path: polygon(50% 0, 100% 40%, 80% 100%, 20% 100%, 0 40%) }
    #circle { left: 130px; top: 110px; background: #e9c46a; clip-path: circle(30px at 45px 35px) }
    #group { left: 240px; top: 110px; opacity: 0.5; isolation: isolate }
    #group i { position: absolute; width: 50px; height: 40px; background: #e63946 }
    #group i + i { left: 30px; top: 25px; background: #ffd166 }
    #blur { left: 360px; top: 115px; width: 70px; height: 50px; background: #a8dadc; filter: blur(5px) }
    #mask { left: 20px; top: 200px; background: #f4a261; mask: linear-gradient(90deg, #000, transparent) }
    #tint { left: 130px; top: 200px; background: #457b9d; filter: hue-rotate(120deg) }
    #up { left: 250px; top: 200px; background: #e76f51; transform: translateZ(80px) }
    #uptext { left: 350px; top: 205px; width: 120px; transform: translateZ(60px) }
    #upblur { left: 30px; top: 285px; height: 50px; background: #ffd166; filter: blur(4px); transform: translateZ(-90px) }
    #upgroup { left: 140px; top: 285px; height: 50px; opacity: 0.6; isolation: isolate; transform: translateZ(70px) }
    #upgroup i { position: absolute; width: 60px; height: 35px; background: #2a9d8f }
    #upgroup i + i { left: 25px; top: 15px; background: #a8dadc }
    #upcut { left: 250px; top: 285px; height: 50px; background: #a8dadc; transform: translateZ(90px);
        clip-path: polygon(0 0, 100% 20%, 85% 100%, 15% 80%) }
    svg { left: 360px; top: 280px }
</style></head><body><div id="panel">
    <div id="round"></div><div id="ring"></div><div id="shadow"></div><div id="text">Berth</div>
    <div id="cut"></div><div id="circle"></div><div id="group"><i></i><i></i></div><div id="blur"></div>
    <div id="mask"></div><div id="tint"></div><div id="up"></div><div id="uptext">Lifted</div>
    <div id="upblur"></div><div id="upgroup"><i></i><i></i></div><div id="upcut"></div>
    <svg viewBox="0 0 90 60" style="width: 90px; height: 60px"><path d="M5 5C60 0 90 20 80 55L40 40Z" fill="#fc0"/></svg>
</div></body></html>"##;

#[test]
fn head_on_it_is_the_page_drawn_flat() {
    let Some(mut gpu) = gpu() else { return };
    let html = PAGE.replace("TRANSFORM", "");
    let under = plain([20, 20, 20]);
    let there = scene(&gpu, &under, 0.0, 1);
    let found = drawn(&mut gpu, &html, &there, &turned(0.0));
    let expected = flat(&html, &under, true).unwrap();
    // Text and paths are drawn to be sharp from anywhere, not on the pixels a flat page puts them on, and a group lifted off
    // the page is drawn at the page's size and then seen closer up.
    check_linear_within("in-world-head-on", &expected, &found, 1.0, 0.015, Some(0.5));
}

#[test]
fn turned_it_is_the_page_turned_with_css() {
    let Some(mut gpu) = gpu() else { return };
    let under = plain([20, 20, 20]);
    let there = scene(&gpu, &under, 0.0, 1);
    let found = drawn(&mut gpu, &PAGE.replace("TRANSFORM", ""), &there, &turned(35.0));
    let expected = flat(&PAGE.replace("TRANSFORM", "transform: rotateY(35deg);"), &under, true).unwrap();
    check_linear_within("in-world-turned", &expected, &found, 1.0, 0.03, Some(1.0));
}

/// Boxes, gradients, text, paths and groups in clips that are turned another way than they are, some in two such clips.
const CLIPS: &str = r##"<html><head><style>
    body { margin: 0; width: 480px; height: 360px; perspective: 1000px; font-size: 40px; font-weight: 700; color: #fff }
    #panel { position: relative; width: 480px; height: 360px; background: #1d3557; TRANSFORM transform-style: preserve-3d }
    .clip { position: absolute; width: 120px; height: 90px; transform: rotate(-20deg) }
    .clip * { position: absolute; left: -10px; top: 20px; width: 140px; height: 50px; transform: rotate(45deg) }
    #square { left: 25px; top: 30px; overflow: hidden; background: #457b9d }
    #round { left: 180px; top: 30px; overflow: hidden; border-radius: 40px 12px; background: #457b9d }
    #polygon { left: 335px; top: 30px; clip-path: polygon(50% 0, 100% 40%, 80% 100%, 20% 100%, 0 40%); background: #457b9d }
    #curved { left: 25px; top: 200px; clip-path: path("M60 0C130 0 130 90 60 90C-10 90 -10 0 60 0Z"); background: #457b9d }
    #both { left: 180px; top: 200px; overflow: hidden; border-radius: 30px; background: #457b9d }
    #both .inner { left: 10px; top: 0; width: 100px; height: 90px; overflow: hidden; background: #2a9d8f }
    #upright { left: 335px; top: 200px; overflow: hidden; background: #457b9d; transform: translateZ(50px) }
    .fill { background: #e63946 }
    .gradient { background: linear-gradient(90deg, #e63946, #ffd166) }
    .group { background: #ffd166; opacity: 0.6; isolation: isolate }
    .clip .group i { left: 20px; top: 10px; width: 60px; height: 30px; background: #e63946; transform: none }
</style></head><body><div id="panel">
    <div class="clip" id="square"><div class="fill"></div></div>
    <div class="clip" id="round"><div class="gradient"></div></div>
    <div class="clip" id="polygon"><div class="fill">Berth</div></div>
    <div class="clip" id="curved"><div class="gradient"></div></div>
    <div class="clip" id="both"><div class="inner"><div class="fill"></div></div></div>
    <div class="clip" id="upright"><div class="group"><i></i></div></div>
</div></body></html>"##;

/// Each clip cuts where it is, and not where what's in it would have it.
#[test]
fn a_clip_turned_another_way_than_what_is_in_it_cuts_where_it_is() {
    let Some(mut gpu) = gpu() else { return };
    let under = plain([20, 20, 20]);
    for (degrees, transform) in [(0.0, ""), (35.0, "transform: rotateY(35deg);")] {
        let there = scene(&gpu, &under, 0.0, 1);
        let found = drawn(&mut gpu, &CLIPS.replace("TRANSFORM", ""), &there, &turned(degrees));
        let expected = flat(&CLIPS.replace("TRANSFORM", transform), &under, true).unwrap();
        check_linear_within(
            &format!("in-world-clips-{degrees}"),
            &expected,
            &found,
            1.0,
            0.03,
            Some(1.0),
        );
    }
}

/// Emoji 16 px tall in the middle of a page, `times` as big as that.
fn emoji_page(times: f32) -> Document {
    let (size, high) = (16.0 * times, 20.0 * times);
    let html = format!(
        r##"<html><head><style>
        body {{ margin: 0; width: 480px; height: 360px; background: #1d3557 }}
        p {{ position: absolute; margin: 0; left: {}px; top: {}px; white-space: nowrap; font-size: {size}px; line-height: {high}px }}
        </style></head><body><p>😀❤️⚫</p></body></html>"##,
        240.0 - 24.0 * times,
        180.0 - high / 2.0,
    );
    let mut doc = Document::from_html("emoji.html", &html);
    let font = include_bytes!("../../fonts/emoji/Emoji.ttf");
    assert!(doc.add_fallback_font(&FallbackFont::new(font.to_vec())));
    doc
}

/// Seen from nearer, an emoji is what one of that size is on a flat page, and not a small one's picture made bigger.
#[test]
fn an_emoji_is_sharp_up_close() {
    let Some(mut gpu) = gpu() else { return };
    let under = plain([29, 53, 87]);
    for times in [1.0f32, 2.0, 4.0, 8.0] {
        let there = scene(&gpu, &under, 0.0, 1);
        let found = drawn_of(&mut gpu, emoji_page(1.0), &there, &away(0.0, FAR / times));
        let expected = flat_of(emoji_page(times), &under, true).unwrap();
        check_linear_within(
            &format!("in-world-emoji-{times}"),
            &expected,
            &found,
            1.0,
            0.02,
            Some(0.5),
        );
    }
}

/// Far away and from the side, each pixel has all it covers of the emoji there: one that has only a point of it shimmers as
/// the camera moves. What it covers is seen in a view so much closer that it has [`IN_ONE`] pixels a side there.
#[test]
fn an_emoji_far_away_or_from_the_side_is_all_in_its_pixels() {
    const IN_ONE: u32 = 6;
    let Some(mut gpu) = gpu() else { return };
    let light = |v: u8| ((f32::from(v) / 255.0 + 0.055) / 1.055).powf(2.4);
    let html = format!(
        "<html><head><style>body {{ margin: 0; background: #1d3557; font-size: 20px; line-height: 24px }}
        p {{ margin: 0; white-space: nowrap }}</style></head><body>{}</body></html>",
        format!("<p>{}</p>", "😀❤️⚫👍🏽".repeat(5)).repeat(15)
    );
    let under = plain([0; 3]);
    let mut seen = |view: &WorldView| {
        let mut doc = Document::from_html("emoji.html", &html);
        let font = include_bytes!("../../fonts/emoji/Emoji.ttf");
        assert!(doc.add_fallback_font(&FallbackFont::new(font.to_vec())));
        let there = scene(&gpu, &under, 0.0, 1);
        drawn_of(&mut gpu, doc, &there, view)
    };
    let views = [
        (0.0, 3.0, 0.02),
        (0.0, 6.0, 0.03),
        (0.0, 12.0, 0.013),
        (60.0, 1.0, 0.01),
        (75.0, 1.0, 0.012),
        (60.0, 3.0, 0.0115),
    ];
    for (degrees, far, most) in views {
        let (found, closer) = (
            seen(&away(degrees, FAR * far)),
            seen(&zoomed(degrees, FAR * far, IN_ONE as f32)),
        );
        let (wide, high) = (WIDTH / IN_ONE, HEIGHT / IN_ONE);
        let mut off = 0.0;
        for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            let there = found.pixel((WIDTH - wide) / 2 + x, (HEIGHT - high) / 2 + y);
            for k in 0..3 {
                let all = (0..IN_ONE * IN_ONE).map(|i| {
                    let at = closer.pixel(x * IN_ONE + i % IN_ONE, y * IN_ONE + i / IN_ONE);
                    light(at[k])
                });
                off += (light(there[k]) - all.sum::<f32>() / (IN_ONE * IN_ONE) as f32).powi(2);
            }
        }
        let off = (off / (wide * high * 3) as f32).sqrt();
        assert!(off < most, "{degrees} degrees, {far} times as far: {off} off");
    }
}

/// Dashes with flat ends, shorter than the stroke is wide, as a dial's marks are.
#[test]
fn a_dial_has_its_marks() {
    let Some(mut gpu) = gpu() else { return };
    let page = r##"<html><head><style>
        body { margin: 0; width: 480px; height: 360px; perspective: 1000px }
        #panel { width: 480px; height: 360px; background: #1d3557; TRANSFORM transform-style: preserve-3d }
        svg { position: absolute; left: 60px; top: 10px; width: 340px; height: 340px }
        circle { fill: none; stroke-width: 20; stroke: #7be9ff }
        circle + circle { stroke-width: 24; stroke: #03080a }
    </style></head><body><div id="panel"><svg viewBox="0 0 200 200"><g transform="rotate(135 100 100)">
        <circle cx="100" cy="100" r="80" stroke-dasharray="377 503"/>
        <circle cx="100" cy="100" r="80" stroke-dasharray="4 43.1" stroke-dashoffset="2"/>
    </g></svg></div></body></html>"##;
    let under = plain([20, 20, 20]);
    for degrees in [0, 40] {
        let there = scene(&gpu, &under, 0.0, 1);
        let found = drawn(
            &mut gpu,
            &page.replace("TRANSFORM", ""),
            &there,
            &turned(degrees as f32),
        );
        let turn = format!("transform: rotateY({degrees}deg);");
        let expected = flat(&page.replace("TRANSFORM", &turn), &under, true).unwrap();
        // Marks lean a little one way or the other with the lines their ring is cut into, finer here than for a mask.
        check_linear_within(
            &format!("in-world-dial-{degrees}"),
            &expected,
            &found,
            1.0,
            0.015,
            Some(0.5),
        );
    }
}

/// Widgets turned on their page, one of them in a scene of its own.
const TILTED: &str = r##"<html><head><style>
    body { margin: 0; width: 480px; height: 360px; perspective: 1000px }
    #panel { position: relative; width: 480px; height: 360px; background: #1d3557; TRANSFORM transform-style: preserve-3d }
    #panel > * { position: absolute; width: 160px; height: 120px; background: #e63946 }
    #door { left: 30px; top: 30px; transform-origin: 0 50%; transform: rotateY(-50deg) }
    #flap { left: 280px; top: 40px; border-radius: 30px; transform: translateZ(40px) rotateX(35deg) rotateZ(20deg) }
    #box { left: 160px; top: 210px; width: 120px; transform-style: preserve-3d; transform: rotateY(25deg) }
    #box i { position: absolute; left: 10px; top: 10px; width: 80px; height: 60px; background: #ffd166;
        transform: translateZ(50px) }
</style></head><body><div id="panel">
    <div id="door"></div><div id="flap"></div><div id="box"><i></i></div>
</div></body></html>"##;

#[test]
fn a_widget_turned_on_its_page_is_where_it_is_from_any_side() {
    let Some(mut gpu) = gpu() else { return };
    let under = plain([20, 20, 20]);
    for degrees in [0, 30, -40] {
        let there = scene(&gpu, &under, 0.0, 1);
        let view = turned(degrees as f32);
        let found = drawn(&mut gpu, &TILTED.replace("TRANSFORM", ""), &there, &view);
        let turn = format!("transform: rotateY({degrees}deg);");
        let expected = flat(&TILTED.replace("TRANSFORM", &turn), &under, true).unwrap();
        check_linear_within(
            &format!("in-world-tilted-{degrees}"),
            &expected,
            &found,
            1.0,
            0.01,
            Some(0.5),
        );
    }
}

/// Bars down a curved page, one of them off it, are where the circle has them.
#[test]
fn a_curved_page_goes_around_its_reader() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; width: 480px; height: 360px; perspective: 1000px }
        div { position: absolute; top: 0; width: 8px; height: 360px; background: #fff }
        #a { left: 36px } #b { left: 236px } #c { left: 396px; transform: translateZ(60px) }
    </style></head><body><div id="a"></div><div id="b"></div><div id="c"></div></body></html>"##;
    for curve in [90.0f32, -60.0] {
        let there = scene(&gpu, &plain([0; 3]), 0.0, 1);
        let bend = Bend::Y(curve);
        let view = WorldView { bend, ..turned(0.0) };
        let found = drawn(&mut gpu, html, &there, &view);
        let r = SIZE[0] / curve.to_radians();
        for (x, z) in [(40.0f32, 0.0f32), (240.0, 0.0), (400.0, 60.0)] {
            let angle = (x - 240.0) / r;
            let (across, off) = ((r - z) * angle.sin(), r - (r - z) * angle.cos());
            let seen = 240.0 + across * FAR / (FAR - off);
            // The middle of what's lit near there, along the page's middle.
            let lit = (0..WIDTH).map(|x| (x as f32 + 0.5, f32::from(found.pixel(x, 180)[0])));
            let (sum, all) = lit
                .filter(|(at, _)| (at - seen).abs() < 12.0)
                .fold((0.0, 0.0), |(s, a), (at, v)| (s + at * v, a + v));
            assert!(
                all > 500.0 && (sum / all - seen).abs() < 0.3,
                "{curve}: {x} at {} for {seen}",
                sum / all
            );
        }
    }
}

/// The panel that [`turned`] and the like see, in the space `WorldPanel` has, and the way the pixel at (x, y) looks from
/// `far` away, `degrees` to the side.
fn ray(x: u32, y: u32, degrees: f32, far: f32) -> ([f32; 3], [f32; 3]) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (right, down) = (x as f32 + 0.5 - SIZE[0] * 0.5, y as f32 + 0.5 - SIZE[1] * 0.5);
    let seen = |[x, y, z]: [f32; 3]| [x * cos - z * sin, y, x * sin + z * cos];
    (seen([0.0, 0.0, far]), seen([right, -down, -FAR]))
}

/// Each pixel of a page that's one color is lit exactly where a ray through it meets the page, and one of its border where it
/// meets the border: from the front, from the side, and past where a bend hides part of itself.
#[test]
fn a_bent_page_is_drawn_where_a_ray_meets_it() {
    let Some(mut gpu) = gpu() else { return };
    let full = r##"<html><style>body { margin: 0; width: 480px; height: 360px; background: #fff }</style><body></body></html>"##;
    let ring = r##"<html><style>body { margin: 0 }
        div { box-sizing: border-box; width: 480px; height: 360px; border: 30px solid #fff }</style><body><div></div></body></html>"##;
    for way in [Bend::Y(1.0), Bend::X(1.0), Bend::Dome(1.0)] {
        for (degrees, side) in [(50.0, 0.0), (-50.0, 35.0), (170.0, 20.0), (-170.0, 50.0), (3.0, 40.0)] {
            let bend = way.by(degrees);
            let far = FAR * 1.5;
            let view = WorldView {
                bend,
                ..away(side, far)
            };
            let panel = WorldPanel {
                page: SIZE,
                width: SIZE[0],
                bend,
            };
            for (html, border) in [(full, None), (ring, Some(30.0))] {
                let there = scene(&gpu, &plain([0; 3]), 0.0, 1);
                let found = drawn(&mut gpu, html, &there, &view);
                // Whether the pixel's middle sees what's white, and whether it sees the page all but edge on.
                let meets = |x: u32, y: u32| {
                    let (from, along) = ray(x, y, side, far);
                    let Some((point, _)) = panel.trace(from, along) else {
                        return (false, false);
                    };
                    let faces = panel.place(point).1;
                    let [turned, long] = [faces, along].map(|v| (0..3).map(|i| v[i] * along[i]).sum::<f32>());
                    let [x, y] = point;
                    let edge = x.min(y).min(SIZE[0] - x).min(SIZE[1] - y);
                    (border.is_none_or(|b| edge < b), turned > -0.25 * long.sqrt())
                };
                let (mut lit, mut wrong) = (0, Vec::new());
                for y in 2..HEIGHT - 2 {
                    for x in 2..WIDTH - 2 {
                        let here = meets(x, y).0;
                        // Edges cover part of a pixel. On a bend's horizon a pixel sees a long way across the page, so what's
                        // hidden just past it shows in it a little.
                        if (0..25).any(|i| meets(x + i % 5 - 2, y + i / 5 - 2) != (here, false)) {
                            continue;
                        }
                        lit += u32::from(here);
                        let v = found.pixel(x, y)[0];
                        let wants = if here { 255 } else { 0 };
                        if v.abs_diff(wants) >= 2 {
                            wrong.push((x, y, v));
                        }
                    }
                }
                // A corner that's on the horizon is a pixel or two beside it.
                assert!(wrong.len() <= 8, "{bend:?} from {side}, {border:?}: {wrong:?}");
                assert!(lit > 500, "{bend:?} from {side}: {lit} lit");
            }
        }
    }
}

/// Dots on a bent page, one of them off it, are where the math has them, as big as the bend leaves them.
#[test]
fn dots_on_a_bent_page_are_where_they_belong() {
    let Some(mut gpu) = gpu() else { return };
    let dots = [
        [60.0f32, 50.0, 0.0],
        [240.0, 180.0, 0.0],
        [400.0, 300.0, 0.0],
        [100.0, 290.0, 50.0],
        [410.0, 70.0, 50.0],
    ];
    let html: String = dots
        .iter()
        .map(|[x, y, z]| {
            let (x, y) = (x - 10.0, y - 10.0);
            format!("<i style='left: {x}px; top: {y}px; transform: translateZ({z}px)'></i>")
        })
        .collect();
    let html = format!(
        "<html><style>body {{ margin: 0; width: 480px; height: 360px; perspective: 1000px }}
        i {{ position: absolute; width: 20px; height: 20px; border-radius: 10px; background: #fff }}</style><body>{html}</body></html>"
    );
    for way in [Bend::X(1.0), Bend::Dome(1.0)] {
        for (degrees, side) in [(80.0, 0.0), (-60.0, 0.0), (60.0, 30.0), (-60.0, -25.0)] {
            let bend = way.by(degrees);
            let there = scene(&gpu, &plain([0; 3]), 0.0, 1);
            let view = WorldView { bend, ..turned(side) };
            let found = drawn(&mut gpu, &html, &there, &view);
            let panel = WorldPanel {
                page: SIZE,
                width: SIZE[0],
                bend,
            };
            for [x, y, z] in dots {
                // The pixel that a point z off the page is seen at.
                let seen = |point: [f32; 2]| {
                    let (at, faces) = panel.place(point);
                    let p: [f32; 3] = std::array::from_fn(|i| at[i] + faces[i] * z);
                    let row = |r: usize| {
                        let m = view.panel_to_clip.map(|c| c[r]);
                        m[0] * p[0] - m[1] * p[1] + m[2] * p[2] + m[3]
                    };
                    [
                        (row(0) / row(3) + 1.0) * SIZE[0] * 0.5,
                        (1.0 - row(1) / row(3)) * SIZE[1] * 0.5,
                    ]
                };
                let [ax, ay] = seen([x, y]);
                let (mut sum, mut all) = ([0.0; 2], 0.0);
                for py in 0..HEIGHT {
                    for px in 0..WIDTH {
                        let at = [px as f32 + 0.5, py as f32 + 0.5];
                        if (at[0] - ax).hypot(at[1] - ay) < 18.0 {
                            let v = srgb_to_light(found.pixel(px, py)[0]);
                            sum = [sum[0] + at[0] * v, sum[1] + at[1] * v];
                            all += v;
                        }
                    }
                }
                let [fx, fy] = sum.map(|v| v / all);
                assert!(
                    (fx - ax).hypot(fy - ay) < 0.35,
                    "{bend:?} from {side}: the dot at {x}, {y} is at {fx}, {fy} for {ax}, {ay}"
                );
                // Its size, from an outline of points.
                let around: Vec<_> = (0..64)
                    .map(|i| {
                        let (sin, cos) = (i as f32 / 64.0 * std::f32::consts::TAU).sin_cos();
                        seen([x + 10.0 * cos, y + 10.0 * sin])
                    })
                    .collect();
                let area: f32 = (0..64)
                    .map(|i| {
                        let (a, b) = (around[i], around[(i + 1) % 64]);
                        (a[0] * b[1] - a[1] * b[0]) * 0.5
                    })
                    .sum();
                assert!(
                    (all / area.abs() - 1.0).abs() < 0.03,
                    "{bend:?} from {side}: {all} for {area}"
                );
            }
        }
    }
}

/// A page bent about x is one bent about y, turned over its corner: as the page is, letter for letter.
#[test]
fn one_about_x_is_one_about_y_on_its_side() {
    let Some(mut gpu) = gpu() else { return };
    let boxes = [
        [20, 30, 90, 40, 12],
        [200, 60, 120, 150, 30],
        [30, 250, 300, 60, 8],
        [380, 40, 60, 280, 0],
    ];
    let page = |over: bool| {
        let all: String = boxes
            .iter()
            .map(|&[x, y, w, h, r]| {
                // The other way in a page of 360 by 480, which its first 480 pixels across hold the middle of.
                let [x, y, w, h] = if over { [y + 60, x - 60, h, w] } else { [x, y, w, h] };
                format!("<i style='left:{x}px;top:{y}px;width:{w}px;height:{h}px;border-radius:{r}px'></i>")
            })
            .collect();
        format!(
            "<html><style>body {{ margin: 0; width: 480px; height: 360px }}
            i {{ position: absolute; background: #fff }}</style><body>{all}</body></html>"
        )
    };
    // The page's height bends as far as its width does for as many pixels, so that the radius is one.
    let (y, x) = (Bend::Y(80.0), Bend::X(80.0 * SIZE[1] / SIZE[0]));
    let mut draw = |html: &str, bend| {
        let there = scene(&gpu, &plain([0; 3]), 0.0, 1);
        drawn(&mut gpu, html, &there, &WorldView { bend, ..turned(0.0) })
    };
    let (upright, over) = (draw(&page(false), y), draw(&page(true), x));
    let mut worst = 0;
    for v in 4..HEIGHT - 4 {
        for u in 64..WIDTH - 64 {
            let (a, b) = (upright.pixel(u, v)[0], over.pixel(v + 60, u - 60)[0]);
            worst = worst.max(a.abs_diff(b));
        }
    }
    assert!(worst <= 3, "they differ by {worst}");
}

#[test]
fn what_is_in_front_hides_all_but_the_ghost_of_its_text() {
    let Some(mut gpu) = gpu() else { return };
    let html = PAGE.replace("TRANSFORM", "").replace("background: #1d3557;", "");
    let under = plain([20, 20, 20]);
    let count = |image: &Image| image.pixels.chunks(4).filter(|p| p[..3] != [20, 20, 20]).count();
    for samples in [1, 4] {
        // A wall halfway to the page, then one behind it.
        let front = scene(&gpu, &under, NEAR / (FAR * 0.5), samples);
        let mut view = turned(0.0);
        assert_eq!(count(&drawn(&mut gpu, &html, &front, &view)), 0, "{samples} samples");
        let behind = scene(&gpu, &under, NEAR / (FAR * 1.5), samples);
        let all = count(&drawn(&mut gpu, &html, &behind, &view));
        assert!(all > 40_000, "{samples} samples: {all} pixels drawn");
        view.ghost = 0.5;
        let front = scene(&gpu, &under, NEAR / (FAR * 0.5), samples);
        let ghost = drawn(&mut gpu, &html, &front, &view);
        let lit = |x: std::ops::Range<u32>, y: std::ops::Range<u32>| {
            y.flat_map(|y| x.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| ghost.pixel(x, y)[..3] != [20, 20, 20])
                .count()
        };
        assert!(lit(350..470, 20..60) > 200, "{samples} samples: the text's ghost");
        assert_eq!(lit(0..330, 0..360), 0, "{samples} samples: only text has one");
    }
}

/// From behind, a page is its mirror image, as much of it as is asked for: flat, and curved, where it bulges.
#[test]
fn from_behind_it_is_mirrored_or_not_there() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; width: 480px; height: 360px; font-size: 40px; font-weight: 700; color: #fff }
        div { position: absolute; width: 100px; height: 90px; background: #e63946 }
        #a { left: 30px; top: 30px; border-radius: 40px 0 } #b { left: 340px; top: 200px; background: #ffd166 }
        p { position: absolute; margin: 0; left: 160px; top: 140px }
    </style></head><body><div id="a"></div><div id="b"></div><p>Berth</p></body></html>"##;
    let under = plain([20, 20, 20]);
    for bend in [
        Bend::FLAT,
        Bend::Y(60.0),
        Bend::Y(-60.0),
        Bend::X(60.0),
        Bend::X(-60.0),
        Bend::Dome(60.0),
        Bend::Dome(-60.0),
    ] {
        let there = scene(&gpu, &under, 0.0, 1);
        let mut view = WorldView { bend, ..turned(180.0) };
        let none = drawn(&mut gpu, html, &there, &view);
        assert!(none.pixels == under.pixels, "{bend:?}: nothing shows from behind");
        view.behind = 1.0;
        let found = drawn(&mut gpu, html, &there, &view);
        let there = scene(&gpu, &under, 0.0, 1);
        let view = WorldView {
            bend: bend.by(-bend.degrees()),
            ..turned(0.0)
        };
        let mut expected = drawn(&mut gpu, html, &there, &view);
        for row in expected.pixels.chunks_mut(WIDTH as usize * 4) {
            row.as_chunks_mut::<4>().0.reverse();
        }
        check_linear_within(
            &format!("in-world-behind-{bend:?}"),
            &expected,
            &found,
            1.0,
            0.002,
            Some(0.5),
        );
    }
}

/// What goes past the page's edge is cut there, lifted or not, as it is in a window.
#[test]
fn a_page_is_cut_at_its_edge() {
    let Some(mut gpu) = gpu() else { return };
    let html = r##"<html><head><style>
        body { margin: 0; width: 480px; height: 360px; perspective: 1000px }
        div { position: absolute; width: 200px; height: 90px; background: #e63946 }
        #a { left: -100px; top: 40px } #b { left: 380px; top: 40px; transform: translateZ(80px) }
        #c { left: 140px; top: 300px; box-shadow: 0 0 30px #fff }
    </style></head><body><div id="a"></div><div id="b"></div><div id="c"></div></body></html>"##;
    let under = plain([20, 20, 20]);
    let there = scene(&gpu, &under, 0.0, 1);
    // Twice as far away the panel is the middle half of the view.
    let found = drawn(&mut gpu, html, &there, &away(0.0, FAR * 2.0));
    let lit = |x: u32, y: u32| found.pixel(x, y)[..3] != [20, 20, 20];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            // The lifted one's edge is nearer, so it's a little farther out.
            let out = !(119..365).contains(&x) || !(89..271).contains(&y);
            assert!(!(out && lit(x, y)), "({x}, {y}) is off the page");
        }
    }
    assert!(
        lit(122, 120) && lit(357, 130) && lit(240, 268),
        "what's on the page is there"
    );
}

#[test]
fn a_pointer_has_its_mark() {
    let Some(mut gpu) = gpu() else { return };
    let under = plain([20, 20, 20]);
    for (pressed, ring) in [(false, 11), (true, 7)] {
        let there = scene(&gpu, &under, 0.0, 1);
        let mut view = turned(0.0);
        view.pointer = Some(WorldPointer {
            at: [200.0, 100.0],
            pressed,
            color: [0.0, 1.0, 0.0, 1.0],
        });
        let found = drawn(&mut gpu, "<body></body>", &there, &view);
        let at = |x: u32, y: u32| <[u8; 3]>::try_from(&found.pixel(x, y)[..3]).unwrap();
        for (x, y) in [(200, 100), (200 + ring, 100), (200, 100 - ring)] {
            let [r, g, b] = at(x, y);
            assert!(
                r < 3 && g > 252 && b < 3,
                "({x}, {y}) of the mark, pressed {pressed}: {:?}",
                at(x, y)
            );
        }
        for (x, y) in [(204, 100), (200, 96), (200 + ring + 4, 100)] {
            assert_eq!(at(x, y), [20, 20, 20], "({x}, {y}) beside it, pressed {pressed}");
        }
    }
}

/// What reads what's under it: glass, turned glass off the page, and blend modes.
const GLASS: &str = r##"<html><head><style>
    body { margin: 0; width: 480px; height: 360px; perspective: 1000px }
    #panel { position: relative; width: 480px; height: 360px; TRANSFORM transform-style: preserve-3d }
    #panel > * { position: absolute; width: 180px; height: 120px }
    #glass { left: 40px; top: 40px; backdrop-filter: blur(8px) }
    #gray { left: 260px; top: 40px; backdrop-filter: grayscale(1); border-radius: 30px }
    #up { left: 40px; top: 200px; backdrop-filter: blur(6px) brightness(1.4); transform: translateZ(90px) }
    #multiply { left: 260px; top: 200px; background: #e9c46a; mix-blend-mode: multiply }
</style></head><body><div id="panel">
    <div id="glass"></div><div id="gray"></div><div id="up"></div><div id="multiply"></div>
</div></body></html>"##;

#[test]
fn glass_shows_the_scene_behind_it() {
    let Some(mut gpu) = gpu() else { return };
    // Squares of two colors, wide enough that their blurred edges are most of what's under the glass.
    let mut under = plain([0; 3]);
    for (i, p) in under.pixels.chunks_mut(4).enumerate() {
        let (x, y) = (i as u32 % WIDTH / 24, i as u32 / WIDTH / 24);
        p[..3].copy_from_slice(match (x + y) % 2 {
            0 => &[230, 57, 70],
            _ => &[168, 218, 220],
        });
    }
    let there = scene(&gpu, &under, 0.0, 1);
    let found = drawn(&mut gpu, &GLASS.replace("TRANSFORM", ""), &there, &turned(0.0));
    let expected = flat(&GLASS.replace("TRANSFORM", ""), &under, false).unwrap();
    check_within("in-world-glass", &expected, &found, 1.0, 0.005, Some(1.0));
    // Turned, a page alone has nothing under what's turned with it, so this looks at the pixels themselves.
    let there = scene(&gpu, &under, 0.0, 1);
    let found = drawn(&mut gpu, &GLASS.replace("TRANSFORM", ""), &there, &turned(-30.0));
    let near = |a: [f32; 3], b: [f32; 3], by: f32| a.iter().zip(b).all(|(a, b)| (a - b).abs() <= by);
    let at = |image: &Image, x: u32, y: u32| {
        let p = image.pixel(x, y);
        [p[0], p[1], p[2]].map(f32::from)
    };
    let mut looked = 0;
    for (x, y) in (60..150).flat_map(|y| (275..420).map(move |x| (x, y))) {
        // In the middle of a square: the seams are a little soft, seen through the page's pixels.
        if !(3..21).contains(&(x % 24)) || !(3..21).contains(&(y % 24)) {
            continue;
        }
        let [r, g, b] = at(&under, x, y);
        let gray = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        assert!(
            near(at(&found, x, y), [gray; 3], 3.0),
            "gray at ({x}, {y}): {:?}",
            at(&found, x, y)
        );
        let blend = at(&found, x, y + 160);
        let [r, g, b] = at(&under, x, y + 160);
        let seam = !(3..21).contains(&((y + 160) % 24));
        let product = [r * 233.0 / 255.0, g * 196.0 / 255.0, b * 106.0 / 255.0];
        assert!(
            seam || near(blend, product, 3.0),
            "multiplied at ({x}, {}): {blend:?}",
            y + 160
        );
        looked += 1;
    }
    assert!(looked > 5000, "{looked}");
    // Blurred, there's less between one square and the next.
    let across: Vec<f32> = (100..200).map(|x| at(&found, x, 100)[0]).collect();
    let most = across.iter().fold(0.0f32, |a, &b| a.max(b));
    let least = across.iter().fold(255.0f32, |a, &b| a.min(b));
    assert!(most - least < 45.0, "from {least} to {most} under the glass");
}

/// How much light an sRGB value is, from 0 to 1.
fn srgb_to_light(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
