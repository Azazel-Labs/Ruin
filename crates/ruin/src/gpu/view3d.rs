//! 3D views drawn on the GPU ([`crate::render::view3d`]): each view's geometry kept in buffers by the slots its
//! [`Scene3d`] gives, its image a texture drawn with depth and multisampling, where it would otherwise upload
//! the pixels the CPU draws.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use crate::gpu::texture_desc;
use crate::render::{
    BLOCK_STRIDE, CAPSULE_VERTEX_STRIDE, CUBE_VERTEX_STRIDE, FLAT_STRIDE, FlatStep, Frame3dJob, MESH_STRIDE,
    ModelBuffers, ROUND_STRIDE, Scene3d, Slots, VIEW3D_UNIFORMS_SIZE, steps, unit_meshes,
};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// What every renderer on a device shares for 3D: the shader, the uniforms' layout, the unit meshes' buffers
/// and the pipelines, one pair a sample count. Made the first time a page has a 3D view.
pub(crate) struct Shared3d {
    module: wgpu::ShaderModule,
    layout: wgpu::BindGroupLayout,
    pipeline_layout: wgpu::PipelineLayout,
    /// The capsules at each level of detail: vertices, indices and how many.
    capsules: Vec<(wgpu::Buffer, wgpu::Buffer, u32)>,
    cube: (wgpu::Buffer, wgpu::Buffer, u32),
    /// By sample count.
    pipelines: Mutex<HashMap<u32, Arc<Pipelines>>>,
}

/// The pipelines that draw one sample count.
struct Pipelines {
    /// Rounds, blocks, flat shapes and hidden lines.
    base: [wgpu::RenderPipeline; 4],
    /// Meshes, then a faded model's rounds, blocks and meshes. Made for the first view with a mesh or a model, all at
    /// once so that the first model to fade in doesn't hold up its frame.
    models: OnceLock<[wgpu::RenderPipeline; 4]>,
}

/// The bytes from one placement's uniforms to the next in a view's buffer: what any device can start a binding at.
const UNIFORMS_STEP: u64 = 256;

fn buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    bytes: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let b = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: (bytes.len() as u64)
            .max(16)
            .next_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT),
        usage: usage | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    queue.write_buffer(&b, 0, bytes);
    b
}

impl Shared3d {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Shared3d {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin 3D"),
            source: wgpu::ShaderSource::Wgsl(crate::render::shaders::VIEW3D.wgsl.into()),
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
        let meshes = unit_meshes();
        let (v, i) = (wgpu::BufferUsages::VERTEX, wgpu::BufferUsages::INDEX);
        let capsules = meshes
            .capsules
            .iter()
            .map(|(verts, index)| {
                (
                    buffer(device, queue, "ruin 3D capsule", bytemuck::cast_slice(verts), v),
                    buffer(device, queue, "ruin 3D capsule", bytemuck::cast_slice(index), i),
                    index.len() as u32,
                )
            })
            .collect();
        let (verts, index) = &meshes.cube;
        let cube = (
            buffer(device, queue, "ruin 3D cube", bytemuck::cast_slice(verts), v),
            buffer(device, queue, "ruin 3D cube", bytemuck::cast_slice(index), i),
            index.len() as u32,
        );
        Shared3d {
            module,
            layout,
            pipeline_layout,
            capsules,
            cube,
            pipelines: Mutex::new(HashMap::new()),
        }
    }

    /// The pipelines drawing `samples` samples a pixel, those of meshes and models too when it has any (`models`).
    fn pipelines(&self, device: &wgpu::Device, samples: u32, models: bool) -> Arc<Pipelines> {
        let mut map = self.pipelines.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let held = map.entry(samples).or_insert_with(|| {
            Arc::new(Pipelines {
                base: self.base(device, samples),
                models: OnceLock::new(),
            })
        });
        if models {
            held.models.get_or_init(|| self.of_models(device, samples));
        }
        held.clone()
    }

