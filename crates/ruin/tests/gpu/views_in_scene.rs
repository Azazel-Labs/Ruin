//! 3D views laid over a game's scene (`Renderer::set_view3d_depth`), as a level editor's handles are: what the scene's depth
//! hides fades, where it hides it, and what's on top doesn't.
//!
//! Without a GPU the tests say so and pass.

use ruin::Change;
use ruin::Image;
use ruin::document::view3d::{Camera, Color, Draw3d, World};
use ruin::document::{Document, Viewport};
use ruin::gpu::{ViewDepth, wgpu};
use ruin::render::SceneDepth;

use crate::common::*;

const PAGE: &str = r#"<html><head><style>
body { margin: 0; background: #000 }
#v { width: 200px; height: 100px }
</style></head><body><div id="v"></div></body></html>"#;

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 100.0,
    auto_height: false,
};

const NEAR: f32 = 1.0;

/// A page that's one view, 20 units across and 10 high where its camera, 10 away, looks.
fn page(draw: impl FnMut(&mut Draw3d<'_>)) -> Document {
    let mut doc = Document::from_html("views-in-scene.html", PAGE);
    doc.update(VIEW);
    let node = doc.element_by_id("v").unwrap();
    let camera = Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]);
    doc.set_camera3d(node, camera.fov_deg(2.0 * 0.5f32.atan().to_degrees()).near(NEAR));
    doc.draw3d(node, draw);
    doc
}

/// A white bar across the view, 10 away.
fn bar(d: &mut Draw3d<'_>) {
    d.fill(Color::WHITE).disc([0.0; 3], World(9.0)).facing_camera();
}

fn draw(gpu: &mut Gpu, doc: &mut Document) -> Image {
    let list = doc.frame(VIEW).display_list;
    gpu.renderer
        .render_image(&gpu.device, &gpu.queue, &list, doc.engine_mut())
}

/// The red of the pixel at `x`, `y`.
fn at(image: &Image, x: u32, y: u32) -> u8 {
    image.pixels[((y * image.width + x) * 4) as usize]
}

fn near(got: u8, want: u8) -> bool {
    got.abs_diff(want) <= 2
}

fn depth_texture(
    gpu: &Gpu,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("game depth"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        #[cfg(feature = "wgpu")]
        texture_binding_view_dimension: None,
    })
}

/// A depth texture at half the page's size and in a corner of a bigger one: a wall 5 away in its left half, where the view
/// is, and the sky in its right.
fn half_wall(gpu: &Gpu) -> (wgpu::TextureView, SceneDepth) {
    let (width, height) = (120u32, 60u32);
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST;
    let texture = depth_texture(gpu, (width, height), wgpu::TextureFormat::Depth16Unorm, 1, usage);
    let wall = (NEAR / 5.0 * 65535.0) as u16;
    let texels: Vec<u8> = (0..width * height)
        .flat_map(|i| if i % width < 7 + 50 { wall } else { 0 }.to_le_bytes())
        .collect();
    gpu.queue.write_texture(
        texture.as_image_copy(),
        &texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(width * 2),
            rows_per_image: None,
        },
        texture.size(),
    );
    let scene = SceneDepth::reversed([7.0, 5.0, 100.0, 50.0], NEAR);
    (texture.create_view(&Default::default()), scene)
}

/// A depth texture of `samples` a pixel that's a wall `away`.
fn wall(gpu: &Gpu, away: f32, samples: u32) -> wgpu::TextureView {
    let usage = wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT;
    let view = depth_texture(gpu, (200, 100), wgpu::TextureFormat::Depth32Float, samples, usage)
        .create_view(&Default::default());
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(NEAR / away),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    }));
    gpu.queue.submit([encoder.finish()]);
    view
}

fn whole() -> [f32; 4] {
    [0.0, 0.0, 200.0, 100.0]
}

/// Whether this adapter reads a scene's depth: OpenGL can't.
fn lays(gpu: &mut Gpu, key: u64, given: ViewDepth) -> bool {
    let laid = gpu.renderer.set_view3d_depth(&gpu.queue, key, Some(given));
    if let Change::Failed(why) = laid {
        eprintln!("skipping: {why}");
    }
    !laid.failed()
}

#[test]
fn a_scene_hides_whats_behind_it_where_it_is() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page(bar);
    let key = doc.view3d_key(doc.element_by_id("v").unwrap());
    let image = draw(&mut gpu, &mut doc);
    assert_eq!((at(&image, 90, 50), at(&image, 110, 50)), (255, 255), "over no scene");

    let (depth, scene) = half_wall(&gpu);
    let hidden = 0.25;
    if !lays(&mut gpu, key, ViewDepth { depth, scene, hidden }) {
        return;
    }
    let image = draw(&mut gpu, &mut doc);
    for y in [20, 50, 80] {
        for x in [60, 97] {
            assert!(near(at(&image, x, y), 64), "hidden at {x} {y}: {}", at(&image, x, y));
        }
        for x in [103, 140] {
            assert_eq!(at(&image, x, y), 255, "before the sky at {x} {y}");
        }
    }
    // Over no scene again.
    gpu.renderer.set_view3d_depth(&gpu.queue, key, None).unwrap();
    let image = draw(&mut gpu, &mut doc);
    assert_eq!((at(&image, 90, 50), at(&image, 110, 50)), (255, 255), "over none again");
}

