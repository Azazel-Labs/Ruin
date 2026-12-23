//! The passes between a camera's picture and a page's texture.

use std::collections::HashMap;

use bevy::camera::CompositingSpace;
use wgpu::util::DeviceExt;

use super::FORMAT;

/// Which of the shader's fragments a pipeline runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Step {
    /// What's under the page, into its texture.
    Under,
    /// The page over the picture.
    Over,
    /// The page, drawn over what was under it already, in place of the picture.
    Instead,
}

/// The pipelines, made as cameras need them.
pub(super) struct Composite {
    shader: wgpu::ShaderModule,
    picture: wgpu::BindGroupLayout,
    page: wgpu::BindGroupLayout,
    under: wgpu::PipelineLayout,
    over: wgpu::PipelineLayout,
    pipelines: HashMap<(Step, u32, wgpu::TextureFormat), wgpu::RenderPipeline>,
}

/// A page's own texture, and where it goes.
pub(super) struct Target {
    pub size: (u32, u32),
    pub origin: (u32, u32),
    pub view: wgpu::TextureView,
    page: wgpu::BindGroup,
    place: wgpu::Buffer,
}

/// The picture a pass reads, and what it writes.
pub(super) struct Pass<'a> {
    pub step: Step,
    pub picture: &'a wgpu::TextureView,
    /// The space the picture's colors are in.
    pub space: Option<CompositingSpace>,
    pub into: &'a wgpu::TextureView,
    pub format: wgpu::TextureFormat,
}

/// The shader's `SPACE`.
fn space_number(space: Option<CompositingSpace>) -> u32 {
    match space {
        None | Some(CompositingSpace::Linear) => 0,
        Some(CompositingSpace::Srgb) => 1,
        Some(CompositingSpace::Oklab) => 2,
    }
}

impl Composite {
    pub fn new(device: &wgpu::Device) -> Composite {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin composite"),
            source: wgpu::ShaderSource::Wgsl(include_str!("composite.wgsl").into()),
        });
        let texture = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let uniform = wgpu::BindGroupLayoutEntry {
            binding: 1,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(16),
            },
            count: None,
        };
        let picture = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin composite: picture"),
            entries: &[texture, uniform],
        });
        let page = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin composite: page"),
            entries: &[texture],
        });
        // The pass that draws into the page's texture can't also bind it.
        let layout = |groups: &[Option<&wgpu::BindGroupLayout>]| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("ruin composite"),
                bind_group_layouts: groups,
                immediate_size: 0,
            })
        };
        Composite {
            under: layout(&[Some(&picture)]),
            over: layout(&[Some(&picture), Some(&page)]),
            shader,
            picture,
            page,
            pipelines: HashMap::new(),
        }
    }

    /// A texture for a page `size` big that goes at `origin` of its camera's picture.
    pub fn target(&self, device: &wgpu::Device, size: (u32, u32), origin: (u32, u32)) -> Target {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ruin page"),
            size: wgpu::Extent3d {
                width: size.0,
                height: size.1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            // Copied from by `backdrop-filter`.
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let page = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin composite: page"),
            layout: &self.page,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            }],
        });
        let place: Vec<u8> = [origin.0, origin.1, size.0, size.1]
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        let place = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ruin composite: place"),
            contents: &place,
            usage: wgpu::BufferUsages::UNIFORM,
        });
        Target {
            size,
            origin,
            view,
            page,
            place,
        }
    }

    /// Records one pass for the page in `target`.
    pub fn draw(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder, target: &Target, pass: Pass<'_>) {
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin composite: picture"),
            layout: &self.picture,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(pass.picture),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: target.place.as_entire_binding(),
                },
            ],
        });
        let pipeline = self.pipeline(device, pass.step, space_number(pass.space), pass.format);
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(match pass.step {
                Step::Under => "ruin composite: under the page",
                Step::Over | Step::Instead => "ruin composite: page",
            }),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: pass.into,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Every pixel is written.
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[]);
        if pass.step != Step::Under {
            rp.set_bind_group(1, &target.page, &[]);
        }
        rp.draw(0..3, 0..1);
    }

    fn pipeline(
        &mut self,
        device: &wgpu::Device,
        step: Step,
        space: u32,
        format: wgpu::TextureFormat,
    ) -> &wgpu::RenderPipeline {
        self.pipelines.entry((step, space, format)).or_insert_with(|| {
            let (entry, layout) = match step {
                Step::Under => ("under", &self.under),
                Step::Over => ("over", &self.over),
                Step::Instead => ("instead", &self.over),
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("ruin composite"),
                layout: Some(layout),
                vertex: wgpu::VertexState {
                    module: &self.shader,
                    entry_point: Some("whole"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &self.shader,
                    entry_point: Some(entry),
                    compilation_options: wgpu::PipelineCompilationOptions {
                        constants: &[("SPACE", f64::from(space))],
                        ..Default::default()
                    },
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }
}
