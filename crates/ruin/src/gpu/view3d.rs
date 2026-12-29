//! 3D views drawn on the GPU: the passes the core lists ([`Passes3d`]) replayed with wgpu, each into the texture of its
//! view's image, with depth and multisampling, where it would otherwise upload the pixels the CPU draws.

mod in_scene;
pub use in_scene::ViewDepth;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::gpu::release::Retired;
use crate::gpu::texture_desc;
use crate::paint::view3d::render3d::UNIFORM_FLOATS;
use crate::render::{
    BLOCK_STRIDE, CAPSULE_VERTEX_STRIDE, CUBE_VERTEX_STRIDE, Call3d, FLAT_STRIDE, MESH_STRIDE, Pass3d, Passes3d,
    Pipeline3d, ROUND_STRIDE, RenderCore, TextureWrite, VIEW3D_UNIFORMS_SIZE,
};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// How a line's distances reach its pixels, straight across the image, and how they do on OpenGL ES, WebGL among it,
/// which interpolates in perspective alone: multiplied by the depth that divides them there.
const STRAIGHT: [(&str, &str); 3] = [
    ("@interpolate(linear) seg: vec4f", "seg: vec4f"),
    (
        "out.seg = vec4f(dot(corner - first, way), len, hw, side);",
        "out.seg = vec4f(dot(corner - first, way), len, hw, side) * qp.z;",
    ),
    (
        "fn fs_flat(in: Flat) -> @location(0) vec4f {",
        "fn fs_flat(given: Flat) -> @location(0) vec4f {\n    var in = given;\n    in.seg *= given.position.w;",
    ),
];

/// The 3D shader as OpenGL takes it.
pub(crate) fn for_opengl() -> String {
    let mut wgsl = crate::render::shaders::VIEW3D.wgsl.to_owned();
    for (straight, divided) in STRAIGHT {
        debug_assert_eq!(wgsl.matches(straight).count(), 1, "{straight}");
        wgsl = wgsl.replacen(straight, divided, 1);
    }
    wgsl
}

/// What every renderer on a device shares for 3D: the shader, the uniforms' layout and the pipelines. Made the first
/// time a page has a 3D view.
pub(crate) struct Shared3d {
    layout: wgpu::BindGroupLayout,
    plain: Shading3d,
    /// What draws a view over a game's scene, made for the first of them.
    in_scene: OnceLock<in_scene::Shared>,
}

/// A shader and the pipelines that draw with it, a set a sample count.
struct Shading3d {
    module: wgpu::ShaderModule,
    pipeline_layout: wgpu::PipelineLayout,
    /// What shades the solids, and the flat shapes.
    fragments: [&'static str; 2],
    /// By sample count.
    pipelines: Mutex<HashMap<u32, Arc<Pipelines>>>,
}

/// The pipelines that draw one sample count.
#[derive(Default)]
struct Pipelines {
    /// Those any view may draw with, [`BASE`].
    base: OnceLock<[wgpu::RenderPipeline; 4]>,
    /// Those of meshes and models, [`OF_MODELS`]. Made for the first view with a mesh or a model, all at once so that the
    /// first model to fade in doesn't hold up its frame.
    models: OnceLock<[wgpu::RenderPipeline; 4]>,
}

const BASE: [Pipeline3d; 4] = [
    Pipeline3d::Round,
    Pipeline3d::Block,
    Pipeline3d::Flat,
    Pipeline3d::Hidden,
];
const OF_MODELS: [Pipeline3d; 4] = [
    Pipeline3d::Mesh,
    Pipeline3d::FadedRound,
    Pipeline3d::FadedBlock,
    Pipeline3d::FadedMesh,
];

/// The bytes from one placement's uniforms to the next in their buffer: what any device can start a binding at.
const UNIFORMS_STEP: u64 = 256;

impl Shared3d {
    pub(crate) fn new(device: &wgpu::Device) -> Shared3d {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin 3D"),
            source: wgpu::ShaderSource::Wgsl(match device.adapter_info().backend {
                wgpu::Backend::Gl => for_opengl().into(),
                _ => crate::render::shaders::VIEW3D.wgsl.into(),
            }),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin 3D"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(VIEW3D_UNIFORMS_SIZE),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin 3D"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        Shared3d {
            layout,
            plain: Shading3d::new(module, pipeline_layout, ["fs_lit", "fs_flat"]),
            in_scene: OnceLock::new(),
        }
    }

    fn bind(&self, device: &wgpu::Device, uniforms: &wgpu::Buffer) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin 3D"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: uniforms,
                    offset: 0,
                    size: wgpu::BufferSize::new(VIEW3D_UNIFORMS_SIZE),
                }),
            }],
        })
    }
}