    fn base(&self, device: &wgpu::Device, samples: u32) -> [wgpu::RenderPipeline; 4] {
        // Solids write depth and replace; flat shapes test it, Greater or (hidden lines) Less, and blend.
        let make = |draws: Draws, compare| self.pipeline(device, samples, draws, compare);
        let greater = wgpu::CompareFunction::Greater;
        [
            make(Draws::Round { faded: false }, greater),
            make(Draws::Block { faded: false }, greater),
            make(Draws::Flat("vs_flat"), greater),
            make(Draws::Flat("vs_hidden"), wgpu::CompareFunction::Less),
        ]
    }

    fn of_models(&self, device: &wgpu::Device, samples: u32) -> [wgpu::RenderPipeline; 4] {
        [
            Draws::Mesh { faded: false },
            Draws::Round { faded: true },
            Draws::Block { faded: true },
            Draws::Mesh { faded: true },
        ]
        .map(|d| self.pipeline(device, samples, d, wgpu::CompareFunction::Greater))
    }

    fn pipeline(
        &self,
        device: &wgpu::Device,
        samples: u32,
        draws: Draws,
        compare: wgpu::CompareFunction,
    ) -> wgpu::RenderPipeline {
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
        let (entry, vertex, instance, faded): (&str, Attributes<'_>, Option<Attributes<'_>>, bool) = match draws {
            Draws::Round { faded } => (
                "vs_round",
                (CAPSULE_VERTEX_STRIDE, &round_attrs),
                Some((ROUND_STRIDE, &round_instance)),
                faded,
            ),
            Draws::Block { faded } => (
                "vs_block",
                (CUBE_VERTEX_STRIDE, &block_attrs),
                Some((BLOCK_STRIDE, &block_instance)),
                faded,
            ),
            Draws::Mesh { faded } => ("vs_mesh", (MESH_STRIDE, &mesh_attrs), None, faded),
            Draws::Flat(entry) => (entry, (FLAT_STRIDE, &flat_attrs), None, true),
        };
        let flat = matches!(draws, Draws::Flat(_));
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
                cull_mode: matches!(draws, Draws::Round { .. }).then_some(wgpu::Face::Back),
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
                entry_point: Some(if flat { "fs_flat" } else { "fs_lit" }),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: faded.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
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

/// What a pipeline draws, a faded model's over what's behind it.
#[derive(Clone, Copy)]
enum Draws {
    Round {
        faded: bool,
    },
    Block {
        faded: bool,
    },
    Mesh {
        faded: bool,
    },
    /// Flat shapes, by the vertex stage's entry point.
    Flat(&'static str),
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

/// An instance buffer kept in step with a view's [`Slots`].
#[derive(Default)]
struct Instances {
    buffer: Option<wgpu::Buffer>,
    /// Slots it has room for.
    room: u32,
}

impl Instances {
    /// Copies what `slots` wrote since last time, or all of it into a bigger buffer when it's outgrown this one
    /// (the old one to `retired`).
    fn sync<const N: usize>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        slots: &mut Slots<N>,
        retired: &mut crate::gpu::release::Retired,
    ) {
        let writes = slots.writes();
        let stride = (N * 4) as u64;
        if slots.len() > self.room || self.buffer.is_none() {
            let room = slots.len().max(16).next_power_of_two();
            if let Some(old) = self.buffer.take() {
                retired.buffer(old);
            }
            let (size, usage) = (
                u64::from(room) * stride,
                wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            );
            let b = retired.reuse_buffer(size, usage).unwrap_or_else(|| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("ruin 3D instances"),
                    size,
                    usage,
                    mapped_at_creation: false,
                })
            });
            let room = (b.size() / stride) as u32;
            queue.write_buffer(&b, 0, bytemuck::cast_slice(&slots.data));
            self.buffer = Some(b);
            self.room = room;
            return;
        }
        let b = self.buffer.as_ref().expect("a buffer");
        for run in writes {
            let data = &slots.data[run.start as usize..run.end as usize];
            queue.write_buffer(b, u64::from(run.start) * stride, bytemuck::cast_slice(data));
        }
    }
}

