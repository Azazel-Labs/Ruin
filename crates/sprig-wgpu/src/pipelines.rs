//! The compiled pipelines, shared by every renderer on a device that draws into the same format.

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Mutex, PoisonError, Weak};

use sprig_render::{GLOBALS_SIZE, INSTANCE_STRIDE, SHADER};

use crate::fx::fx_pipeline;

/// What a renderer draws with that costs a shader compile, and the layouts its bind groups are made from:
/// compiled once for a device and target format and shared by every renderer drawing there ([`Pipelines::shared`]),
/// since compiling the paint shader takes seconds on some drivers (FXC, software Direct3D).
pub(crate) struct Pipelines {
    /// Where they draw, to find them again ([`Pipelines::shared`]).
    #[cfg(not(target_arch = "wasm32"))]
    device: wgpu::Device,
    #[cfg(not(target_arch = "wasm32"))]
    format: wgpu::TextureFormat,
    pub pipeline: wgpu::RenderPipeline,
    pub layout0: wgpu::BindGroupLayout,
    pub layout1: wgpu::BindGroupLayout,
    /// What draws the effects' shapes, and its uniforms' layout.
    pub fx_pipeline: wgpu::RenderPipeline,
    pub fx_layout: wgpu::BindGroupLayout,
}

/// The pipelines compiled in this process. Those on the shared headless device ([`crate::headless_device`]) are
/// kept for the process's life, so tests that make renderer after renderer compile once; others are held weakly,
/// shared by the renderers alive at once and let go with the last of them (and their device with them).
#[cfg(not(target_arch = "wasm32"))]
static COMPILED: Mutex<Vec<Held>> = Mutex::new(Vec::new());

#[cfg(not(target_arch = "wasm32"))]
enum Held {
    Kept(Arc<Pipelines>),
    Weak(Weak<Pipelines>),
}

#[cfg(not(target_arch = "wasm32"))]
impl Held {
    fn get(&self) -> Option<Arc<Pipelines>> {
        match self {
            Held::Kept(p) => Some(p.clone()),
            Held::Weak(p) => p.upgrade(),
        }
    }
}

impl Pipelines {
    /// The pipelines that draw into `format` targets on `device`: the ones compiled already, where they still
    /// are, else compiled now. Compiling holds the lock, so renderers made at once on other threads wait for this
    /// compile rather than each doing their own. (On the web a page has one renderer, which compiles its own.)
    #[cfg(not(target_arch = "wasm32"))]
    pub fn shared(device: &wgpu::Device, format: wgpu::TextureFormat) -> Arc<Pipelines> {
        let mut compiled = COMPILED.lock().unwrap_or_else(PoisonError::into_inner);
        compiled.retain(|held| held.get().is_some());
        let found = compiled
            .iter()
            .filter_map(Held::get)
            .find(|p| p.device == *device && p.format == format);
        if let Some(pipelines) = found {
            return pipelines;
        }
        let pipelines = Arc::new(Pipelines::new(device, format));
        compiled.push(if crate::headless::is_shared(device) {
            Held::Kept(pipelines.clone())
        } else {
            Held::Weak(Arc::downgrade(&pipelines))
        });
        pipelines
    }

    /// The pipelines that draw into `format` targets on `device`, compiled now.
    #[cfg(target_arch = "wasm32")]
    pub fn shared(device: &wgpu::Device, format: wgpu::TextureFormat) -> Arc<Pipelines> {
        Arc::new(Pipelines::new(device, format))
    }

    /// Compiles the pipelines that draw into `format` targets on `device`.
    fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Pipelines {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sprig paint"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let storage = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let texture = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let layout0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sprig paint"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: true,
                        min_binding_size: wgpu::BufferSize::new(GLOBALS_SIZE),
                    },
                    count: None,
                },
                storage(1),
                storage(2),
                texture(3),
                storage(4),
                storage(5),
                texture(6),
            ],
        });
        let layout1 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sprig layer"),
            entries: &[texture(0), texture(1)],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sprig paint"),
            bind_group_layouts: &[Some(&layout0), Some(&layout1)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x4];
        let color_attrs = wgpu::vertex_attr_array![2 => Uint32];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sprig paint"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: INSTANCE_STRIDE,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &attrs,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<u32>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &color_attrs,
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let (fx_pipeline, fx_layout) = fx_pipeline(device, format);
        Pipelines {
            #[cfg(not(target_arch = "wasm32"))]
            device: device.clone(),
            #[cfg(not(target_arch = "wasm32"))]
            format,
            pipeline,
            layout0,
            layout1,
            fx_pipeline,
            fx_layout,
        }
    }
}