impl Shading3d {
    fn new(
        module: wgpu::ShaderModule,
        pipeline_layout: wgpu::PipelineLayout,
        fragments: [&'static str; 2],
    ) -> Shading3d {
        Shading3d {
            module,
            pipeline_layout,
            fragments,
            pipelines: Mutex::default(),
        }
    }

    /// The pipelines that draw `samples` samples a pixel.
    fn pipelines(&self, samples: u32) -> Arc<Pipelines> {
        let mut map = self.pipelines.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        map.entry(samples).or_default().clone()
    }

    /// Of `held`, which draw `samples` samples a pixel, pipeline `which`, made with those it goes with the first time.
    fn pick<'a>(
        &self,
        device: &wgpu::Device,
        samples: u32,
        held: &'a Pipelines,
        which: Pipeline3d,
    ) -> &'a wgpu::RenderPipeline {
        let (set, all) = if which.of_models() {
            (&held.models, OF_MODELS)
        } else {
            (&held.base, BASE)
        };
        let set = set.get_or_init(|| all.map(|p| self.pipeline(device, samples, p)));
        let at = all.iter().position(|&p| p == which).expect("one of its set");
        &set[at]
    }

    fn pipeline(&self, device: &wgpu::Device, samples: u32, which: Pipeline3d) -> wgpu::RenderPipeline {
        let round_attrs = wgpu::vertex_attr_array![0 => Float32x4];
        let round_instance = wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
        let block_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
        let block_instance = wgpu::vertex_attr_array![
            2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
        ];
        let mesh_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Unorm8x4, 2 => Snorm8x4, 3 => Snorm8x4];
        let flat_attrs = wgpu::vertex_attr_array![
            0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Uint32x4
        ];
        type Attributes<'a> = (u64, &'a [wgpu::VertexAttribute]);
        let (entry, vertex, instance): (&str, Attributes<'_>, Option<Attributes<'_>>) = match which {
            Pipeline3d::Round | Pipeline3d::FadedRound => (
                "vs_round",
                (CAPSULE_VERTEX_STRIDE, &round_attrs),
                Some((ROUND_STRIDE, &round_instance)),
            ),
            Pipeline3d::Block | Pipeline3d::FadedBlock => (
                "vs_block",
                (CUBE_VERTEX_STRIDE, &block_attrs),
                Some((BLOCK_STRIDE, &block_instance)),
            ),
            Pipeline3d::Mesh | Pipeline3d::FadedMesh => ("vs_mesh", (MESH_STRIDE, &mesh_attrs), None),
            Pipeline3d::Flat => ("vs_flat", (FLAT_STRIDE, &flat_attrs), None),
            Pipeline3d::Hidden => ("vs_hidden", (FLAT_STRIDE, &flat_attrs), None),
        };
        // Solids write depth and replace; flat shapes test it, Greater or (hidden lines) Less, and blend.
        let flat = matches!(which, Pipeline3d::Flat | Pipeline3d::Hidden);
        let round = matches!(which, Pipeline3d::Round | Pipeline3d::FadedRound);
        let compare = if which == Pipeline3d::Hidden {
            wgpu::CompareFunction::Less
        } else {
            wgpu::CompareFunction::Greater
        };
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ruin 3D"),
            layout: Some(&self.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &self.module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: vertex.0,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: vertex.1,
                    }),
                    instance.map(|(stride, attributes)| wgpu::VertexBufferLayout {
                        array_stride: stride,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes,
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                // The meshes are wound counterclockwise seen from outside, on an image whose y is up.
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: round.then_some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(!flat),
                depth_compare: Some(compare),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: samples,
                ..Default::default()
            },
            fragment: Some(wgpu::FragmentState {
                module: &self.module,
                entry_point: Some(self.fragments[usize::from(flat)]),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: which.blends().then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }
}

/// A buffer for `placements` placements' uniforms.
fn uniform_buffer(device: &wgpu::Device, placements: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ruin 3D uniforms"),
        size: placements * UNIFORMS_STEP,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// The bytes of placements' uniforms [`UNIFORMS_STEP`] apart, as their buffer has them.
fn spaced(placed: &[[f32; UNIFORM_FLOATS]], bytes: &mut Vec<u8>) {
    bytes.clear();
    bytes.resize(placed.len() * UNIFORMS_STEP as usize, 0);
    let steps = bytes.as_chunks_mut::<{ UNIFORMS_STEP as usize }>().0;
    for (to, u) in steps.iter_mut().zip(placed) {
        let u: &[u8] = bytemuck::cast_slice(u);
        to[..u.len()].copy_from_slice(u);
    }
}

/// What views of a size and sample count draw into besides their textures.
struct Target {
    /// With more than one sample a pixel, the color they're drawn in.
    samples: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
    /// Whether one was drawn since the last [`Views3d::finish`].
    used: bool,
}

/// By size and sample count.
type Targets = HashMap<(u32, u32, u32), Target>;

/// The 3D views a renderer draws.
#[derive(Default)]
pub(crate) struct Views3d {
    passes: Passes3d,
    /// Memory for writes on their way to the GPU, kept from frame to frame: see [`Views3d::update`].
    #[cfg(not(target_arch = "wasm32"))]
    belt: Option<wgpu::util::StagingBelt>,
    /// By the core's ids.
    buffers: HashMap<u32, wgpu::Buffer>,
    /// The placements' uniforms, [`UNIFORMS_STEP`] bytes apart.
    uniforms: Option<(wgpu::Buffer, wgpu::BindGroup)>,
    /// Room for the uniforms' bytes as they're written.
    bytes: Vec<u8>,
    targets: Targets,
    /// The views over a game's scene, by their keys.
    in_scene: HashMap<u64, in_scene::InScene>,
    /// Whether one of those changed since [`Views3d::finish`]: its size may be another.
    kept: bool,
}

/// What a view is drawn from: its pass, the draws and uniforms that names, and the scene's depth when it's over a game's.
struct Drawing<'a> {
    pass: &'a Pass3d,
    calls: &'a [Call3d],
    uniforms: &'a wgpu::BindGroup,
    shading: &'a Shading3d,
    scene: Option<&'a wgpu::BindGroup>,
}

impl Drawing<'_> {
    /// Records the draw into `out`, a view of the pass' texture ([`Views3d::draw`]).
    #[allow(clippy::too_many_arguments)]
    fn record(
        &self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        buffers: &HashMap<u32, wgpu::Buffer>,
        targets: &mut Targets,
        out: &wgpu::TextureView,
        (name, timestamps): (&str, Option<wgpu::RenderPassTimestampWrites<'_>>),
        supported: u32,
    ) {
        let (shading, (width, height)) = (self.shading, self.pass.size);
        let samples = crate::render::supported_samples(self.pass.samples, supported);
        let target = targets.entry((width, height, samples)).or_insert_with(|| {
            let target = |label, format| {
                let texture = device.create_texture(&wgpu::TextureDescriptor {
                    sample_count: samples,
                    ..texture_desc(label, (width, height), format, wgpu::TextureUsages::RENDER_ATTACHMENT)
                });
                texture.create_view(&Default::default())
            };
            Target {
                samples: (samples > 1).then(|| target("ruin 3D samples", FORMAT)),
                depth: target("ruin 3D depth", DEPTH),
                used: true,
            }
        });
        target.used = true;
        let samples_view = target.samples.as_ref();
        let pipelines = shading.pipelines(samples);
        encoder.push_debug_group(name);
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(name),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: samples_view.unwrap_or(out),
                depth_slice: None,
                resolve_target: samples_view.map(|_| out),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: if samples_view.is_some() {
                        wgpu::StoreOp::Discard
                    } else {
                        wgpu::StoreOp::Store
                    },
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &target.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(0.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: timestamps,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        // What's bound, so a call like the last sets only what differs.
        let (mut pipeline, mut uniforms, mut vertices, mut indices) = (None, None, None, None);
        if let Some(scene) = self.scene {
            rp.set_bind_group(1, scene, &[]);
        }
        for call in self.calls {
            let (Some(v), Some(i)) = (buffers.get(&call.vertices.0), buffers.get(&call.indices)) else {
                continue;
            };
            if pipeline.replace(call.pipeline) != Some(call.pipeline) {
                rp.set_pipeline(shading.pick(device, samples, &pipelines, call.pipeline));
            }
            if uniforms.replace(call.uniforms) != Some(call.uniforms) {
                rp.set_bind_group(0, self.uniforms, &[call.uniforms * UNIFORMS_STEP as u32]);
            }
            if vertices.replace(call.vertices) != Some(call.vertices) {
                rp.set_vertex_buffer(0, v.slice(call.vertices.1..));
            }
            if indices.replace(call.indices) != Some(call.indices) {
                rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            }
            if let Some((id, offset)) = call.instances {
                let Some(b) = buffers.get(&id) else { continue };
                rp.set_vertex_buffer(1, b.slice(offset..));
            }
            let range = call.first_index..call.first_index + call.index_count;
            rp.draw_indexed(range, 0, 0..call.instance_count);
        }
        drop(rp);
        encoder.pop_debug_group();
    }
}

/// What records the 3D views drawn and what's written for them.
pub(crate) fn encoder3d(device: &wgpu::Device) -> wgpu::CommandEncoder {
    device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ruin 3D") })
}

/// One buffer of writes a frame, and the most that goes through the belt: it keeps what it grows to, so a level's first frame
/// goes to the queue.
#[cfg(not(target_arch = "wasm32"))]
const STAGED: (u64, u64) = (1024 * 1024, 4 * 1024 * 1024);

/// Copies `writes`, each to an offset in a buffer, with `encoder`, through one piece of `belt`'s memory.
#[cfg(not(target_arch = "wasm32"))]
fn stage(
    belt: &mut wgpu::util::StagingBelt,
    encoder: &mut wgpu::CommandEncoder,
    writes: &[(&wgpu::Buffer, u64, &[u8])],
    total: u64,
) {
    let (Some(size), Some(align)) = (wgpu::BufferSize::new(total), wgpu::BufferSize::new(wgpu::MAP_ALIGNMENT)) else {
        return;
    };
    let slice = belt.allocate(size, align);
    let (from, start) = (slice.buffer().clone(), slice.offset());
    // A lost device maps nothing, and draws nothing.
    let mut mapped = slice.get_mapped_range_mut().ok();
    let mut at = 0;
    for (to, offset, bytes) in writes {
        if let Some(mapped) = &mut mapped {
            mapped.slice(at..at + bytes.len()).copy_from_slice(bytes);
        }
        encoder.copy_buffer_to_buffer(&from, start + at as u64, to, *offset, bytes.len() as u64);
        at += bytes.len();
    }
    drop(mapped);
    belt.finish_and_recall_on_submit(encoder);
}

impl Views3d {
    pub(crate) fn new() -> Views3d {
        Views3d::default()
    }

    /// Brings the buffers up to the 3D views among `textures`, which `core` draws, writing only what changed. What's to draw of
    /// them is found with [`Views3d::pass`].
    ///
    /// A write straight to the queue goes through memory of its own, new each time: a frame that drags a handle writes most of a
    /// megabyte, and now and then waits for the driver to find room. So a frame's writes are copied with `encoder`, made
    /// when there are any and to be submitted before anything is drawn from the buffers, through memory that's kept. A browser
    /// has its queue do it.
    pub(crate) fn update<'a>(
        &mut self,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
        shared: &OnceLock<Shared3d>,
        core: &RenderCore,
        textures: impl Iterator<Item = TextureWrite<'a>>,
        encoder: &mut Option<wgpu::CommandEncoder>,
        retired: &mut Retired,
    ) {
        self.passes.update(core, textures);
        self.sweep_in_scene(core, retired);
        for id in self.passes.drops() {
            if let Some(b) = self.buffers.remove(id) {
                retired.buffer(b);
            }
        }
        for w in self.passes.writes() {
            self.buffers.entry(w.buffer).or_insert_with(|| {
                let of = if w.index {
                    wgpu::BufferUsages::INDEX
                } else {
                    wgpu::BufferUsages::VERTEX
                };
                let usage = of | wgpu::BufferUsages::COPY_DST;
                retired.reuse_buffer(w.size, usage).unwrap_or_else(|| {
                    device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("ruin 3D geometry"),
                        size: w.size,
                        usage,
                        mapped_at_creation: false,
                    })
                })
            });
        }
        let placed = self.passes.uniforms();
        let need = placed.len() as u64 * UNIFORMS_STEP;
        self.bytes.clear();
        if need > 0 && self.uniforms.as_ref().is_none_or(|(b, _)| b.size() < need) {
            let made = uniform_buffer(device, (placed.len() as u64).next_power_of_two());
            let bind = shared.get_or_init(|| Shared3d::new(device)).bind(device, &made);
            if let Some((old, _)) = self.uniforms.replace((made, bind)) {
                retired.buffer(old);
            }
        }
        if need > 0 {
            spaced(placed, &mut self.bytes);
        }
        let uniforms = (self.uniforms.iter()).map(|(buffer, _)| (buffer, 0, self.bytes.as_slice()));
        let geometry = (self.passes.writes()).filter_map(|w| Some((self.buffers.get(&w.buffer)?, w.offset, w.bytes)));
        let writes: Vec<_> = geometry
            .chain(uniforms)
            .filter(|(.., bytes)| !bytes.is_empty())
            .collect();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let total = writes.iter().map(|(.., bytes)| bytes.len() as u64).sum();
            if total <= STAGED.1 {
                if total > 0 {
                    let belt =
                        (self.belt).get_or_insert_with(|| wgpu::util::StagingBelt::new(device.clone(), STAGED.0));
                    stage(belt, encoder.get_or_insert_with(|| encoder3d(device)), &writes, total);
                }
                return;
            }
        }
        #[cfg(target_arch = "wasm32")]
        let _ = encoder;
        for (buffer, offset, bytes) in writes {
            queue.write_buffer(buffer, offset, bytes);
        }
    }

    /// The pass that draws the texture whose id is `texture`, if it's a 3D view's.
    pub(crate) fn pass(&self, texture: u32) -> Option<Pass3d> {
        self.passes.passes().iter().find(|p| p.texture == texture).cloned()
    }

    /// A texture for `pass` to draw into: RGBA8 unorm, premultiplied sRGB values, as an external image's texture is.
    pub(crate) fn texture(device: &wgpu::Device, pass: &Pass3d, retired: &mut Retired) -> wgpu::Texture {
        let (width, height) = pass.size;
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        (retired.reuse_texture(size, FORMAT, usage))
            .unwrap_or_else(|| device.create_texture(&texture_desc("ruin 3D view", (width, height), FORMAT, usage)))
    }

    /// Draws `pass`, one of [`Views3d::pass`], into `out`, a view of its texture. The draw is recorded into `encoder`, to be submitted before
    /// anything samples the texture, in a debug group called `name`, its pass timed by `timestamps`. `supported` is the
    /// sample counts the device can draw ([`samples3d_supported`]).
    pub(crate) fn draw(
        &mut self,
        (device, shared): (&wgpu::Device, &Shared3d),
        encoder: &mut wgpu::CommandEncoder,
        pass: &Pass3d,
        out: &wgpu::TextureView,
        (name, timestamps): (&str, Option<wgpu::RenderPassTimestampWrites<'_>>),
        supported: u32,
    ) {
        let Some((_, uniforms)) = &self.uniforms else { return };
        let drawing = Drawing {
            pass,
            calls: &self.passes.calls()[pass.calls.clone()],
            uniforms,
            shading: &shared.plain,
            scene: None,
        };
        let targets = &mut self.targets;
        drawing.record(
            device,
            encoder,
            &self.buffers,
            targets,
            out,
            (name, timestamps),
            supported,
        );
    }

    /// The views are drawn. When any was (`drew`), or one over a scene changed, lets go of the targets none
    /// drew into since the last call.
    pub(crate) fn finish(&mut self, drew: bool, retired: &mut Retired) {
        self.passes.clear();
        if !(std::mem::take(&mut self.kept) || drew) {
            return;
        }
        self.targets.retain(|_, target| {
            let kept = std::mem::take(&mut target.used);
            if !kept {
                for view in target.samples.iter().chain([&target.depth]) {
                    retired.texture(view.texture().clone());
                }
            }
            kept
        });
    }
}

