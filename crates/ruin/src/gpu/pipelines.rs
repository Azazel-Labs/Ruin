//! The compiled pipelines, shared by a renderer and its siblings.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use std::ops::Range;

use crate::paint::Blend;
use crate::render::{GLOBALS_SIZE, INSTANCE_STRIDE, Shading};

use crate::gpu::fx::{fx_layout, fx_pipeline};

/// What a renderer draws with that costs a shader compile, and the layouts its bind groups are made from:
/// compiled once and shared by a renderer's siblings ([`crate::gpu::Renderer::sibling`]), since compiling the paint
/// shader takes seconds on some drivers (FXC, software Direct3D).
///
/// They're not found again by device: wgpu tells devices apart only within one instance, so a device from another
/// instance can look like this one, and drawing with pipelines from another device panics.
pub(crate) struct Pipelines {
    /// The pipelines, once they're compiled: `None` inside when compiling them panicked.
    compiled: OnceLock<Option<Compiled>>,
    pub layout0: wgpu::BindGroupLayout,
    pub layout1: wgpu::BindGroupLayout,
    /// The layout of the effects' uniforms.
    pub fx_layout: wgpu::BindGroupLayout,
    /// How the targets they draw into blend.
    pub blend: Blend,
    /// What draws 3D views, made the first time a page has one.
    pub view3d: OnceLock<crate::gpu::view3d::Shared3d>,
    /// The sample counts 3D views may be drawn with on the device, a bit each (1 << n for n samples).
    pub samples3d: std::sync::atomic::AtomicU32,
}

/// The pipelines, one for each [`Shading`] and one for the effects.
pub(crate) struct Compiled {
    /// What draws most of a page ([`Shading::Page`]): anything but paths, a filter's passes and what's in clip
    /// paths covered from their edges.
    pub page: wgpu::RenderPipeline,
    /// What draws paths ([`Shading::Path`]): the same vertices, a fragment shader with only what a path needs.
    pub path: wgpu::RenderPipeline,
    /// What draws plain items ([`ruin::render::RenderCore::plain`]): the same vertices, a small fragment shader.
    pub plain: wgpu::RenderPipeline,
    /// What draws a filter's blurs and the composites that grow shrunk ones back
    /// ([`ruin::render::RenderCore::filter_shaded`]), so the page's pipeline goes without their loops.
    pub filter: wgpu::RenderPipeline,
    /// What draws as `page` does in clip paths covered from their edges ([`Shading::Clipped`]), with the code that
    /// covers paths, and what draws as `filter` does there ([`Shading::ClippedFilter`]).
    pub clipped: wgpu::RenderPipeline,
    pub clipped_filter: wgpu::RenderPipeline,
    /// What draws the effects' shapes.
    pub fx: wgpu::RenderPipeline,
}

/// How many times this process compiled the paint shader.
static COMPILES: AtomicUsize = AtomicUsize::new(0);

/// More compiles than this in one process says renderers are made afresh where siblings would do.
const MANY_COMPILES: usize = 8;