/// A buffer kept in step with one of a view's flat arenas.
#[derive(Default)]
struct Arena {
    buffer: Option<wgpu::Buffer>,
    /// Bytes it has room for.
    room: u64,
}

impl Arena {
    /// Copies runs `writes` of `data` (`None`: all of it), or all of it into a bigger buffer when it's outgrown
    /// this one (the old one to `retired`).
    fn sync<T: bytemuck::Pod>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        data: &[T],
        writes: Option<&[std::ops::Range<u32>]>,
        usage: wgpu::BufferUsages,
        retired: &mut crate::gpu::release::Retired,
    ) {
        let stride = size_of::<T>() as u64;
        let need = data.len() as u64 * stride;
        if need > self.room || self.buffer.is_none() {
            if let Some(old) = self.buffer.take() {
                retired.buffer(old);
            }
            let size = need.max(4096).next_power_of_two();
            let usage = usage | wgpu::BufferUsages::COPY_DST;
            let b = retired.reuse_buffer(size, usage).unwrap_or_else(|| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("ruin 3D flat shapes"),
                    size,
                    usage,
                    mapped_at_creation: false,
                })
            });
            self.room = b.size();
            queue.write_buffer(&b, 0, bytemuck::cast_slice(data));
            self.buffer = Some(b);
            return;
        }
        let b = self.buffer.as_ref().expect("a buffer");
        match writes {
            None => queue.write_buffer(b, 0, bytemuck::cast_slice(data)),
            Some(runs) => {
                for run in runs {
                    let part = &data[run.start as usize..run.end as usize];
                    queue.write_buffer(b, u64::from(run.start) * stride, bytemuck::cast_slice(part));
                }
            }
        }
    }
}

/// A 3D view's geometry on the GPU.
pub(crate) struct View3dGpu {
    scene: Scene3d,
    rounds: Instances,
    blocks: Instances,
    flat_verts: Arena,
    flat_index: Arena,
    mesh_verts: Arena,
    mesh_index: Arena,
    /// The view's own uniforms, then each model's it draws, [`UNIFORMS_STEP`] bytes apart.
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Whether a frame drew it, since the views were last looked over.
    seen: bool,
}

/// A model's geometry on the GPU, whichever views draw it.
struct ModelGpu {
    /// Its instances and vertices, and its indices (apart, as WebGL needs them), none where it has none.
    verts: wgpu::Buffer,
    index: wgpu::Buffer,
    /// Where in them each kind is, the words let go of.
    parts: ModelBuffers,
}

/// The multisampled color and the depth targets views draw into, by size and sample count.
type Targets = HashMap<(u32, u32, u32), (Option<wgpu::Texture>, wgpu::Texture, bool)>;

/// The 3D views a renderer draws.
#[derive(Default)]
pub(crate) struct Views3d {
    views: HashMap<u64, View3dGpu>,
    /// By their keys.
    models: HashMap<u64, ModelGpu>,
    targets: Targets,
}

impl Views3d {
    pub(crate) fn new() -> Views3d {
        Views3d::default()
    }

