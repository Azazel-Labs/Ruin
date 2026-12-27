//! A page drawn straight into a 3D scene, with no texture of the page between: the root pass, through the panel's place in the
//! camera's view. Its other passes are a flat page's, drawn as ever (sheet.rs in the core).

use std::ops::Range;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use crate::gpu::modules::Shaders;
use crate::gpu::parsed::Shader;
#[cfg(not(target_arch = "wasm32"))]
use crate::gpu::pipelines::on_threads;
use crate::gpu::{HostDraw, HostFn, Renderer, holds_light, texture_desc};
use crate::paint::Blend;
use crate::render::{GLOBALS_STRIDE, INSTANCE_STRIDE, PassItem, Shading, WORLD_ROWS, WORLD_VERTICES, WorldView};

const VERTICES: Range<u32> = 0..WORLD_VERTICES;

/// What draws pages into scenes whose frame has one format, compiled: made once, and shared by all the renderers that are
/// siblings of the one it was made with ([`Renderer::sibling`]).
pub struct WorldPipelines {
    /// The fragment stages of [`PARTS`].
    parts: [wgpu::RenderPipeline; PARTS.len()],
    whole: Whole,
    /// Draws the pointer's mark.
    mark: wgpu::RenderPipeline,
    /// Reads the scene for a backdrop filter or a blend mode, into a layer's texture.
    backdrop: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    /// The depth texture not used, of one sample and of four.
    no_depth: [wgpu::TextureView; 2],
}

/// What draws all but what's in a clip path covered from its edges.
const PARTS: [&str; 6] = [
    "fs_boxes",
    "fs_gradients",
    "fs_pictures",
    "fs_path",
    "fs_plain",
    "fs_plain_gradients",
];

/// `fs`, which draws anything. A driver takes as long over it as over all of [`PARTS`], and few pages need it.
struct Whole {
    maker: Arc<Maker>,
    made: Arc<OnceLock<wgpu::RenderPipeline>>,
    #[cfg(not(target_arch = "wasm32"))]
    asked: AtomicBool,
}

impl Whole {
    /// It, or none while it compiles, which starts when it's first asked for.
    fn get(&self) -> Option<&wgpu::RenderPipeline> {
        #[cfg(not(target_arch = "wasm32"))]
        if self.made.get().is_none() && on_threads(&self.maker.device) {
            if self.asked.swap(true, Ordering::Relaxed) {
                return None;
            }
            let (maker, made) = (self.maker.clone(), self.made.clone());
            let compile = move || {
                made.get_or_init(|| maker.page("fs"));
            };
            let thread = std::thread::Builder::new().name("ruin shaders".into()).spawn(compile);
            if thread.is_ok() {
                return None;
            }
        }
        Some(self.wait())
    }

    fn wait(&self) -> &wgpu::RenderPipeline {
        self.made.get_or_init(|| self.maker.page("fs"))
    }
}

/// What the pipelines are made of.
struct Maker {
    device: wgpu::Device,
    shaders: Shaders,
    layout: wgpu::PipelineLayout,
    /// The scene's.
    format: wgpu::TextureFormat,
}

