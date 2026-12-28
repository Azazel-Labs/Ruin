//! Ruin's render contract on Godot's RenderingDevice: the buffers, atlases and layer targets a render core
//! writes, uploaded as its writes say, and its passes drawn with Ruin's paint and effect shaders
//! ([`crate::shader`]) into a texture of its own, shown through a [`Texture2Drd`].
//!
//! Every call goes to the main RenderingDevice from the main thread, which Godot's default render thread model
//! allows (see the README).

use std::ops::Range;

use godot::classes::rendering_device::{DataFormat, DrawFlags, Limit, TextureType, TextureUsageBits, UniformType};
use godot::classes::{RdTextureFormat, RdTextureView, RdUniform, RenderingDevice, RenderingServer, Texture2Drd};
use godot::prelude::*;
use ruin::render::{Buffer, GLOBALS_STRIDE, PassItem, RenderCore, Shading};

use crate::shader::{Kind, SHADERS};
use pictures::Pictures;
use programs::{Made, Program};
use views::Views;

mod backdrop;
pub mod pictures;
pub mod programs;
pub mod samples;
pub mod views;
pub mod world;

/// The usage of every render target, the root's and the layers': the same bits give the same framebuffer
/// format, so a pipeline draws into all of them. Copies from and to them are what backdrop filters take (and the
/// selftest reads the root back).
fn target_usage() -> TextureUsageBits {
    TextureUsageBits::SAMPLING_BIT
        | TextureUsageBits::COLOR_ATTACHMENT_BIT
        | TextureUsageBits::CAN_COPY_FROM_BIT
        | TextureUsageBits::CAN_COPY_TO_BIT
}

/// A texture to draw into, and its framebuffer.
struct Target {
    texture: Rid,
    framebuffer: Rid,
    size: (u32, u32),
}

/// What a draw sets in the shader's immediate data (`Draw` in paint_godot.wgsl and fx_godot.wgsl): its first
/// instance, its globals' slot and its first vertex.
fn immediate(first: u32, globals: u64, vertex: u32) -> PackedByteArray {
    let slot = (globals / GLOBALS_STRIDE) as u32;
    let mut bytes = [0u8; 16];
    bytes[..4].copy_from_slice(&first.to_le_bytes());
    bytes[4..8].copy_from_slice(&slot.to_le_bytes());
    bytes[8..12].copy_from_slice(&vertex.to_le_bytes());
    PackedByteArray::from(&bytes[..])
}

/// An open draw list, and what's bound in it.
struct Pen {
    list: i64,
    /// The offset of the pass's globals.
    globals: u64,
    /// The shader of the program that's bound.
    program: Option<Rid>,
    /// The layer and mask textures the program's group 1 binds.
    layers: Option<(Rid, Rid)>,
    /// The picture's texture bound at group 2.
    picture: Option<Rid>,
}

/// The paint shader's bindings in group 0, by [`Buffer`] (None: a texture or no binding).
const PAINT_BINDING: [Option<i32>; 9] = [
    Some(7), // Instances
    Some(8), // Colors
    Some(5), // Colds
    Some(1), // Clips
    Some(2), // Stops
    Some(4), // Xforms
    Some(0), // Globals
    None,    // Effects
    None,    // EffectGlobals
];

/// Ruin's backend on a RenderingDevice.
pub struct Gpu {
    rd: Gd<RenderingDevice>,
    /// The programs made when the frame began.
    made: Made,
    /// Draws the page shader's items with its three parts even once it's made: for tests.
    pub in_parts: bool,
    /// A range's runs, kept from draw to draw.
    runs: Vec<(Range<u32>, Shading)>,
    /// Each buffer and its size in bytes, by [`Buffer`].
    buffers: [(Rid, u64); 9],
    /// The R8 mask atlas, an array, its side and its layers; and the RGBA8 image atlas and its side.
    atlas: (Rid, u32, u32),
    images: (Rid, u32),
    /// The 1x1 transparent texture bound for no layer and no mask.
    empty: Rid,
    root: Option<Target>,
    targets: Vec<Target>,
    /// Group 0 by the shader it's for, made again when a buffer or atlas is. Each has its own, as a set binds just what
    /// its shader reads.
    sets: Vec<(Rid, Rid)>,
    /// Group 1 (layer, mask) of the paint programs, by the shader it's for and the textures it binds.
    layer_sets: Vec<((Rid, Rid, Rid), Rid)>,
    /// Pictures' own textures, and the game's that pages draw from.
    pub pictures: Pictures,
    /// The 3D views, drawn into some of them.
    pub views: Views,
    max_texture: u32,
    /// The texture that shows the root target in Godot's canvas.
    pub texture: Gd<Texture2Drd>,
    /// Canvas items skipped: Ruin leaves `<canvas>` to the host, and this host draws none.
    pub skipped_hosts: usize,
    /// A texture on this device the root starts as each frame, instead of transparent: a SubViewport's picture,
    /// for the page to draw over (and for `backdrop-filter` to see).
    pub scene: Option<Rid>,
    /// Whether the root target shows the core as it's uploaded, so there's nothing to draw again.
    drawn: bool,
    /// Whether the picture in the root target has the scene in it.
    drew_scene: bool,
    /// The page is drawn into the 3D scene ([`Gpu::draw_in_world`]) and not into the root target, which is a pixel big.
    pub in_world: bool,
    world: world::World,
    /// The format of every target's framebuffer.
    format: i64,
    /// Says the programs aren't made yet, as while the driver compiles them: for tests.
    pub waiting: bool,
    /// The scene blit's binding of the scene's texture.
    scene_set: Option<(Rid, Rid)>,
}

