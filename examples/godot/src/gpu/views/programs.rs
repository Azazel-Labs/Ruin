//! The pipelines of 3D views, made in the background as the page's are ([`super::super::programs`]), the first time a page
//! has a view.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::mem::ManuallyDrop;

use godot::classes::rendering_device::{
    CompareOperator, DataFormat, PolygonCullMode, PolygonFrontFace, RenderPrimitive, VertexFrequency,
};
use godot::classes::{
    RdPipelineDepthStencilState, RdPipelineMultisampleState, RdPipelineRasterizationState, RdVertexAttribute,
    RenderingDevice,
};
use godot::prelude::*;
use ruin::render::{BLOCK_STRIDE, CAPSULE_VERTEX_STRIDE, CUBE_VERTEX_STRIDE, MESH_STRIDE, ROUND_STRIDE};

use super::samples_of;
use crate::background::Job;
use crate::gpu::programs::{Program, Programs, blending};
use crate::shader::{Shape, VIEWS};

/// The programs that are made, by [`Shape`].
pub type Made = [Option<Program>; VIEWS.len()];

thread_local! {
    /// By how many samples a pixel they draw. Kept from being dropped as the page's are.
    static PROGRAMS: ManuallyDrop<RefCell<BTreeMap<u32, Programs<{ VIEWS.len() }>>>> =
        const { ManuallyDrop::new(RefCell::new(BTreeMap::new())) };
}

/// The programs that draw `samples` samples a pixel into framebuffers of the first of `formats`, and where solids end into
/// those of the second, once all are made, which this starts. An error when one can't be.
pub fn get(rd: &Gd<RenderingDevice>, samples: u32, into: [i64; 2]) -> Result<Option<Made>, String> {
    PROGRAMS.with(|programs| {
        let mut programs = programs.borrow_mut();
        let of = programs.entry(samples).or_insert_with(|| {
            let formats = Shape::ALL.map(|shape| vertex_format(&mut rd.clone(), shape));
            let link = move |rd: &Gd<RenderingDevice>, i: usize, shader: Rid| {
                let far = Shape::ALL[i].is_far();
                let (samples, format) = if far { (1, into[1]) } else { (samples, into[0]) };
                let one = |over| link(rd, (Shape::ALL[i], over), samples, (format, formats[i]), shader);
                match Shape::ALL[i] {
                    Shape::Flat | Shape::Hidden => (one(true), None),
                    _ if far => (one(false), None),
                    _ => (one(false), Some(one(true))),
                }
            };
            Programs::new(rd, &VIEWS, VIEWS.len(), link)
        });
        of.go_on();
        let made = of.result()?;
        Ok(made.iter().all(Option::is_some).then_some(made))
    })
}

/// Waits for those that are being made: for tests.
#[cfg(feature = "selftest")]
pub fn wait() -> Result<(), String> {
    PROGRAMS.with(|programs| programs.borrow_mut().values_mut().try_for_each(|p| p.wait().map(drop)))
}

/// Lets go of them all, after waiting for the threads that are at work.
pub fn stop() {
    for programs in PROGRAMS
        .with(|programs| std::mem::take(&mut *programs.borrow_mut()))
        .into_values()
    {
        programs.free();
    }
}

/// An attribute: the vertex buffer it's in (0, or 1 for the instances'), its place there and its format.
type Attribute = (u32, u64, DataFormat);

