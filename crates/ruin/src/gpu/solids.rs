//! 3D views' solids drawn on the GPU ([`ruin::render::solids_job`]): each view's image is a texture this
//! renderer draws with depth, where it would otherwise upload the pixels the CPU draws.

use crate::render::{SOLID_STRIDE, SOLIDS_SHADER, SOLIDS_UNIFORMS_SIZE, SolidsJob};

/// The pipeline that draws solids, and its uniforms' layout: compiled the first time a page has solids.
pub(crate) struct SolidsPipeline {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl SolidsPipeline {
    pub(crate) fn new(device: &wgpu::Device) -> SolidsPipeline {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin solids"),
            source: wgpu::ShaderSource::Wgsl(SOLIDS_SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin solids"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(SOLIDS_UNIFORMS_SIZE),
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin solids"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let attributes = wgpu::vertex_attr_array![
            0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4,
            5 => Float32x4, 6 => Float32x4, 7 => Float32x4
        ];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ruin solids"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: SOLID_STRIDE,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        SolidsPipeline { pipeline, layout }
    }

    /// A texture `job` draws, as an external image's texture is: RGBA8 unorm, its colors premultiplied sRGB
    /// values. The draw is submitted on `queue` before it returns, so it's done before anything later samples it.
    /// The depth texture and buffers it draws with go to `retired`, the draw being submitted, and it takes them,
    /// and the texture it draws into, from there when it can (see [`crate::gpu::release`]).
    pub(crate) fn draw(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        job: &SolidsJob,
        retired: &mut crate::gpu::release::Retired,
        name: &str,
        timestamps: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::Texture {
        let size = wgpu::Extent3d {
            width: job.size.0,
            height: job.size.1,
            depth_or_array_layers: 1,
        };
        let mut target = |label, format, usage| {
            retired.reuse_texture(size, format, usage).unwrap_or_else(|| {
                device.create_texture(&wgpu::TextureDescriptor {
                    label: Some(label),
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format,
                    usage,
                    view_formats: &[],
                })
            })
        };
        let texture = target(
            "ruin solids",
            FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let depth = target("ruin solids depth", DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT);
        let mut buffer = |label, bytes: &[u8], usage: wgpu::BufferUsages| {
            let (len, usage) = ((bytes.len() as u64).max(16), usage | wgpu::BufferUsages::COPY_DST);
            let b = retired.reuse_buffer(len, usage).unwrap_or_else(|| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some(label),
                    size: len,
                    usage,
                    mapped_at_creation: false,
                })
            });
            queue.write_buffer(&b, 0, bytes);
            (b, len)
        };
        let (uniforms, uniforms_len) = buffer(
            "ruin solids uniforms",
            bytemuck::cast_slice(&job.uniforms),
            wgpu::BufferUsages::UNIFORM,
        );
        let (instances, instances_len) = buffer(
            "ruin solids instances",
            bytemuck::cast_slice(&job.instances),
            wgpu::BufferUsages::VERTEX,
        );
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin solids"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &uniforms,
                    offset: 0,
                    size: std::num::NonZeroU64::new(uniforms_len),
                }),
            }],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ruin solids"),
        });
        encoder.push_debug_group(name);
        {
            let color = texture.create_view(&Default::default());
            let depth = depth.create_view(&Default::default());
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(name),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: timestamps,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if job.count() > 0 {
                rp.set_pipeline(&self.pipeline);
                rp.set_bind_group(0, &bind, &[]);
                rp.set_vertex_buffer(0, instances.slice(..instances_len));
                rp.draw(0..4, 0..job.count());
            }
        }
        encoder.pop_debug_group();
        queue.submit([encoder.finish()]);
        retired.texture(depth);
        retired.buffer(uniforms);
        retired.buffer(instances);
        texture
    }
}
