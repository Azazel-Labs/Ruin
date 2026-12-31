//! A frame kept from render to render ([`Renderer::set_retained`]): the root pass draws into a texture of the
//! renderer's own, again only where the core says it may have changed ([`RenderCore::root_damage`]), and the
//! texture is copied into the target, or drawn into one that takes no copies. While most of the page changes, frame
//! after frame, it's drawn straight into the target instead ([`straight`]).

use crate::Change;
use crate::gpu::{Renderer, texture_desc};
use crate::render::{BUSY, PassItem};

/// Whether a frame is drawn straight into the target rather than kept, `big` being how many in a row, with this one,
/// changed most of the page, and `fits` whether the kept texture is the target's size: a window being resized would
/// need another for each frame.
fn straight(big: u32, fits: bool) -> bool {
    big > if fits { BUSY } else { 0 }
}

/// The kept frame, and what fills the backdrop under what's drawn again in it.
pub(crate) struct Retained {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    /// Whether the texture holds the frame drawn at the core's last look.
    pub(crate) drawn: bool,
    fill: Option<Fill>,
    /// What draws it into a target that can't be copied into ([`Retained::show`]).
    show: Option<Show>,
}

struct Show {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// The frame's texture, once it's shown.
    bind: Option<wgpu::BindGroup>,
}

struct Fill {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// The color the bind group's buffer holds, and the bind group.
    color: Option<([f32; 4], wgpu::BindGroup)>,
}

impl Retained {
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat, size: wgpu::Extent3d) -> Retained {
        let texture = device.create_texture(&texture_desc(
            "ruin kept frame",
            (size.width, size.height),
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
        ));
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Retained {
            texture,
            view,
            drawn: false,
            fill: None,
            show: None,
        }
    }

    /// Puts the frame into `target`, whose format is the renderer's, `format`: a copy, or a draw where it takes none.
    pub(crate) fn show(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        format: wgpu::TextureFormat,
    ) {
        let into = target.texture();
        if into.usage().contains(wgpu::TextureUsages::COPY_DST) {
            encoder.copy_texture_to_texture(self.texture.as_image_copy(), into.as_image_copy(), into.size());
            return;
        }
        let show = self.show.get_or_insert_with(|| Show::new(device, format));
        let bind = show.bind.get_or_insert_with(|| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ruin show kept frame"),
                layout: &show.layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&self.view),
                }],
            })
        });
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ruin show kept frame"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    // Every texel is drawn: a clear only says that what's there needn't be read.
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        rp.set_pipeline(&show.pipeline);
        rp.set_bind_group(0, &*bind, &[]);
        rp.draw(0..3, 0..1);
    }

    /// Makes what fills with `color` ([`Retained::fill`]), when it isn't yet.
    pub(crate) fn fill_with(&mut self, device: &wgpu::Device, format: wgpu::TextureFormat, color: wgpu::Color) {
        let fill = self.fill.get_or_insert_with(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("ruin backdrop fill"),
                source: wgpu::ShaderSource::Wgsl(crate::render::shaders::FILL.wgsl.into()),
            });
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ruin backdrop fill"),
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
                label: Some("ruin backdrop fill"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
            let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("ruin backdrop fill"),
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
                label: Some("ruin backdrop fill"),
                size: 16,
                usage: wgpu::BufferUsages::UNIFORM,
                mapped_at_creation: true,
            });
            // A lost device maps nothing, and draws nothing.
            if let Ok(mut mapped) = buffer.slice(..).get_mapped_range_mut() {
                mapped.copy_from_slice(bytemuck::cast_slice(&c));
            }
            buffer.unmap();
            let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("ruin backdrop fill"),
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

impl Show {
    /// What draws the frame into a target of `format`, texel by texel.
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Show {
        let label = Some("ruin show kept frame");
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(include_str!("show.wgsl").into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: false },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label,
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
                targets: &[Some(format.into())],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
        Show {
            pipeline,
            layout,
            bind: None,
        }
    }
}

impl Renderer {
    /// Keeps the frame from render to render and draws it again only where the page may have changed, copying it
    /// into the target, or stops. That saves the GPU most of a frame when little changes (a counter, a hover, a
    /// caret). While most of it changes, frame after frame, or the target's size does, frames are drawn whole, straight
    /// into the target. It's used while there's a backdrop ([`Renderer::set_backdrop`]) and the target is the renderer's
    /// format (or that with or without sRGB encoding, where it can be copied into, `COPY_DST`; one that can't is drawn
    /// into); a frame is drawn whole otherwise, as it is when this is off, the default. Leave it off when drawing over a
    /// frame of the host's.
    pub fn set_retained(&mut self, on: bool) -> Change {
        let change = Change::set(&mut self.retain, on);
        if change.changed() {
            if let Some(r) = self.retained.take() {
                self.retired.texture(r.texture);
            }
            self.core.set_root_damage(on);
        }
        change
    }

    /// The kept frame to draw into for `target`, if one is used: made or made again for its size.
    pub(crate) fn retained_for(&mut self, target: &wgpu::Texture) -> Option<&mut Retained> {
        let fits = match target.usage().contains(wgpu::TextureUsages::COPY_DST) {
            true => target.format().remove_srgb_suffix() == self.format.remove_srgb_suffix(),
            false => target.format() == self.format,
        };
        let usable = self.retain && self.backdrop.is_some() && fits;
        let size = target.size();
        let fits = self.retained.as_ref().is_some_and(|r| r.texture.size() == size);
        // A target of the other encoding is only copied into, and one with a backdrop over it may take no copies out.
        let straight = straight(self.core.root_mostly_changed(), fits)
            && target.format() == self.format
            && !(self.core.passes().first())
                .is_some_and(|root| root.items.iter().any(|item| matches!(item, PassItem::Backdrop(_))));
        if !usable || straight {
            return None;
        }
        if !fits {
            let mut new = Retained::new(&self.device, self.format, size);
            // Another size draws with the same pipelines.
            if let Some(old) = self.retained.take() {
                new.fill = old.fill;
                new.show = old.show.map(|show| Show { bind: None, ..show });
                self.retired.texture(old.texture);
            }
            self.retained = Some(new);
        }
        self.retained.as_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_that_change_most_of_the_page_are_drawn_straight_after_a_few() {
        assert!(!straight(0, true) && !straight(1, true) && !straight(BUSY, true));
        assert!(straight(BUSY + 1, true));
        // At another size, from the first; a small change has the frame kept from there.
        assert!(straight(1, false));
        assert!(!straight(0, false));
    }
}