#[test]
fn a_scene_is_read_with_any_samples_and_each_frame() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page(|d| {
        bar(d);
        // A solid as far as the bar, and a disc on top.
        d.no_stroke().sphere([-9.5, -4.0, 0.0], World(0.5));
        d.on_top().disc([9.5, 4.0, 0.0], World(0.5)).facing_camera();
    });
    let key = doc.view3d_key(doc.element_by_id("v").unwrap());
    for samples in [1, 4] {
        for (away, hidden, want) in [(5.0, 0.0, 0), (20.0, 0.0, 255), (5.0, 0.5, 128), (10.0, 0.0, 255)] {
            let given = ViewDepth {
                depth: wall(&gpu, away, samples),
                scene: SceneDepth::reversed(whole(), NEAR),
                hidden,
            };
            if !lays(&mut gpu, key, given) {
                return;
            }
            let image = draw(&mut gpu, &mut doc);
            let what = format!("a wall {away} away with {samples} samples, {hidden} showing");
            assert!(near(at(&image, 100, 50), want), "{what}: {}", at(&image, 100, 50));
            assert_eq!(at(&image, 5, 90) > 0, want > 0, "{what}: a solid");
            assert_eq!(at(&image, 195, 10), 255, "{what}: on top");
        }
    }
    // The view changes with the scene under it as it was.
    let node = doc.element_by_id("v").unwrap();
    doc.draw3d(node, |d| {
        d.fill(Color::WHITE).disc([0.0, 0.0, 6.0], World(1.0)).facing_camera();
    });
    let given = ViewDepth {
        depth: wall(&gpu, 5.0, 1),
        scene: SceneDepth::reversed(whole(), NEAR),
        hidden: 0.0,
    };
    assert!(lays(&mut gpu, key, given));
    let image = draw(&mut gpu, &mut doc);
    assert_eq!(
        (at(&image, 100, 50), at(&image, 20, 50)),
        (255, 0),
        "moved before the wall"
    );
}

/// An orthographic game camera's depth goes evenly from its near plane to its far one, either way round.
#[test]
fn an_orthographic_scene_hides_whats_behind_it() {
    let Some(mut gpu) = gpu() else { return };
    let mut doc = page(bar);
    let node = doc.element_by_id("v").unwrap();
    let camera = Camera::look_at([0.0, 0.0, 10.0], [0.0; 3]).orthographic(10.0);
    doc.set_camera3d(node, camera.near(NEAR));
    let key = doc.view3d_key(node);
    // `wall` clears to `NEAR / away`: a depth of a quarter or three quarters, of 1 to 21 units, is 6 or 16 away.
    for (at_0, at_1) in [(21.0, 1.0), (1.0, 21.0)] {
        for (depth, away) in [(0.25, 0.25 * (at_1 - at_0) + at_0), (0.75, 0.75 * (at_1 - at_0) + at_0)] {
            let given = ViewDepth {
                depth: wall(&gpu, NEAR / depth, 1),
                scene: SceneDepth::orthographic(whole(), at_0, at_1),
                hidden: 0.0,
            };
            if !lays(&mut gpu, key, given) {
                return;
            }
            let image = draw(&mut gpu, &mut doc);
            let want = if away < 10.0 { 0 } else { 255 };
            assert_eq!(at(&image, 100, 50), want, "a wall {away} away, 0 at {at_0}");
        }
    }
    // A flat shape on the wall shows.
    let given = ViewDepth {
        depth: wall(&gpu, NEAR / 0.55, 1),
        scene: SceneDepth::orthographic(whole(), 21.0, 1.0),
        hidden: 0.0,
    };
    assert!(lays(&mut gpu, key, given));
    let image = draw(&mut gpu, &mut doc);
    assert_eq!(at(&image, 100, 50), 255, "on the wall");
}

#[test]
fn a_texture_that_isnt_a_depth_is_refused() {
    let Some(mut gpu) = gpu() else { return };
    let usage = wgpu::TextureUsages::TEXTURE_BINDING;
    for (format, usage) in [
        (wgpu::TextureFormat::R32Float, usage),
        (
            wgpu::TextureFormat::Depth32Float,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ),
    ] {
        let texture = depth_texture(&gpu, (4, 4), format, 1, usage);
        let given = ViewDepth {
            depth: texture.create_view(&Default::default()),
            scene: SceneDepth::reversed(whole(), NEAR),
            hidden: 0.0,
        };
        assert!(gpu.renderer.set_view3d_depth(&gpu.queue, 1, Some(given)).failed());
    }
}
