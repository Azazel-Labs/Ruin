//! 3D views drawn on the GPU: the passes [`Passes3d`] lists, each into the texture the page draws the view from, with
//! depth and several samples a pixel. The reference is `ruin::gpu`'s `view3d.rs`.
//!
//! While the graphics driver compiles their pipelines, seconds the first time, a view's picture is the CPU's, as it is for
//! good where the driver won't take one.

use std::collections::HashMap;

use godot::classes::rendering_device::{
    BufferCreationBits, DataFormat, DrawFlags, IndexBufferFormat, TextureSamples, TextureUsageBits, UniformType,
};
use godot::classes::{RdFramebufferPass, RdTextureView, RenderingDevice};
use godot::prelude::*;
use ruin::render::{Call3d, FLAT_STRIDE, Pass3d, Passes3d, Pipeline3d, RenderCore, TextureWrite, VIEW3D_UNIFORMS_SIZE};

use super::{free_texture, texture_format, uniform};
use crate::shader::Shape;
use programs::Made;

pub mod programs;

const COLOR: DataFormat = DataFormat::R8G8B8A8_UNORM;
const DEPTH: DataFormat = DataFormat::D32_SFLOAT;

/// The texture a view is drawn into.
#[derive(Clone, Copy, PartialEq)]
pub struct Drawn {
    pub texture: Rid,
    framebuffer: Rid,
    of: Size,
}

/// A view's width, height and samples a pixel.
type Size = (u32, u32, u32);

/// What views of one size share: where their samples go, none with one a pixel, and their depth.
#[derive(Clone, Copy)]
struct Shared {
    samples: Option<Rid>,
    depth: Rid,
    /// Where the solids of the view that's drawn end, and the framebuffer that draws it, once one has hidden lines.
    far: Option<(Rid, Rid)>,
}

struct Buffer {
    rid: Rid,
    size: u64,
}

/// What a draw takes its vertices from: how they're laid out, their buffer and place, and their instances'.
type Vertices = (Shape, (u32, u64), Option<(u32, u64)>);
/// And its indices: their buffer, the first and how many.
type Indices = (u32, u32, u32);
/// What it binds: a set is its shader's, by samples and shape, and has the buffer of a flat shape's vertices, and for hidden
/// lines the texture that says where solids end.
type Bound = (u32, Shape, Option<u32>, Option<Rid>);

/// The 3D views a page draws.
#[derive(Default)]
pub struct Views {
    passes: Passes3d,
    /// By the ids the passes have for them.
    buffers: HashMap<u32, Buffer>,
    /// The cameras and places the draws read, and their bytes.
    placements: Option<(Rid, u64)>,
    /// Binds the placements, and the vertices of flat shapes.
    sets: HashMap<Bound, Rid>,
    /// Godot's objects for the places in buffers that draws read, and whether the last draws did.
    vertices: HashMap<Vertices, (Rid, bool)>,
    indices: HashMap<Indices, (Rid, bool)>,
    shared: HashMap<Size, Shared>,
    /// Godot's name for what the framebuffers of each number of samples are.
    formats: HashMap<u32, i64>,
    /// And for those that draw where solids end.
    far_format: Option<i64>,
    /// A texel that says none does.
    nowhere: Option<(Rid, Rid)>,
    /// Why they're the CPU's, once a pipeline can't be made.
    failed: bool,
    /// How many views the GPU has drawn: for tests.
    pub drawn: u64,
}

/// `n` samples a pixel in Godot's terms. It takes fewer where the graphics card has no such number.
pub fn samples_of(n: u32) -> TextureSamples {
    match n {
        8.. => TextureSamples::SAMPLES_8,
        4.. => TextureSamples::SAMPLES_4,
        2.. => TextureSamples::SAMPLES_2,
        _ => TextureSamples::SAMPLES_1,
    }
}

/// A texture to draw a view into, of `size`. One that's only drawn `through` isn't kept once a view is done.
fn target(rd: &mut Gd<RenderingDevice>, format: DataFormat, (w, h, samples): Size, through: bool) -> Rid {
    let usage = match (format, through) {
        (DEPTH, true) => TextureUsageBits::DEPTH_STENCIL_ATTACHMENT_BIT,
        (DEPTH, _) => TextureUsageBits::DEPTH_STENCIL_ATTACHMENT_BIT | TextureUsageBits::SAMPLING_BIT,
        (_, true) => TextureUsageBits::COLOR_ATTACHMENT_BIT,
        _ => TextureUsageBits::COLOR_ATTACHMENT_BIT | TextureUsageBits::SAMPLING_BIT,
    };
    let mut f = texture_format(format, (w, h), usage);
    f.set_samples(samples_of(samples));
    f.set_is_discardable(through);
    rd.texture_create(&f, &RdTextureView::new_gd())
}

