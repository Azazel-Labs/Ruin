//! The compiled pipelines, shared by a renderer and its siblings.

use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};

use std::ops::Range;

use crate::paint::cpu::MAX_EXACT_EDGES;
use crate::paint::{Blend, Cmd, DisplayList, ExactShape};
use crate::render::{GLOBALS_SIZE, INSTANCE_STRIDE, Shading};

use crate::gpu::fx::{fx_layout, fx_pipeline};
use crate::gpu::modules::Shaders;
use crate::gpu::parsed::Shader;
use crate::gpu::{pictures, records};

/// What a renderer draws with that costs a shader compile, and the layouts its bind groups are made from:
/// compiled once and shared by a renderer's siblings ([`crate::gpu::Renderer::sibling`]), since compiling the paint
/// shader takes seconds on some drivers (FXC, software Direct3D).
///
/// They're not found again by device: wgpu tells devices apart only within one instance, so a device from another
/// instance can look like this one, and drawing with pipelines from another device panics.
pub(crate) struct Pipelines {
    /// The pipelines that draw most pages, once they're compiled: `None` inside when compiling them panicked.
    first: OnceLock<Option<First>>,
    /// The big ones, once they're compiled, likewise.
    whole: OnceLock<Option<Whole>>,
    /// The device and the format to compile for once they're needed, where that waits ([`Pipelines::in_background`]).
    #[cfg(not(target_arch = "wasm32"))]
    later: std::sync::Mutex<Option<(wgpu::Device, wgpu::TextureFormat)>>,
    pub layout0: wgpu::BindGroupLayout,
    pub layout1: wgpu::BindGroupLayout,
    /// How a picture's texture is bound, or many are.
    pub pictures: pictures::Binding,
    /// The layout of the effects' uniforms.
    pub fx_layout: wgpu::BindGroupLayout,
    /// How the targets they draw into blend.
    pub blend: Blend,
    /// Whether they keep colors past white ([`crate::gpu::Renderer::hdr`]).
    pub hdr: bool,
    /// Whether wgpu compiled any of them from WGSL, rather than take it compiled ahead.
    pub wgsl: Arc<AtomicBool>,
    /// What draws 3D views, made the first time a page has one.
    pub view3d: OnceLock<crate::gpu::view3d::Shared3d>,
    /// The sample counts 3D views may be drawn with on the device, a bit each (1 << n for n samples).
    pub samples3d: std::sync::atomic::AtomicU32,
}

/// The pipelines that draw all of a page but what [`Whole`]'s must.
pub(crate) struct First {
    /// What draws paths ([`Shading::Path`]): the same vertices, a fragment shader with only what a path needs.
    pub path: wgpu::RenderPipeline,
    /// What draws plain items ([`ruin::render::RenderCore::plain`]): the same vertices, a small fragment shader.
    pub plain: wgpu::RenderPipeline,
    /// What draws a filter's blurs and the composites that grow shrunk ones back
    /// ([`ruin::render::RenderCore::filter_shaded`]), so the page's pipeline goes without their loops.
    pub filter: wgpu::RenderPipeline,
    /// What draws as [`Whole::page`] does till that's compiled, when it's compiled after these
    /// ([`Shading::Boxes`], [`Shading::Gradients`] and [`Shading::Pictures`]): three shaders that take about half
    /// as long.
    pub parts: Option<[wgpu::RenderPipeline; 3]>,
    /// What draws the effects' shapes.
    pub fx: wgpu::RenderPipeline,
}

/// The pipelines whose shaders take longest to compile.
pub(crate) struct Whole {
    /// What draws most of a page ([`Shading::Page`]): anything but paths, a filter's passes and what's in clip
    /// paths covered from their edges.
    pub page: wgpu::RenderPipeline,
    /// What draws as `page` does in clip paths covered from their edges ([`Shading::Clipped`]), with the code that
    /// covers paths, and what draws as [`First::filter`] does there ([`Shading::ClippedFilter`]).
    pub clipped: wgpu::RenderPipeline,
    pub clipped_filter: wgpu::RenderPipeline,
}

