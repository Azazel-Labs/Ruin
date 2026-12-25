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

/// The paint shader's WGSL for an HDR renderer ([`crate::render::RenderCore::keep_light`]), into a float target that
/// blends as `blend` says: [`PAINT`]'s, but that its colors may be past white. It has one binding more, the palette of
/// those ([`crate::render::RenderCore::lights`]), an unfilterable float texture at 7 in group 0. It's made of the other
/// the first time it's asked for, so a program that draws none has no second copy of it.
/// `bindless` gives [`PAINT_BINDLESS`]'s.
pub fn hdr(blend: Blend, bindless: bool) -> &'static str {
    static SRGB: OnceLock<String> = OnceLock::new();
    static LINEAR: OnceLock<String> = OnceLock::new();
    static MANY: OnceLock<String> = OnceLock::new();
    static MANY_LINEAR: OnceLock<String> = OnceLock::new();
    let (set, made) = match (blend, bindless) {
        (Blend::Srgb, false) => (&PAINT, &SRGB),
        (Blend::Linear, false) => (&PAINT, &LINEAR),
        (Blend::Srgb, true) => (&PAINT_BINDLESS, &MANY),
        (Blend::Linear, true) => (&PAINT_BINDLESS, &MANY_LINEAR),
    };
    made.get_or_init(|| {
        let lit = set
            .source(blend)
            .replacen("const HDR: bool = false;", "const HDR: bool = true;", 1)
            .replacen("unpack4x8unorm(c)", "ruin_light(c)", 1);
        lit + include_str!("lights.wgsl")
    })
}

/// The effects' shader for an HDR renderer, whose shapes may be past white ([`crate::fx::Fx::keep_light`]), made as
/// [`hdr`] is.
pub fn hdr_fx(blend: Blend) -> &'static str {
    static SRGB: OnceLock<String> = OnceLock::new();
    static LINEAR: OnceLock<String> = OnceLock::new();
    let made = match blend {
        Blend::Srgb => &SRGB,
        Blend::Linear => &LINEAR,
    };
    made.get_or_init(|| {
        FX.source(blend)
            .replacen("const HDR: bool = false;", "const HDR: bool = true;", 1)
    })
}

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
        Entry::fragment("fs_lit"),
        Entry::fragment("fs_flat"),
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
pub const SHADERS: [ShaderSet; 5] = [PAINT, PAINT_BINDLESS, FX, VIEW3D, FILL];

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
        for blend in [Blend::Srgb, Blend::Linear] {
            for (set, bindless) in [(PAINT, false), (PAINT_BINDLESS, true)] {
                assert_eq!(set.source(blend).matches("unpack4x8unorm(").count(), 1);
                let lit = hdr(blend, bindless);
                assert!(lit.contains("const HDR: bool = true;") && !lit.contains("const HDR: bool = false;"));
                assert_eq!(lit.matches("ruin_light(").count(), 2);
            }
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
