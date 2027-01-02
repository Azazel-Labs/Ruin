//! What an engine adds to draw Ruin's 3D views on its GPU: buffers by id, eight pipelines, and a render pass a view, with
//! three more pipelines and a pass before it where a line may be hidden. It's ruin.h's "3D views on the backend's GPU", step
//! by step.

use std::collections::HashMap;
use std::sync::mpsc;

use ruin_capi::passes3d::*;
use ruin_capi::render::{RuinCore, ruin_core_clear_writes, ruin_core_texture_writes};

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// What every device draws with; one with more would ask for the pass' own count.
const SAMPLES: u32 = 4;
/// The bytes from one call's uniforms to the next: what any device can start a binding at.
const STEP: usize = 256;

/// A getter's array, as a slice.
///
/// # Safety
///
/// `core` is live, and isn't changed while the slice is used.
pub unsafe fn list<'a, T>(
    core: *mut RuinCore,
    get: unsafe extern "C" fn(*mut RuinCore, *mut usize) -> *const T,
) -> &'a [T] {
    let mut count = 0;
    // SAFETY: as the caller promises; the array has as many items as the getter counts.
    unsafe {
        let first = get(core, &mut count);
        if count == 0 {
            &[]
        } else {
            std::slice::from_raw_parts(first, count)
        }
    }
}

/// How much a frame moved to the GPU.
#[derive(Default, Debug, Clone, Copy)]
pub struct Cost {
    pub buffer_bytes: usize,
    pub uniform_bytes: usize,
    pub calls: usize,
}

pub struct Backend {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Vec<wgpu::RenderPipeline>,
    /// What says where solids end, by the same numbers: blocks, rounds and meshes.
    far_pipelines: Vec<wgpu::RenderPipeline>,
    layout: wgpu::BindGroupLayout,
    /// What `fs_hidden` reads that from.
    far_layout: wgpu::BindGroupLayout,
    buffers: HashMap<u32, wgpu::Buffer>,
    /// The views' textures, by the id a page's items name them with.
    pub textures: HashMap<u32, wgpu::Texture>,
}

