//! The list of the shaders Ruin's wgpu renderer draws with: their WGSL, entry points and variants, for whatever
//! compiles or checks every one of them.
//!
//! [`SHADERS`] is Ruin's own. An extension that brings shaders keeps a list of its own, of the same type.

pub use crate::paint::Blend;

use std::sync::OnceLock;

/// The stage an entry point runs in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    Vertex,
    Fragment,
}

/// One entry point of a [`ShaderSet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// Its name in the WGSL.
    pub name: &'static str,
    pub stage: Stage,
    /// Whether it compiles to something else for a target that blends in linear light: one that doesn't is
    /// compiled once, for both.
    pub blends: bool,
}

impl Entry {
    /// A vertex stage, the same however the target blends.
    pub const fn vertex(name: &'static str) -> Entry {
        Entry {
            name,
            stage: Stage::Vertex,
            blends: false,
        }
    }

    /// A fragment stage, the same however the target blends.
    pub const fn fragment(name: &'static str) -> Entry {
        Entry {
            name,
            stage: Stage::Fragment,
            blends: false,
        }
    }

    /// The entry point with a variant for a target that blends in linear light.
    pub const fn blending(self) -> Entry {
        Entry { blends: true, ..self }
    }
}

/// Shaders written as one WGSL source, and its entry points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShaderSet {
    /// What it's called: with an entry point's name, it names a shader.
    pub name: &'static str,
    /// The WGSL for a target that blends in sRGB.
    pub wgsl: &'static str,
    /// The WGSL for one that blends in linear light, where that's another.
    pub linear_wgsl: Option<&'static str>,
    /// Every entry point of the WGSL that Ruin's renderer draws with.
    pub entries: &'static [Entry],
}

impl ShaderSet {
    /// The WGSL to draw into a target that blends as `blend` says.
    pub fn source(&self, blend: Blend) -> &'static str {
        match (blend, self.linear_wgsl) {
            (Blend::Linear, Some(wgsl)) => wgsl,
            _ => self.wgsl,
        }
    }

    /// Each shader there is to compile for targets that blend as `blends` say: every entry point, once for each
    /// blend that changes it.
    pub fn variants<'a>(&'a self, blends: &'a [Blend]) -> impl Iterator<Item = (&'a Entry, Blend)> + 'a {
        self.entries.iter().flat_map(move |entry| {
            let count = if entry.blends {
                blends.len()
            } else {
                blends.len().min(1)
            };
            blends[..count].iter().map(move |&blend| (entry, blend))
        })
    }
}

/// The paint shader, which draws pages. Its WGSL has one more entry point, `fs`, which draws whatever the others do,
/// for hosts that make a single pipeline from it: Ruin's renderer makes none, so it isn't listed.
pub const PAINT: ShaderSet = ShaderSet {
    name: "paint",
    wgsl: crate::render::SHADER,
    linear_wgsl: Some(crate::render::SHADER_LINEAR),
    entries: &[
        Entry::vertex("vs"),
        Entry::fragment("fs_page").blending(),
        Entry::fragment("fs_clipped").blending(),
        Entry::fragment("fs_clipped_filter").blending(),
        Entry::fragment("fs_path").blending(),
        Entry::fragment("fs_plain").blending(),
        Entry::fragment("fs_filter").blending(),
        Entry::fragment("fs_boxes").blending(),
        Entry::fragment("fs_gradients").blending(),
        Entry::fragment("fs_pictures").blending(),
    ],
};

/// [`PAINT`] for a GPU that binds many pictures at once.
pub const PAINT_BINDLESS: ShaderSet = ShaderSet {
    name: "paint_bindless",
    wgsl: crate::render::SHADER_BINDLESS,
    linear_wgsl: Some(crate::render::SHADER_BINDLESS_LINEAR),
    entries: PAINT.entries,
};

/// How many pictures a paint shader has bound at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pictures {
    /// One, as [`PAINT`] does.
    One,
    /// Every one a page draws, as [`PAINT_BINDLESS`] does.
    Many,
}