impl Pipelines {
    /// The pipelines that draw into `format` targets, which blend as `blend` says, on `device`, compiled.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Pipelines {
        let pipelines = Pipelines::uncompiled(device, blend, false);
        pipelines.compile(device, format);
        pipelines
    }

    /// The same for an HDR renderer ([`crate::gpu::Renderer::hdr`]), whose `format` is a float one.
    pub fn hdr(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Pipelines {
        let pipelines = Pipelines::uncompiled(device, blend, true);
        pipelines.compile(device, format);
        pipelines
    }

    /// The same, compiled on a thread of their own, which calls `done` once there's enough to draw most pages with
    /// ([`Pipelines::ready_for`]) and again once there's all ([`Pipelines::ready`]). Whatever draws before waits for
    /// what it needs.
    ///
    /// On OpenGL, which one thread uses at a time, whoever draws would wait for the compile at its next call, and wgpu
    /// panics when that's a second or more. So there they compile when first asked for, on the thread that asks, and
    /// `done` is called at once.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn in_background(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        blend: Blend,
        done: impl Fn() + Send + 'static,
    ) -> Arc<Pipelines> {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let pipelines = Arc::new(Pipelines::uncompiled(device, blend, false));
        if !on_threads(device) {
            *pipelines.later.lock().unwrap_or_else(|e| e.into_inner()) = Some((device.clone(), format));
            done();
            return pipelines;
        }
        let (shared, on) = (pipelines.clone(), device.clone());
        let thread = std::thread::Builder::new().name("ruin shaders".into()).spawn(move || {
            // A panic is told to whoever draws, who would wait forever otherwise.
            let made = catch_unwind(AssertUnwindSafe(|| {
                let paint = shared.paint(&on, format);
                (shared.compile_first(&paint, true), paint)
            }));
            let (first, paint) = made.ok().unzip();
            _ = shared.first.set(first);
            done();
            let whole = catch_unwind(AssertUnwindSafe(|| paint.map(|paint| compile_whole(&paint))));
            _ = shared.whole.set(whole.ok().flatten());
            drop((shared, on));
            done();
        });
        if thread.is_err() {
            pipelines.compile(device, format);
        }
        pipelines
    }

    /// Compiles the pipelines now, if they wait for that.
    fn compile_later(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.whole.get().is_none() {
            // Held while they compile: another thread that asks waits for them here.
            let mut later = self.later.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((device, format)) = later.take() {
                self.compile(&device, format);
            }
        }
    }

    /// Whether every pipeline is compiled, so no drawing waits for one.
    pub fn ready(&self) -> bool {
        self.compile_later();
        matches!(self.whole.get(), Some(Some(_)))
    }

    /// Whether the pipelines that draw `list` are compiled: all but the biggest ones do, unless something's in a clip
    /// path with a part covered from its edges.
    pub fn ready_for(&self, list: &DisplayList) -> bool {
        self.ready() || self.first.get().is_some() && !list.cmds.iter().any(in_edges)
    }

    /// Whether [`First::parts`] draw a page for now ([`crate::render::RenderCore::set_page_parts`]).
    pub fn in_parts(&self) -> bool {
        !self.ready()
    }

    /// The pipelines that draw most pages, after waiting for them to compile if they haven't.
    fn first(&self) -> &First {
        self.compile_later();
        wait(&self.first)
    }

    /// The big ones, likewise.
    fn whole(&self) -> &Whole {
        self.compile_later();
        wait(&self.whole)
    }

    /// What draws the effects' shapes.
    pub fn fx(&self) -> &wgpu::RenderPipeline {
        &self.first().fx
    }

    /// The layouts, with no pipelines yet.
    fn uncompiled(device: &wgpu::Device, blend: Blend, hdr: bool) -> Pipelines {
        let in_textures = records::needed(device);
        let storage = |binding| match in_textures {
            true => records::layout(binding),
            false => wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        };
        let texture_as = |binding, view_dimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension,
                multisampled: false,
            },
            count: None,
        };
        let texture = |binding| texture_as(binding, wgpu::TextureViewDimension::D2);
        let entries = [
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
            texture_as(3, wgpu::TextureViewDimension::D2Array),
            storage(4),
            storage(5),
            texture(6),
            // Colors past white, in a layout that has them.
            wgpu::BindGroupLayoutEntry {
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ..texture(7)
            },
        ];
        let layout0 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin paint"),
            entries: &entries[..entries.len() - usize::from(!hdr)],
        });
        let layout1 = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ruin layer"),
            entries: &[texture(0), texture(1)],
        });
        Pipelines {
            first: OnceLock::new(),
            wgsl: Arc::default(),
            whole: OnceLock::new(),
            #[cfg(not(target_arch = "wasm32"))]
            later: Default::default(),
            layout0,
            layout1,
            pictures: pictures::Binding::new(device),
            fx_layout: fx_layout(device),
            blend,
            hdr,
            view3d: OnceLock::new(),
            samples3d: std::sync::atomic::AtomicU32::new(crate::render::BASE_SAMPLES),
        }
    }

    /// Compiles the page and the clipped pipelines alongside the smaller ones. With the page's
    /// among them, nothing draws with its parts.
    fn compile(&self, device: &wgpu::Device, format: wgpu::TextureFormat) {
        profiling::scope!("ruin create pipelines");
        let mut paint = self.paint(device, format);
        paint.shaders.waited_for = true;
        let (whole, first) = both(&paint, || compile_whole(&paint), || self.compile_first(&paint, false));
        _ = self.first.set(Some(first));
        _ = self.whole.set(Some(whole));
    }

    /// Compiles the pipelines that draw most pages, the page's parts among them when `parts` is.
    fn compile_first(&self, paint: &Paint, parts: bool) -> First {
        profiling::scope!("ruin create first pipelines");
        let effects = || {
            fx_pipeline(
                &paint.device,
                paint.format,
                (self.blend, self.hdr),
                (&self.fx_layout, &self.wgsl),
            )
        };
        // Translating an entry point takes a temporary copy of the paint shader. Use the same
        // thread for the three smaller ones, alongside the three long compiles. Start effects
        // while the other threads parse the shared paint shader.
        let rest = || ["fs_path", "fs_plain", "fs_filter"].map(|name| paint.pipeline(name));
        let split = ["fs_boxes", "fs_gradients", "fs_pictures"];
        let (parts, (fx, [path, plain, filter])) = if parts {
            both(paint, || Some(paint.three(split)), || (effects(), rest()))
        } else {
            (None, (effects(), rest()))
        };
        First {
            path,
            plain,
            filter,
            parts,
            fx,
        }
    }

    /// What makes the paint shader's pipelines, which draw into `format` targets on `device`.
    fn paint(&self, device: &wgpu::Device, format: wgpu::TextureFormat) -> Paint {
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin paint"),
            bind_group_layouts: &[Some(&self.layout0), Some(&self.layout1), Some(&self.pictures.layout)],
            immediate_size: 0,
        });
        let shader = Shader::Paint(self.pictures.reads());
        Paint {
            #[cfg(not(target_arch = "wasm32"))]
            threads: on_threads(device),
            device: device.clone(),
            format,
            shaders: Shaders::new(device, shader, (self.blend, self.hdr), &self.wgsl),
            layout,
        }
    }
}