impl Backend {
    /// `None` without a GPU.
    pub fn new() -> Option<Backend> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = block_on(instance.request_adapter(&Default::default())).ok()?;
        println!("drawing on {}", adapter.get_info().name);
        let (device, queue) = block_on(adapter.request_device(&Default::default())).ok()?;
        let wgsl = ruin_view3d_shader_wgsl();
        // SAFETY: a shader's string is `len` bytes of UTF-8, there for as long as the library is.
        let wgsl = unsafe { std::str::from_utf8(std::slice::from_raw_parts(wgsl.ptr.cast(), wgsl.len)) }.ok()?;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let far_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let pipelines = (0..=RUIN_PIPELINE3D_HIDDEN)
            .map(|which| pipeline(&device, &module, [&layout, &far_layout], which, false))
            .collect();
        let far_pipelines = (0..=RUIN_PIPELINE3D_MESH)
            .map(|which| pipeline(&device, &module, [&layout, &far_layout], which, true))
            .collect();
        Some(Backend {
            device,
            queue,
            pipelines,
            far_pipelines,
            layout,
            far_layout,
            buffers: HashMap::new(),
            textures: HashMap::new(),
        })
    }

    /// Draws the 3D views `core` has to draw again.
    pub fn draw(&mut self, core: *mut RuinCore) -> Cost {
        // SAFETY: the caller's core is live, and only the last call here changes it, after the slices' last use.
        unsafe {
            let passes = list(core, ruin_core_passes3d);
            let calls = list(core, ruin_core_calls3d);
            let mut cost = Cost {
                calls: calls.len(),
                ..Cost::default()
            };
            for id in list(core, ruin_core_buffer_drops3d) {
                self.buffers.remove(id);
            }
            for w in list(core, ruin_core_buffer_writes3d) {
                let buffer = self.buffers.entry(w.buffer).or_insert_with(|| {
                    let of = if w.index == 1 {
                        wgpu::BufferUsages::INDEX
                    } else {
                        wgpu::BufferUsages::VERTEX
                    };
                    self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: None,
                        size: w.size,
                        usage: of | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    })
                });
                self.queue
                    .write_buffer(buffer, w.offset, std::slice::from_raw_parts(w.data, w.len));
                cost.buffer_bytes += w.len;
            }
            for w in list(core, ruin_core_texture_writes)
                .iter()
                .filter(|w| w.pixels.is_null())
            {
                let usage = wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::COPY_SRC;
                self.textures
                    .insert(w.id, target(&self.device, (w.width, w.height), COLOR, 1, usage));
            }
            let uniforms = list(core, ruin_core_uniforms3d);
            cost.uniform_bytes = size_of_val(uniforms);
            let bind = self.uniforms(uniforms);
            let mut encoder = self.device.create_command_encoder(&Default::default());
            for (i, p) in passes.iter().enumerate() {
                let calls = &calls[p.first_call as usize..][..p.call_count as usize];
                let mut count = 0;
                let first = ruin_core_far_calls3d(core, i, &mut count);
                let far_calls = if count == 0 {
                    &[]
                } else {
                    std::slice::from_raw_parts(first, count)
                };
                self.pass(&mut encoder, p, [calls, far_calls], &bind);
            }
            self.queue.submit([encoder.finish()]);
            ruin_core_clear_writes(core);
            cost
        }
    }

    fn uniforms(&self, floats: &[f32]) -> wgpu::BindGroup {
        let each = floats.as_chunks::<{ RUIN_UNIFORMS3D_FLOATS as usize }>().0;
        let mut bytes = vec![0u8; each.len().max(1) * STEP];
        for (to, from) in bytes.as_chunks_mut::<STEP>().0.iter_mut().zip(each) {
            to[..size_of_val(from)].copy_from_slice(bytemuck::cast_slice(from));
        }
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.queue.write_buffer(&buffer, 0, &bytes);
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(u64::from(RUIN_UNIFORMS3D_FLOATS) * 4),
                }),
            }],
        })
    }

    fn pass(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        pass: &RuinPass3d,
        [calls, far_calls]: [&[RuinCall3d]; 2],
        bind: &wgpu::BindGroup,
    ) {
        let size = (pass.width, pass.height);
        let on = wgpu::TextureUsages::RENDER_ATTACHMENT;
        // Where solids end, for the lines they hide. Cleared alone, to 0, it says that nothing does.
        let far_size = if far_calls.is_empty() { (1, 1) } else { size };
        let far = target(
            &self.device,
            far_size,
            DEPTH,
            1,
            on | wgpu::TextureUsages::TEXTURE_BINDING,
        )
        .create_view(&Default::default());
        let far_bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.far_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&far),
            }],
        });
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(depth_of(&far, wgpu::StoreOp::Store)),
            ..Default::default()
        });
        self.replay(&mut rp, &self.far_pipelines, far_calls, bind);
        drop(rp);
        let color = target(&self.device, size, COLOR, SAMPLES, on).create_view(&Default::default());
        let depth = target(&self.device, size, DEPTH, SAMPLES, on).create_view(&Default::default());
        let out = self.textures[&pass.texture].create_view(&Default::default());
        let mut rp = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color,
                depth_slice: None,
                resolve_target: Some(&out),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(depth_of(&depth, wgpu::StoreOp::Discard)),
            ..Default::default()
        });
        rp.set_bind_group(2, &far_bind, &[]);
        self.replay(&mut rp, &self.pipelines, calls, bind);
    }

    fn replay(
        &self,
        rp: &mut wgpu::RenderPass<'_>,
        pipelines: &[wgpu::RenderPipeline],
        calls: &[RuinCall3d],
        bind: &wgpu::BindGroup,
    ) {
        for c in calls {
            rp.set_pipeline(&pipelines[c.pipeline as usize]);
            rp.set_bind_group(0, bind, &[c.uniforms * STEP as u32]);
            rp.set_vertex_buffer(0, self.buffers[&c.vertex_buffer].slice(c.vertex_offset..));
            if c.instance_buffer != 0 {
                rp.set_vertex_buffer(1, self.buffers[&c.instance_buffer].slice(c.instance_offset..));
            }
            rp.set_index_buffer(self.buffers[&c.index_buffer].slice(..), wgpu::IndexFormat::Uint32);
            rp.draw_indexed(c.first_index..c.first_index + c.index_count, 0, 0..c.instance_count);
        }
    }

    /// The texels of the view's texture `id`, and its width.
    pub fn read(&self, id: u32) -> (Vec<u8>, u32) {
        let texture = &self.textures[&id];
        let (width, height) = (texture.width(), texture.height());
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        let (done, wait) = mpsc::channel();
        buffer.map_async(wgpu::MapMode::Read, .., move |r| done.send(r).expect("someone waits"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the GPU finishes");
        wait.recv().expect("an answer").expect("the buffer maps");
        let mapped = buffer.get_mapped_range(..).expect("mapped");
        let texels = mapped
            .chunks(row as usize)
            .flat_map(|r| &r[..width as usize * 4])
            .copied()
            .collect();
        (texels, width)
    }
}

/// Depth to draw into, cleared to 0, which is far away.
fn depth_of(view: &wgpu::TextureView, store: wgpu::StoreOp) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(0.0),
            store,
        }),
        stencil_ops: None,
    }
}