/// A texture of `size` for where solids end, and the framebuffer that draws into it.
fn far_target(rd: &mut Gd<RenderingDevice>, (w, h): (u32, u32)) -> (Rid, Rid) {
    let texture = target(rd, DEPTH, (w, h, 1), false);
    let mut pass = RdFramebufferPass::new_gd();
    pass.set_depth_attachment(0);
    let (mut textures, mut passes): (Array<Rid>, _) = (Array::new(), Array::new());
    textures.push(texture);
    passes.push(&pass);
    (texture, rd.framebuffer_create_multipass(&textures, &passes))
}

/// Frees what [`far_target`] made.
fn free_far(rd: &mut Gd<RenderingDevice>, (texture, framebuffer): (Rid, Rid)) {
    if rd.framebuffer_is_valid(framebuffer) {
        rd.free_rid(framebuffer);
    }
    free_texture(rd, texture);
}

/// A list that draws into `framebuffer`, one of [`far_target`]'s, cleared to say that nothing ends anywhere.
fn far_list(rd: &mut Gd<RenderingDevice>, framebuffer: Rid) -> i64 {
    rd.draw_list_begin_ex(framebuffer)
        .draw_flags(DrawFlags::CLEAR_DEPTH)
        .clear_depth_value(0.0)
        .done()
}

/// A call, the shape it's drawn as, and Godot's objects for its set, vertices and indices.
type Ready = (Call3d, Shape, [Rid; 3]);

/// Puts `calls` in `list`.
fn draw(rd: &mut Gd<RenderingDevice>, list: i64, calls: &[Ready], made: &Made) {
    let (mut pipeline, mut bound, mut read) = (None, Rid::Invalid, [Rid::Invalid; 2]);
    for &(call, shape, [set, vertices, indices]) in calls {
        if pipeline.replace((call.pipeline, shape)) != Some((call.pipeline, shape)) {
            let Some(program) = made[shape as usize] else { continue };
            let blends = call.pipeline.blends() && program.faded.is_valid();
            rd.draw_list_bind_render_pipeline(list, if blends { program.faded } else { program.pipeline });
            bound = Rid::Invalid;
        }
        if bound != set {
            rd.draw_list_bind_uniform_set(list, set, 0);
            bound = set;
        }
        if read[0] != vertices && vertices.is_valid() {
            rd.draw_list_bind_vertex_array(list, vertices);
        }
        if read[1] != indices {
            rd.draw_list_bind_index_array(list, indices);
        }
        read = [vertices, indices];
        let mut draw = [0u8; 16];
        draw[..4].copy_from_slice(&call.uniforms.to_le_bytes());
        draw[4..8].copy_from_slice(&((call.vertices.1 / FLAT_STRIDE) as u32).to_le_bytes());
        rd.draw_list_set_push_constant(list, &PackedByteArray::from(&draw[..]), 16);
        rd.draw_list_draw(list, true, call.instance_count);
    }
}