impl Gpu {
    /// A backend on Godot's main RenderingDevice; an error when there's none (the Compatibility renderer, or
    /// `--headless`). It starts making the programs ([`programs`]), unless another did.
    pub fn new() -> Result<Gpu, String> {
        let mut rd = RenderingServer::singleton()
            .get_rendering_device()
            .ok_or("no RenderingDevice: run Godot with the Forward+ or Mobile renderer, not headless")?;
        let max_texture = rd.limit_get(Limit::MAX_TEXTURE_SIZE_2D).min(16384) as u32;
        let target = make_target(&mut rd, (1, 1));
        let format = rd.framebuffer_get_format(target.framebuffer);
        programs::start(&rd, format);
        rd.free_rid(target.framebuffer);
        rd.free_rid(target.texture);
        let empty = make_texture(
            &mut rd,
            DataFormat::R8G8B8A8_UNORM,
            (1, 1),
            TextureUsageBits::SAMPLING_BIT | TextureUsageBits::CAN_UPDATE_BIT,
            Some(&[0u8; 4]),
        );
        Ok(Gpu {
            rd,
            made: [None; SHADERS.len()],
            in_parts: false,
            runs: Vec::new(),
            buffers: [(Rid::Invalid, 0); 9],
            atlas: (Rid::Invalid, 0, 0),
            images: (Rid::Invalid, 0),
            empty,
            root: None,
            targets: Vec::new(),
            sets: Vec::new(),
            layer_sets: Vec::new(),
            pictures: Pictures::default(),
            views: Views::default(),
            max_texture,
            texture: Texture2Drd::new_gd(),
            skipped_hosts: 0,
            scene: None,
            drawn: false,
            drew_scene: false,
            in_world: false,
            world: Default::default(),
            format,
            waiting: false,
            scene_set: None,
        })
    }

    /// The largest texture side the device takes, for [`RenderCore::new`].
    pub fn max_texture(&self) -> u32 {
        self.max_texture
    }

    /// Frees the root target's texture and keeps its place, for the selftest. It's taken out of the shown texture first,
    /// as that has views of it that Godot frees itself.
    #[cfg(feature = "selftest")]
    pub fn lose_root(&mut self) {
        if let Some(root) = &self.root {
            self.texture.set_texture_rd_rid(Rid::Invalid);
            self.rd.free_rid(root.texture);
        }
    }

    /// Whether there's a root target of `size` to draw into, or to show again.
    fn has_root(&mut self, size: (u32, u32)) -> bool {
        self.root
            .as_ref()
            .is_some_and(|r| r.size == size && self.rd.texture_is_valid(r.texture))
    }

    /// Whether [`Gpu::draw`] would draw another picture than the one in the root target, after [`Gpu::upload`]. Over a
    /// scene it always may, as the scene's picture changes without the page's, and so may a texture of the game's in it.
    pub fn is_stale(&self) -> bool {
        !self.drawn || self.drew_scene || self.scene.is_some() || self.pictures.draws_the_games()
    }

    /// Uploads what the core wrote since last time, for a page of `size` pixels, which `changed` when it shows something
    /// else than before. It needs no program, and has nothing to do for a page at rest.
    pub fn upload(&mut self, core: &mut RenderCore, size: (u32, u32), changed: bool) {
        let size = if self.in_world { (1, 1) } else { size };
        let waiting = core.writes().next().is_some()
            || core.atlas_writes().next().is_some()
            || core.image_writes().next().is_some()
            || core.texture_writes().next().is_some();
        if !changed && !waiting && self.has_root((size.0.max(1), size.1.max(1))) {
            return;
        }
        self.drawn = false;
        self.size(core, size);
        self.copy(core);
        core.clear_writes();
    }

