//! One sample of each pixel of a scene's depth, for what draws pages into it. Forward+ makes that itself, and the Mobile renderer
//! doesn't.

use std::cell::RefCell;
use std::mem::ManuallyDrop;

use godot::classes::RenderingDevice;
use godot::classes::rendering_device::{DataFormat, TextureUsageBits, UniformType};
use godot::prelude::*;

use super::programs::{Program, Programs, link};
use super::{make_texture, uniform};
use crate::shader::DEPTH;

thread_local! {
    /// Kept from being dropped as the page's are.
    static PROGRAM: ManuallyDrop<RefCell<Option<Programs<1>>>> = const { ManuallyDrop::new(RefCell::new(None)) };
}

/// The program that writes framebuffers of `format`, or none while it's compiled.
fn program(rd: &Gd<RenderingDevice>, format: i64) -> Result<Option<Program>, String> {
    PROGRAM.with(|program| {
        let mut program = program.borrow_mut();
        let program = program.get_or_insert_with(|| {
            let link =
                move |rd: &Gd<RenderingDevice>, _: usize, shader: Rid| (link(rd, format, (true, false), shader), None);
            Programs::new(rd, &DEPTH, 1, link)
        });
        program.go_on();
        program.result().map(|[made]| made)
    })
}

/// Lets go of it, after waiting for the threads that are at work.
pub fn stop() {
    if let Some(program) = PROGRAM.with(|program| program.borrow_mut().take()) {
        program.free();
    }
}

/// The depths made of samples, each kept as long as what it's of.
#[derive(Default)]
pub struct Depths(Vec<Depth>);

struct Depth {
    samples: Rid,
    texture: Rid,
    framebuffer: Rid,
    /// Gone once `samples` is.
    set: Rid,
}

impl Depths {
    /// The depth of one of the `samples` of each pixel now, or none while its shader is compiled.
    pub fn of(&mut self, rd: &mut Gd<RenderingDevice>, samples: Rid) -> Result<Option<Rid>, String> {
        self.0.retain(|depth| {
            let kept = rd.uniform_set_is_valid(depth.set);
            if !kept {
                depth.free(rd);
            }
            kept
        });
        let at = match self.0.iter().position(|d| d.samples == samples) {
            Some(at) => at,
            None => {
                let Some(depth) = Depth::new(rd, samples)? else {
                    return Ok(None);
                };
                self.0.push(depth);
                self.0.len() - 1
            }
        };
        let depth = &self.0[at];
        let format = rd.framebuffer_get_format(depth.framebuffer);
        let Some(program) = program(rd, format)? else {
            return Ok(None);
        };
        let list = rd.draw_list_begin(depth.framebuffer);
        rd.draw_list_bind_render_pipeline(list, program.pipeline);
        rd.draw_list_bind_uniform_set(list, depth.set, 0);
        rd.draw_list_draw_ex(list, false, 1).procedural_vertex_count(3).done();
        rd.draw_list_end();
        Ok(Some(depth.texture))
    }

    /// Frees them.
    pub fn free(&mut self, rd: &mut Gd<RenderingDevice>) {
        for depth in self.0.drain(..) {
            depth.free(rd);
        }
    }
}

impl Depth {
    fn new(rd: &mut Gd<RenderingDevice>, samples: Rid) -> Result<Option<Depth>, String> {
        let Some(format) = rd.texture_get_format(samples) else {
            return Err("the scene has no depth".into());
        };
        let usage = TextureUsageBits::SAMPLING_BIT | TextureUsageBits::COLOR_ATTACHMENT_BIT;
        let size = (format.get_width(), format.get_height());
        let texture = make_texture(rd, DataFormat::R32_SFLOAT, size, usage, None);
        let mut attachments = Array::new();
        attachments.push(texture);
        let framebuffer = rd.framebuffer_create(&attachments);
        let mut depth = Depth {
            samples,
            texture,
            framebuffer,
            set: Rid::Invalid,
        };
        let format = rd.framebuffer_get_format(framebuffer);
        let made = program(rd, format);
        if let Ok(Some(program)) = &made {
            let mut uniforms = Array::new();
            uniforms.push(&uniform(UniformType::TEXTURE, 0, samples));
            depth.set = rd.uniform_set_create(&uniforms, program.shader, 0);
            return Ok(Some(depth));
        }
        depth.free(rd);
        made.map(|_| None)
    }

    fn free(&self, rd: &mut Gd<RenderingDevice>) {
        if self.set.is_valid() && rd.uniform_set_is_valid(self.set) {
            rd.free_rid(self.set);
        }
        if rd.framebuffer_is_valid(self.framebuffer) {
            rd.free_rid(self.framebuffer);
        }
        rd.free_rid(self.texture);
    }
}
