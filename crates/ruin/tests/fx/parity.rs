//! The GPU draws what the CPU reference draws: every kind of shape, with each option, within a step of 8 bits where
//! blending doesn't round, and within what rounding each layer adds where it does.

use ruin::fx::cpu::{self, Placement};
use ruin::fx::gpu::FxRenderer;
use ruin::fx::lightning::{Bolt, Crackle, bolt, crackle};
use ruin::fx::{Cap, Fill, Fx, Polyline, Stroke};
use ruin::gpu::{headless_device, wgpu};
use ruin::layout::RRect;
use ruin::layout::Rect;
use ruin::style::values::Color;

const SIZE: (u32, u32) = (200, 140);

/// How far the GPU may be from the CPU before any blending rounds, in 8-bit steps: how each draws the shapes.
const DRAWN: f32 = 0.5;

fn scene() -> Fx {
    let mut fx = Fx::new();
    let red = Color::rgba(0.9, 0.2, 0.1, 1.0);
    let blue = Color::rgba(0.1, 0.4, 1.0, 0.8);
    let gold = Color::rgba(1.0, 0.8, 0.2, 1.0);
    fx.line([10.0, 10.0], [70.0, 30.0], &Stroke::new(5.0, red));
    fx.line([10.0, 40.0], [70.0, 44.0], &Stroke::new(0.3, gold));
    fx.line(
        [10.0, 52.0],
        [70.0, 52.0],
        &Stroke::new(3.0, blue).cap(Cap::Butt).dash(6.0, 3.0).phase(1.5),
    );
    fx.polyline(
        &[[80.0, 10.0], [110.0, 40.0], [130.0, 12.0], [150.0, 38.0]],
        Polyline::Open,
        &Stroke::new(6.0, blue).gradient(gold),
    );
    fx.polyline_widths(
        &[[160.0, 10.0], [190.0, 30.0], [170.0, 55.0]],
        &[1.0, 6.0, 2.0],
        Polyline::Closed,
        &Stroke::new(3.0, red).cap(Cap::Square),
    );
    fx.disc([25.0, 80.0], 12.0, &Fill::new(red).gradient(gold).feather(1.5));
    fx.ring([60.0, 80.0], 11.0, &Stroke::new(3.0, blue).glow(6.0, 0.8));
    fx.arc([100.0, 80.0], 13.0, 0.5, 3.5, &Stroke::new(4.0, gold).cap(Cap::Round));
    fx.pie([140.0, 80.0], 14.0, -1.0, 2.0, &Fill::new(blue));
    fx.rect([165.0, 66.0], [28.0, 26.0], 6.0, &Fill::new(gold).glow(5.0, 0.6));
    fx.rect_stroke([12.0, 104.0], [60.0, 28.0], 8.0, &Stroke::new(2.5, red).dash(5.0, 4.0));
    bolt(&mut fx, [90.0, 110.0], [190.0, 125.0], 3, &Bolt::default());
    let button = RRect::new(
        Rect {
            x: 95.0,
            y: 100.0,
            w: 60.0,
            h: 24.0,
        },
        [6.0; 4],
    );
    crackle(&mut fx, &button, 0.42, 11, &Crackle::default());
    fx
}

