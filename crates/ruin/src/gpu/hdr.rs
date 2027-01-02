//! An HDR page on a display ([`crate::render::hdr`]): the textures and pipelines its passes are drawn with.

use crate::Change;
use crate::gpu::capture::read_back;
use crate::gpu::{Blend, HostDraw, Renderer, is_srgb, texture_desc};
use crate::paint::cpu::Image;
use crate::render::hdr::{self, Bloom, Display, Encoding, Light, Pass, Stage, Surface};

/// The format of the page's texture and the bloom's.
const LIGHT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Shows an HDR page on a display: the page is drawn into a float texture of its ([`HdrOutput::page`]), by a renderer
/// made with [`Renderer::hdr`](crate::gpu::Renderer::hdr) and [`Blend::Srgb`](crate::gpu::Blend::Srgb), and
/// [`HdrOutput::render`] makes it what the display takes, with a bloom around what's brighter than white.
///
/// ```no_run
/// # use ruin::gpu::{Blend, HdrOutput, Renderer, wgpu};
/// # fn frame(device: &wgpu::Device, queue: &wgpu::Queue, list: &ruin::paint::DisplayList,
/// #     engine: &mut dyn ruin::text::GlyphSource, target: &wgpu::TextureView) {
/// let mut renderer = Renderer::hdr(device, HdrOutput::PAGE_FORMAT, Blend::Srgb);
/// let mut output = HdrOutput::new(device, wgpu::TextureFormat::Rgba8Unorm);
/// renderer.prepare(device, queue, list, engine);
/// let mut encoder = device.create_command_encoder(&Default::default());
/// renderer.render(&mut encoder, output.page(device, (800, 600)));
/// output.render(device, queue, &mut encoder, target, Light::when(renderer.has_light()));
/// queue.submit([encoder.finish()]);
/// # }
/// ```
///
/// An engine that blooms and tone maps its own scene doesn't need one: it draws the page into its scene's light
/// ([`Blend::Linear`](crate::gpu::Blend::Linear)), and Ruin's bloom would only be a second.
pub struct HdrOutput {
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// By [`Stage`].
    pipelines: [wgpu::RenderPipeline; 4],
    format: wgpu::TextureFormat,
    display: Display,
    bloom: Bloom,
    uniforms: Option<wgpu::Buffer>,
    /// The page's texture and the bloom's levels, made for the size last asked for.
    page: Option<(wgpu::TextureView, (u32, u32))>,
    levels: Vec<wgpu::TextureView>,
    /// The passes, what they're bound with, and whether that's still so.
    passes: Vec<Pass>,
    binds: Vec<wgpu::BindGroup>,
    /// What the last passes were made for.
    made_for: Option<(Light, Display, Bloom)>,
    none: wgpu::TextureView,
}

impl HdrOutput {
    /// The format of the page's texture: what the renderer that draws it is made for.
    pub const PAGE_FORMAT: wgpu::TextureFormat = LIGHT;