    /// Whether the programs that draw `core` are made, so [`Gpu::draw`] can. An error when one can't be.
    pub fn ready(&mut self, core: &mut RenderCore) -> Result<bool, String> {
        if self.waiting {
            return Ok(false);
        }
        if !programs::has_all(&self.made) {
            self.made = programs::made()?;
        }
        core.set_page_parts(self.in_parts || self.made[Kind::Page as usize].is_none());
        if programs::has_all(&self.made) {
            return Ok(true);
        }
        Ok(programs::has_first(&self.made) && self.has_what_draws(core))
    }

    /// Waits for every program, those of 3D views too once there's been one: for tests.
    #[cfg(feature = "selftest")]
    pub fn wait(&mut self) -> Result<(), String> {
        self.made = programs::wait()?;
        views::programs::wait()
    }

    /// Whether the programs `core`'s items draw with are made.
    fn has_what_draws(&mut self, core: &RenderCore) -> bool {
        let made = self.made;
        let has = |shading: Shading| made[Kind::of(shading) as usize].is_some();
        let mut runs = std::mem::take(&mut self.runs);
        let all = core
            .passes()
            .iter()
            .flat_map(|pass| &pass.items)
            .all(|item| match item {
                PassItem::Instances(range) => {
                    core.runs(range.clone(), &mut runs);
                    runs.iter().all(|(_, shading)| has(*shading))
                }
                PassItem::Layer(_, k) | PassItem::Masked(_, _, k) => has(core.shading(*k as usize)),
                _ => true,
            });
        self.runs = runs;
        all
    }

    /// Step 1 of the contract: buffers, atlases and targets of the sizes the core asks for.
    fn size(&mut self, core: &RenderCore, size: (u32, u32)) {
        let mut replaced = false;
        for b in Buffer::ALL {
            let need = core.capacity(b);
            let (rid, have) = &mut self.buffers[b as usize];
            if *have < need {
                // A grown buffer is written again whole: the old one's bytes needn't move.
                if rid.is_valid() {
                    self.rd.free_rid(*rid);
                }
                *rid = self.rd.storage_buffer_create(need as u32);
                *have = need;
                replaced = true;
            }
        }
        let side = core.atlas_size().max(1);
        let layers = core.atlas_layers().max(1);
        let (old, was, had) = self.atlas;
        if (was, had) != (side, layers) {
            let new = self.new_atlas(DataFormat::R8_UNORM, side, Some(layers));
            // One with more layers keeps what's in the others: the core sends only new masks.
            if was == side && had < layers {
                let (from, size) = (Vector3::ZERO, Vector3::new(side as f32, side as f32, 1.0));
                for layer in 0..had {
                    self.rd.texture_copy(old, new, from, from, size, 0, 0, layer, layer);
                }
            }
            free_texture(&mut self.rd, old);
            self.atlas = (new, side, layers);
            replaced = true;
        }
        let side = core.image_atlas_size().max(1);
        if self.images.1 != side {
            free_texture(&mut self.rd, self.images.0);
            self.images = (self.new_atlas(DataFormat::R8G8B8A8_UNORM, side, None), side);
            replaced = true;
        }
        if replaced {
            self.free_sets();
        }
        let size = (size.0.max(1), size.1.max(1));
        if !self.has_root(size) {
            let new = self.new_target(size);
            let old = self.root.replace(new);
            let root = self.root.as_ref().expect("made").texture;
            self.texture.set_texture_rd_rid(root);
            if let Some(old) = old {
                self.free_target(old);
            }
        }
        let sizes = core.targets();
        while self.targets.len() > sizes.len() {
            let old = self.targets.pop().expect("there's one");
            self.free_target(old);
        }
        for (k, &s) in sizes.iter().enumerate() {
            let s = (s.0.max(1), s.1.max(1));
            if k == self.targets.len() {
                let t = self.new_target(s);
                self.targets.push(t);
            } else if self.targets[k].size != s {
                let t = self.new_target(s);
                let old = std::mem::replace(&mut self.targets[k], t);
                self.free_target(old);
            }
        }
    }