impl Maker {
    /// The pipeline that draws a page's instances into the scene with the stage `fragment`.
    fn page(&self, fragment: &'static str) -> wgpu::RenderPipeline {
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x4];
        let color_attrs = wgpu::vertex_attr_array![2 => Uint32];
        let buffers = [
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
        ];
        let strip = wgpu::PrimitiveTopology::TriangleStrip;
        self.pipeline(["vs", fragment], strip, &buffers, self.format, true)
    }

    /// The pipeline of the stages `vertex` and `fragment`, into `format`: `over` what's there, or in place of it.
    fn pipeline(
        &self,
        [vertex, fragment]: [&'static str; 2],
        topology: wgpu::PrimitiveTopology,
        buffers: &[Option<wgpu::VertexBufferLayout<'_>>],
        format: wgpu::TextureFormat,
        over: bool,
    ) -> wgpu::RenderPipeline {
        self.shaders.pipeline([vertex, fragment], |vs, fs| {
            self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(&format!("ruin world: {fragment}")),
                layout: Some(&self.layout),
                vertex: wgpu::VertexState {
                    module: vs,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: fs,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: over.then_some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    /// The pipelines of [`PARTS`], each made on a thread of its own where the device takes that.
    fn parts(&self) -> [wgpu::RenderPipeline; PARTS.len()] {
        #[cfg(not(target_arch = "wasm32"))]
        if on_threads(&self.device) {
            return std::thread::scope(|s| {
                PARTS
                    .map(|fragment| s.spawn(move || self.page(fragment)))
                    .map(|made| made.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            });
        }
        PARTS.map(|fragment| self.page(fragment))
    }
}

/// The scene a page is drawn into with [`Renderer::render_in_world`].
#[derive(Clone, Copy, Debug)]
pub struct WorldScene<'a> {
    /// The scene's frame, of the pipelines' format, one sample a pixel and holding linear light: after the scene's own passes,
    /// and before bloom and the tonemapper. A `backdrop-filter` or a `mix-blend-mode` reads it, so its texture has
    /// `TEXTURE_BINDING` as well as `RENDER_ATTACHMENT`; without that they find nothing under them.
    pub color: &'a wgpu::TextureView,
    /// Its depth (the depth aspect alone), with one sample a pixel or several, of `TEXTURE_BINDING`.
    pub depth: &'a wgpu::TextureView,
}

/// A page's place in a scene for one frame, ready to draw with.
pub(crate) struct Panel<'a> {
    pipelines: &'a WorldPipelines,
    color: &'a wgpu::TextureView,
    bind: wgpu::BindGroup,
    /// The scene's frame, bound as a layer is, when it can be read.
    under: Option<wgpu::BindGroup>,
    /// The rectangle of the frame the camera draws in.
    view: [u32; 4],
    pointed: bool,
}

impl WorldPipelines {
    /// The pipelines that draw what `renderer` and its siblings prepare into scenes of `format`, which holds linear light: a
    /// float format, or an sRGB one. This compiles shaders, which takes a driver seconds the first time it sees them: make them
    /// as the game loads, or on another thread.
    ///
    /// Not with wgpu's OpenGL backend, WebGL 2 among it: wgpu can't write a shader that looks the scene's depth up there.
    pub fn new(renderer: &Renderer, format: wgpu::TextureFormat) -> WorldPipelines {
        profiling::scope!("ruin create world pipelines");
        assert!(
            holds_light(format),
            "a scene is linear light, in an sRGB or a float format, not {format:?}"
        );
        assert!(
            renderer.blend() == Blend::Srgb,
            "a page's own passes blend in sRGB, as a page does: draw it into a scene with a renderer made by Renderer::new"
        );
        let (device, shared) = (&renderer.device, &renderer.shared);
        let entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty,
            count: None,
        };
        let depth = |binding, multisampled| {
            entry(
                binding,
                wgpu::ShaderStages::FRAGMENT,
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Depth,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled,
                },
            )
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin world"),
            entries: &[
                entry(
                    0,
                    wgpu::ShaderStages::VERTEX_FRAGMENT,
                    wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size_of::<[[f32; 4]; WORLD_ROWS]>() as u64),
                    },
                ),
                depth(1, false),
                depth(2, true),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin world"),
            bind_group_layouts: &[
                Some(&shared.layout0),
                Some(&shared.layout1),
                Some(&shared.pictures.layout),
                Some(&layout),
            ],
            immediate_size: 0,
        });
        let shader = Shader::World(shared.pictures.reads());
        let maker = Arc::new(Maker {
            device: device.clone(),
            shaders: Shaders::new(device, shader, Blend::Linear, &Arc::default()),
            layout: pipeline_layout,
            format,
        });
        let parts = maker.parts();
        let strip = wgpu::PrimitiveTopology::TriangleStrip;
        let mark = maker.pipeline(["vs_mark", "fs_mark"], strip, &[], format, true);
        let list = wgpu::PrimitiveTopology::TriangleList;
        let backdrop = maker.pipeline(["vs_backdrop", "fs_backdrop"], list, &[], renderer.format, false);
        let no_depth = [1, 4].map(|sample_count| {
            let one = texture_desc(
                "ruin no depth",
                (1, 1),
                wgpu::TextureFormat::Depth32Float,
                wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            );
            device
                .create_texture(&wgpu::TextureDescriptor { sample_count, ..one })
                .create_view(&Default::default())
        });
        WorldPipelines {
            parts,
            whole: Whole {
                maker,
                made: Arc::default(),
                #[cfg(not(target_arch = "wasm32"))]
                asked: AtomicBool::new(false),
            },
            mark,
            backdrop,
            layout,
            no_depth,
        }
    }

    /// The scene format they draw into.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.whole.maker.format
    }

    /// Compiles the one shader that [`WorldPipelines::new`] leaves: it draws what's in a clip path with curved sides, or a lot
    /// of corners. Otherwise it's compiled on another thread when a page first has something there, which doesn't show until
    /// that's done. Call it for a picture that has to be whole the first time, or as the game loads.
    pub fn compile_all(&self) {
        self.whole.wait();
    }

    /// What draws `shading`, each part of a page by itself, as a panel may fill the view. None while it compiles.
    fn of(&self, shading: Shading) -> Option<&wgpu::RenderPipeline> {
        let part = match shading {
            Shading::Boxes => 0,
            Shading::Gradients => 1,
            Shading::Pictures => 2,
            Shading::Path => 3,
            Shading::Plain => 4,
            Shading::PlainGradients => 5,
            _ => return self.whole.get(),
        };
        Some(&self.parts[part])
    }
}

