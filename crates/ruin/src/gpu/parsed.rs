//! Shaders parsed once in the process. Every renderer's device takes the same module, so the first renderer
//! parses the text and the rest are handed the module it made (native only: on the web, the browser is handed
//! the text, which it compiles itself).

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    OnceLock,
    atomic::{AtomicUsize, Ordering},
};

/// The paint shader ([`crate::render::SHADER`]).
pub(crate) static PAINT: Parsed = Parsed::new(crate::render::SHADER);

/// The effects' shader ([`crate::fx::SHADER`]).
pub(crate) static FX: Parsed = Parsed::new(crate::fx::SHADER);

/// How many times this process parsed a shader's text.
#[cfg(not(target_arch = "wasm32"))]
static PARSES: AtomicUsize = AtomicUsize::new(0);

/// A shader's WGSL, and the module parsed from it the first time it's asked for.
pub(crate) struct Parsed {
    wgsl: &'static str,
    /// The module, or `None` when the text doesn't parse.
    #[cfg(not(target_arch = "wasm32"))]
    module: OnceLock<Option<wgpu::naga::Module>>,
}

impl Parsed {
    const fn new(wgsl: &'static str) -> Parsed {
        Parsed {
            wgsl,
            #[cfg(not(target_arch = "wasm32"))]
            module: OnceLock::new(),
        }
    }

    /// The shader as a module's source: the module parsed the first time, or the text when it doesn't parse, for
    /// the device to say why.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn source(&'static self) -> wgpu::ShaderSource<'static> {
        let module = self.module.get_or_init(|| {
            PARSES.fetch_add(1, Ordering::Relaxed);
            wgpu::naga::front::wgsl::parse_str(self.wgsl).ok()
        });
        match module {
            Some(module) => wgpu::ShaderSource::Naga(std::borrow::Cow::Borrowed(module)),
            None => wgpu::ShaderSource::Wgsl(self.wgsl.into()),
        }
    }

    /// The shader as a module's source: its text.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn source(&'static self) -> wgpu::ShaderSource<'static> {
        wgpu::ShaderSource::Wgsl(self.wgsl.into())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// Two renderers parse the paint and effects shaders once between them, and both compile their pipelines from
    /// the parsed modules.
    #[test]
    fn renderers_parse_their_shaders_once() {
        let Some((device, _)) = crate::gpu::headless_device() else {
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let _first = crate::gpu::Renderer::new(&device, format);
        let _second = crate::gpu::Renderer::new(&device, format);
        assert_eq!(PARSES.load(Ordering::Relaxed), 2);
    }
}