    /// A new atlas, an array of `array` layers or one alone, cleared to zero: Vulkan and D3D12 don't clear new
    /// textures.
    fn new_atlas(&mut self, format: DataFormat, side: u32, array: Option<u32>) -> Rid {
        let usage = TextureUsageBits::SAMPLING_BIT
            | TextureUsageBits::CAN_UPDATE_BIT
            | TextureUsageBits::CAN_COPY_TO_BIT
            | TextureUsageBits::CAN_COPY_FROM_BIT;
        let mut f = texture_format(format, (side, side), usage);
        if let Some(layers) = array {
            f.set_texture_type(TextureType::TYPE_2D_ARRAY);
            f.set_array_layers(layers);
        }
        let rid = self.rd.texture_create(&f, &RdTextureView::new_gd());
        self.rd
            .texture_clear(rid, Color::from_rgba(0.0, 0.0, 0.0, 0.0), 0, 1, 0, array.unwrap_or(1));
        rid
    }

    fn new_target(&mut self, size: (u32, u32)) -> Target {
        make_target(&mut self.rd, size)
    }

    /// Frees each program's group 0. Those that bound something freed went with it.
    fn free_sets(&mut self) {
        for (_, set) in std::mem::take(&mut self.sets) {
            if self.rd.uniform_set_is_valid(set) {
                self.rd.free_rid(set);
            }
        }
    }

    /// Frees a target, and the layer bindings that sampled it first (Godot would free them with it, but the
    /// cache must forget them too).
    fn free_target(&mut self, target: Target) {
        let t = target.texture;
        let rd = &mut self.rd;
        self.layer_sets.retain(|&((_, a, b), set)| {
            let keep = a != t && b != t;
            if !keep && rd.uniform_set_is_valid(set) {
                rd.free_rid(set);
            }
            keep
        });
        if self.rd.framebuffer_is_valid(target.framebuffer) {
            self.rd.free_rid(target.framebuffer);
        }
        free_texture(&mut self.rd, t);
    }

    /// Step 2: the buffer writes, then the atlas and image writes.
    fn copy(&mut self, core: &RenderCore) {
        // Writes that follow on in one buffer go up as one.
        let mut run: Option<(Buffer, u64, Vec<u8>)> = None;
        for w in core.writes() {
            if let Some((b, offset, bytes)) = &mut run
                && *b == w.buffer
                && *offset + bytes.len() as u64 == w.offset
            {
                bytes.extend_from_slice(w.data);
                continue;
            }
            if let Some(done) = run.take() {
                self.write_buffer(done);
            }
            run = Some((w.buffer, w.offset, w.data.to_vec()));
        }
        if let Some(done) = run {
            self.write_buffer(done);
        }
        let masks: Vec<Region<'_>> = core
            .atlas_writes()
            .map(|w| Region {
                at: (w.x, w.y),
                layer: w.layer,
                size: (w.width, w.height),
                pixels: w.pixels,
            })
            .collect();
        let atlas = (self.atlas.0, self.atlas.1);
        copy_regions(&mut self.rd, atlas, DataFormat::R8_UNORM, 1, &masks, self.max_texture);
        let images: Vec<Region<'_>> = core
            .image_writes()
            .map(|w| Region {
                at: (w.x, w.y),
                layer: 0,
                size: (w.width, w.height),
                pixels: w.pixels,
            })
            .collect();
        let atlas = self.images;
        copy_regions(
            &mut self.rd,
            atlas,
            DataFormat::R8G8B8A8_UNORM,
            4,
            &images,
            self.max_texture,
        );
        self.copy_pictures(core);
    }

    fn write_buffer(&mut self, (buffer, offset, bytes): (Buffer, u64, Vec<u8>)) {
        let rid = self.buffers[buffer as usize].0;
        let data = PackedByteArray::from(&bytes[..]);
        self.rd.buffer_update(rid, offset as u32, bytes.len() as u32, &data);
    }

    /// The program of `kind`, which [`Gpu::ready`] said is made.
    fn program(&self, kind: Kind) -> Program {
        self.made[kind as usize].expect("it's made before it draws")
    }

    /// Group 0 of a paint program: every buffer the paint shader reads and both atlases (Godot takes those of them the
    /// program reads). Of the effects': its globals and shapes.
    fn set0(&mut self, shader: Rid, effects: bool) -> Rid {
        if let Some(&(_, set)) = self.sets.iter().find(|(of, _)| *of == shader)
            && self.rd.uniform_set_is_valid(set)
        {
            return set;
        }
        let mut uniforms = Array::new();
        if effects {
            let globals = self.buffers[Buffer::EffectGlobals as usize].0;
            let shapes = self.buffers[Buffer::Effects as usize].0;
            uniforms.push(&uniform(UniformType::STORAGE_BUFFER, 0, globals));
            uniforms.push(&uniform(UniformType::STORAGE_BUFFER, 1, shapes));
        } else {
            for b in Buffer::ALL {
                if let Some(binding) = PAINT_BINDING[b as usize] {
                    uniforms.push(&uniform(
                        UniformType::STORAGE_BUFFER,
                        binding,
                        self.buffers[b as usize].0,
                    ));
                }
            }
            uniforms.push(&uniform(UniformType::TEXTURE, 3, self.atlas.0));
            uniforms.push(&uniform(UniformType::TEXTURE, 6, self.images.0));
        }
        let set = self.rd.uniform_set_create(&uniforms, shader, 0);
        self.sets.retain(|(of, _)| *of != shader);
        self.sets.push((shader, set));
        set
    }