/// The features Ruin asks of an adapter when it makes the device itself: timestamp queries, to time frames, and
/// the adapter's own texture format features, so 3D views can be drawn with every sample count it supports, and BC
/// textures, so block-compressed pictures stay compressed, and arrays of textures, so many pictures are one draw (with
/// [`wanted_limits`](crate::gpu::wanted_limits)). With the
/// feature `precompiled`, on Direct3D 12, the one that takes shaders compiled ahead too.
pub fn wanted_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    #[cfg(all(feature = "precompiled", windows))]
    let ahead = ruin_precompiled::wanted_features(adapter);
    #[cfg(not(all(feature = "precompiled", windows)))]
    let ahead = wgpu::Features::empty();
    crate::gpu::timing_features(adapter)
        | (adapter.features()
            & (wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
                | wgpu::Features::TEXTURE_COMPRESSION_BC
                | crate::gpu::pictures::BINDLESS))
        | ahead
}

/// The sample counts 3D views can be drawn with on `device`, made from `adapter`: a bit each (1 << n for n
/// samples), as [`crate::gpu::Renderer::set_samples3d_supported`] takes them. 1 and 4 unless the device has
/// [`wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES`].
pub fn samples3d_supported(adapter: &wgpu::Adapter, device: &wgpu::Device) -> u32 {
    if !device
        .features()
        .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
    {
        return crate::render::BASE_SAMPLES;
    }
    let color = adapter.get_texture_format_features(FORMAT).flags;
    let depth = adapter.get_texture_format_features(DEPTH).flags;
    [1, 2, 4, 8]
        .into_iter()
        .filter(|&n| {
            n == 1
                || (color.sample_count_supported(n)
                    && depth.sample_count_supported(n)
                    && color.contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_RESOLVE))
        })
        .fold(0, |m, n| m | 1 << n)
}
