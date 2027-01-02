//! Shaders parsed for every renderer in the process. The first renderer parses the text, and most programs have no other,
//! so the module, 2 MB, goes with it to the device. A second one parses it again and keeps it, for all those after to be
//! handed the same (native only: on the web, the browser is handed the text, which it compiles itself).
//!
//! Each stage is a module of its own, made of what it uses ([`of_stage`]): parsing takes three times the module's
//! memory for a moment, the most a small program ever holds, and one stage after the other takes less than both at once.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use crate::gpu::stages::of_stage;
use crate::packed::{Packed, joined};
use crate::paint::Blend;
use crate::render::parts::*;
use crate::render::shaders::Stage;

/// What a shader that draws pages reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reads {
    /// Its records from storage buffers, and the one picture bound.
    Buffers,
    /// The same, choosing among many pictures' textures (bindless).
    Pictures,
    /// Its records from textures ([`crate::gpu::records`]), and the one picture bound.
    Textures,
}

/// A shader the renderer compiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shader {
    /// Draws pages ([`crate::render::SHADER`]).
    Paint(Reads),
    /// Draws a page straight into a 3D scene ([`crate::render::WORLD_SHADER`]), which is linear light.
    World(Reads),
    /// Draws effects ([`crate::fx::SHADER`]).
    Fx,
}

impl Shader {
    /// What [`crate::render::shaders`] calls it.
    pub fn name(self) -> &'static str {
        match self {
            Shader::Paint(Reads::Buffers) => "paint",
            Shader::Paint(Reads::Pictures) => "paint_bindless",
            Shader::Paint(Reads::Textures) => "paint_in_textures",
            Shader::World(Reads::Buffers) => "world",
            Shader::World(Reads::Pictures) => "world_bindless",
            Shader::World(Reads::Textures) => "world_in_textures",
            Shader::Fx => "fx",
        }
    }

    /// It for a target that blends as `blend` says, or an HDR renderer's when `hdr` is ([`crate::render::shaders::hdr`]).
    pub fn parsed(self, (blend, hdr): (Blend, bool)) -> &'static Parsed {
        static PAINT_ONE: [Parsed; 2] = Parsed::new(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_SRGB]);
        static PAINT_ONE_LINEAR: [Parsed; 2] = Parsed::new(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_LINEAR]);
        static PAINT_MANY: [Parsed; 2] = Parsed::new(&[ENABLE, PAINT, PATHS, PAINT_WGPU, MANY, IN_SRGB]);
        static PAINT_MANY_LINEAR: [Parsed; 2] = Parsed::new(&[ENABLE, PAINT, PATHS, PAINT_WGPU, MANY, IN_LINEAR]);
        static WORLD_ONE: [Parsed; 2] = Parsed::new(&[PAINT, PATHS, WORLD, WORLD_WGPU, ONE, IN_LINEAR]);
        static WORLD_MANY: [Parsed; 2] = Parsed::new(&[ENABLE, PAINT, PATHS, WORLD, WORLD_WGPU, MANY, IN_LINEAR]);
        static PAINT_TEXTURES: [Parsed; 2] = Parsed::in_textures(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_SRGB]);
        static PAINT_TEXTURES_LINEAR: [Parsed; 2] = Parsed::in_textures(&[PAINT, PATHS, PAINT_WGPU, ONE, IN_LINEAR]);
        static WORLD_TEXTURES: [Parsed; 2] = Parsed::in_textures(&[PAINT, PATHS, WORLD, WORLD_WGPU, ONE, IN_LINEAR]);
        static FX: [Parsed; 2] = Parsed::new(&[Packed::plain(crate::fx::SHADER)]);
        static FX_LINEAR: [Parsed; 2] = Parsed::new(&[Packed::plain(crate::fx::SHADER_LINEAR)]);
        let both = match (self, blend) {
            (Shader::Paint(Reads::Buffers), Blend::Srgb) => &PAINT_ONE,
            (Shader::Paint(Reads::Buffers), Blend::Linear) => &PAINT_ONE_LINEAR,
            (Shader::Paint(Reads::Pictures), Blend::Srgb) => &PAINT_MANY,
            (Shader::Paint(Reads::Pictures), Blend::Linear) => &PAINT_MANY_LINEAR,
            (Shader::Paint(Reads::Textures), Blend::Srgb) => &PAINT_TEXTURES,
            (Shader::Paint(Reads::Textures), Blend::Linear) => &PAINT_TEXTURES_LINEAR,
            (Shader::World(Reads::Buffers), _) => &WORLD_ONE,
            (Shader::World(Reads::Pictures), _) => &WORLD_MANY,
            (Shader::World(Reads::Textures), _) => &WORLD_TEXTURES,
            (Shader::Fx, Blend::Srgb) => &FX,
            (Shader::Fx, Blend::Linear) => &FX_LINEAR,
        };
        &both[usize::from(hdr)]
    }
}

