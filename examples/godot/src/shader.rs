//! Ruin's shaders as SPIR-V for RenderingDevice: build.rs translates them as the extension builds.

use ruin::render::{Pipeline3d, Shading};

/// A shader's two stages, as SPIR-V.
pub struct Shader {
    pub name: &'static str,
    pub vertex: &'static [u8],
    pub fragment: &'static [u8],
}

impl Shader {
    /// Whether it binds anything in descriptor set `set`.
    pub fn binds(&self, set: u32) -> bool {
        const DECORATE: u32 = 71;
        const DESCRIPTOR_SET: u32 = 34;
        [self.vertex, self.fragment].iter().any(|spirv| {
            let words: Vec<u32> = spirv.as_chunks().0.iter().map(|w| u32::from_le_bytes(*w)).collect();
            // After a header of five words, each instruction starts with its length and its opcode.
            let mut at = 5;
            while let Some(&head) = words.get(at) {
                if head & 0xffff == DECORATE && words.get(at + 2..at + 4) == Some(&[DESCRIPTOR_SET, set]) {
                    return true;
                }
                at += (head >> 16).max(1) as usize;
            }
            false
        })
    }
}

macro_rules! shader {
    ($vertex:literal, $name:literal) => {
        shader!($vertex, $name, $name)
    };
    ($vertex:literal, $fragment:literal, $name:literal) => {
        Shader {
            name: $name,
            vertex: include_bytes!(concat!(env!("OUT_DIR"), "/", $vertex, ".vert.spv")),
            fragment: include_bytes!(concat!(env!("OUT_DIR"), "/", $fragment, ".frag.spv")),
        }
    };
}

/// Which of [`SHADERS`]: the parts of Ruin's paint shader that [`ruin::render::Shading`] names, its effects' shader,
/// and the blit that copies a scene into the root target, opaque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Plain,
    Path,
    Filter,
    Boxes,
    Gradients,
    Pictures,
    Effects,
    Scene,
    Page,
    Clipped,
    ClippedFilter,
}

impl Kind {
    /// The one that draws with `shading`.
    pub fn of(shading: Shading) -> Kind {
        match shading {
            Shading::Plain | Shading::Shaped => Kind::Plain,
            Shading::Path => Kind::Path,
            Shading::Filter => Kind::Filter,
            Shading::Boxes => Kind::Boxes,
            Shading::Gradients => Kind::Gradients,
            Shading::Pictures => Kind::Pictures,
            Shading::Page => Kind::Page,
            Shading::Clipped => Kind::Clipped,
            Shading::ClippedFilter => Kind::ClippedFilter,
        }
    }
}

/// Which of [`VIEWS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Round,
    Block,
    Mesh,
    Flat,
    Hidden,
}

impl Shape {
    pub const ALL: [Shape; VIEWS.len()] = [Shape::Round, Shape::Block, Shape::Mesh, Shape::Flat, Shape::Hidden];

    /// The one that draws with `pipeline`.
    pub fn of(pipeline: Pipeline3d) -> Shape {
        match pipeline {
            Pipeline3d::Round | Pipeline3d::FadedRound => Shape::Round,
            Pipeline3d::Block | Pipeline3d::FadedBlock => Shape::Block,
            Pipeline3d::Mesh | Pipeline3d::FadedMesh => Shape::Mesh,
            Pipeline3d::Flat => Shape::Flat,
            Pipeline3d::Hidden => Shape::Hidden,
        }
    }
}

/// Every shader the pages are drawn with, by [`Kind`].
pub const SHADERS: [Shader; 11] = [
    shader!("paint", "paint_plain"),
    shader!("paint", "paint_path"),
    shader!("paint", "paint_filter"),
    shader!("paint", "paint_boxes"),
    shader!("paint", "paint_gradients"),
    shader!("paint", "paint_pictures"),
    shader!("effects", "effects"),
    shader!("scene", "scene"),
    shader!("paint", "paint_page"),
    shader!("paint", "paint_clipped"),
    shader!("paint", "paint_clipped_filter"),
];

/// How many of [`SHADERS`], from the first, draw most pages. The rest take the driver longest.
pub const FIRST: usize = Kind::Page as usize;

