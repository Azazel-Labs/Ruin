//! 3D views drawn on the GPU ([`crate::render::view3d`]): each view's geometry kept in buffers by the slots its
//! [`Scene3d`] gives, its image a texture drawn with depth and multisampling, where it would otherwise upload
//! the pixels the CPU draws.

use std::collections::HashMap;
use std::sync::Mutex;

use crate::render::{
    BLOCK_STRIDE, CAPSULE_VERTEX_STRIDE, CUBE_VERTEX_STRIDE, FLAT_STRIDE, Frame3dJob, ROUND_STRIDE, Scene3d, Slots,
    VIEW3D_UNIFORMS_SIZE, unit_meshes,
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
    /// Round, block, flat and hidden-line pipelines by sample count.
    pipelines: Mutex<HashMap<u32, std::sync::Arc<[wgpu::RenderPipeline; 4]>>>,
}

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
                    has_dynamic_offset: false,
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

    /// The round, block, flat and hidden-line pipelines drawing `samples` samples a pixel.
    fn pipelines(&self, device: &wgpu::Device, samples: u32) -> std::sync::Arc<[wgpu::RenderPipeline; 4]> {
        let mut map = self.pipelines.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        map.entry(samples)
            .or_insert_with(|| {
                let round_attrs = wgpu::vertex_attr_array![0 => Float32x4];
                let round_instance =
                    wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4];
                let block_attrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3];
                let block_instance = wgpu::vertex_attr_array![
                    2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
                ];
                let flat_attrs = wgpu::vertex_attr_array![
                    0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
                    5 => Float32x4, 6 => Float32x4, 7 => Float32x4, 8 => Float32x4, 9 => Uint32x4
                ];
                // Solids write depth and replace; flat shapes test it, Greater or (hidden lines) Less, and blend.
                let solid = (true, wgpu::CompareFunction::Greater, None, "fs_lit");
                let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);
                let make = |entry: &str,
                            vertex: (u64, &[wgpu::VertexAttribute]),
                            instance: Option<(u64, &[wgpu::VertexAttribute])>,
                            cull: Option<wgpu::Face>,
                            (write, compare, blend, fragment): (
                    bool,
                    wgpu::CompareFunction,
                    Option<wgpu::BlendState>,
                    &str,
                )| {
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
                            cull_mode: cull,
                            ..Default::default()
                        },
                        depth_stencil: Some(wgpu::DepthStencilState {
                            format: DEPTH,
                            depth_write_enabled: Some(write),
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
                            entry_point: Some(fragment),
                            compilation_options: Default::default(),
                            targets: &[Some(wgpu::ColorTargetState {
                                format: FORMAT,
                                blend,
                                write_mask: wgpu::ColorWrites::ALL,
                            })],
                        }),
                        multiview_mask: None,
                        cache: None,
                    })
                };
                std::sync::Arc::new([
                    make(
                        "vs_round",
                        (CAPSULE_VERTEX_STRIDE, &round_attrs),
                        Some((ROUND_STRIDE, &round_instance)),
                        Some(wgpu::Face::Back),
                        solid,
                    ),
                    make(
                        "vs_block",
                        (CUBE_VERTEX_STRIDE, &block_attrs),
                        Some((BLOCK_STRIDE, &block_instance)),
                        None,
                        solid,
                    ),
                    make(
                        "vs_flat",
                        (FLAT_STRIDE, &flat_attrs),
                        None,
                        None,
                        (false, wgpu::CompareFunction::Greater, over, "fs_flat"),
                    ),
                    make(
                        "vs_hidden",
                        (FLAT_STRIDE, &flat_attrs),
                        None,
                        None,
                        (false, wgpu::CompareFunction::Less, over, "fs_flat"),
                    ),
                ])
            })
            .clone()
    }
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
    uniforms: wgpu::Buffer,
    bind: wgpu::BindGroup,
    /// Whether a frame drew it, since the views were last looked over.
    seen: bool,
}

