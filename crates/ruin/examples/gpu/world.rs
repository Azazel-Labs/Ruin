//! A page as a panel in a 3D scene, drawn straight into the scene's frame (docs/world.md): curved around whoever reads it,
//! its price tag standing off it, and a pillar in front that hides part of it, but for the ghost of its text.
//!
//! `cargo run -p ruin --features wgpu --example gpu_world` writes `world.png` to the current directory. After `--` it takes
//! a page of your own (`--page shop.html --css 1280x760`), `--size 3840x2160`, `--far 2` for how many meters away the
//! camera is, `--turn 30` for how far to the side, in degrees, and `--rise 1` for how much higher, in meters, `--bend y:50`, `x:50` or
//! `dome:50` for another bend than the page has, `--behind 0.3` to see the page from behind too, `--scan-lines 0.3`, and `--time`, which says how
//! long the GPU takes over the page.

use ruin::document::{Document, Viewport};
use ruin::gpu::{Renderer, WorldPipelines, WorldScene, headless_device, wgpu};
use ruin::render::{Bend, SceneDepth, WorldView};

const PAGE: &str = r#"<html><head><style>
:root { -ruin-host-bend: y 50deg }
body { margin: 0; height: 100vh; perspective: 1000px; font: 600 26px inter; color: #a9f0ff }
main { position: absolute; inset: 12px; display: flex; flex-direction: column; gap: 14px; padding: 30px;
       background: #06202ac0; border: 3px solid #6fdff080; border-radius: 28px; transform-style: preserve-3d }
h1 { margin: 0 0 10px; font-size: 54px; color: #fff; transform: translateZ(40px) }
.row { display: flex; justify-content: space-between; padding: 18px 24px; background: #0c3a48c0; border-radius: 14px }
.row.on { background: #a9f0ff; color: #06303c; transform: translateZ(26px) }
b { color: #ffc861 } .on b { color: #7a4c00 }
</style></head><body><main><h1>Harbor supplies</h1>
<div class="row"><span>Rope, thirty fathoms</span><b>12</b></div>
<div class="row on"><span>Storm lantern</span><b>45</b></div>
<div class="row"><span>Salted plums</span><b>3</b></div>
<div class="row"><span>A very small anchor</span><b>80</b></div></main></body></html>"#;

/// The game's own scene: a floor in squares and two pillars, found along each pixel's ray, and how far away they are.
const SCENE: &str = r"
struct Camera { eye: vec4<f32>, right: vec4<f32>, up: vec4<f32>, ahead: vec4<f32> }
@group(0) @binding(0) var<uniform> camera: Camera;
struct Out { @builtin(position) at: vec4<f32>, @location(0) p: vec2<f32> }
struct Seen { @location(0) color: vec4<f32>, @builtin(frag_depth) depth: f32 }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let p = vec2(f32((i << 1u) & 2u), f32(i & 2u)) * 2.0 - 1.0;
    return Out(vec4(p, 0.0, 1.0), p);
}
@fragment fn fs(v: Out) -> Seen {
    let eye = camera.eye.xyz;
    let ray = camera.ahead.xyz + camera.right.xyz * v.p.x + camera.up.xyz * v.p.y;
    var color = vec3(0.012, 0.016, 0.024);
    var far = 1e6;
    if ray.y < 0.0 {
        far = -eye.y / ray.y;
        let on = eye.xz + ray.xz * far;
        let odd = (floor(on.x * 2.0) + floor(on.y * 2.0)) % 2.0;
        color = mix(vec3(0.05), vec3(0.085), abs(odd)) * exp(-0.12 * far) + color;
    }
    for (var i = 0; i < 2; i++) {
        let middle = select(vec3(-1.5, 1.5, -0.9), vec3(0.62, 1.5, 0.75), i == 1);
        let half = vec3(0.07, 1.5, 0.07);
        let a = (middle - half - eye) / ray;
        let b = (middle + half - eye) / ray;
        let near = max(max(min(a.x, b.x), min(a.y, b.y)), min(a.z, b.z));
        let out = min(min(max(a.x, b.x), max(a.y, b.y)), max(a.z, b.z));
        if near < out && near > 0.0 && near < far {
            far = near;
            color = vec3(0.16, 0.11, 0.08) * select(1.0, 0.45, near == min(a.x, b.x));
        }
    }
    return Seen(vec4(color, 1.0), camera.eye.w / far);
}
";

/// How near the camera sees, in the scene's units, which are meters.
const NEAR: f32 = 0.05;
/// How wide the panel is.
const WIDTH: f32 = 1.9;

type Vec3 = [f32; 3];

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: Vec3) -> Vec3 {
    a.map(|v| v / dot(a, a).sqrt())
}

/// Where the camera is and what it sees: the ways right, up and ahead, and how wide its view is at a distance of 1.
struct Camera {
    eye: Vec3,
    right: Vec3,
    up: Vec3,
    ahead: Vec3,
    reach: [f32; 2],
}

impl Camera {
    /// From `far` meters away, `degrees` to the side of the panel's middle.
    fn new(degrees: f32, far: f32, rise: f32, size: [f32; 2]) -> Camera {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let (at, eye) = ([0.0, 1.55, 0.0], [far * sin, 1.65 + rise, far * cos]);
        let ahead = unit([at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]]);
        let right = unit(cross(ahead, [0.0, 1.0, 0.0]));
        let tall = 0.42;
        Camera {
            eye,
            right,
            up: cross(right, ahead),
            ahead,
            reach: [tall * size[0] / size[1], tall],
        }
    }

    /// From a page of `page` pixels, its middle at (0, 1.55, 0) and facing along z, to clip space, whose depth is 1 at the
    /// near plane and 0 far away. A panel's y goes down.
    fn panel_to_clip(&self, page: [f32; 2]) -> [[f32; 4]; 4] {
        let unit = WIDTH / page[0];
        let from = [0.0 - self.eye[0], 1.55 - self.eye[1], 0.0 - self.eye[2]];
        let clip = |v: Vec3, z: f32| {
            [
                dot(self.right, v) / self.reach[0],
                dot(self.up, v) / self.reach[1],
                z,
                dot(self.ahead, v),
            ]
        };
        [
            clip([unit, 0.0, 0.0], 0.0),
            clip([0.0, -unit, 0.0], 0.0),
            clip([0.0, 0.0, unit], 0.0),
            clip(from, NEAR),
        ]
    }

    /// What the scene's shader reads.
    fn uniform(&self) -> [f32; 16] {
        let row = |v: Vec3, by: f32, w: f32| [v[0] * by, v[1] * by, v[2] * by, w];
        let rows = [
            row(self.eye, 1.0, NEAR),
            row(self.right, self.reach[0], 0.0),
            row(self.up, self.reach[1], 0.0),
            row(self.ahead, 1.0, 0.0),
        ];
        std::array::from_fn(|i| rows[i / 4][i % 4])
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |name: &str| Some(args[args.iter().position(|a| a == name)? + 1..].first()?.as_str());
    let size = |name: &str, or: [u32; 2]| {
        let given = after(name).and_then(|v| v.split_once('x'));
        given.map_or(or, |(w, h)| [w, h].map(|v| v.parse().expect("a size such as 1280x720")))
    };
    let [width, height] = size("--size", [1280, 720]);
    let page = size("--css", [900, 560]).map(|v| v as f32);
    let number = |name: &str, or: f32| after(name).map_or(or, |v| v.parse().expect("a number"));
    let turn = number("--turn", 28.0);
    let Some((device, queue)) = headless_device() else {
        eprintln!("no GPU adapter");
        return;
    };

    // The page knows it's in a scene, so that what stands off it keeps its distance.
    let mut doc = match after("--page") {
        Some(path) => Document::open(path).expect("the page opens"),
        None => Document::from_html("world.html", PAGE),
    };
    for d in doc.diagnostics() {
        eprintln!("{}", d.message);
    }
    doc.set_in_world(true);
    let list = doc
        .frame(Viewport {
            width: page[0],
            height: page[1],
            auto_height: false,
        })
        .display_list;
    let mut renderer = Renderer::new(&device, wgpu::TextureFormat::Rgba8Unorm);
    renderer.prepare(&device, &queue, &list, doc.engine_mut());

    // The scene's frame, in linear light. A game's is a float format, that its bloom and tonemapper follow.
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let texture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    };
    let color = texture(format, wgpu::TextureUsages::COPY_SRC);
    let depth = texture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty());
    let (frame, far) = (
        color.create_view(&Default::default()),
        depth.create_view(&Default::default()),
    );
    let camera = Camera::new(
        turn,
        number("--far", 2.1),
        number("--rise", 0.0),
        [width as f32, height as f32],
    );
    let port = [0.0, 0.0, width as f32, height as f32];
    let bend = match after("--bend").and_then(|b| b.split_once(':')) {
        Some((way, degrees)) => {
            let degrees = degrees.parse().expect("degrees");
            Some(match way {
                "x" => Bend::X(degrees),
                "dome" => Bend::Dome(degrees),
                _ => Bend::Y(degrees),
            })
        }
        None => doc.host_bend(),
    };
    let view = WorldView {
        bend: bend.unwrap_or_default(),
        near: NEAR,
        ghost: 0.3,
        behind: number("--behind", 0.0),
        scan_lines: number("--scan-lines", 0.0),
        ..WorldView::new(camera.panel_to_clip(page), port, page, SceneDepth::reversed(port, NEAR))
    };

    let pipelines = WorldPipelines::new(&renderer, format);
    pipelines.compile_all();
    let mut scene = Scene::new(&device, format, &camera);
    let mut encoder = device.create_command_encoder(&Default::default());
    scene.draw(&mut encoder, &frame, &far);
    let into = WorldScene {
        color: &frame,
        depth: &far,
    };
    renderer.render_in_world(&mut encoder, &pipelines, into, &view);
    let pixels = read(&device, &queue, encoder, &color);
    save("world.png", width, height, &pixels);
    println!("wrote world.png");

    if args.iter().any(|a| a == "--time") {
        if renderer.set_gpu_timing(&queue, true).failed() {
            println!("this GPU doesn't tell the time");
            return;
        }
        let mut times = Vec::new();
        // One frame at a time, as two at once would each take the other's time too. The later half counts, once the GPU's
        // clock has settled.
        let since = std::time::Instant::now();
        while since.elapsed().as_secs_f32() < 4.0 {
            let mut encoder = device.create_command_encoder(&Default::default());
            renderer.render_in_world(&mut encoder, &pipelines, into, &view);
            let last = queue.submit([encoder.finish()]);
            let _ = device.poll(wgpu::PollType::Wait {
                submission_index: last,
                timeout: None,
            });
            times.extend(renderer.gpu_time());
        }
        times.drain(..times.len() / 2);
        times.sort_by(f64::total_cmp);
        println!(
            "{:.2} ms of GPU time for the page at {width}x{height}",
            times[times.len() / 2]
        );
    }
}

/// What draws the game's own scene.
struct Scene {
    pipeline: wgpu::RenderPipeline,
    bind: wgpu::BindGroup,
}

impl Scene {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, camera: &Camera) -> Scene {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("scene"),
            source: wgpu::ShaderSource::Wgsl(SCENE.into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("scene"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(format.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("camera"),
            size: 64,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        let bytes: Vec<u8> = camera.uniform().iter().flat_map(|v| v.to_le_bytes()).collect();
        uniform
            .slice(..)
            .get_mapped_range_mut()
            .expect("it's mapped")
            .copy_from_slice(&bytes);
        uniform.unmap();
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("camera"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform.as_entire_binding(),
            }],
        });
        Scene { pipeline, bind }
    }

    fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, frame: &wgpu::TextureView, far: &wgpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("scene"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: frame,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations::default(),
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: far,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// The texture's pixels, once what's in the encoder is drawn.
fn read(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mut encoder: wgpu::CommandEncoder,
    texture: &wgpu::Texture,
) -> Vec<u8> {
    let row = (texture.width() * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("read"),
        size: u64::from(row * texture.height()),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let layout = wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(row),
        rows_per_image: None,
    };
    let into = wgpu::TexelCopyBufferInfo {
        buffer: &staging,
        layout,
    };
    encoder.copy_texture_to_buffer(texture.as_image_copy(), into, texture.size());
    queue.submit([encoder.finish()]);
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, |r| r.expect("the frame can be read"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU finishes");
    let data = staging.slice(..).get_mapped_range().expect("it's mapped");
    let rows = data.chunks(row as usize);
    rows.flat_map(|r| r[..texture.width() as usize * 4].to_vec()).collect()
}

fn save(path: &str, width: u32, height: u32, pixels: &[u8]) {
    let file = std::fs::File::create(path).expect("the picture's file opens");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    let mut writer = png.write_header().expect("png header");
    writer.write_image_data(pixels).expect("png data");
}
