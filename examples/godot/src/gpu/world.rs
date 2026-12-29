//! A page drawn straight into Godot's 3D scene, with no texture of the page between: the root pass, through its panel's place
//! in the camera's view. Its other passes are a flat page's. The reference is `ruin::gpu`'s `world.rs`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::mem::ManuallyDrop;

use godot::classes::RenderingDevice;
use godot::classes::rendering_device::UniformType;
use godot::prelude::*;
use ruin::render::{GLOBALS_STRIDE, PassItem, RenderCore, WORLD_ROWS, WORLD_VERTICES, WorldView};

use super::programs::{Program, Programs, link};
use super::{Gpu, Pen, immediate, rect, uniform};
use crate::shader::{Part, WORLD};

/// The programs that are made, by [`Part`].
type Made = [Option<Program>; WORLD.len()];

thread_local! {
    /// By the format of the scenes' framebuffers they draw into. Kept from being dropped as the page's are.
    static PROGRAMS: ManuallyDrop<RefCell<BTreeMap<i64, Programs<{ WORLD.len() }>>>> =
        const { ManuallyDrop::new(RefCell::new(BTreeMap::new())) };
}

/// Runs `f` on the programs for scenes of `format` and layers of `layers`, which this starts making.
fn with<R>(
    rd: &Gd<RenderingDevice>,
    (format, layers): (i64, i64),
    f: impl FnOnce(&mut Programs<{ WORLD.len() }>) -> R,
) -> R {
    PROGRAMS.with(|programs| {
        let mut programs = programs.borrow_mut();
        f(programs.entry(format).or_insert_with(|| {
            let link = move |rd: &Gd<RenderingDevice>, i: usize, shader: Rid| {
                let job = if i == Part::Backdrop as usize {
                    link(rd, layers, (true, false), shader)
                } else {
                    link(rd, format, (false, true), shader)
                };
                (job, None)
            };
            let mut programs = Programs::new(rd, &WORLD, Part::All as usize, link);
            programs.rest = false;
            programs
        }))
    })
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

/// What a camera sees, after the scene is drawn and before bloom and the tonemapper: linear light, one sample a pixel.
#[derive(Clone, Copy, Debug)]
pub struct Scene {
    pub color: Rid,
    pub depth: Rid,
}

/// What a backend has for drawing into scenes.
#[derive(Default)]
pub struct World {
    /// The panel's place ([`WorldView::record`]), written for each camera.
    record: Option<Rid>,
    /// Framebuffers, by the scene's color texture.
    framebuffers: Vec<(Rid, Rid)>,
    /// Group 3, by the shader it's for and the scene's depth texture.
    sets: Vec<((Rid, Rid), Rid)>,
}

impl Gpu {
    /// Draws the page, which [`Gpu::draw`] drew the layers of, into `scene` where `view` has it. Returns whether it could: not
    /// while the graphics driver compiles what it needs. An error when that can't be made.
    pub fn draw_in_world(&mut self, core: &RenderCore, scene: Scene, view: &WorldView) -> Result<bool, String> {
        if !self.drawn || !core.is_prepared() {
            return Ok(false);
        }
        let framebuffer = self.framebuffer_of(scene.color);
        let formats = (self.rd.framebuffer_get_format(framebuffer), self.format);
        let made = with(&self.rd, formats, |programs| {
            programs.go_on();
            programs.result()
        })?;
        if made[..Part::All as usize].iter().any(Option::is_none) {
            return Ok(false);
        }
        let Some(record) = view.record() else {
            return Ok(true);
        };
        self.write_record(&record);

        let empty = (self.empty, self.empty);
        let mut pen = self.begin(framebuffer, false);
        let mut runs = std::mem::take(&mut self.runs);
        for item in core.whole_draw_items(0) {
            let (range, layers, picture) = match item {
                PassItem::Instances(range) => (range, empty, self.empty),
                PassItem::Textured(id, range) => (range, empty, self.picture(id)),
                PassItem::Layer(child, instance) => {
                    let Some(layer) = self.pass_texture(core, child) else {
                        continue;
                    };
                    (instance..instance + 1, (layer, self.empty), self.empty)
                }
                PassItem::Masked(content, mask, instance) => {
                    let Some(layer) = self.pass_texture(core, content) else {
                        continue;
                    };
                    let mask = mask.and_then(|m| self.pass_texture(core, m)).unwrap_or(self.empty);
                    (instance..instance + 1, (layer, mask), self.empty)
                }
                PassItem::Backdrop(k) => {
                    self.rd.draw_list_end();
                    self.backdrop_in_world(core, &made, scene, k);
                    pen = self.begin(framebuffer, false);
                    continue;
                }
                PassItem::Host(_) => {
                    self.skipped_hosts += 1;
                    continue;
                }
                // A page in a scene has its effects in passes of their own, and nothing cut to a rectangle.
                PassItem::Effect(_) | PassItem::Trimmed(..) => continue,
            };
            // A layer's composite has a shading of its own.
            if layers != empty {
                runs.clear();
                runs.push((range, ruin::render::Shading::Pictures));
            } else {
                core.world_runs(range, &mut runs);
            }
            for (run, shading) in runs.drain(..) {
                if run.is_empty() {
                    continue;
                }
                let Some(program) = self.bind_in_world(&mut pen, &made, Part::of(shading), scene.depth) else {
                    // What needs it shows once it's compiled.
                    with(&self.rd, formats, |programs| programs.rest = true);
                    continue;
                };
                self.bind_textures(&mut pen, program, layers, picture);
                self.draw_strip(&pen, run.start, run.len() as u32, WORLD_VERTICES);
            }
        }
        self.runs = runs;
        if view.pointer.is_some() {
            self.bind_in_world(&mut pen, &made, Part::Mark, scene.depth);
            self.draw_strip(&pen, 0, 1, 4);
        }
        self.rd.draw_list_end();
        Ok(true)
    }

    /// Does backdrop `k` of the root pass, with no draw list open: draws what the scene has under each of its pixels into its
    /// copy pass, then its filter passes.
    fn backdrop_in_world(&mut self, core: &RenderCore, made: &Made, scene: Scene, k: usize) {
        let Some((copy, through)) = core.backdrop_in_world(k) else {
            return;
        };
        let Some(framebuffer) = self.pass_target(core, copy).map(|t| t.framebuffer) else {
            return;
        };
        let mut pen = self.begin(framebuffer, true);
        pen.globals = copy as u64 * GLOBALS_STRIDE;
        let pass = &core.passes()[copy];
        let (w, h) = pass.size();
        self.rd
            .draw_list_enable_scissor_ex(pen.list)
            .rect(rect(pass.offset[0], pass.offset[1], w, h))
            .done();
        if let Some(program) = self.bind_in_world(&mut pen, made, Part::Backdrop, scene.depth) {
            self.bind_textures(&mut pen, program, (scene.color, self.empty), self.empty);
            self.draw_strip(&pen, through, 1, 3);
        }
        self.rd.draw_list_end();
        self.draw_late(core, core.backdrop_passes(k));
    }

    /// Binds the program of `part`, with its records and its panel, unless it is. None when it isn't made.
    fn bind_in_world(&mut self, pen: &mut Pen, made: &Made, part: Part, depth: Rid) -> Option<Program> {
        let program = made[part as usize]?;
        if self.bind(pen, program, false) {
            let set = self.panel_set(program.shader, depth);
            self.rd.draw_list_bind_uniform_set(pen.list, set, 3);
        }
        Some(program)
    }

    /// Draws `count` instances from `first`, of `vertices` vertices each.
    fn draw_strip(&mut self, pen: &Pen, first: u32, count: u32, vertices: u32) {
        let sets = immediate(first, pen.globals, 0);
        self.rd.draw_list_set_push_constant(pen.list, &sets, 16);
        self.rd
            .draw_list_draw_ex(pen.list, false, count)
            .procedural_vertex_count(vertices)
            .done();
    }

    fn write_record(&mut self, record: &[[f32; 4]; WORLD_ROWS]) {
        let bytes: Vec<u8> = record.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        let size = bytes.len() as u32;
        let rd = &mut self.rd;
        let buffer = *self.world.record.get_or_insert_with(|| rd.storage_buffer_create(size));
        rd.buffer_update(buffer, 0, size, &PackedByteArray::from(&bytes[..]));
    }

    fn framebuffer_of(&mut self, color: Rid) -> Rid {
        let rd = &mut self.rd;
        // Godot frees them with the texture, when the view is resized.
        self.world.framebuffers.retain(|&(_, f)| rd.framebuffer_is_valid(f));
        if let Some(&(_, framebuffer)) = self.world.framebuffers.iter().find(|(of, _)| *of == color) {
            return framebuffer;
        }
        let mut attachments = Array::new();
        attachments.push(color);
        let framebuffer = rd.framebuffer_create(&attachments);
        self.world.framebuffers.push((color, framebuffer));
        framebuffer
    }

    /// Group 3 of a program: the panel's place and the scene's depth.
    fn panel_set(&mut self, shader: Rid, depth: Rid) -> Rid {
        let rd = &mut self.rd;
        let sets = &mut self.world.sets;
        if let Some(&(_, set)) = sets.iter().find(|(of, _)| *of == (shader, depth))
            && rd.uniform_set_is_valid(set)
        {
            return set;
        }
        sets.retain(|&(_, set)| rd.uniform_set_is_valid(set));
        let record = self.world.record.expect("it's written first");
        let mut uniforms = Array::new();
        uniforms.push(&uniform(UniformType::STORAGE_BUFFER, 0, record));
        uniforms.push(&uniform(UniformType::TEXTURE, 1, depth));
        let set = rd.uniform_set_create(&uniforms, shader, 3);
        sets.push(((shader, depth), set));
        set
    }

    /// Frees what's here.
    pub(super) fn free_world(&mut self) {
        let World {
            record,
            framebuffers,
            sets,
        } = std::mem::take(&mut self.world);
        let rd = &mut self.rd;
        for (_, set) in sets {
            if rd.uniform_set_is_valid(set) {
                rd.free_rid(set);
            }
        }
        for (_, framebuffer) in framebuffers {
            if rd.framebuffer_is_valid(framebuffer) {
                rd.free_rid(framebuffer);
            }
        }
        if let Some(record) = record {
            rd.free_rid(record);
        }
    }
}
