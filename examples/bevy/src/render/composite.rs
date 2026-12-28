//! The passes between a camera's picture and the texture its pages are in.

use std::collections::HashMap;

use bevy::camera::CompositingSpace;
use ruin::paint::Blend;
use wgpu::util::DeviceExt;

/// Which of the shader's fragments a pipeline runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Step {
    /// What's under the pages, into their texture.
    Under,
    /// The pages over the picture.
    Over,
    /// The pages, drawn over what was under them already, in place of the picture.
    Instead,
}

/// The pipelines, made as cameras need them.
pub(super) struct Composite {
    shader: wgpu::ShaderModule,
    picture: wgpu::BindGroupLayout,
    page: wgpu::BindGroupLayout,
    under: wgpu::PipelineLayout,
    over: wgpu::PipelineLayout,
    pipelines: HashMap<Key, wgpu::RenderPipeline>,
}

/// What a pipeline is made for: the spaces are the shader's `SPACE`, `MIX` and `INTO`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    step: Step,
    space: u32,
    mix: u32,
    into: u32,
    format: wgpu::TextureFormat,
    blend: Option<wgpu::BlendState>,
}

/// The texture of a camera's pages, and where it goes.
pub(super) struct Target {
    pub size: (u32, u32),
    pub origin: (u32, u32),
    pub format: wgpu::TextureFormat,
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
    /// How the pages were blended, which is how they go over the picture.
    pub mix: Blend,
    pub into: Dest<'a>,
}

/// What a pass draws into.
pub(super) struct Dest<'a> {
    pub attachment: wgpu::RenderPassColorAttachment<'a>,
    pub format: wgpu::TextureFormat,
    /// The space colors are written in: the picture's own, or linear.
    pub space: Option<CompositingSpace>,
    pub blend: Option<wgpu::BlendState>,
    /// The only part drawn: x, y, width and height.
    pub scissor: Option<[u32; 4]>,
}

impl Dest<'_> {
    /// All of `view`, whatever it holds.
    pub fn whole(view: &wgpu::TextureView, format: wgpu::TextureFormat, space: Option<CompositingSpace>) -> Dest<'_> {
        Dest {
            attachment: wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Every pixel is written.
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            },
            format,
            space,
            blend: None,
            scissor: None,
        }
    }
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

    /// A texture for pages `size` big that goes at `origin` of its camera's picture.
    pub fn target(
        &self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size: (u32, u32),
        origin: (u32, u32),
    ) -> Target {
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
            format,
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
            format,
            view,
            page,
            place,
        }
    }

    /// Records one pass for the pages in `target`.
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
        let into = pass.into;
        let pipeline = self.pipeline(
            device,
            Key {
                step: pass.step,
                space: space_number(pass.space),
                mix: match pass.mix {
                    Blend::Linear => space_number(Some(CompositingSpace::Linear)),
                    Blend::Srgb => space_number(Some(CompositingSpace::Srgb)),
                },
                into: space_number(into.space),
                format: into.format,
                blend: into.blend,
            },
        );
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(match pass.step {
                Step::Under => "ruin composite: under the page",
                Step::Over | Step::Instead => "ruin composite: page",
            }),
            color_attachments: &[Some(into.attachment)],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if let Some([x, y, w, h]) = into.scissor {
            rp.set_scissor_rect(x, y, w, h);
        }
        rp.set_pipeline(pipeline);
        rp.set_bind_group(0, &group, &[]);
        if pass.step != Step::Under {
            rp.set_bind_group(1, &target.page, &[]);
        }
        rp.draw(0..3, 0..1);
    }

    fn pipeline(&mut self, device: &wgpu::Device, key: Key) -> &wgpu::RenderPipeline {
        self.pipelines.entry(key).or_insert_with(|| {
            let (entry, layout) = match key.step {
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
                        constants: &[
                            ("SPACE", f64::from(key.space)),
                            ("MIX", f64::from(key.mix)),
                            ("INTO", f64::from(key.into)),
                        ],
                        ..Default::default()
                    },
                    targets: &[Some(wgpu::ColorTargetState {
                        format: key.format,
                        blend: key.blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }
}