/// The bytes from a vertex to the next, those from an instance to the next (0 with none), and the attributes by location:
/// none for flat shapes, whose vertices the shader reads from storage. There may be eight, no more: RenderingDevice wants a
/// buffer for each, and its Direct3D 12 driver writes past its room for them.
pub fn layout(shape: Shape) -> (u64, u64, &'static [Attribute]) {
    const F3: DataFormat = DataFormat::R32G32B32_SFLOAT;
    const F4: DataFormat = DataFormat::R32G32B32A32_SFLOAT;
    match shape {
        Shape::Round | Shape::RoundFar => (
            CAPSULE_VERTEX_STRIDE,
            ROUND_STRIDE,
            &[(0, 0, F4), (1, 0, F4), (1, 16, F4), (1, 32, F4), (1, 48, F4)],
        ),
        Shape::Block | Shape::BlockFar => (
            CUBE_VERTEX_STRIDE,
            BLOCK_STRIDE,
            &[
                (0, 0, F3),
                (0, 12, F3),
                (1, 0, F4),
                (1, 16, F4),
                (1, 32, F4),
                (1, 48, F4),
                (1, 64, F4),
                (1, 80, F4),
            ],
        ),
        Shape::Mesh | Shape::MeshFar => (
            MESH_STRIDE,
            0,
            &[
                (0, 0, F3),
                (0, 12, DataFormat::R8G8B8A8_UNORM),
                (0, 16, DataFormat::R8G8B8A8_SNORM),
                (0, 20, DataFormat::R8G8B8A8_SNORM),
            ],
        ),
        Shape::Flat | Shape::Hidden => (0, 0, &[]),
    }
}

/// Godot's name for `shape`'s layout: the same each time it's asked for.
pub fn vertex_format(rd: &mut Gd<RenderingDevice>, shape: Shape) -> i64 {
    let (vertex, instance, attributes) = layout(shape);
    if attributes.is_empty() {
        return RenderingDevice::INVALID_FORMAT_ID as i64;
    }
    let mut list = Array::new();
    for (location, &(buffer, offset, format)) in attributes.iter().enumerate() {
        let mut attribute = RdVertexAttribute::new_gd();
        attribute.set_location(location as u32);
        attribute.set_offset(offset as u32);
        attribute.set_format(format);
        let (stride, frequency) = if buffer == 0 {
            (vertex, VertexFrequency::VERTEX)
        } else {
            (instance, VertexFrequency::INSTANCE)
        };
        attribute.set_stride(stride as u32);
        attribute.set_frequency(frequency);
        list.push(&attribute);
    }
    rd.vertex_format_create(&list)
}

/// Compiles the pipeline that draws `shape`, `over` what's there or in place of it, as [`ruin::render::Pipeline3d`] says.
fn link(
    rd: &Gd<RenderingDevice>,
    (shape, over): (Shape, bool),
    samples: u32,
    (framebuffer, vertices): (i64, i64),
    shader: Rid,
) -> Job {
    let mut raster = RdPipelineRasterizationState::new_gd();
    raster.set_front_face(PolygonFrontFace::COUNTER_CLOCKWISE);
    if shape == Shape::Round {
        raster.set_cull_mode(PolygonCullMode::BACK);
    }
    if shape == Shape::RoundFar {
        raster.set_cull_mode(PolygonCullMode::FRONT);
    }
    let mut multisample = RdPipelineMultisampleState::new_gd();
    multisample.set_sample_count(samples_of(samples));
    // Depth is reversed: what's nearer is greater.
    let mut depth = RdPipelineDepthStencilState::new_gd();
    depth.set_enable_depth_test(true);
    depth.set_enable_depth_write(!matches!(shape, Shape::Flat | Shape::Hidden));
    depth.set_depth_compare_operator(if shape == Shape::Hidden {
        CompareOperator::LESS
    } else {
        CompareOperator::GREATER
    });
    let args = [
        shader.to_variant(),
        framebuffer.to_variant(),
        vertices.to_variant(),
        RenderPrimitive::TRIANGLES.to_variant(),
        raster.to_variant(),
        multisample.to_variant(),
        depth.to_variant(),
        blending(over).to_variant(),
    ];
    Job::start(rd, "render_pipeline_create", &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_vertex_takes_more_buffers_than_direct3d_12_has_room_for() {
        assert!(Shape::ALL.iter().all(|&shape| layout(shape).2.len() <= 8));
    }
}