fn target(
    device: &wgpu::Device,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    samples: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

/// Pipeline `which`, as the tables in ruin.h have it: with `far`, the one that says where solids end.
fn pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    [layout, far_layout]: [&wgpu::BindGroupLayout; 2],
    which: u32,
    far: bool,
) -> wgpu::RenderPipeline {
    use wgpu::VertexFormat::{Float32x3, Float32x4, Snorm8x4, Uint32x4, Unorm8x4};
    let (round, block, mesh) = (
        matches!(which, RUIN_PIPELINE3D_ROUND | RUIN_PIPELINE3D_FADED_ROUND),
        matches!(which, RUIN_PIPELINE3D_BLOCK | RUIN_PIPELINE3D_FADED_BLOCK),
        matches!(which, RUIN_PIPELINE3D_MESH | RUIN_PIPELINE3D_FADED_MESH),
    );
    let solid = round || block || mesh;
    let hidden = which == RUIN_PIPELINE3D_HIDDEN;
    // Attributes one after another, from location `first` on.
    let attributes = |first: u32, formats: &[wgpu::VertexFormat]| {
        let mut offset = 0;
        let made: Vec<_> = (first..)
            .zip(formats)
            .map(|(shader_location, &format)| {
                let a = wgpu::VertexAttribute {
                    format,
                    offset,
                    shader_location,
                };
                offset += format.size();
                a
            })
            .collect();
        (made, offset)
    };
    let (vertex, instance) = if round {
        (attributes(0, &[Float32x4]), Some(attributes(1, &[Float32x4; 4])))
    } else if block {
        (attributes(0, &[Float32x3; 2]), Some(attributes(2, &[Float32x4; 6])))
    } else if mesh {
        (attributes(0, &[Float32x3, Unorm8x4, Snorm8x4, Snorm8x4]), None)
    } else {
        let mut formats = [Float32x4; 10];
        formats[9] = Uint32x4;
        (attributes(0, &formats), None)
    };
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(layout), None, hidden.then_some(far_layout)],
        immediate_size: 0,
    });
    let entry = match which {
        _ if round => "vs_round",
        _ if block && far => "vs_block_far",
        _ if block => "vs_block",
        _ if mesh && far => "vs_mesh_far",
        _ if mesh => "vs_mesh",
        _ if hidden => "vs_hidden",
        _ => "vs_flat",
    };
    let shaded = [Some(wgpu::ColorTargetState {
        format: COLOR,
        blend: (which > RUIN_PIPELINE3D_MESH).then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let fragment = match which {
        _ if far && mesh => Some("fs_mesh_far"),
        _ if far => None,
        _ if solid => Some("fs_lit"),
        _ if hidden => Some("fs_hidden"),
        _ => Some("fs_flat"),
    };
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            buffers: &[
                Some(wgpu::VertexBufferLayout {
                    array_stride: vertex.1,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &vertex.0,
                }),
                instance.as_ref().map(|(attributes, stride)| wgpu::VertexBufferLayout {
                    array_stride: *stride,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes,
                }),
            ],
        },
        primitive: wgpu::PrimitiveState {
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: round.then_some(if far { wgpu::Face::Front } else { wgpu::Face::Back }),
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_write_enabled: Some(solid),
            depth_compare: Some(if hidden {
                wgpu::CompareFunction::Less
            } else {
                wgpu::CompareFunction::Greater
            }),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: wgpu::MultisampleState {
            count: if far { 1 } else { SAMPLES },
            ..Default::default()
        },
        fragment: fragment.map(|entry| wgpu::FragmentState {
            module,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets: if far { &[] } else { &shaded },
        }),
        multiview_mask: None,
        cache: None,
    })
}

fn block_on<F: Future>(f: F) -> F::Output {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(out) = f.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::yield_now();
    }
}