    /// Group 1 of a paint program: a layer texture and a mask texture.
    fn layer_set(&mut self, shader: Rid, (layer, mask): (Rid, Rid)) -> Rid {
        let key = (shader, layer, mask);
        if let Some(&(_, set)) = self.layer_sets.iter().find(|(k, _)| *k == key)
            && self.rd.uniform_set_is_valid(set)
        {
            return set;
        }
        // Godot frees a set with what it binds: the scene's frame, when it's resized.
        let rd = &mut self.rd;
        self.layer_sets.retain(|&(_, set)| rd.uniform_set_is_valid(set));
        let mut uniforms = Array::new();
        uniforms.push(&uniform(UniformType::TEXTURE, 0, layer));
        uniforms.push(&uniform(UniformType::TEXTURE, 1, mask));
        let set = self.rd.uniform_set_create(&uniforms, shader, 1);
        self.layer_sets.push((key, set));
        set
    }

    /// The target pass `pass` draws into, if it draws: None for the root's pass and an empty layer.
    fn pass_target(&self, core: &RenderCore, pass: usize) -> Option<&Target> {
        let p = core.passes().get(pass)?;
        let t = p.target.checked_sub(1).filter(|_| pass > 0 && p.composited)?;
        self.targets.get(t)
    }

    /// The texture pass `pass` drew into, if it drew: None for an empty layer.
    fn pass_texture(&self, core: &RenderCore, pass: usize) -> Option<Rid> {
        self.pass_target(core, pass).map(|t| t.texture)
    }

    /// Target `t`: the root for 0, else `core.targets()[t - 1]`.
    fn target(&self, t: usize) -> &Target {
        match t {
            0 => self.root.as_ref().expect("sized"),
            _ => &self.targets[t - 1],
        }
    }

    /// Opens a draw list on `framebuffer`, clearing it to transparent or keeping what it holds.
    fn begin(&mut self, framebuffer: Rid, clear: bool) -> Pen {
        let flags = if clear {
            DrawFlags::CLEAR_COLOR_0
        } else {
            DrawFlags::DEFAULT_ALL
        };
        let clear = PackedColorArray::from(&[Color::from_rgba(0.0, 0.0, 0.0, 0.0)][..]);
        let list = self
            .rd
            .draw_list_begin_ex(framebuffer)
            .draw_flags(flags)
            .clear_color_values(&clear)
            .done();
        Pen {
            list,
            globals: 0,
            program: None,
            layers: None,
            picture: None,
        }
    }

    /// Draws [`Gpu::scene`] into the root's open draw list `list`, for the page to draw over.
    fn draw_scene(&mut self, list: i64) {
        let Some(scene) = self.scene.filter(|s| s.is_valid()) else {
            return;
        };
        if !self.rd.texture_is_valid(scene) {
            return;
        }
        // The scene's texture is made again when the viewport is resized, and its binding with it.
        let blit = self.program(Kind::Scene);
        let set = match self.scene_set {
            Some((was, set)) if was == scene && self.rd.uniform_set_is_valid(set) => set,
            old => {
                if let Some((_, set)) = old
                    && self.rd.uniform_set_is_valid(set)
                {
                    self.rd.free_rid(set);
                }
                let mut uniforms = Array::new();
                uniforms.push(&uniform(UniformType::TEXTURE, 0, scene));
                let set = self.rd.uniform_set_create(&uniforms, blit.shader, 0);
                self.scene_set = Some((scene, set));
                set
            }
        };
        self.rd.draw_list_bind_render_pipeline(list, blit.pipeline);
        self.rd.draw_list_bind_uniform_set(list, set, 0);
        self.rd
            .draw_list_draw_ex(list, false, 1)
            .procedural_vertex_count(3)
            .done();
    }