    /// One that draws into `format` targets: at first for an SDR display, with a bloom ([`Bloom::default`]).
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> HdrOutput {
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin hdr"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(hdr::UNIFORM_SIZE),
                    },
                    count: None,
                },
                texture(1),
                texture(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin hdr"),
            source: wgpu::ShaderSource::Wgsl(hdr::SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin hdr"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |stage: Stage| {
            let blend = (stage == Stage::Up).then_some(wgpu::BlendState {
                color: wgpu::BlendComponent {
                    src_factor: wgpu::BlendFactor::One,
                    dst_factor: wgpu::BlendFactor::SrcAlpha,
                    operation: wgpu::BlendOperation::Add,
                },
                alpha: wgpu::BlendComponent::REPLACE,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(match stage {
                    Stage::Bright => "ruin hdr: light past white",
                    Stage::Down => "ruin hdr: bloom, halved",
                    Stage::Up => "ruin hdr: bloom, doubled",
                    Stage::Out => "ruin hdr: to the display",
                }),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(stage.entry()),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: if stage == Stage::Out { format } else { LIGHT },
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        HdrOutput {
            pipelines: [Stage::Bright, Stage::Down, Stage::Up, Stage::Out].map(pipeline),
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("ruin hdr"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            layout,
            format,
            display: Display {
                // An sRGB format encodes what it's given.
                encoding: if is_srgb(format) {
                    Encoding::Linear(1.0)
                } else {
                    Encoding::Srgb
                },
                headroom: 1.0,
            },
            bloom: Bloom::default(),
            uniforms: None,
            page: None,
            levels: Vec::new(),
            passes: Vec::new(),
            binds: Vec::new(),
            made_for: None,
            none: light_texture(device, "ruin hdr nothing", (1, 1)),
        }
    }

    /// The format of the targets it draws into.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// Sets what the display shows and how it's told to: again each time the window moves to another, or its
    /// brightness changes.
    pub fn set_display(&mut self, display: Display) -> Change {
        Change::set(&mut self.display, display)
    }

    pub fn display(&self) -> Display {
        self.display
    }

    /// Sets the glow around what's brighter than white: [`Bloom::NONE`] when whoever shows the page blooms it.
    pub fn set_bloom(&mut self, bloom: Bloom) -> Change {
        Change::set(&mut self.bloom, bloom)
    }

    pub fn bloom(&self) -> Bloom {
        self.bloom
    }

    /// The texture to draw the page into, `size` big: the same one until the size changes, so a page that didn't change
    /// needn't be drawn into it again.
    pub fn page(&mut self, device: &wgpu::Device, size: (u32, u32)) -> &wgpu::TextureView {
        let size = (size.0.max(1), size.1.max(1));
        if self.page.as_ref().is_none_or(|p| p.1 != size) {
            self.levels.clear();
            self.made_for = None;
            self.page = None;
        }
        &self
            .page
            .get_or_insert_with(|| (light_texture(device, "ruin hdr page", size), size))
            .0
    }

    /// How many passes the last [`HdrOutput::render`] drew: one without a bloom.
    pub fn passes(&self) -> usize {
        self.passes.len()
    }

    /// Draws the page last drawn into [`HdrOutput::page`] into `target`, as big as it is. `light` says whether anything
    /// may be past white ([`Renderer::has_light`], or a canvas the host drew): without it there's nothing to bloom, and no pass or texture for it.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        light: Light,
    ) {
        profiling::scope!("ruin hdr output");
        let Some(size) = self.page.as_ref().map(|p| p.1) else {
            return;
        };
        if self.made_for != Some((light, self.display, self.bloom)) {
            self.make(device, queue, size, light);
        }
        encoder.push_debug_group("ruin hdr output");
        for (pass, bind) in self.passes.iter().zip(&self.binds) {
            let view = match pass.to {
                Surface::Level(k) => &self.levels[k as usize],
                Surface::Page | Surface::Target => target,
            };
            let pipeline = &self.pipelines[pass.stage as usize];
            let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(match pass.stage {
                    Stage::Bright => "light past white",
                    Stage::Down => "bloom, halved",
                    Stage::Up => "bloom, doubled",
                    Stage::Out => "to the display",
                }),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: match pass.stage {
                            Stage::Up => wgpu::LoadOp::Load,
                            _ => wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        },
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rp.set_pipeline(pipeline);
            rp.set_bind_group(0, bind, &[]);
            rp.draw(0..3, 0..1);
        }
        encoder.pop_debug_group();
    }

    /// The page `renderer` (made as [`HdrOutput`] says) last prepared or patched, `size` big, as this shows it. It must
    /// be one for `Rgba8Unorm`.
    pub fn capture(
        &mut self,
        renderer: &mut Renderer,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: (u32, u32),
    ) -> Image {
        let light = Light::when(renderer.has_light());
        self.image(device, queue, size, light, |encoder, page| {
            renderer.render(encoder, page)
        })
    }

    /// [`HdrOutput::capture`] with a host drawing into the canvases, as in [`Renderer::render_with`]: into a float target,
    /// where anything may be past white.
    pub fn capture_with(
        &mut self,
        renderer: &mut Renderer,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: (u32, u32),
        host: impl FnMut(&HostDraw<'_>, &mut wgpu::CommandEncoder),
    ) -> Image {
        self.image(device, queue, size, Light::PastWhite, |encoder, page| {
            renderer.render_with(encoder, page, host);
        })
    }

    /// The page that `draw` draws, `size` big, as this shows it.
    fn image(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: (u32, u32),
        light: Light,
        draw: impl FnOnce(&mut wgpu::CommandEncoder, &wgpu::TextureView),
    ) -> Image {
        let size = (size.0.max(1), size.1.max(1));
        let texture = device.create_texture(&texture_desc(
            "ruin image",
            size,
            self.format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        ));
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ruin hdr image"),
        });
        draw(&mut encoder, self.page(device, size));
        self.render(device, queue, &mut encoder, &view, light);
        read_back(device, queue, encoder, &texture, Blend::Srgb)
    }

    /// Makes the passes for a page of `size`, their textures and what they're bound with.
    fn make(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: (u32, u32), light: Light) {
        hdr::passes(&mut self.passes, size, self.display, self.bloom, light);
        self.made_for = Some((light, self.display, self.bloom));
        let levels = self.passes.iter().filter_map(|p| match p.to {
            Surface::Level(k) => Some(k as usize + 1),
            _ => None,
        });
        let levels = levels.max().unwrap_or(0);
        // Kept while nothing's bright, as what glows often comes and goes; but not without a bloom.
        if self.bloom.strength <= 0.0 {
            self.levels.clear();
        }
        while self.levels.len() < levels {
            let k = self.levels.len() as u32;
            self.levels
                .push(light_texture(device, "ruin hdr bloom", hdr::level_size(size, k)));
        }
        let bytes = self.passes.len() as u64 * hdr::UNIFORM_STRIDE;
        if self.uniforms.as_ref().is_none_or(|b| b.size() < bytes) {
            self.uniforms = Some(device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ruin hdr"),
                size: bytes,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        let (Some(uniforms), Some((page, _))) = (&self.uniforms, &self.page) else {
            return;
        };
        self.binds.clear();
        for (i, pass) in self.passes.iter().enumerate() {
            let offset = i as u64 * hdr::UNIFORM_STRIDE;
            queue.write_buffer(uniforms, offset, bytemuck::bytes_of(&pass.uniforms));
            let from = match pass.from {
                Surface::Level(k) => &self.levels[k as usize],
                Surface::Page | Surface::Target => page,
            };
            let bloom = match pass.stage {
                Stage::Out if levels > 0 => &self.levels[0],
                _ => &self.none,
            };
            self.binds.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ruin hdr"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: uniforms,
                            offset,
                            size: wgpu::BufferSize::new(hdr::UNIFORM_SIZE),
                        }),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(from),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(bloom),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            }));
        }
    }
}

/// A float texture `size` big, to draw into and read; and to copy from, for tests and backdrops.
fn light_texture(device: &wgpu::Device, label: &str, size: (u32, u32)) -> wgpu::TextureView {
    let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::TEXTURE_BINDING
        | wgpu::TextureUsages::COPY_SRC
        | wgpu::TextureUsages::COPY_DST;
    device
        .create_texture(&texture_desc(label, size, LIGHT, usage))
        .create_view(&wgpu::TextureViewDescriptor::default())
}