/// A shader's WGSL, in parts, and the modules parsed from it, once they've been asked for twice.
pub(crate) struct Parsed {
    parts: &'static [Packed],
    /// Whether it reads its records from textures, which the parts read from buffers.
    in_textures: bool,
    /// Whether it's an HDR renderer's, which the parts are made into.
    hdr: bool,
    #[cfg(not(target_arch = "wasm32"))]
    vertex: Kept,
    #[cfg(not(target_arch = "wasm32"))]
    fragment: Kept,
}

/// The module of one stage.
#[cfg(not(target_arch = "wasm32"))]
struct Kept {
    /// Whether it's been asked for.
    asked: AtomicBool,
    /// It, or `None` when the text doesn't parse.
    module: OnceLock<Option<wgpu::naga::Module>>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Kept {
    const fn new() -> Kept {
        Kept {
            asked: AtomicBool::new(false),
            module: OnceLock::new(),
        }
    }
}

impl Parsed {
    /// The shader that `parts` make, and an HDR renderer's.
    const fn new(parts: &'static [Packed]) -> [Parsed; 2] {
        [Parsed::made(parts, false, false), Parsed::made(parts, false, true)]
    }

    const fn in_textures(parts: &'static [Packed]) -> [Parsed; 2] {
        [Parsed::made(parts, true, false), Parsed::made(parts, true, true)]
    }

    const fn made(parts: &'static [Packed], in_textures: bool, hdr: bool) -> Parsed {
        Parsed {
            parts,
            in_textures,
            hdr,
            #[cfg(not(target_arch = "wasm32"))]
            vertex: Kept::new(),
            #[cfg(not(target_arch = "wasm32"))]
            fragment: Kept::new(),
        }
    }

    /// Its WGSL, whole.
    pub(crate) fn wgsl(&self) -> String {
        let mut wgsl = joined(self.parts);
        if self.hdr {
            wgsl = crate::render::shaders::lit(&wgsl);
        }
        match self.in_textures {
            true => crate::gpu::records::in_textures(&wgsl),
            false => wgsl,
        }
    }

    /// The WGSL of one stage.
    fn stage(&self, stage: Stage) -> String {
        let attribute = match stage {
            Stage::Vertex => "@vertex",
            Stage::Fragment => "@fragment",
        };
        of_stage(&self.wgsl(), attribute)
    }

    /// A stage as a module's source: the module parsed, kept from the second time on, or the text when it doesn't
    /// parse, for the device to say why.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn source(&'static self, stage: Stage) -> wgpu::ShaderSource<'static> {
        use std::borrow::Cow;
        let parse = || wgpu::naga::front::wgsl::parse_str(&self.stage(stage)).ok().map(trimmed);
        let kept = match stage {
            Stage::Vertex => &self.vertex,
            Stage::Fragment => &self.fragment,
        };
        let module = if kept.asked.swap(true, Ordering::Relaxed) {
            kept.module.get_or_init(parse).as_ref().map(Cow::Borrowed)
        } else {
            parse().map(Cow::Owned)
        };
        match module {
            Some(module) => wgpu::ShaderSource::Naga(module),
            None => wgpu::ShaderSource::Wgsl(self.stage(stage).into()),
        }
    }

    /// A stage as a module's source: its text.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn source(&'static self, stage: Stage) -> wgpu::ShaderSource<'static> {
        wgpu::ShaderSource::Wgsl(self.stage(stage).into())
    }
}