    /// Steps 3 and 4: each target from the last to the first, then the root, each one draw list that clears it
    /// to transparent (the root then gets [`Gpu::scene`] when there is one), with the passes drawn into it from
    /// the last to the first. A backdrop closes the list for its copy and opens it again after.
    ///
    /// The programs it draws with must be made ([`Gpu::ready`]).
    pub fn draw(&mut self, core: &RenderCore) {
        self.drawn = true;
        self.drew_scene = self.scene.is_some();
        self.skipped_hosts = 0;
        let root_size = self.root.as_ref().map_or((1, 1), |r| r.size);
        for t in (usize::from(self.in_world)..=self.targets.len()).rev() {
            let framebuffer = self.target(t).framebuffer;
            let mut pen = self.begin(framebuffer, true);
            if t == 0 {
                self.draw_scene(pen.list);
            }
            if !core.is_prepared() {
                self.rd.draw_list_end();
                continue;
            }
            for (i, pass) in core.passes().iter().enumerate().rev() {
                let drawn = if i == 0 {
                    t == 0
                } else {
                    // A backdrop's late passes draw when the pass under it gets there.
                    t > 0 && pass.composited && !pass.late && pass.target == t
                };
                if !drawn {
                    continue;
                }
                // A layer draws in its own rectangle of a target it may share.
                let scissor = (t > 0).then(|| {
                    let (w, h) = pass.size();
                    rect(pass.offset[0], pass.offset[1], w, h)
                });
                let enter = |rd: &mut Gd<RenderingDevice>, pen: &mut Pen| {
                    pen.globals = i as u64 * GLOBALS_STRIDE;
                    match scissor {
                        Some(r) => rd.draw_list_enable_scissor_ex(pen.list).rect(r).done(),
                        None => rd.draw_list_disable_scissor(pen.list),
                    }
                };
                enter(&mut self.rd, &mut pen);
                for item in core.whole_draw_items(i) {
                    match item {
                        PassItem::Instances(range) => self.draw_instances(&mut pen, core, range, self.empty),
                        PassItem::Textured(id, range) => {
                            let picture = self.picture(id);
                            self.draw_instances(&mut pen, core, range, picture);
                        }
                        PassItem::Layer(child, instance) => {
                            let Some(layer) = self.pass_texture(core, child) else {
                                continue;
                            };
                            self.draw_layer(&mut pen, core, instance, (layer, self.empty));
                        }
                        PassItem::Masked(content, mask, instance) => {
                            let Some(layer) = self.pass_texture(core, content) else {
                                continue;
                            };
                            let mask = mask.and_then(|m| self.pass_texture(core, m)).unwrap_or(self.empty);
                            self.draw_layer(&mut pen, core, instance, (layer, mask));
                        }
                        PassItem::Effect(e) => {
                            let Some(place) = core.effect_place(i, e) else {
                                continue;
                            };
                            let Some([x, y, w, h]) = keep_to(place.scissor, t, root_size) else {
                                continue;
                            };
                            self.bind(&mut pen, self.program(Kind::Effects), true);
                            let (rd, list) = (&mut self.rd, pen.list);
                            rd.draw_list_set_push_constant(
                                list,
                                &immediate(place.instances.start, place.globals, 0),
                                16,
                            );
                            rd.draw_list_enable_scissor_ex(list).rect(rect(x, y, w, h)).done();
                            rd.draw_list_draw_ex(list, false, place.instances.len() as u32)
                                .procedural_vertex_count(6)
                                .done();
                            // Back to the pass's rectangle.
                            enter(rd, &mut pen);
                        }
                        PassItem::Backdrop(k) => {
                            // What's under it is drawn (the list is open, so a clearing target is cleared): the
                            // list closes for the copy and the filter passes, and opens again over what it holds.
                            self.rd.draw_list_end();
                            self.draw_backdrop(core, t, i, k);
                            pen = self.begin(framebuffer, false);
                            enter(&mut self.rd, &mut pen);
                        }
                        PassItem::Host(_) => self.skipped_hosts += 1,
                        // Only `RenderCore::draw_items` trims draws; these are whole.
                        PassItem::Trimmed(..) => unreachable!("these items have no trimmed draws"),
                    }
                }
            }
            self.rd.draw_list_end();
        }
    }

    /// Binds `program` and its group 0, unless they are, which it returns whether they weren't.
    fn bind(&mut self, pen: &mut Pen, program: Program, effects: bool) -> bool {
        if pen.program == Some(program.shader) {
            return false;
        }
        self.rd.draw_list_bind_render_pipeline(pen.list, program.pipeline);
        if program.records {
            let set = self.set0(program.shader, effects);
            self.rd.draw_list_bind_uniform_set(pen.list, set, 0);
        }
        pen.program = Some(program.shader);
        pen.layers = None;
        pen.picture = None;
        true
    }

