//! The pipeline that draws registered effects' shapes ([`ruin::fx`]) into Ruin's targets.

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use crate::gpu::modules::Shaders;
use crate::gpu::parsed::Shader;

/// The bytes of an effect draw's uniforms ([`ruin::fx::SHADER`]'s `Globals`).
pub(crate) const FX_GLOBALS_SIZE: u64 = 32;

/// The layout of its uniforms: one binding, at a dynamic offset for each draw.
pub(crate) fn fx_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("ruin fx"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(FX_GLOBALS_SIZE),
            },
            count: None,
        }],
    })
}

/// The pipeline that draws effects' shapes into Ruin's targets, its uniforms laid out as `layout`. `wgsl` is set when
/// wgpu has to compile its shaders.
pub(crate) fn fx_pipeline(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    (blend, hdr): (crate::paint::Blend, bool),
    (layout, wgsl): (&wgpu::BindGroupLayout, &Arc<AtomicBool>),
) -> wgpu::RenderPipeline {
    let shaders = Shaders::new(device, Shader::Fx, (blend, hdr), wgsl);
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("ruin fx"),
        bind_group_layouts: &[Some(layout)],
        immediate_size: 0,
    });
    let attributes = wgpu::vertex_attr_array![
        0 => Uint32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4
    ];
    let make = |vs: &wgpu::ShaderModule, fs: &wgpu::ShaderModule| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ruin fx"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: vs,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: crate::fx::INSTANCE_STRIDE,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attributes,
                })],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: fs,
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
        })
    };
    shaders.pipeline(["vs", "fs"], make)
}