/// The multisampled color and the depth targets views draw into, by size and sample count.
type Targets = HashMap<(u32, u32, u32), (Option<wgpu::Texture>, wgpu::Texture, bool)>;

/// The 3D views a renderer draws.
#[derive(Default)]
pub(crate) struct Views3d {
    views: HashMap<u64, View3dGpu>,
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
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("ruin 3D view"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage,
                view_formats: &[],
            })
        });
        let view = self.views.entry(key).or_insert_with(|| {
            let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ruin 3D uniforms"),
                size: VIEW3D_UNIFORMS_SIZE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ruin 3D"),
                layout: &shared.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniforms.as_entire_binding(),
                }],
            });
            View3dGpu {
                scene: Scene3d::default(),
                rounds: Instances::default(),
                blocks: Instances::default(),
                flat_verts: Arena::default(),
                flat_index: Arena::default(),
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
        queue.write_buffer(&view.uniforms, 0, bytemuck::cast_slice(&job.uniforms));

        let samples = crate::render::supported_samples(job.samples, supported);
        let (color, depth, used) = self
            .targets
            .entry((job.size.0, job.size.1, samples))
            .or_insert_with(|| {
                let target = |label, format| {
                    device.create_texture(&wgpu::TextureDescriptor {
                        label: Some(label),
                        size,
                        mip_level_count: 1,
                        sample_count: samples,
                        dimension: wgpu::TextureDimension::D2,
                        format,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                };
                let color = (samples > 1).then(|| target("ruin 3D samples", FORMAT));
                (color, target("ruin 3D depth", DEPTH), true)
            });
        *used = true;
        let out = texture.create_view(&Default::default());
        let samples_view = color.as_ref().map(|t| t.create_view(&Default::default()));
        let depth_view = depth.create_view(&Default::default());
        let pipelines = shared.pipelines(device, samples);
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
        rp.set_bind_group(0, &view.bind, &[]);
        if let (Some(b), false) = (&view.blocks.buffer, view.scene.blocks.is_empty()) {
            let (verts, index, count) = &shared.cube;
            rp.set_pipeline(&pipelines[1]);
            rp.set_vertex_buffer(0, verts.slice(..));
            rp.set_vertex_buffer(1, b.slice(..));
            rp.set_index_buffer(index.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..*count, 0, 0..view.scene.blocks.len());
        }
        if let (Some(b), false) = (&view.rounds.buffer, view.scene.rounds.is_empty()) {
            let (verts, index, count) = &shared.capsules[job.lod.min(shared.capsules.len() - 1)];
            rp.set_pipeline(&pipelines[0]);
            rp.set_vertex_buffer(0, verts.slice(..));
            rp.set_vertex_buffer(1, b.slice(..));
            rp.set_index_buffer(index.slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(0..*count, 0, 0..view.scene.rounds.len());
        }
        if let (Some(v), Some(i)) = (&view.flat_verts.buffer, &view.flat_index.buffer) {
            rp.set_vertex_buffer(0, v.slice(..));
            rp.set_index_buffer(i.slice(..), wgpu::IndexFormat::Uint32);
            for (pipeline, draws) in [
                (&pipelines[3], &view.scene.hidden_draws),
                (&pipelines[2], &view.scene.flat_draws),
            ] {
                if draws.is_empty() {
                    continue;
                }
                rp.set_pipeline(pipeline);
                for r in draws {
                    rp.draw_indexed(r.clone(), 0, 0..1);
                }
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
/// the adapter's own texture format features, so 3D views can be drawn with every sample count it supports. With the
/// feature `precompiled`, on Direct3D 12, the one that takes shaders compiled ahead too.
pub fn wanted_features(adapter: &wgpu::Adapter) -> wgpu::Features {
    #[cfg(all(feature = "precompiled", windows))]
    let ahead = ruin_precompiled::wanted_features(adapter);
    #[cfg(not(all(feature = "precompiled", windows)))]
    let ahead = wgpu::Features::empty();
    crate::gpu::timing_features(adapter)
        | (adapter.features() & wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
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