/// `module` with no more room than it takes: the device keeps it for as long as its pipelines are there, and the parser
/// leaves a third of it empty, as its lists double each time they're full.
#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::needless_pass_by_value, clippy::redundant_clone)] // The one parsed goes, for its copy.
fn trimmed(module: wgpu::naga::Module) -> wgpu::naga::Module {
    module.clone()
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::render::shaders::{SHADERS, Stage, VIEW3D_SCENE};
    use wgpu::naga;

    /// Each is the shader of its name in the list, part by part.
    #[test]
    fn the_parts_make_the_listed_shaders() {
        let paint = [Reads::Buffers, Reads::Pictures].map(Shader::Paint);
        let world = [Reads::Buffers, Reads::Pictures].map(Shader::World);
        for shader in paint.into_iter().chain(world).chain([Shader::Fx]) {
            let set = SHADERS.iter().find(|set| set.name == shader.name()).unwrap();
            for blend in [Blend::Srgb, Blend::Linear] {
                assert!(
                    shader.parsed((blend, false)).wgsl() == set.source(blend),
                    "{shader:?} {blend:?}"
                );
            }
        }
    }

    /// What tests depth returns once, at its end: WARP 1.0.21 to 1.0.23 drops the device at a shader FXC compiled that
    /// returns inside an `if` there.
    #[test]
    fn the_3d_shader_returns_at_its_end() {
        fn returns_inside(block: &naga::Block) -> bool {
            block.iter().any(|s| match s {
                naga::Statement::Block(b) => holds_return(b),
                naga::Statement::If { accept, reject, .. } => holds_return(accept) || holds_return(reject),
                naga::Statement::Switch { cases, .. } => cases.iter().any(|c| holds_return(&c.body)),
                naga::Statement::Loop { body, continuing, .. } => holds_return(body) || holds_return(continuing),
                _ => false,
            })
        }
        fn holds_return(block: &naga::Block) -> bool {
            block.iter().any(|s| matches!(s, naga::Statement::Return { .. })) || returns_inside(block)
        }
        for set in [crate::render::shaders::VIEW3D, VIEW3D_SCENE] {
            let module = naga::front::wgsl::parse_str(set.wgsl).unwrap();
            let fragments = module
                .entry_points
                .iter()
                .filter(|e| e.stage == naga::ShaderStage::Fragment);
            for entry in fragments {
                assert!(!returns_inside(&entry.function.body), "{}", entry.name);
            }
            // What light and ink those give, which are functions of their own.
            for name in ["lit", "inked"] {
                let (_, function) = module
                    .functions
                    .iter()
                    .find(|(_, f)| f.name.as_deref() == Some(name))
                    .unwrap();
                assert!(!returns_inside(&function.body), "{name}");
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
                if set.name == VIEW3D_SCENE.name {
                    // Those of the shader it adds to, which its own stand in for.
                    let plain = ["fs_lit", "fs_flat", "fs_hidden"].map(|name| (name, Stage::Fragment));
                    written.retain(|e| !plain.contains(e));
                }
                written.sort_by_key(|(name, _)| *name);
                assert_eq!(listed, written, "{} {blend:?}", set.name);
            }
        }
    }

    /// Every entry point is in the module of its stage, which parses, and in no other.
    #[test]
    fn each_stage_has_its_entry_points() {
        let reads = [Reads::Buffers, Reads::Pictures, Reads::Textures];
        let shaders = reads
            .into_iter()
            .flat_map(|reads| [Shader::Paint(reads), Shader::World(reads)]);
        for shader in shaders.chain([Shader::Fx]) {
            for how in [Blend::Srgb, Blend::Linear]
                .iter()
                .flat_map(|&b| [(b, false), (b, true)])
            {
                let parsed = shader.parsed(how);
                let entries = |wgsl: &str| {
                    let module = naga::front::wgsl::parse_str(wgsl)
                        .unwrap_or_else(|e| panic!("{shader:?} {how:?}: {}", e.emit_to_string(wgsl)));
                    module
                        .entry_points
                        .into_iter()
                        .map(|e| (e.stage, e.name))
                        .collect::<Vec<_>>()
                };
                let (vertex, fragment) = (
                    entries(&parsed.stage(Stage::Vertex)),
                    entries(&parsed.stage(Stage::Fragment)),
                );
                assert!(
                    vertex.iter().all(|(stage, _)| *stage == naga::ShaderStage::Vertex),
                    "{vertex:?}"
                );
                assert!(
                    fragment.iter().all(|(stage, _)| *stage == naga::ShaderStage::Fragment),
                    "{fragment:?}"
                );
                let (mut both, mut whole) = ([vertex, fragment].concat(), entries(&parsed.wgsl()));
                both.sort_by(|a, b| a.1.cmp(&b.1));
                whole.sort_by(|a, b| a.1.cmp(&b.1));
                assert_eq!(both, whole, "{shader:?} {how:?}");
            }
        }
    }

    /// The first renderer's module is its own, and the second's is kept for all those after.
    #[test]
    fn a_shader_asked_for_again_is_parsed_once_more_and_kept() {
        use std::borrow::Cow;
        static BOTH: [Parsed; 2] = Parsed::new(&[
            Packed::plain("@vertex fn a() -> @builtin(position) "),
            Packed::plain("vec4f { return vec4f(1.0); }"),
        ]);
        let one = &BOTH[0];
        let source = || one.source(Stage::Vertex);
        let first = source();
        assert!(matches!(first, wgpu::ShaderSource::Naga(Cow::Owned(_))));
        assert!(one.vertex.module.get().is_none(), "kept for one renderer");
        let kept = |source| match source {
            wgpu::ShaderSource::Naga(Cow::Borrowed(module)) => std::ptr::from_ref::<naga::Module>(module),
            _ => panic!("not the module kept"),
        };
        assert_eq!(kept(source()), kept(source()));
    }

    /// Every shader a page is drawn with on a device without storage buffers is one that wgpu can write for WebGL 2, and
    /// that it takes there: a uniform block fills a multiple of 16 bytes. (Not a page in a 3D scene, nor lines told
    /// inside a solid from behind it: OpenGL's shaders can't look depth up, as wgpu writes them.)
    #[cfg(not(target_vendor = "apple"))]
    #[test]
    fn webgl_2_can_have_every_shader() {
        use naga::back::glsl;
        let blends = [Blend::Srgb, Blend::Linear];
        let mut shaders = Vec::new();
        for (listed, shader) in [("paint", Shader::Paint(Reads::Textures)), ("fx", Shader::Fx)] {
            let set = SHADERS.iter().find(|set| set.name == listed).unwrap();
            for hdr in [false, true] {
                shaders.extend(blends.map(|blend| (shader.name(), shader.parsed((blend, hdr)).wgsl(), set.entries)));
            }
        }
        let of_views = crate::render::shaders::VIEW3D;
        shaders.push((of_views.name, crate::gpu::view3d::for_opengl(), of_views.entries));
        let options = glsl::Options {
            version: glsl::Version::Embedded {
                version: 300,
                is_webgl: true,
            },
            ..Default::default()
        };
        let mut wrong = Vec::new();
        for (name, wgsl, entries) in shaders {
            let module =
                naga::front::wgsl::parse_str(&wgsl).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&wgsl)));
            let mut layouter = naga::proc::Layouter::default();
            layouter.update(module.to_ctx()).unwrap();
            for (_, var) in module.global_variables.iter() {
                let size = layouter[var.ty].size;
                if var.space == naga::AddressSpace::Uniform && size % 16 != 0 {
                    wrong.push(format!("{name}: {:?} has {size} bytes", var.name));
                }
            }
            let info =
                naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
                    .validate(&module)
                    .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&wgsl)));
            for entry in entries.iter().filter(|entry| entry.name != "fs_hidden") {
                let pipeline = glsl::PipelineOptions {
                    shader_stage: match entry.stage {
                        Stage::Vertex => naga::ShaderStage::Vertex,
                        Stage::Fragment => naga::ShaderStage::Fragment,
                    },
                    entry_point: entry.name.into(),
                    multiview: None,
                };
                let mut out = String::new();
                let written = glsl::Writer::new(&mut out, &module, &info, &options, &pipeline, Default::default())
                    .and_then(|mut writer| writer.write());
                if let Err(e) = written {
                    wrong.push(format!("{name} {}: {e}", entry.name));
                }
                if let Ok(dir) = std::env::var("RUIN_GLSL_DIR") {
                    std::fs::write(format!("{dir}/{name}-{}.glsl", entry.name), &out).unwrap();
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
