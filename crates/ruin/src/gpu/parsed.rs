//! Shaders parsed once in the process. Every renderer's device takes the same module, so the first renderer
//! parses the text and the rest are handed the module it made (native only: on the web, the browser is handed
//! the text, which it compiles itself).

use std::sync::OnceLock;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::paint::Blend;
use crate::render::shaders;

/// The paint shader ([`crate::render::SHADER`]) for a target that blends as `blend` says, and the one that chooses among
/// many pictures' textures when `bindless` is.
pub(crate) fn paint(blend: Blend, bindless: bool) -> &'static Parsed {
    static SRGB: Parsed = Parsed::new(shaders::PAINT.wgsl);
    static LINEAR: Parsed = Parsed::new(crate::render::SHADER_LINEAR);
    static MANY: Parsed = Parsed::new(crate::render::SHADER_BINDLESS);
    static MANY_LINEAR: Parsed = Parsed::new(crate::render::SHADER_BINDLESS_LINEAR);
    match (blend, bindless) {
        (Blend::Srgb, false) => &SRGB,
        (Blend::Linear, false) => &LINEAR,
        (Blend::Srgb, true) => &MANY,
        (Blend::Linear, true) => &MANY_LINEAR,
    }
}

/// The paint shader an HDR renderer draws with ([`shaders::hdr`]), and the one that chooses among many pictures' textures
/// when `bindless` is.
pub(crate) fn hdr(blend: Blend, bindless: bool) -> &'static Parsed {
    static SRGB: OnceLock<Parsed> = OnceLock::new();
    static LINEAR: OnceLock<Parsed> = OnceLock::new();
    static MANY: OnceLock<Parsed> = OnceLock::new();
    static MANY_LINEAR: OnceLock<Parsed> = OnceLock::new();
    match (blend, bindless) {
        (Blend::Srgb, false) => &SRGB,
        (Blend::Linear, false) => &LINEAR,
        (Blend::Srgb, true) => &MANY,
        (Blend::Linear, true) => &MANY_LINEAR,
    }
    .get_or_init(|| Parsed::new(shaders::hdr(blend, bindless)))
}

/// The effects' shader an HDR renderer draws with ([`shaders::hdr_fx`]).
pub(crate) fn hdr_fx(blend: Blend) -> &'static Parsed {
    static SRGB: OnceLock<Parsed> = OnceLock::new();
    static LINEAR: OnceLock<Parsed> = OnceLock::new();
    match blend {
        Blend::Srgb => &SRGB,
        Blend::Linear => &LINEAR,
    }
    .get_or_init(|| Parsed::new(shaders::hdr_fx(blend)))
}

/// The effects' shader ([`crate::fx::SHADER`]) for a target that blends as `blend` says.
pub(crate) fn fx(blend: Blend) -> &'static Parsed {
    static SRGB: Parsed = Parsed::new(shaders::FX.wgsl);
    static LINEAR: Parsed = Parsed::new(crate::fx::SHADER_LINEAR);
    match blend {
        Blend::Srgb => &SRGB,
        Blend::Linear => &LINEAR,
    }
}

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
    use crate::render::shaders::{SHADERS, Stage};
    use wgpu::naga;

    /// The list of shaders names every entry point their WGSL has for Ruin's renderer, each at its stage, in both
    /// blends: one left out would never be compiled ahead.
    #[test]
    fn the_shader_list_names_every_entry_point() {
        for set in &SHADERS {
            let mut listed: Vec<_> = set.entries.iter().map(|e| (e.name, e.stage)).collect();
            listed.sort_by_key(|(name, _)| *name);
            for blend in [Blend::Srgb, Blend::Linear] {
                let wgsl = set.source(blend);
                let module = naga::front::wgsl::parse_str(wgsl)
                    .unwrap_or_else(|e| panic!("{} {blend:?}: {}", set.name, e.emit_to_string(wgsl)));
                let mut written: Vec<_> = module
                    .entry_points
                    .iter()
                    .map(|e| {
                        let stage = match e.stage {
                            naga::ShaderStage::Vertex => Stage::Vertex,
                            naga::ShaderStage::Fragment => Stage::Fragment,
                            other => panic!("{}: {} is a {other:?} shader", set.name, e.name),
                        };
                        (e.name.as_str(), stage)
                    })
                    .collect();
                if set.name.starts_with("paint") {
                    // For hosts' own pipelines: Ruin's renderer has none of it, so it's compiled for nothing.
                    let hosts = written.iter().position(|e| *e == ("fs", Stage::Fragment));
                    written.remove(hosts.expect("the paint shader has the entry point hosts are told of"));
                }
                written.sort_by_key(|(name, _)| *name);
                assert_eq!(listed, written, "{} {blend:?}", set.name);
            }
        }
    }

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