/// Those that draw 3D views, by [`Shape`]. A page without a view never makes them.
pub const VIEWS: [Shader; 5] = [
    shader!("view3d_round", "view3d_lit", "view3d_round"),
    shader!("view3d_block", "view3d_lit", "view3d_block"),
    shader!("view3d_mesh", "view3d_lit", "view3d_mesh"),
    shader!("view3d_stored_flat", "view3d_flat", "view3d_flat"),
    shader!("view3d_stored_hidden", "view3d_flat", "view3d_hidden"),
];

/// Every shader there is.
pub fn all() -> impl Iterator<Item = &'static Shader> {
    const PAGES: &[Shader] = &SHADERS;
    const OF_VIEWS: &[Shader] = &VIEWS;
    PAGES.iter().chain(OF_VIEWS)
}

/// Changes when any of them does.
pub const HASH: &str = env!("RUIN_SHADERS_HASH");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_is_spirv() {
        for shader in all() {
            for stage in [shader.vertex, shader.fragment] {
                // SPIR-V's magic number.
                assert_eq!(stage[..4], [0x03, 0x02, 0x23, 0x07], "{}", shader.name);
                assert_eq!(stage.len() % 4, 0, "{}", shader.name);
            }
        }
    }

    #[test]
    fn only_what_reads_layers_binds_them() {
        let layered = |kind: Kind| SHADERS[kind as usize].binds(1);
        assert!(
            [
                Kind::Pictures,
                Kind::Page,
                Kind::Filter,
                Kind::Clipped,
                Kind::ClippedFilter
            ]
            .map(layered)
                == [true; 5]
        );
        assert!([Kind::Plain, Kind::Path, Kind::Effects, Kind::Scene].map(layered) == [false; 4]);
        assert!(SHADERS.iter().all(|s| s.binds(0)));
    }

    #[test]
    fn the_shaders_are_made_of_this_ruins_math() {
        let paint = include_str!(concat!(env!("OUT_DIR"), "/paint.math.wgsl"));
        let effects = include_str!(concat!(env!("OUT_DIR"), "/effects.math.wgsl"));
        assert!(
            paint == ruin::render::SHADER_CORE,
            "build.rs reads other files than ruin::render::SHADER_CORE"
        );
        assert!(
            effects == ruin::fx::SHADER_CORE,
            "build.rs reads other files than ruin::fx::SHADER_CORE"
        );
        let views = include_str!(concat!(env!("OUT_DIR"), "/view3d.math.wgsl"));
        assert!(
            views == ruin::render::VIEW3D_SHADER,
            "build.rs reads another file than ruin::render::VIEW3D_SHADER"
        );
    }

    /// The size of the struct `name` in the shader of `math` and `bindings`, as a storage buffer lays it out.
    fn size_of_struct(math: &str, bindings: &str, name: &str) -> u32 {
        let source = format!("{math}\n{bindings}");
        let module = naga::front::wgsl::parse_str(&source).expect("it parses");
        let (_, ty) = module
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no struct {name}"));
        ty.inner.size(module.to_ctx())
    }

    #[test]
    fn the_records_have_the_render_cores_strides() {
        let paint = (ruin::render::SHADER_CORE, include_str!("paint_godot.wgsl"));
        let fx = (ruin::fx::SHADER_CORE, include_str!("fx_godot.wgsl"));
        let stride = ruin::render::GLOBALS_STRIDE as u32;
        assert_eq!(size_of_struct(paint.0, paint.1, "GlobalsSlot"), stride);
        assert_eq!(
            size_of_struct(paint.0, paint.1, "InstanceRecord") as u64,
            ruin::render::INSTANCE_STRIDE
        );
        assert_eq!(size_of_struct(fx.0, fx.1, "FxGlobalsSlot"), stride);
        assert_eq!(
            size_of_struct(fx.0, fx.1, "InstRecord") as usize,
            size_of::<ruin::fx::Instance>()
        );
        let views = |name| u64::from(size_of_struct(ruin::render::VIEW3D_SHADER, "", name));
        assert_eq!(views("Camera"), ruin::render::VIEW3D_UNIFORMS_SIZE);
        assert_eq!(views("FlatIn"), ruin::render::FLAT_STRIDE);
    }
}