impl Pipelines {
    /// The pipelines that draw into `format` targets, which blend as `blend` says, on `device`, compiled.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, blend: Blend) -> Pipelines {
        let pipelines = Pipelines::uncompiled(device, blend);
        _ = pipelines.compiled.set(Some(pipelines.compile(device, format)));
        pipelines
    }

    /// The same, compiled on a thread of their own, which calls `done` after: until then
    /// [`Pipelines::ready`] is false, and whatever draws with them waits.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn in_background(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        blend: Blend,
        done: impl FnOnce() + Send + 'static,
    ) -> std::sync::Arc<Pipelines> {
        let pipelines = std::sync::Arc::new(Pipelines::uncompiled(device, blend));
        let (shared, on) = (pipelines.clone(), device.clone());
        let thread = std::thread::Builder::new().name("ruin shaders".into()).spawn(move || {
            // A panic is told to whoever draws, who would wait forever otherwise.
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| shared.compile(&on, format)));
            _ = shared.compiled.set(made.ok());
            drop((shared, on));
            done();
        });
        if thread.is_err() {
            _ = pipelines.compiled.set(Some(pipelines.compile(device, format)));
        }
        pipelines
    }

    /// Whether the pipelines are compiled, so drawing doesn't wait for them.
    pub fn ready(&self) -> bool {
        self.compiled.get().is_some()
    }

    /// The pipelines, after waiting for them to compile if they haven't.
    pub fn compiled(&self) -> &Compiled {
        #[cfg(not(target_arch = "wasm32"))]
        let compiled = self.compiled.wait();
        #[cfg(target_arch = "wasm32")]
        let compiled = self.compiled.get().expect("compiled when made");
        compiled.as_ref().expect("Ruin's shaders didn't compile")
    }

    /// The layouts, with no pipelines yet.
    fn uncompiled(device: &wgpu::Device, blend: Blend) -> Pipelines {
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
            label: Some("ruin paint"),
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
            label: Some("ruin layer"),
            entries: &[texture(0), texture(1)],
        });
        Pipelines {
            compiled: OnceLock::new(),
            layout0,
            layout1,
            fx_layout: fx_layout(device),
            blend,
            view3d: OnceLock::new(),
            samples3d: std::sync::atomic::AtomicU32::new(crate::render::BASE_SAMPLES),
        }
    }

    /// Compiles the pipelines.
    fn compile(&self, device: &wgpu::Device, format: wgpu::TextureFormat) -> Compiled {
        profiling::scope!("ruin create pipelines");
        if COMPILES.fetch_add(1, Ordering::Relaxed) + 1 == MANY_COMPILES {
            eprintln!(
                "ruin: the paint shader has compiled {MANY_COMPILES} times in this process, which takes seconds each on \
                 some drivers; make further renderers with Renderer::sibling (or crate::gpu::headless_renderer) to share one compile"
            );
        }
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ruin paint"),
            // Parsed by the first renderer in the process; translated and compiled for each device.
            source: crate::gpu::parsed::paint(self.blend).source(),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ruin paint"),
            bind_group_layouts: &[Some(&self.layout0), Some(&self.layout1)],
            immediate_size: 0,
        });
        let attrs = wgpu::vertex_attr_array![0 => Float32x4, 1 => Uint32x4];
        let color_attrs = wgpu::vertex_attr_array![2 => Uint32];
        let paint = |fragment: &str| {
            let label = match fragment {
                "fs_clipped" => "ruin paint: clip paths",
                "fs_clipped_filter" => "ruin paint: filters in clip paths",
                "fs_path" => "ruin paint: paths",
                "fs_page" => "ruin paint: page",
                "fs_plain" => "ruin paint: plain",
                "fs_filter" => "ruin paint: filters",
                _ => "ruin paint",
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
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
                    entry_point: Some(fragment),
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
        // Each pipeline's shader translation and driver compile take a while and share nothing, so they're made
        // at once, one thread each, where there are threads.
        #[cfg(not(target_arch = "wasm32"))]
        let ([clipped, clipped_filter, path, page, plain, filter], fx) = std::thread::scope(|s| {
            let paint = &paint;
            let effects = s.spawn(|| fx_pipeline(device, format, self.blend, &self.fx_layout));
            let rest =
                ["fs_clipped_filter", "fs_path", "fs_page", "fs_plain", "fs_filter"].map(|f| s.spawn(move || paint(f)));
            let clipped = paint("fs_clipped");
            let [clipped_filter, path, page, plain, filter] = rest.map(join);
            ([clipped, clipped_filter, path, page, plain, filter], join(effects))
        });
        #[cfg(target_arch = "wasm32")]
        let ([clipped, clipped_filter, path, page, plain, filter], fx) = (
            [
                "fs_clipped",
                "fs_clipped_filter",
                "fs_path",
                "fs_page",
                "fs_plain",
                "fs_filter",
            ]
            .map(paint),
            fx_pipeline(device, format, self.blend, &self.fx_layout),
        );
        Compiled {
            page,
            path,
            plain,
            filter,
            clipped,
            clipped_filter,
            fx,
        }
    }
}

/// What thread `h` made, or its panic, carried on.
#[cfg(not(target_arch = "wasm32"))]
fn join<T>(h: std::thread::ScopedJoinHandle<'_, T>) -> T {
    h.join().unwrap_or_else(|e| std::panic::resume_unwind(e))
}

impl Pipelines {
    /// The pipeline that draws with `shading`.
    pub fn of(&self, shading: Shading) -> &wgpu::RenderPipeline {
        let compiled = self.compiled();
        match shading {
            Shading::Plain | Shading::Shaped => &compiled.plain,
            Shading::Page => &compiled.page,
            Shading::Path => &compiled.path,
            Shading::Filter => &compiled.filter,
            Shading::Clipped => &compiled.clipped,
            Shading::ClippedFilter => &compiled.clipped_filter,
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
            (Shading::Clipped, Shading::Page) | (Shading::ClippedFilter, Shading::Filter) => {}
            (_, own) => self.bind(rp, bound, own),
        }
    }
}
