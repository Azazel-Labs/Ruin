//! The modules of a shader's pipelines: compiled ahead where they are for the device (feature `precompiled`), and
//! wgpu's to compile everywhere else.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use crate::gpu::fxc;
use crate::gpu::parsed::Shader;
use crate::paint::Blend;
use crate::render::shaders::Stage;

/// How many times this process compiled the paint shader.
static COMPILES: AtomicUsize = AtomicUsize::new(0);

/// More compiles than this in one process says renderers are made afresh where siblings would do.
const MANY_COMPILES: usize = 8;

/// The modules of the paint or the effects shader on a device.
pub(crate) struct Shaders {
    device: wgpu::Device,
    shader: Shader,
    blend: Blend,
    /// Whether it's an HDR renderer's ([`crate::render::shaders::hdr`]).
    hdr: bool,
    /// The vertex and the fragment stage from the shader's WGSL, which wgpu compiles: made for the first pipeline that
    /// needs them.
    stages: OnceLock<[wgpu::ShaderModule; 2]>,
    /// Set when it is.
    wgsl: Arc<AtomicBool>,
    /// Whether the app waits for them, so it's told when that takes minutes ([`fxc::warn_of_wait`]).
    pub waited_for: bool,
    #[cfg(all(feature = "precompiled", windows))]
    ahead: Option<ruin_precompiled::Compiled>,
}

impl Shaders {
    /// `shader`'s modules for targets that blend as `blend` says, of an HDR renderer when `hdr` is. `wgsl` is set when wgpu
    /// has to compile any.
    pub fn new(device: &wgpu::Device, shader: Shader, (blend, hdr): (Blend, bool), wgsl: &Arc<AtomicBool>) -> Shaders {
        Shaders {
            device: device.clone(),
            shader,
            blend,
            hdr,
            stages: OnceLock::new(),
            wgsl: wgsl.clone(),
            waited_for: false,
            #[cfg(all(feature = "precompiled", windows))]
            ahead: (!hdr)
                .then(|| ruin_precompiled::Compiled::of(device, &shader.parsed((blend, false)).wgsl()))
                .flatten(),
        }
    }

    /// The pipeline `make` makes of the modules with the vertex and fragment `entries`.
    pub fn pipeline(
        &self,
        entries: [&'static str; 2],
        make: impl Fn(&wgpu::ShaderModule, &wgpu::ShaderModule) -> wgpu::RenderPipeline,
    ) -> wgpu::RenderPipeline {
        if let Some(made) = self.pipeline_ahead(entries, &make) {
            return made;
        }
        let [vertex, fragment] = self.stages.get_or_init(|| {
            self.wgsl.store(true, Ordering::Relaxed);
            if self.waited_for {
                fxc::warn_of_wait(&self.device, self.blend);
            }
            let paint = matches!(self.shader, Shader::Paint(_));
            if paint && COMPILES.fetch_add(1, Ordering::Relaxed) + 1 == MANY_COMPILES {
                eprintln!(
                    "ruin: the paint shader has compiled {MANY_COMPILES} times in this process, which takes seconds each on \
                     some drivers; make further renderers with Renderer::sibling (or crate::gpu::headless_renderer) to share \
                     one compile"
                );
            }
            let module = |stage| {
                self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some(&format!("ruin {}", self.shader.name())),
                    // Parsed by the first renderer in the process; translated and compiled for each device.
                    source: self.shader.parsed((self.blend, self.hdr)).source(stage),
                })
            };
            // The bigger one first, before the other takes any memory.
            let fragment = module(Stage::Fragment);
            [module(Stage::Vertex), fragment]
        });
        make(vertex, fragment)
    }

    /// The same of modules compiled ahead, or `None` when there are none or the device refuses them, as one older than
    /// shader model 6 does.
    #[cfg(all(feature = "precompiled", windows))]
    fn pipeline_ahead(
        &self,
        [vertex, fragment]: [&'static str; 2],
        make: impl Fn(&wgpu::ShaderModule, &wgpu::ShaderModule) -> wgpu::RenderPipeline,
    ) -> Option<wgpu::RenderPipeline> {
        let ahead = self.ahead.as_ref()?;
        let internal = self.device.push_error_scope(wgpu::ErrorFilter::Internal);
        let validation = self.device.push_error_scope(wgpu::ErrorFilter::Validation);
        let made = ahead
            .module(vertex)
            .zip(ahead.module(fragment))
            .map(|(vs, fs)| make(&vs, &fs));
        let errors = [
            crate::gpu::block_on(validation.pop()),
            crate::gpu::block_on(internal.pop()),
        ];
        made.filter(|_| errors.iter().all(Option::is_none))
    }

    #[cfg(not(all(feature = "precompiled", windows)))]
    fn pipeline_ahead(
        &self,
        _: [&'static str; 2],
        _: impl Fn(&wgpu::ShaderModule, &wgpu::ShaderModule) -> wgpu::RenderPipeline,
    ) -> Option<wgpu::RenderPipeline> {
        None
    }
}