impl Views {
    /// Brings the buffers up to the views among `textures`, which `core` draws: once for each frame's writes.
    pub fn update<'a>(
        &mut self,
        rd: &mut Gd<RenderingDevice>,
        core: &RenderCore,
        textures: impl Iterator<Item = TextureWrite<'a>>,
    ) {
        self.passes.update(core, textures);
        for id in self.passes.drops() {
            let Some(buffer) = self.buffers.remove(id) else {
                continue;
            };
            // What reads a buffer goes before it does.
            self.vertices.retain(|(_, v, i), (rid, _)| {
                let kept = v.0 != *id && i.is_none_or(|i| i.0 != *id);
                if !kept {
                    rd.free_rid(*rid);
                }
                kept
            });
            self.indices.retain(|(buffer, ..), (rid, _)| {
                if buffer == id {
                    rd.free_rid(*rid);
                }
                buffer != id
            });
            self.sets.retain(|(_, _, flats, _), set| {
                let kept = *flats != Some(*id);
                if !kept && rd.uniform_set_is_valid(*set) {
                    rd.free_rid(*set);
                }
                kept
            });
            rd.free_rid(buffer.rid);
        }
        for w in self.passes.writes() {
            let buffer = self.buffers.entry(w.buffer).or_insert_with(|| Buffer {
                rid: if w.index {
                    rd.index_buffer_create(w.size as u32 / 4, IndexBufferFormat::UINT32)
                } else {
                    // The shader reads flat shapes' as storage (src/view3d_godot.wgsl).
                    rd.vertex_buffer_create_ex(w.size as u32)
                        .creation_bits(BufferCreationBits::AS_STORAGE_BIT)
                        .done()
                },
                size: w.size,
            });
            let bytes = PackedByteArray::from(w.bytes);
            rd.buffer_update(buffer.rid, w.offset as u32, w.bytes.len() as u32, &bytes);
        }
        let bytes: Vec<u8> = (self.passes.uniforms().iter().flatten())
            .flat_map(|f| f.to_le_bytes())
            .collect();
        if bytes.is_empty() {
            return;
        }
        let need = bytes.len() as u64;
        if self.placements.is_none_or(|(_, size)| size < need) {
            self.free_placements(rd);
            let size = (need / VIEW3D_UNIFORMS_SIZE).next_power_of_two() * VIEW3D_UNIFORMS_SIZE;
            self.placements = Some((rd.storage_buffer_create(size as u32), size));
        }
        if let Some((buffer, _)) = self.placements {
            rd.buffer_update(buffer, 0, need as u32, &PackedByteArray::from(&bytes[..]));
        }
    }

    /// Draws the view whose texture is `texture`, into `old` when that's still what it takes. `None` when it's the CPU's to
    /// draw: it's no 3D view, or its pipelines aren't made.
    pub fn draw(&mut self, rd: &mut Gd<RenderingDevice>, texture: u32, old: Option<Drawn>) -> Option<Drawn> {
        if self.failed {
            return None;
        }
        let pass = self.passes.passes().iter().find(|p| p.texture == texture)?.clone();
        let of = (pass.size.0, pass.size.1, pass.samples);
        let formats = [self.format(rd, pass.samples), self.far_format(rd)];
        let made = programs::get(rd, pass.samples, formats).unwrap_or_else(|e| {
            godot_warn!("Ruin draws 3D views on the CPU instead: {e}");
            self.failed = true;
            None
        })?;
        let into = match old {
            Some(old) if old.of == of && rd.framebuffer_is_valid(old.framebuffer) => old,
            _ => self.target(rd, of),
        };
        self.replay(rd, &pass, into, &made);
        self.drawn += 1;
        Some(into)
    }

    /// The format of the framebuffers with `samples` samples a pixel, which the pipelines are made for before any view is
    /// drawn.
    fn format(&mut self, rd: &mut Gd<RenderingDevice>, samples: u32) -> i64 {
        if let Some(&format) = self.formats.get(&samples) {
            return format;
        }
        let of = (1, 1, samples);
        let one = self.target(rd, of);
        let format = rd.framebuffer_get_format(one.framebuffer);
        one.free(rd);
        if let Some(shared) = self.shared.remove(&of) {
            shared.free(rd);
        }
        self.formats.insert(samples, format);
        format
    }

    /// The format of the framebuffers that draw where solids end.
    fn far_format(&mut self, rd: &mut Gd<RenderingDevice>) -> i64 {
        if let Some(format) = self.far_format {
            return format;
        }
        let (_, framebuffer) = *self.nowhere.get_or_insert_with(|| far_target(rd, (1, 1)));
        // It's never drawn to but here, and says nothing ends anywhere.
        far_list(rd, framebuffer);
        rd.draw_list_end();
        let format = rd.framebuffer_get_format(framebuffer);
        self.far_format = Some(format);
        format
    }

    /// A texture for a view of `of`, and the framebuffer that draws into it.
    fn target(&mut self, rd: &mut Gd<RenderingDevice>, of: Size) -> Drawn {
        let (w, h, samples) = of;
        let shared = *self.shared.entry(of).or_insert_with(|| Shared {
            samples: (samples > 1).then(|| target(rd, COLOR, of, true)),
            depth: target(rd, DEPTH, of, true),
            far: None,
        });
        let texture = target(rd, COLOR, (w, h, 1), false);
        let mut pass = RdFramebufferPass::new_gd();
        pass.set_color_attachments(&PackedInt32Array::from(&[0][..]));
        pass.set_depth_attachment(1);
        let mut textures: Array<Rid> = Array::new();
        textures.push(shared.samples.unwrap_or(texture));
        textures.push(shared.depth);
        if shared.samples.is_some() {
            textures.push(texture);
            pass.set_resolve_attachments(&PackedInt32Array::from(&[2][..]));
        }
        let mut passes = Array::new();
        passes.push(&pass);
        Drawn {
            texture,
            framebuffer: rd.framebuffer_create_multipass(&textures, &passes),
            of,
        }
    }

    fn replay(&mut self, rd: &mut Gd<RenderingDevice>, pass: &Pass3d, into: Drawn, made: &Made) {
        let mut ends = None;
        if !self.passes.far_calls(pass).is_empty()
            && let Some(shared) = self.shared.get_mut(&into.of)
        {
            let (texture, framebuffer) = *shared.far.get_or_insert_with(|| far_target(rd, pass.size));
            let calls = self.passes.far_calls(pass).to_vec();
            let calls = self.ready(rd, pass.samples, calls, (Shape::far, None), made);
            let list = far_list(rd, framebuffer);
            draw(rd, list, &calls, made);
            rd.draw_list_end();
            ends = Some(texture);
        }
        let calls = self.passes.calls()[pass.calls.clone()].to_vec();
        let calls = self.ready(rd, pass.samples, calls, (Shape::of, ends), made);
        let clear = PackedColorArray::from(&[Color::from_rgba(0.0, 0.0, 0.0, 0.0)][..]);
        let list = rd
            .draw_list_begin_ex(into.framebuffer)
            .draw_flags(DrawFlags::CLEAR_COLOR_0 | DrawFlags::CLEAR_DEPTH)
            .clear_color_values(&clear)
            .clear_depth_value(0.0)
            .done();
        draw(rd, list, &calls, made);
        rd.draw_list_end();
    }

    /// `calls` with the shapes `shape` says they are and Godot's objects for what they read, `ends` being where solids do:
    /// it takes no new object while a list is open.
    fn ready(
        &mut self,
        rd: &mut Gd<RenderingDevice>,
        samples: u32,
        calls: Vec<Call3d>,
        (shape, ends): (fn(Pipeline3d) -> Shape, Option<Rid>),
        made: &Made,
    ) -> Vec<Ready> {
        let nowhere = self.nowhere.map(|(texture, _)| texture);
        let ready = calls.into_iter().filter_map(|call| {
            let shape = shape(call.pipeline);
            let flats = matches!(shape, Shape::Flat | Shape::Hidden).then_some(call.vertices.0);
            let ends = (shape == Shape::Hidden).then_some(ends.or(nowhere)).flatten();
            let set = self.set(rd, (samples, shape, flats, ends), made)?;
            Some((call, shape, [set, self.vertices(rd, &call)?, self.indices(rd, &call)?]))
        });
        ready.collect()
    }

    /// The set that binds what `of` says.
    fn set(&mut self, rd: &mut Gd<RenderingDevice>, of: Bound, made: &Made) -> Option<Rid> {
        if let Some(&set) = self.sets.get(&of) {
            return Some(set);
        }
        let mut uniforms = Array::new();
        uniforms.push(&uniform(UniformType::STORAGE_BUFFER, 0, self.placements?.0));
        if let Some(flats) = of.2 {
            uniforms.push(&uniform(UniformType::STORAGE_BUFFER, 1, self.buffers.get(&flats)?.rid));
        }
        if let Some(ends) = of.3 {
            uniforms.push(&uniform(UniformType::TEXTURE, 2, ends));
        }
        let set = rd.uniform_set_create(&uniforms, made[of.1 as usize]?.shader, 0);
        self.sets.insert(of, set);
        Some(set)
    }

    /// Godot's object for where `call`'s vertices and instances are. An invalid one when its shader reads them from storage.
    fn vertices(&mut self, rd: &mut Gd<RenderingDevice>, call: &Call3d) -> Option<Rid> {
        let shape = Shape::of(call.pipeline);
        let key = (shape, call.vertices, call.instances);
        if let Some((rid, used)) = self.vertices.get_mut(&key) {
            *used = true;
            return Some(*rid);
        }
        let (stride, _, attributes) = programs::layout(shape);
        if attributes.is_empty() {
            return Some(Rid::Invalid);
        }
        let (id, at) = call.vertices;
        let from = self.buffers.get(&id)?;
        let instances = match call.instances {
            Some((id, at)) => Some((self.buffers.get(&id)?.rid, at)),
            None => None,
        };
        // Godot wants a buffer and a place in it for each attribute.
        let (mut buffers, mut offsets): (Array<Rid>, _) = (Array::new(), PackedInt64Array::new());
        for (buffer, ..) in attributes {
            let (rid, at) = if *buffer == 0 { (from.rid, at) } else { instances? };
            buffers.push(rid);
            offsets.push(at as i64);
        }
        let count = (from.size - at) / stride;
        let format = programs::vertex_format(rd, shape);
        let rid = rd
            .vertex_array_create_ex(count as u32, format, &buffers)
            .offsets(&offsets)
            .done();
        self.vertices.insert(key, (rid, true));
        Some(rid)
    }

    /// Godot's object for `call`'s indices.
    fn indices(&mut self, rd: &mut Gd<RenderingDevice>, call: &Call3d) -> Option<Rid> {
        let key = (call.indices, call.first_index, call.index_count);
        if let Some((rid, used)) = self.indices.get_mut(&key) {
            *used = true;
            return Some(*rid);
        }
        let buffer = self.buffers.get(&call.indices)?.rid;
        let rid = rd.index_array_create(buffer, call.first_index, call.index_count);
        self.indices.insert(key, (rid, true));
        Some(rid)
    }

    /// The frame's views are drawn, and `views` are all there are. Lets go of what no draw read, if there were any, and of the
    /// targets of sizes no view has.
    pub fn finish(&mut self, rd: &mut Gd<RenderingDevice>, drew: bool, views: impl Iterator<Item = Drawn>) {
        self.passes.clear();
        if !self.shared.is_empty() {
            let sizes: Vec<Size> = views.map(|v| v.of).collect();
            self.shared.retain(|of, shared| {
                let kept = sizes.contains(of);
                if !kept {
                    // What reads a texture goes before it does.
                    if let Some((ends, _)) = shared.far {
                        self.sets.retain(|bound, set| {
                            let kept = bound.3 != Some(ends);
                            if !kept && rd.uniform_set_is_valid(*set) {
                                rd.free_rid(*set);
                            }
                            kept
                        });
                    }
                    shared.free(rd);
                }
                kept
            });
        }
        if !drew {
            return;
        }
        let mut old = Vec::new();
        let mut keep = |rid: Rid, used: &mut bool| {
            let kept = std::mem::take(used);
            if !kept {
                old.push(rid);
            }
            kept
        };
        self.vertices.retain(|_, (rid, used)| keep(*rid, used));
        self.indices.retain(|_, (rid, used)| keep(*rid, used));
        for rid in old {
            rd.free_rid(rid);
        }
    }

    fn free_placements(&mut self, rd: &mut Gd<RenderingDevice>) {
        for (_, set) in self.sets.drain() {
            if rd.uniform_set_is_valid(set) {
                rd.free_rid(set);
            }
        }
        if let Some((buffer, _)) = self.placements.take() {
            rd.free_rid(buffer);
        }
    }

    /// Frees all of it but the views' own textures.
    pub fn free(&mut self, rd: &mut Gd<RenderingDevice>) {
        self.free_placements(rd);
        let arrays = self.vertices.drain().map(|(_, (rid, _))| rid);
        for rid in arrays.chain(self.indices.drain().map(|(_, (rid, _))| rid)) {
            rd.free_rid(rid);
        }
        for (_, buffer) in self.buffers.drain() {
            rd.free_rid(buffer.rid);
        }
        for (_, shared) in self.shared.drain() {
            shared.free(rd);
        }
        if let Some(nowhere) = self.nowhere.take() {
            free_far(rd, nowhere);
        }
        self.far_format = None;
    }
}

impl Shared {
    fn free(&self, rd: &mut Gd<RenderingDevice>) {
        for rid in self.samples.into_iter().chain([self.depth]) {
            free_texture(rd, rid);
        }
        if let Some(far) = self.far {
            free_far(rd, far);
        }
    }
}

impl Drawn {
    /// Frees its texture and its framebuffer.
    pub fn free(self, rd: &mut Gd<RenderingDevice>) {
        if rd.framebuffer_is_valid(self.framebuffer) {
            rd.free_rid(self.framebuffer);
        }
        free_texture(rd, self.texture);
    }
}