/// What makes the paint shader's pipelines.
struct Paint {
    /// Whether they compile at once ([`on_threads`]).
    #[cfg(not(target_arch = "wasm32"))]
    threads: bool,
    device: wgpu::Device,
    format: wgpu::TextureFormat,
    shaders: Shaders,
    layout: wgpu::PipelineLayout,
}

impl Paint {
    /// The pipeline whose fragment shader is the entry point `fragment`, compiled.
    fn pipeline(&self, fragment: &'static str) -> wgpu::RenderPipeline {
        (self.shaders).pipeline(["vs", fragment], |vs, fs| self.pipeline_of(fragment, vs, fs))
    }

    /// The same, its stages in the modules `vs` and `fs`.
    fn pipeline_of(&self, fragment: &str, vs: &wgpu::ShaderModule, fs: &wgpu::ShaderModule) -> wgpu::RenderPipeline {
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x4];
        let color_attrs = wgpu::vertex_attr_array![2 => Uint32];
        let label = match fragment {
            "fs_clipped" => "ruin paint: clip paths",
            "fs_clipped_filter" => "ruin paint: filters in clip paths",
            "fs_path" => "ruin paint: paths",
            "fs_page" => "ruin paint: page",
            "fs_plain" => "ruin paint: plain",
            "fs_filter" => "ruin paint: filters",
            "fs_boxes" => "ruin paint: page, boxes",
            "fs_gradients" => "ruin paint: page, gradients",
            "fs_pictures" => "ruin paint: page, pictures",
            _ => "ruin paint",
        };
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(label),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: vs,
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
                module: fs,
                entry_point: Some(fragment),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: self.format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        })
    }

    /// The pipelines of three fragment shaders.
    fn three(&self, [a, b, c]: [&'static str; 3]) -> [wgpu::RenderPipeline; 3] {
        let make = |f| self.pipeline(f);
        let (c, (b, a)) = both(self, || make(c), || both(self, || make(b), || make(a)));
        [a, b, c]
    }
}

/// Whether `device`'s pipelines can compile on several threads, and while another one draws: anywhere but on OpenGL,
/// where one thread at a time has the context, and wgpu panics in one that waits for it a second or more.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn on_threads(device: &wgpu::Device) -> bool {
    device.adapter_info().backend != wgpu::Backend::Gl
}

/// What `a` and `b` make. Each pipeline's shader translation and driver compile take a while and share nothing, so
/// they're made at once, `a` on a thread of its own, where `paint`'s device takes that.
#[cfg(not(target_arch = "wasm32"))]
fn both<A: Send, B>(paint: &Paint, a: impl FnOnce() -> A + Send, b: impl FnOnce() -> B) -> (A, B) {
    if !paint.threads {
        return (a(), b());
    }
    std::thread::scope(|s| {
        let a = s.spawn(a);
        let b = b();
        (a.join().unwrap_or_else(|e| std::panic::resume_unwind(e)), b)
    })
}

