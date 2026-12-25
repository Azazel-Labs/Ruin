//! The modules of a shader's pipelines: compiled ahead where they are for the device (feature `precompiled`), and
//! wgpu's to compile everywhere else.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use crate::paint::Blend;
use crate::render::shaders::{FX, PAINT_BINDLESS, ShaderSet};

/// How many times this process compiled the paint shader.
static COMPILES: AtomicUsize = AtomicUsize::new(0);

/// More compiles than this in one process says renderers are made afresh where siblings would do.
const MANY_COMPILES: usize = 8;

/// The modules of the paint or the effects shader on a device.
pub(crate) struct Shaders {
    device: wgpu::Device,
    set: &'static ShaderSet,
    blend: Blend,
    /// Whether it's an HDR renderer's ([`crate::render::shaders::hdr`]).
    hdr: bool,
    /// The whole set from its WGSL, which wgpu compiles: made for the first pipeline that needs it.
    whole: OnceLock<wgpu::ShaderModule>,
    /// Set when it is.
    wgsl: Arc<AtomicBool>,
    #[cfg(all(feature = "precompiled", windows))]
    ahead: Option<ruin_precompiled::Compiled>,
}

impl Shaders {
    /// `set`'s modules for targets that blend as `blend` says. `wgsl` is set when wgpu has to compile any.
    pub fn new(
        device: &wgpu::Device,
        set: &'static ShaderSet,
        (blend, hdr): (Blend, bool),
        wgsl: &Arc<AtomicBool>,
    ) -> Shaders {
        Shaders {
            device: device.clone(),
            set,
            blend,
            hdr,
            whole: OnceLock::new(),
            wgsl: wgsl.clone(),
            #[cfg(all(feature = "precompiled", windows))]
            ahead: (!hdr)
                .then(|| ruin_precompiled::Compiled::of(device, set.source(blend)))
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
        let whole = self.whole.get_or_init(|| {
            self.wgsl.store(true, Ordering::Relaxed);
            if self.set.name != FX.name && COMPILES.fetch_add(1, Ordering::Relaxed) + 1 == MANY_COMPILES {
                eprintln!(
                    "ruin: the paint shader has compiled {MANY_COMPILES} times in this process, which takes seconds each on \
                     some drivers; make further renderers with Renderer::sibling (or crate::gpu::headless_renderer) to share \
                     one compile"
                );
            }
            self.device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some(&format!("ruin {}", self.set.name)),
                // Parsed by the first renderer in the process; translated and compiled for each device.
                source: match self.set.name {
                    "fx" if self.hdr => crate::gpu::parsed::hdr_fx(self.blend),
                    "fx" => crate::gpu::parsed::fx(self.blend),
                    name => {
                        let many = name == PAINT_BINDLESS.name;
                        match self.hdr {
                            true => crate::gpu::parsed::hdr(self.blend, many),
                            false => crate::gpu::parsed::paint(self.blend, many),
                        }
                    }
                }
                .source(),
            })
        });
        make(whole, whole)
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
