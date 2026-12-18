//! A frame kept from render to render ([`Renderer::set_retained`]): the root pass draws into a texture of the
//! renderer's own, again only where the core says it may have changed ([`RenderCore::root_damage`]), and the
//! texture is copied into the target.

use crate::Renderer;

/// Fills a scissored rectangle with one color, replacing what's there: the backdrop under a piece of the frame
/// drawn again.
const FILL: &str = "
@group(0) @binding(0) var<uniform> color: vec4<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs() -> @location(0) vec4<f32> {
    return color;
}
";

/// The kept frame, and what fills the backdrop under what's drawn again in it.
pub(crate) struct Retained {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    /// Whether the texture holds the frame drawn at the core's last look.
    pub(crate) drawn: bool,
    fill: Option<Fill>,
}

struct Fill {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// The color the bind group's buffer holds, and the bind group.
    color: Option<([f32; 4], wgpu::BindGroup)>,
}

impl Retained {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, size: wgpu::Extent3d) -> Retained {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("sprig kept frame"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Retained {
            texture,
            view,
            drawn: false,
            fill: None,
        }
    }

    /// Makes what fills with `color` ([`Retained::fill`]), when it isn't yet.
    pub(crate) fn fill_with(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, color: wgpu::Color) {
        let fill = self.fill.get_or_insert_with(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("sprig backdrop fill"),
                source: wgpu::ShaderSource::Wgsl(FILL.into()),
            });
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("sprig backdrop fill"),
                entries: &[wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            });
            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("sprig backdrop fill"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("sprig backdrop fill"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            });
            Fill {
                pipeline,
                layout,
                color: None,
            }
        });
        let c = [color.r, color.g, color.b, color.a].map(|v| v as f32);
        if fill.color.as_ref().is_none_or(|(was, _)| *was != c) {
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("sprig backdrop fill"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM,
                mapped_at_creation: true,
            });
            buffer
                .slice(..)
                .get_mapped_range_mut()
                .expect("mapped at creation")
                .copy_from_slice(bytemuck::cast_slice(&c));
            buffer.unmap();
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("sprig backdrop fill"),
                layout: &fill.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buffer.as_entire_binding(),
                }],
            });
            fill.color = Some((c, bind));
        }
    }

    /// The pipeline and bind group that fill with the color [`Retained::fill_with`] last made them for.
    pub(crate) fn fill(&self) -> Option<(&wgpu::RenderPipeline, &wgpu::BindGroup)> {
        let fill = self.fill.as_ref()?;
        Some((&fill.pipeline, &fill.color.as_ref()?.1))
    }
}

impl Renderer {
    /// Keeps the frame from render to render and draws it again only where the page may have changed, copying it
    /// into the target, or stops. That saves the GPU most of a frame when little changes (a counter, a hover, a
    /// caret). It's used while there's a backdrop ([`Renderer::set_backdrop`]) and the target is the renderer's
    /// format (or its sRGB form) and can be copied into (`COPY_DST`); a frame is drawn whole otherwise, as it is
    /// when this is off, the default. Leave it off when drawing over a frame of the host's.
    pub fn set_retained(&mut self, on: bool) {
        if on != self.retain {
            self.retain = on;
            if let Some(r) = self.retained.take() {
                self.retired.texture(r.texture);
            }
            self.core.set_root_damage(on);
        }
    }

    /// The kept frame to draw into for `target`, if one is used: made or made again for its size.
    pub(crate) fn retained_for(&mut self, target: &wgpu::Texture) -> Option<&mut Retained> {
        let usable = self.retain
            && self.backdrop.is_some()
            && target.format().remove_srgb_suffix() == self.format
            && target.usage().contains(wgpu::TextureUsages::COPY_DST);
        if !usable {
            if let Some(r) = &mut self.retained {
                r.drawn = false;
            }
            return None;
        }
        let size = target.size();
        if self.retained.as_ref().is_none_or(|r| r.texture.size() != size) {
            let new = Retained::new(&self.device, self.format, size);
            if let Some(old) = self.retained.replace(new) {
                self.retired.texture(old.texture);
            }
        }
        self.retained.as_mut()
    }
}