#[cfg(target_arch = "wasm32")]
fn both<A, B>(_: &Paint, a: impl FnOnce() -> A, b: impl FnOnce() -> B) -> (A, B) {
    (a(), b())
}

/// Compiles the big pipelines.
fn compile_whole(paint: &Paint) -> Whole {
    profiling::scope!("ruin create whole pipelines");
    let [clipped, clipped_filter, page] = paint.three(["fs_clipped", "fs_clipped_filter", "fs_page"]);
    Whole {
        page,
        clipped,
        clipped_filter,
    }
}

/// The pipelines in `made`, after waiting for them to compile if they haven't.
fn wait<T>(made: &OnceLock<Option<T>>) -> &T {
    #[cfg(not(target_arch = "wasm32"))]
    let made = made.wait();
    #[cfg(target_arch = "wasm32")]
    let made = made.get().expect("compiled when made");
    made.as_ref().expect("Ruin's shaders didn't compile")
}

/// Whether `cmd` clips to a path with a part covered from its edges ([`Shading::Clipped`]).
fn in_edges(cmd: &Cmd) -> bool {
    let Cmd::PushClipPath(clip) = cmd else { return false };
    clip.parts.iter().any(|p| match &p.exact {
        Some(ExactShape::Polygon(points)) => points.len() > MAX_EXACT_EDGES,
        Some(_) => false,
        None => true,
    })
}

impl Pipelines {
    /// The pipeline that draws with `shading`.
    pub fn of(&self, shading: Shading) -> &wgpu::RenderPipeline {
        let part = |k: usize| self.first().parts.as_ref().map(|parts| &parts[k]);
        match shading {
            Shading::Plain | Shading::Shaped => &self.first().plain,
            // A pass starts with the page's bound, whatever it draws: before that's compiled, a part of it.
            Shading::Page if !self.ready() => part(0).unwrap_or_else(|| &self.whole().page),
            Shading::Page => &self.whole().page,
            Shading::Path => &self.first().path,
            Shading::Filter => &self.first().filter,
            Shading::Clipped => &self.whole().clipped,
            Shading::ClippedFilter => &self.whole().clipped_filter,
            Shading::Boxes => part(0).unwrap_or_else(|| &self.whole().page),
            // A page's own passes have no plain gradients: those are a 3D scene's.
            Shading::Gradients | Shading::PlainGradients => part(1).unwrap_or_else(|| &self.whole().page),
            Shading::Pictures => part(2).unwrap_or_else(|| &self.whole().page),
        }
    }

    /// Binds the pipeline that draws with `shading` in `rp`, unless it's the one bound there (`bound`).
    pub fn bind(&self, rp: &mut wgpu::RenderPass<'_>, bound: &mut Shading, shading: Shading) {
        // Plain and shaped runs draw with the same pipeline.
        let shading = match shading {
            Shading::Shaped => Shading::Plain,
            s => s,
        };
        if *bound != shading {
            rp.set_pipeline(self.of(shading));
            *bound = shading;
        }
    }

    /// Draws `runs` ([`ruin::render::RenderCore::runs`]) in `rp`, its pipeline `bound`, each with its shader.
    pub fn draw_runs(
        &self,
        rp: &mut wgpu::RenderPass<'_>,
        bound: &mut Shading,
        runs: impl IntoIterator<Item = (Range<u32>, Shading)>,
    ) {
        for (run, shading) in runs {
            self.bind(rp, bound, shading);
            // A plain run (fills, glyphs, gradients) has no hollow to go around: its quad's four vertices, not
            // the ring's ten, which a software rasterizer shades every one of. A shaped one has.
            let vertices = if shading == Shading::Plain {
                0..4
            } else {
                crate::gpu::RING
            };
            rp.draw(vertices, run);
        }
    }

    /// Binds a pipeline that can draw instance `k` alone (a layer's, a filter's, an image's) in `rp`: the one
    /// bound when it draws `k` too, `k`'s own otherwise ([`ruin::render::RenderCore::shading`]).
    pub fn bind_for(
        &self,
        rp: &mut wgpu::RenderPass<'_>,
        bound: &mut Shading,
        core: &crate::render::RenderCore,
        k: u32,
    ) {
        match (*bound, core.shading(k as usize)) {
            // The clipped ones draw what theirs do outside clip paths.
            (Shading::Clipped, Shading::Page | Shading::Boxes | Shading::Gradients | Shading::Pictures)
            | (Shading::ClippedFilter, Shading::Filter) => {}
            (_, own) => self.bind(rp, bound, own),
        }
    }
}