    /// Binds the textures that the bound `program` reads, unless they are: a layer's and its mask's, and a picture's.
    fn bind_textures(&mut self, pen: &mut Pen, program: Program, layers: (Rid, Rid), picture: Rid) {
        if program.layers && pen.layers != Some(layers) {
            let set = self.layer_set(program.shader, layers);
            self.rd.draw_list_bind_uniform_set(pen.list, set, 1);
            pen.layers = Some(layers);
        }
        if program.pictures && pen.picture != Some(picture) {
            let set = self.picture_set(program.shader, picture);
            self.rd.draw_list_bind_uniform_set(pen.list, set, 2);
            pen.picture = Some(picture);
        }
    }

    /// Draws the instances in `range`, each run with its program, those with a picture of its own from `picture`.
    fn draw_instances(&mut self, pen: &mut Pen, core: &RenderCore, range: Range<u32>, picture: Rid) {
        let mut runs = std::mem::take(&mut self.runs);
        core.runs(range, &mut runs);
        for (run, shading) in runs.drain(..) {
            self.draw_run(pen, shading, run, (self.empty, self.empty), picture);
        }
        self.runs = runs;
    }

    /// Draws instance `k`, a layer's, which reads `layers`: its texture and its mask's.
    fn draw_layer(&mut self, pen: &mut Pen, core: &RenderCore, k: u32, layers: (Rid, Rid)) {
        self.draw_run(pen, core.shading(k as usize), k..k + 1, layers, self.empty);
    }

    /// One paint draw: the instances `run`, with `shading` and the textures `layers` and `picture`.
    fn draw_run(&mut self, pen: &mut Pen, shading: Shading, run: Range<u32>, layers: (Rid, Rid), picture: Rid) {
        if run.is_empty() {
            return;
        }
        let program = self.program(Kind::of(shading));
        self.bind(pen, program, false);
        self.bind_textures(pen, program, layers, picture);
        // Only a plain run has no hollow to go around, so it needs a quad's vertices and not the ring's.
        let vertices = if shading == Shading::Plain { 0..4 } else { 4..14 };
        self.rd
            .draw_list_set_push_constant(pen.list, &immediate(run.start, pen.globals, vertices.start), 16);
        self.rd
            .draw_list_draw_ex(pen.list, false, run.len() as u32)
            .procedural_vertex_count(vertices.len() as u32)
            .done();
    }

    /// The layers of the mask atlas, for tests.
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub fn atlas_layers(&self) -> u32 {
        self.atlas.2
    }

    /// The root target's pixels (premultiplied RGBA8, rows tightly packed), read back from the GPU: slow, for
    /// tests.
    #[cfg_attr(not(feature = "selftest"), allow(dead_code))]
    pub fn read_root(&mut self) -> Option<(u32, u32, Vec<u8>)> {
        let root = self.root.as_ref()?;
        let (w, h, texture) = (root.size.0, root.size.1, root.texture);
        let data = self.rd.texture_get_data(texture, 0);
        Some((w, h, data.to_vec()))
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        let mut rids: Vec<Rid> = self.layer_sets.drain(..).map(|(_, s)| s).collect();
        rids.extend(self.sets.drain(..).map(|(_, s)| s));
        rids.extend(self.scene_set.take().map(|(_, set)| set));
        for rid in rids {
            if self.rd.uniform_set_is_valid(rid) {
                self.rd.free_rid(rid);
            }
        }
        self.free_world();
        self.free_pictures();
        let targets: Vec<Target> = self.targets.drain(..).chain(self.root.take()).collect();
        for t in targets {
            self.free_target(t);
        }
        for rid in [self.atlas.0, self.images.0, self.empty] {
            free_texture(&mut self.rd, rid);
        }
        for (rid, _) in self.buffers {
            if rid.is_valid() {
                self.rd.free_rid(rid);
            }
        }
    }
}

/// An effect's scissor, kept inside the root target when it draws there (wgpu's backend does the same; a
/// layer's target is the size of what it holds).
fn keep_to(scissor: [u32; 4], target: usize, root: (u32, u32)) -> Option<[u32; 4]> {
    let [x, y, mut w, mut h] = scissor;
    if target == 0 {
        w = w.min(root.0.saturating_sub(x));
        h = h.min(root.1.saturating_sub(y));
    }
    (w > 0 && h > 0).then_some([x, y, w, h])
}

