//! Shaders parsed for every renderer in the process. The first renderer parses the text, and most programs have no other,
//! so the module, 2 MB, goes with it to the device. A second one parses it again and keeps it, for all those after to be
//! handed the same (native only: on the web, the browser is handed the text, which it compiles itself).
//!
//! The text is put together from its parts here. Each constant in [`crate::render`] has all of it, 200 KB, and with those a
//! program would carry it six times over.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use crate::paint::Blend;

const PAINT: &str = include_str!("../render/paint.wgsl");
const PATHS: &str = include_str!("../render/paths.wgsl");
const PAINT_WGPU: &str = include_str!("../render/paint_wgpu.wgsl");
const WORLD: &str = include_str!("../render/world.wgsl");
const WORLD_WGPU: &str = include_str!("../render/world_wgpu.wgsl");
const ENABLE: &str = "enable wgpu_binding_array;\n";
const ONE: &str = include_str!("../render/picture_one.wgsl");
const MANY: &str = include_str!("../render/picture_many.wgsl");
const IN_SRGB: &str = include_str!("../render/blend_srgb.wgsl");
const IN_LINEAR: &str = include_str!("../render/blend_linear.wgsl");

/// A shader the renderer compiles. With `bindless`, it chooses among many pictures' textures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shader {
    /// Draws pages ([`crate::render::SHADER`]).
    Paint { bindless: bool },
    /// Draws a page straight into a 3D scene ([`crate::render::WORLD_SHADER`]), which is linear light.
    World { bindless: bool },
    /// Draws effects ([`crate::fx::SHADER`]).
    Fx,
}

impl Shader {
    /// What [`crate::render::shaders`] calls it.
    pub fn name(self) -> &'static str {
        match self {
            Shader::Paint { bindless: false } => "paint",
            Shader::Paint { bindless: true } => "paint_bindless",
            Shader::World { bindless: false } => "world",
            Shader::World { bindless: true } => "world_bindless",
            Shader::Fx => "fx",
        }
    }

    /// It for a target that blends as `blend` says.
    pub fn parsed(self, blend: Blend) -> &'static Parsed {
        static PAINT_ONE: Parsed = Parsed::new(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_SRGB]);
        static PAINT_ONE_LINEAR: Parsed = Parsed::new(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_LINEAR]);
        static PAINT_MANY: Parsed = Parsed::new(&[ENABLE, PAINT, PATHS, PAINT_WGPU, MANY, IN_SRGB]);
        static PAINT_MANY_LINEAR: Parsed = Parsed::new(&[ENABLE, PAINT, PATHS, PAINT_WGPU, MANY, IN_LINEAR]);
        static WORLD_ONE: Parsed = Parsed::new(&[PAINT, PATHS, WORLD, WORLD_WGPU, ONE, IN_LINEAR]);
        static WORLD_MANY: Parsed = Parsed::new(&[ENABLE, PAINT, PATHS, WORLD, WORLD_WGPU, MANY, IN_LINEAR]);
        static FX: Parsed = Parsed::new(&[crate::fx::SHADER]);
        static FX_LINEAR: Parsed = Parsed::new(&[crate::fx::SHADER_LINEAR]);
        match (self, blend) {
            (Shader::Paint { bindless: false }, Blend::Srgb) => &PAINT_ONE,
            (Shader::Paint { bindless: false }, Blend::Linear) => &PAINT_ONE_LINEAR,
            (Shader::Paint { bindless: true }, Blend::Srgb) => &PAINT_MANY,
            (Shader::Paint { bindless: true }, Blend::Linear) => &PAINT_MANY_LINEAR,
            (Shader::World { bindless: false }, _) => &WORLD_ONE,
            (Shader::World { bindless: true }, _) => &WORLD_MANY,
            (Shader::Fx, Blend::Srgb) => &FX,
            (Shader::Fx, Blend::Linear) => &FX_LINEAR,
        }
    }
}

/// A shader's WGSL, in parts, and the module parsed from it, once it's been asked for twice.
pub(crate) struct Parsed {
    parts: &'static [&'static str],
    /// Whether it's been asked for.
    #[cfg(not(target_arch = "wasm32"))]
    asked: AtomicBool,
    /// The module, or `None` when the text doesn't parse.
    #[cfg(not(target_arch = "wasm32"))]
    module: OnceLock<Option<wgpu::naga::Module>>,
}

impl Parsed {
    const fn new(parts: &'static [&'static str]) -> Parsed {
        Parsed {
            parts,
            #[cfg(not(target_arch = "wasm32"))]
            asked: AtomicBool::new(false),
            #[cfg(not(target_arch = "wasm32"))]
            module: OnceLock::new(),
        }
    }

    /// Its WGSL, whole.
    pub(crate) fn wgsl(&self) -> String {
        self.parts.concat()
    }

    /// The shader as a module's source: the module parsed, kept from the second time on, or the text when it doesn't
    /// parse, for the device to say why.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn source(&'static self) -> wgpu::ShaderSource<'static> {
        use std::borrow::Cow;
        let parse = || wgpu::naga::front::wgsl::parse_str(&self.wgsl()).ok();
        let module = if self.asked.swap(true, Ordering::Relaxed) {
            self.module.get_or_init(parse).as_ref().map(Cow::Borrowed)
        } else {
            parse().map(Cow::Owned)
        };
        match module {
            Some(module) => wgpu::ShaderSource::Naga(module),
            None => wgpu::ShaderSource::Wgsl(self.wgsl().into()),
        }
    }

    /// The shader as a module's source: its text.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn source(&'static self) -> wgpu::ShaderSource<'static> {
        wgpu::ShaderSource::Wgsl(self.wgsl().into())
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::render::shaders::{SHADERS, Stage};
    use wgpu::naga;

    /// Each is the shader of its name in the list, part by part.
    #[test]
    fn the_parts_make_the_listed_shaders() {
        let paint = [false, true].map(|bindless| Shader::Paint { bindless });
        let world = [false, true].map(|bindless| Shader::World { bindless });
        for shader in paint.into_iter().chain(world).chain([Shader::Fx]) {
            let set = SHADERS.iter().find(|set| set.name == shader.name()).unwrap();
            for blend in [Blend::Srgb, Blend::Linear] {
                assert!(shader.parsed(blend).wgsl() == set.source(blend), "{shader:?} {blend:?}");
            }
        }
    }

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

    /// The first renderer's module is its own, and the second's is kept for all those after.
    #[test]
    fn a_shader_asked_for_again_is_parsed_once_more_and_kept() {
        use std::borrow::Cow;
        static ONE: Parsed = Parsed::new(&["fn a() -> f32 ", "{ return 1.0; }"]);
        let first = ONE.source();
        assert!(matches!(first, wgpu::ShaderSource::Naga(Cow::Owned(_))));
        assert!(ONE.module.get().is_none(), "kept for one renderer");
        let kept = |source| match source {
            wgpu::ShaderSource::Naga(Cow::Borrowed(module)) => std::ptr::from_ref::<naga::Module>(module),
            _ => panic!("not the module kept"),
        };
        assert_eq!(kept(ONE.source()), kept(ONE.source()));
    }
}