/// The paint shader's WGSL for an HDR renderer ([`crate::render::RenderCore::set_keeps_light`]), into a float target that
/// blends as `blend` says: [`PAINT`]'s, but that its colors may be past white. It has one binding more, the palette of
/// those ([`crate::render::RenderCore::lights`]), an unfilterable float texture at 7 in group 0. It's made of the other
/// the first time it's asked for, so a program that draws none has no second copy of it. With [`Pictures::Many`] it's
/// [`PAINT_BINDLESS`]'s.
pub fn hdr(blend: Blend, pictures: Pictures) -> &'static str {
    static MADE: [OnceLock<String>; 4] = [const { OnceLock::new() }; 4];
    let many = pictures == Pictures::Many;
    MADE[usize::from(many) * 2 + usize::from(blend == Blend::Linear)].get_or_init(|| {
        let paint = if many { PAINT_BINDLESS } else { PAINT };
        lit(paint.source(blend))
    })
}

/// An HDR renderer's copy of `wgsl`, one of the shaders that have a switch for it.
pub(crate) fn lit(wgsl: &str) -> String {
    let lit = wgsl.replacen("const HDR: bool = false;", "const HDR: bool = true;", 1);
    // The one place the paint and the scene shader read a color. The effects' has its light in its shapes.
    match lit.contains("unpack4x8unorm(c)") {
        true => lit.replacen("unpack4x8unorm(c)", "ruin_light(c)", 1) + include_str!("lights.wgsl"),
        false => lit,
    }
}

/// The effects' shader for an HDR renderer, whose shapes may be past white ([`crate::fx::Fx::set_keeps_light`]), made as
/// [`hdr`] is.
pub fn hdr_fx(blend: Blend) -> &'static str {
    static SRGB: OnceLock<String> = OnceLock::new();
    static LINEAR: OnceLock<String> = OnceLock::new();
    let made = match blend {
        Blend::Srgb => &SRGB,
        Blend::Linear => &LINEAR,
    };
    made.get_or_init(|| lit(FX.source(blend)))
}

/// Draws pages straight into a 3D scene ([`crate::render::WORLD_SHADER`]), which is linear light. Its `fs_backdrop` reads
/// the scene for a backdrop filter or a blend mode.
pub const WORLD: ShaderSet = ShaderSet {
    name: "world",
    wgsl: crate::render::WORLD_SHADER,
    linear_wgsl: None,
    entries: &[
        Entry::vertex("vs"),
        Entry::vertex("vs_backdrop"),
        Entry::vertex("vs_mark"),
        Entry::fragment("fs"),
        Entry::fragment("fs_plain"),
        Entry::fragment("fs_plain_gradients"),
        Entry::fragment("fs_boxes"),
        Entry::fragment("fs_gradients"),
        Entry::fragment("fs_pictures"),
        Entry::fragment("fs_path"),
        Entry::fragment("fs_backdrop"),
        Entry::fragment("fs_mark"),
    ],
};

/// [`WORLD`] for a GPU that binds many pictures at once.
pub const WORLD_BINDLESS: ShaderSet = ShaderSet {
    name: "world_bindless",
    wgsl: crate::render::WORLD_SHADER_BINDLESS,
    linear_wgsl: None,
    entries: WORLD.entries,
};

/// The effects' shader ([`crate::fx`]).
pub const FX: ShaderSet = ShaderSet {
    name: "fx",
    wgsl: crate::fx::SHADER,
    linear_wgsl: Some(crate::fx::SHADER_LINEAR),
    entries: &[Entry::vertex("vs"), Entry::fragment("fs").blending()],
};

/// 3D views' shader. It draws into an image of its own, whatever the page's target does.
pub const VIEW3D: ShaderSet = ShaderSet {
    name: "view3d",
    wgsl: crate::render::VIEW3D_SHADER,
    linear_wgsl: None,
    entries: &[
        Entry::vertex("vs_round"),
        Entry::vertex("vs_block"),
        Entry::vertex("vs_mesh"),
        Entry::vertex("vs_flat"),
        Entry::vertex("vs_hidden"),
        Entry::vertex("vs_block_far"),
        Entry::vertex("vs_mesh_far"),
        Entry::fragment("fs_mesh_far"),
        Entry::fragment("fs_lit"),
        Entry::fragment("fs_flat"),
        Entry::fragment("fs_hidden"),
    ],
};