fn rect(x: u32, y: u32, w: u32, h: u32) -> Rect2 {
    Rect2::new(Vector2::new(x as f32, y as f32), Vector2::new(w as f32, h as f32))
}

fn uniform(kind: UniformType, binding: i32, rid: Rid) -> Gd<RdUniform> {
    let mut u = RdUniform::new_gd();
    u.set_uniform_type(kind);
    u.set_binding(binding);
    u.add_id(rid);
    u
}

fn free_texture(rd: &mut Gd<RenderingDevice>, rid: Rid) {
    if rid.is_valid() && rd.texture_is_valid(rid) {
        rd.free_rid(rid);
    }
}

fn texture_format(format: DataFormat, size: (u32, u32), usage: TextureUsageBits) -> Gd<RdTextureFormat> {
    let mut f = RdTextureFormat::new_gd();
    f.set_format(format);
    f.set_texture_type(TextureType::TYPE_2D);
    f.set_width(size.0);
    f.set_height(size.1);
    f.set_usage_bits(usage);
    f
}

pub(crate) fn make_texture(
    rd: &mut Gd<RenderingDevice>,
    format: DataFormat,
    size: (u32, u32),
    usage: TextureUsageBits,
    data: Option<&[u8]>,
) -> Rid {
    let f = texture_format(format, size, usage);
    let view = RdTextureView::new_gd();
    match data {
        Some(bytes) => {
            let mut layers = Array::new();
            layers.push(&PackedByteArray::from(bytes));
            rd.texture_create_ex(&f, &view).data(&layers).done()
        }
        None => rd.texture_create(&f, &view),
    }
}

/// A target of `size`, with [`target_usage`].
fn make_target(rd: &mut Gd<RenderingDevice>, size: (u32, u32)) -> Target {
    let texture = make_texture(rd, DataFormat::R8G8B8A8_UNORM, size, target_usage(), None);
    let mut attachments = Array::new();
    attachments.push(texture);
    let framebuffer = rd.framebuffer_create(&attachments);
    Target {
        texture,
        framebuffer,
        size,
    }
}

/// Texels to copy into an atlas.
struct Region<'a> {
    at: (u32, u32),
    layer: u32,
    size: (u32, u32),
    pixels: &'a [u8],
}

/// Copies `regions` into `atlas` in order. RenderingDevice updates a texture layer only whole, so the regions are
/// packed in rows into staging textures as wide as the atlas, then copied from there on the GPU.
fn copy_regions(
    rd: &mut Gd<RenderingDevice>,
    (atlas, side): (Rid, u32),
    format: DataFormat,
    bpp: usize,
    regions: &[Region<'_>],
    max: u32,
) {
    let regions: Vec<&Region<'_>> = regions.iter().filter(|r| r.size.0 > 0 && r.size.1 > 0).collect();
    let mut start = 0;
    while start < regions.len() {
        // Shelves left to right, top to bottom, until the staging texture would be too tall.
        let width = side;
        let (mut x, mut y, mut shelf) = (0u32, 0u32, 0u32);
        let mut placed = Vec::new();
        let mut end = start;
        while end < regions.len() {
            let (w, h) = regions[end].size;
            if x + w > width {
                (x, y, shelf) = (0, y + shelf, 0);
            }
            if y + h > max && !placed.is_empty() {
                break;
            }
            placed.push((x, y));
            x += w;
            shelf = shelf.max(h);
            end += 1;
        }
        let height = (y + shelf).max(1);
        let mut staging = vec![0u8; width as usize * height as usize * bpp];
        for (r, &(px, py)) in regions[start..end].iter().zip(&placed) {
            let row = r.size.0 as usize * bpp;
            for j in 0..r.size.1 as usize {
                let src = &r.pixels[j * row..(j + 1) * row];
                let at = ((py as usize + j) * width as usize + px as usize) * bpp;
                staging[at..at + row].copy_from_slice(src);
            }
        }
        let usage = TextureUsageBits::CAN_COPY_FROM_BIT | TextureUsageBits::CAN_UPDATE_BIT;
        let texture = make_texture(rd, format, (width, height), usage, Some(&staging));
        for (r, &(px, py)) in regions[start..end].iter().zip(&placed) {
            let v = |a: u32, b: u32| Vector3::new(a as f32, b as f32, 0.0);
            rd.texture_copy(
                texture,
                atlas,
                v(px, py),
                v(r.at.0, r.at.1),
                Vector3::new(r.size.0 as f32, r.size.1 as f32, 1.0),
                0,
                0,
                0,
                r.layer,
            );
        }
        rd.free_rid(texture);
        start = end;
    }
}
