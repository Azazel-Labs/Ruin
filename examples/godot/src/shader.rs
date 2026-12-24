//! Ruin's shaders as SPIR-V for RenderingDevice: build.rs translates them as the extension builds.

/// A shader's two stages, as SPIR-V.
pub struct Shader {
    pub name: &'static str,
    pub vertex: &'static [u8],
    pub fragment: &'static [u8],
}

macro_rules! shader {
    ($name:literal) => {
        Shader {
            name: $name,
            vertex: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".vert.spv")),
            fragment: include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".frag.spv")),
        }
    };
}

/// Ruin's paint shader.
pub const PAINT: Shader = shader!("paint");
/// Its effects' shader.
pub const EFFECTS: Shader = shader!("effects");
/// The blit that copies a scene into the root target, opaque.
pub const SCENE: Shader = shader!("scene");

/// Every shader the pages are drawn with.
pub const SHADERS: [Shader; 3] = [PAINT, EFFECTS, SCENE];

/// Changes when any of [`SHADERS`] does.
pub const HASH: &str = env!("RUIN_SHADERS_HASH");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_is_spirv() {
        for shader in SHADERS {
            for stage in [shader.vertex, shader.fragment] {
                // SPIR-V's magic number.
                assert_eq!(stage[..4], [0x03, 0x02, 0x23, 0x07], "{}", shader.name);
                assert_eq!(stage.len() % 4, 0, "{}", shader.name);
            }
        }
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
    }
}