/// [`VIEW3D`] for a view over a game's scene, whose depth hides what's behind it
/// ([`crate::render::VIEW3D_SCENE_SHADER`]).
pub const VIEW3D_SCENE: ShaderSet = ShaderSet {
    name: "view3d_scene",
    wgsl: crate::render::VIEW3D_SCENE_SHADER,
    linear_wgsl: None,
    entries: &[
        Entry::vertex("vs_round"),
        Entry::vertex("vs_block"),
        Entry::vertex("vs_mesh"),
        Entry::vertex("vs_flat"),
        Entry::vertex("vs_hidden"),
        Entry::vertex("vs_block_far"),
        Entry::vertex("vs_mesh_far"),
        Entry::fragment("fs_mesh_far"),
        Entry::fragment("fs_lit_in_scene"),
        Entry::fragment("fs_flat_in_scene"),
        Entry::fragment("fs_hidden_in_scene"),
    ],
};

/// Fills a scissored rectangle with one color, replacing what's there: the backdrop under a piece of the frame
/// drawn again.
pub const FILL: ShaderSet = ShaderSet {
    name: "fill",
    wgsl: include_str!("fill.wgsl"),
    linear_wgsl: None,
    entries: &[Entry::vertex("vs"), Entry::fragment("fs")],
};

/// Every shader the wgpu renderer draws with.
pub const SHADERS: [ShaderSet; 8] = [
    PAINT,
    PAINT_BINDLESS,
    WORLD,
    WORLD_BINDLESS,
    FX,
    VIEW3D,
    VIEW3D_SCENE,
    FILL,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// The paint and effects shaders are in crates of their own, each with its copy of the switch.
    #[test]
    fn the_linear_blending_switch_is_the_same_in_both_shaders() {
        for (paint, fx) in [
            (
                include_str!("blend_srgb.wgsl"),
                include_str!("../../../ruin-layout/src/fx/blend_srgb.wgsl"),
            ),
            (
                include_str!("blend_linear.wgsl"),
                include_str!("../../../ruin-layout/src/fx/blend_linear.wgsl"),
            ),
        ] {
            assert_eq!(paint, fx);
        }
    }

    /// Every color the shader reads, it reads in one place, which an HDR renderer's reads elsewhere.
    #[test]
    fn an_hdr_shader_reads_every_color_from_its_palette() {
        for (blend, pictures) in [Blend::Srgb, Blend::Linear]
            .map(|b| [(b, Pictures::One), (b, Pictures::Many)])
            .as_flattened()
        {
            let (blend, pictures) = (*blend, *pictures);
            assert_eq!(PAINT.source(blend).matches("unpack4x8unorm(").count(), 1);
            let lit = hdr(blend, pictures);
            assert_eq!(lit.contains("binding_array"), pictures == Pictures::Many);
            assert!(lit.contains("const HDR: bool = true;") && !lit.contains("const HDR: bool = false;"));
            assert_eq!(lit.matches("ruin_light(").count(), 2);
            assert!(hdr_fx(blend).contains("const HDR: bool = true;"));
        }
    }

    #[test]
    fn only_what_blends_has_a_linear_variant() {
        let count = |blends: &[Blend]| SHADERS.iter().map(|s| s.variants(blends).count()).sum::<usize>();
        let one: usize = SHADERS.iter().map(|s| s.entries.len()).sum();
        let blending = SHADERS.iter().flat_map(|s| s.entries).filter(|e| e.blends).count();
        assert_eq!(count(&[]), 0);
        assert_eq!(count(&[Blend::Srgb]), one);
        assert_eq!(count(&[Blend::Srgb, Blend::Linear]), one + blending);
        for set in &SHADERS {
            let blends = set.entries.iter().any(|e| e.blends);
            assert_eq!(blends, set.linear_wgsl.is_some(), "{}", set.name);
        }
    }
}