    /// Draws a frame of `r` (the 3D view whose texture key is `key`) into a new texture it returns: RGBA8 unorm,
    /// premultiplied sRGB values, as an external image's texture is. Its geometry is synced with `r`'s pieces
    /// first, writing only what changed. The draw is recorded into `encoder`, to be submitted before anything
    /// samples the texture, in a debug group called `name`, its pass timed by `timestamps`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shared: &Shared3d,
        encoder: &mut wgpu::CommandEncoder,
        (key, name, timestamps): (u64, &str, Option<wgpu::RenderPassTimestampWrites<'_>>),
        r: &crate::paint::view3d::render3d::Render3d,
        job: &Frame3dJob,
        supported: u32,
        retired: &mut crate::gpu::release::Retired,
    ) -> wgpu::Texture {
        let size = wgpu::Extent3d {
            width: job.size.0,
            height: job.size.1,
            depth_or_array_layers: 1,
        };
        let usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let texture = retired.reuse_texture(size, FORMAT, usage).unwrap_or_else(|| {
            device.create_texture(&texture_desc("ruin 3D view", (size.width, size.height), FORMAT, usage))
        });
        let view = self.views.entry(key).or_insert_with(|| {
            let uniforms = uniform_buffer(device, 1);
            let bind = shared.bind(device, &uniforms);
            View3dGpu {
                scene: Scene3d::default(),
                rounds: Instances::default(),
                blocks: Instances::default(),
                flat_verts: Arena::default(),
                flat_index: Arena::default(),
                mesh_verts: Arena::default(),
                mesh_index: Arena::default(),
                uniforms,
                bind,
                seen: true,
            }
        });
        view.seen = true;
        view.scene.sync(&r.pieces);
        view.rounds.sync(device, queue, &mut view.scene.rounds, retired);
        view.blocks.sync(device, queue, &mut view.scene.blocks, retired);
        if !view.scene.flats.verts.is_empty() {
            let writes = view.scene.flats.writes();
            let (v, i) = match &writes {
                Some((v, i)) => (Some(v.as_slice()), Some(i.as_slice())),
                None => (None, None),
            };
            let flats = &view.scene.flats;
            view.flat_verts
                .sync(device, queue, &flats.verts, v, wgpu::BufferUsages::VERTEX, retired);
            view.flat_index
                .sync(device, queue, &flats.index, i, wgpu::BufferUsages::INDEX, retired);
        }
        if !view.scene.meshes.verts.is_empty() {
            let writes = view.scene.meshes.writes();
            let (v, i) = match &writes {
                Some((v, i)) => (Some(v.as_slice()), Some(i.as_slice())),
                None => (None, None),
            };
            let meshes = &view.scene.meshes;
            view.mesh_verts
                .sync(device, queue, &meshes.verts, v, wgpu::BufferUsages::VERTEX, retired);
            view.mesh_index
                .sync(device, queue, &meshes.index, i, wgpu::BufferUsages::INDEX, retired);
        }
        let placements = 1 + job.models.len() as u64;
        if view.uniforms.size() < placements * UNIFORMS_STEP {
            view.uniforms = uniform_buffer(device, placements.next_power_of_two());
            view.bind = shared.bind(device, &view.uniforms);
        }
        let step = UNIFORMS_STEP as usize / 4;
        let mut uniforms = vec![0f32; step * (placements as usize - 1) + job.uniforms.len()];
        let all = std::iter::once(&job.uniforms).chain(job.models.iter().map(|m| &m.uniforms));
        for (k, u) in all.enumerate() {
            uniforms[k * step..][..u.len()].copy_from_slice(u);
        }
        queue.write_buffer(&view.uniforms, 0, bytemuck::cast_slice(&uniforms));
        for m in &job.models {
            self.models.entry(m.model.key).or_insert_with(|| {
                let mut parts = ModelBuffers::new(&m.model);
                let (verts, index) = (std::mem::take(&mut parts.verts), std::mem::take(&mut parts.index));
                let make =
                    |words: &[u32], usage| buffer(device, queue, "ruin 3D model", bytemuck::cast_slice(words), usage);
                ModelGpu {
                    verts: make(&verts, wgpu::BufferUsages::VERTEX),
                    index: make(&index, wgpu::BufferUsages::INDEX),
                    parts,
                }
            });
        }

        let samples = crate::render::supported_samples(job.samples, supported);
        let (color, depth, used) = self
            .targets
            .entry((job.size.0, job.size.1, samples))
            .or_insert_with(|| {
                let target = |label, format| {
                    device.create_texture(&wgpu::TextureDescriptor {
                        sample_count: samples,
                        ..texture_desc(
                            label,
                            (size.width, size.height),
                            format,
                            wgpu::TextureUsages::RENDER_ATTACHMENT,
                        )
                    })
                };
                let color = (samples > 1).then(|| target("ruin 3D samples", FORMAT));
                (color, target("ruin 3D depth", DEPTH), true)
            });
        *used = true;
        let out = texture.create_view(&Default::default());
        let samples_view = color.as_ref().map(|t| t.create_view(&Default::default()));
        let depth_view = depth.create_view(&Default::default());
        let models = !job.models.is_empty() || !self.views[&key].scene.mesh_draws.is_empty();
        let pipelines = shared.pipelines(device, samples, models);
        let view = &self.views[&key];
        encoder.push_debug_group(name);
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(name),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: samples_view.as_ref().unwrap_or(&out),
                depth_slice: None,
                resolve_target: samples_view.as_ref().map(|_| &out),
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
                view: &depth_view,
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
        let [round, block, flat, hidden] = &pipelines.base;
        // The uniforms of the view's own shapes, or of the job's model `k`.
        let place = |rp: &mut wgpu::RenderPass<'_>, k: Option<usize>| {
            let slot = k.map_or(0, |k| k as u64 + 1);
            rp.set_bind_group(0, &view.bind, &[(slot * UNIFORMS_STEP) as u32]);
        };
        let u32s = wgpu::IndexFormat::Uint32;
        let instances = |rp: &mut wgpu::RenderPass<'_>,
                         pipeline: &wgpu::RenderPipeline,
                         mesh: &(wgpu::Buffer, wgpu::Buffer, u32),
                         slots: wgpu::BufferSlice<'_>,
                         count: u32| {
            rp.set_pipeline(pipeline);
            rp.set_vertex_buffer(0, mesh.0.slice(..));
            rp.set_vertex_buffer(1, slots);
            rp.set_index_buffer(mesh.1.slice(..), u32s);
            rp.draw_indexed(0..mesh.2, 0, 0..count);
        };
        let capsule = |lod: usize| &shared.capsules[lod.min(shared.capsules.len() - 1)];
        place(&mut rp, None);
        if let (Some(b), false) = (&view.blocks.buffer, view.scene.blocks.is_empty()) {
            instances(&mut rp, block, &shared.cube, b.slice(..), view.scene.blocks.len());
        }
        if let (Some(b), false) = (&view.rounds.buffer, view.scene.rounds.is_empty()) {
            instances(&mut rp, round, capsule(job.lod), b.slice(..), view.scene.rounds.len());
        }
        let of_models = pipelines.models.get();
        if let (Some([mesh, ..]), Some(v), Some(i)) = (of_models, &view.mesh_verts.buffer, &view.mesh_index.buffer)
            && !view.scene.mesh_draws.is_empty()
        {
            rp.set_pipeline(mesh);
            rp.set_vertex_buffer(0, v.slice(..));
            rp.set_index_buffer(i.slice(..), u32s);
            for r in &view.scene.mesh_draws {
                rp.draw_indexed(r.clone(), 0, 0..1);
            }
        }
        // The models' solids, the faded ones over all the others.
        if let Some([mesh, faded_round, faded_block, faded_mesh]) = of_models {
            for faded in [false, true] {
                let [round, block, mesh] = if faded {
                    [faded_round, faded_block, faded_mesh]
                } else {
                    [round, block, mesh]
                };
                for (k, m) in job.models.iter().enumerate().filter(|(_, m)| m.faded == faded) {
                    let held = &self.models[&m.model.key];
                    let p = &held.parts;
                    place(&mut rp, Some(k));
                    if !p.blocks.is_empty() {
                        let count = (p.blocks.end - p.blocks.start) / BLOCK_STRIDE;
                        let slots = held.verts.slice(p.blocks.clone());
                        instances(&mut rp, block, &shared.cube, slots, count as u32);
                    }
                    if !p.rounds.is_empty() {
                        let count = (p.rounds.end - p.rounds.start) / ROUND_STRIDE;
                        let slots = held.verts.slice(p.rounds.clone());
                        instances(&mut rp, round, capsule(m.lod), slots, count as u32);
                    }
                    if !p.mesh_index.is_empty() {
                        rp.set_pipeline(mesh);
                        rp.set_vertex_buffer(0, held.verts.slice(p.mesh.clone()));
                        rp.set_index_buffer(held.index.slice(..), u32s);
                        rp.draw_indexed(p.mesh_index.clone(), 0, 0..1);
                    }
                }
            }
        }
        // The flat shapes of the view (some of its draws), or of the job's model `k`.
        let own = |rp: &mut wgpu::RenderPass<'_>, draws: &[std::ops::Range<u32>]| {
            if let (Some(v), Some(i), false) = (&view.flat_verts.buffer, &view.flat_index.buffer, draws.is_empty()) {
                place(rp, None);
                rp.set_vertex_buffer(0, v.slice(..));
                rp.set_index_buffer(i.slice(..), u32s);
                for r in draws {
                    rp.draw_indexed(r.clone(), 0, 0..1);
                }
            }
        };
        let models = &self.models;
        let of_model = |rp: &mut wgpu::RenderPass<'_>, k: usize| {
            let held = &models[&job.models[k].model.key];
            place(rp, Some(k));
            rp.set_vertex_buffer(0, held.verts.slice(held.parts.flat.clone()));
            rp.set_index_buffer(held.index.slice(..), u32s);
            rp.draw_indexed(held.parts.flat_index.clone(), 0, 0..1);
        };
        let hides = |m: &crate::render::ModelJob| m.model.hides;
        if !view.scene.hidden_draws.is_empty() || job.models.iter().any(hides) {
            rp.set_pipeline(hidden);
            own(&mut rp, &view.scene.hidden_draws);
            for (k, _) in job.models.iter().enumerate().filter(|(_, m)| hides(m)) {
                of_model(&mut rp, k);
            }
        }
        let steps = steps(&view.scene, job);
        if !steps.is_empty() {
            rp.set_pipeline(flat);
        }
        for step in steps {
            match step {
                FlatStep::Own(r) => own(&mut rp, &view.scene.flat_draws[r]),
                FlatStep::Model(k) => of_model(&mut rp, k),
            }
        }
        drop(rp);
        encoder.pop_debug_group();
        texture
    }

    /// Marks the view whose texture key is `key` as still on the page, though not drawn again.
    pub(crate) fn keep(&mut self, key: u64) {
        if let Some(v) = self.views.get_mut(&key) {
            v.seen = true;
        }
    }

    /// Lets go of the views not drawn or kept since the last call, and, when `drew`, the targets no view drew
    /// into since.
    pub(crate) fn sweep(&mut self, drew: bool, retired: &mut crate::gpu::release::Retired) {
        self.views.retain(|_, v| {
            let kept = std::mem::take(&mut v.seen);
            if !kept {
                let buffers = [
                    v.rounds.buffer.take(),
                    v.blocks.buffer.take(),
                    v.flat_verts.buffer.take(),
                    v.flat_index.buffer.take(),
                    v.mesh_verts.buffer.take(),
                    v.mesh_index.buffer.take(),
                ];
                for b in buffers.into_iter().flatten() {
                    retired.buffer(b);
                }
            }
            kept
        });
        if !drew {
            return;
        }
        // A model stays while any view records it, in its sight or not, so one that comes back into sight is there.
        let views = &self.views;
        self.models.retain(|key, m| {
            let kept = views.values().any(|v| v.scene.model_keys.contains(key));
            if !kept {
                retired.buffer(m.verts.clone());
                retired.buffer(m.index.clone());
            }
            kept
        });
        self.targets.retain(|_, (color, depth, used)| {
            let kept = std::mem::take(used);
            if !kept {
                if let Some(c) = color.take() {
                    retired.texture(c);
                }
                retired.texture(depth.clone());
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