#[test]
fn the_gpu_draws_what_the_cpu_draws() {
    let Some((device, queue)) = headless_device() else {
        eprintln!("no GPU adapter: skipped");
        return;
    };
    let fx = scene();
    let background = Color::rgba(0.08, 0.09, 0.12, 1.0);
    for at in [
        Placement::default(),
        Placement {
            offset: [7.25, -3.5],
            scale: 0.75,
        },
    ] {
        let want = cpu::render(&fx, SIZE, at, background);
        let mut renderer = FxRenderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
        let clear = wgpu::Color {
            r: f64::from(background.r),
            g: f64::from(background.g),
            b: f64::from(background.b),
            a: 1.0,
        };
        let got = renderer.capture(&device, &queue, &fx, SIZE, at, clear);
        assert_eq!((got.width, got.height), (want.width, want.height));
        // What the layers blend to with nothing rounded between them, and how many there are at each pixel.
        let mut exact = vec![[background.r, background.g, background.b, 1.0]; want.pixels.len() / 4];
        let mut layers = vec![0u8; exact.len()];
        cpu::each_pixel(&fx, at, [0, 0, SIZE.0, SIZE.1], |x, y, c| {
            let i = (y * SIZE.0 + x) as usize;
            exact[i] = std::array::from_fn(|k| c[k] + exact[i][k] * (1.0 - c[3]));
            layers[i] += 1;
        });
        let floats = drawn_in_floats((&device, &queue), &fx, at, clear);
        let mut wrong = Vec::new();
        for i in 0..exact.len() {
            // An 8-bit target rounds after each layer, by up to half a step, and the CPU once at the end. One of half
            // floats rounds by up to the gap between two of them, the closer to nothing the smaller.
            let allowed = 1 + layers[i] / 2;
            for k in 0..4 {
                let (g, w) = (got.pixels[4 * i + k], want.pixels[4 * i + k]);
                let (f, e) = (floats[i][k] * 255.0, exact[i][k] * 255.0);
                if (f - e).abs() > DRAWN + f32::from(layers[i]) * 255.0 * half_gap(exact[i][k])
                    || g.abs_diff(w) > allowed
                {
                    let (x, y) = (i as u32 % SIZE.0, i as u32 / SIZE.0);
                    wrong.push(format!(
                        "({x}, {y}) channel {k}, {} layers: in floats gpu {f} cpu {e}; in 8 bits gpu {g} cpu {w}",
                        layers[i]
                    ));
                }
            }
        }
        assert!(
            wrong.is_empty(),
            "{} channels differ at {at:?}, such as:\n{}",
            wrong.len(),
            wrong[..wrong.len().min(5)].join("\n")
        );
    }
}

/// `fx` on the GPU in a target of half floats, which blending rounds far less than 8 bits: premultiplied RGBA.
fn drawn_in_floats(
    (device, queue): (&wgpu::Device, &wgpu::Queue),
    fx: &Fx,
    at: Placement,
    clear: wgpu::Color,
) -> Vec<[f32; 4]> {
    let format = wgpu::TextureFormat::Rgba16Float;
    let extent = wgpu::Extent3d {
        width: SIZE.0,
        height: SIZE.1,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fx parity"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut renderer = FxRenderer::new(device, format);
    renderer.prepare(device, queue, fx, SIZE, at);
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("fx parity"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        renderer.draw(&mut pass);
    }
    let row = (SIZE.0 * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("fx parity readback"),
        size: u64::from(row * SIZE.1),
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
                rows_per_image: Some(SIZE.1),
            },
        },
        extent,
    );
    queue.submit([encoder.finish()]);
    staging.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("mapped"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU finishes");
    let bytes = staging.slice(..).get_mapped_range().expect("mapped");
    let mut pixels = Vec::new();
    for line in bytes.chunks_exact(row as usize) {
        for p in line[..SIZE.0 as usize * 8].as_chunks::<8>().0 {
            pixels.push(std::array::from_fn(|k| {
                half(u16::from_le_bytes([p[2 * k], p[2 * k + 1]]))
            }));
        }
    }
    pixels
}

/// A half float's value, for those a color has: none negative, infinite or not a number.
fn half(bits: u16) -> f32 {
    let (exponent, mantissa) = (i32::from(bits >> 10), f32::from(bits & 0x3ff));
    match exponent {
        0 => mantissa * 2f32.powi(-24),
        e => (1.0 + mantissa / 1024.0) * 2f32.powi(e - 15),
    }
}

/// How far apart half floats are about `v`.
fn half_gap(v: f32) -> f32 {
    2f32.powi(v.max(1e-4).log2().floor() as i32 - 10)
}