impl Renderer {
    /// Draws the prepared page, of a document that knows it's in a scene
    /// ([`Document::set_in_world`](crate::document::Document::set_in_world)), straight into `scene` where `view` has it: sharp
    /// at any distance, its layers as far off the panel as their `translateZ`, hidden by what stands in front. Drawing one
    /// page for several cameras, or in several places, uploads nothing more. Nothing is drawn for a camera with no
    /// perspective.
    pub fn render_in_world(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &WorldPipelines,
        scene: WorldScene<'_>,
        view: &WorldView,
    ) {
        self.draw_world(encoder, pipelines, scene, view, None);
    }

    /// [`Renderer::render_in_world`], calling `host` for each `canvas` to draw its content, into a texture that then stands in
    /// the scene as the rest of the page does.
    pub fn render_in_world_with(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &WorldPipelines,
        scene: WorldScene<'_>,
        view: &WorldView,
        mut host: impl FnMut(&HostDraw<'_>, &mut wgpu::CommandEncoder),
    ) {
        self.draw_world(encoder, pipelines, scene, view, Some(&mut host));
    }

    fn draw_world(
        &mut self,
        encoder: &mut wgpu::CommandEncoder,
        pipelines: &WorldPipelines,
        scene: WorldScene<'_>,
        view: &WorldView,
        host: Option<&mut HostFn<'_>>,
    ) {
        let Some(record) = view.record() else { return };
        let frame = scene.color.texture();
        let [x, y, w, h] = view.view.map(|v| v.max(0.0).round() as u32);
        let (x, y) = (x.min(frame.width()), y.min(frame.height()));
        let port = [x, y, w.min(frame.width() - x), h.min(frame.height() - y)];
        if port[2] == 0 || port[3] == 0 {
            return;
        }
        let uniform = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ruin world"),
            size: size_of_val(&record) as u64,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        // A lost device maps nothing, and draws nothing.
        if let Ok(mut mapped) = uniform.slice(..).get_mapped_range_mut() {
            mapped.copy_from_slice(bytemuck::cast_slice(&record));
        }
        uniform.unmap();
        let [one, many] = &pipelines.no_depth;
        let (one, many) = match scene.depth.texture().sample_count() {
            1 => (scene.depth, many),
            _ => (one, scene.depth),
        };
        let bind = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ruin world"),
            layout: &pipelines.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(one),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(many),
                },
            ],
        });
        let read = frame.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING);
        let under = read.then(|| self.layer_bind(&self.device, scene.color, &self.empty_view, "ruin scene"));
        let panel = Panel {
            pipelines,
            color: scene.color,
            bind,
            under,
            view: port,
            pointed: view.pointer.is_some(),
        };
        self.draw(encoder, scene.color, host, Some(&panel));
    }

    /// Draws the root pass into the scene, its other passes drawn. `runs` and `name` are scratch.
    pub(crate) fn draw_in_world(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        bind0: &wgpu::BindGroup,
        panel: &Panel<'_>,
        (runs, name): (&mut Vec<(Range<u32>, Shading)>, &mut String),
    ) {
        let [x, y, w, h] = panel.view;
        let begin = |encoder: &mut wgpu::CommandEncoder| {
            let mut rp = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("ruin page in the scene"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: panel.color,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: (self.timer.as_ref())
                        .and_then(|timer| timer.pass_writes(crate::gpu::GpuPass::Target(0), "ruin page in the scene")),
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            rp.set_viewport(x as f32, y as f32, w as f32, h as f32, 0.0, 1.0);
            rp.set_scissor_rect(x, y, w, h);
            rp.set_bind_group(0, bind0, &[0]);
            rp.set_bind_group(1, &self.no_layer, &[]);
            rp.set_bind_group(2, &self.no_picture, &[]);
            rp.set_bind_group(3, &panel.bind, &[]);
            let buffer = |b: crate::render::Buffer| self.buffers[b as usize].buffer.slice(..);
            rp.set_vertex_buffer(0, buffer(crate::render::Buffer::Instances));
            rp.set_vertex_buffer(1, buffer(crate::render::Buffer::Colors));
            rp
        };
        let mut rp: Option<wgpu::RenderPass<'static>> = None;
        // The part bound in rp, and the picture.
        let (mut bound, mut picture) = (None, None);
        for item in self.core.whole_draw_items(0) {
            if let PassItem::Backdrop(k) = item {
                rp = None;
                self.backdrop_in_world(encoder, bind0, panel, k, (&mut *runs, &mut *name));
                continue;
            }
            let rp = rp.get_or_insert_with(|| {
                (bound, picture) = (None, None);
                begin(encoder)
            });
            let mut bind = |rp: &mut wgpu::RenderPass<'static>, shading| {
                if bound == Some(shading) {
                    return true;
                }
                let Some(pipeline) = panel.pipelines.of(shading) else {
                    return false;
                };
                rp.set_pipeline(pipeline);
                bound = Some(shading);
                true
            };
            match item {
                PassItem::Instances(range) | PassItem::Textured(_, range) if range.is_empty() => {}
                PassItem::Instances(ref range) | PassItem::Textured(_, ref range) => {
                    if let PassItem::Textured(id, _) = item
                        && let Some((which, bind)) = self.pictures.binding(&self.core, id)
                        && picture.replace(which) != Some(which)
                    {
                        rp.set_bind_group(2, bind, &[]);
                    }
                    self.core.world_runs(range.clone(), runs);
                    for (run, shading) in runs.drain(..) {
                        if bind(rp, shading) {
                            rp.draw(VERTICES, run);
                        }
                    }
                }
                PassItem::Layer(pass, instance) => {
                    let Some(t) = self.pass_textures[pass] else { continue };
                    bind(rp, Shading::Pictures);
                    rp.set_bind_group(1, &self.pool[t].bind_group, &[]);
                    rp.draw(VERTICES, instance..instance + 1);
                    rp.set_bind_group(1, &self.no_layer, &[]);
                }
                PassItem::Masked(content, mask, instance) => {
                    let Some(t) = self.pass_textures[content] else { continue };
                    let masked = |m: usize| {
                        let id = self.pool[m].id;
                        self.pool[t].masked.iter().find(|(was, _)| *was == id).map(|(_, b)| b)
                    };
                    let layer = match mask.and_then(|m| self.pass_textures[m]) {
                        Some(m) => masked(m),
                        None => Some(&self.pool[t].bind_group),
                    };
                    let Some(layer) = layer else { continue };
                    bind(rp, Shading::Pictures);
                    rp.set_bind_group(1, layer, &[]);
                    rp.draw(VERTICES, instance..instance + 1);
                    rp.set_bind_group(1, &self.no_layer, &[]);
                }
                // A page in a scene has its canvases and effects in passes of their own, and nothing cut to a rectangle.
                PassItem::Host(_) | PassItem::Effect(_) | PassItem::Trimmed(..) | PassItem::Backdrop(_) => {}
            }
        }
        if panel.pointed {
            let mut rp = rp.unwrap_or_else(|| begin(encoder));
            rp.set_pipeline(&panel.pipelines.mark);
            rp.draw(0..4, 0..1);
        }
    }

    /// Does backdrop `backdrop` of the root pass, with no render pass open on the scene: draws what the scene has under each of
    /// its pixels into its copy pass, then its filter passes.
    fn backdrop_in_world(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        bind0: &wgpu::BindGroup,
        panel: &Panel<'_>,
        backdrop: usize,
        (runs, name): (&mut Vec<(Range<u32>, Shading)>, &mut String),
    ) {
        let Some((copy, through)) = self.core.backdrop_in_world(backdrop) else {
            return;
        };
        let Some(t) = self.pass_textures.get(copy).copied().flatten() else {
            return;
        };
        encoder.push_debug_group("ruin backdrop in the scene");
        let clear = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        let mut rp = self.begin_late(encoder, &self.pool[t].view, clear, copy, name);
        if let Some(under) = &panel.under {
            let pass = &self.core.passes()[copy];
            let (width, height) = self.core.targets()[pass.target - 1];
            rp.set_viewport(0.0, 0.0, width.max(1) as f32, height.max(1) as f32, 0.0, 1.0);
            let (w, h) = pass.size();
            rp.set_scissor_rect(pass.offset[0], pass.offset[1], w, h);
            rp.set_pipeline(&panel.pipelines.backdrop);
            rp.set_bind_group(0, bind0, &[(copy as u64 * GLOBALS_STRIDE) as u32]);
            rp.set_bind_group(1, under, &[]);
            rp.set_bind_group(3, &panel.bind, &[]);
            rp.draw(0..3, through..through + 1);
        }
        drop(rp);
        self.draw_late(encoder, bind0, self.core.backdrop_passes(backdrop), (runs, name));
        encoder.pop_debug_group();
    }
}
