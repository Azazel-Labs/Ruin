//! The shaders compiled ahead, which the build script reads: Ruin's own files, put together as `ruin::render::SHADER`
//! and `ruin::fx::SHADER` are.

/// One WGSL source and its entry points: the vertex one, then the fragment ones.
pub struct Source {
    /// What its files are called.
    pub name: &'static str,
    pub wgsl: &'static str,
    pub vertex: &'static str,
    pub fragments: &'static [&'static str],
}

const PAINT: &[&str] = &[
    "fs_page",
    "fs_clipped",
    "fs_clipped_filter",
    "fs_path",
    "fs_plain",
    "fs_filter",
    "fs_boxes",
    "fs_gradients",
    "fs_pictures",
];

/// The sources for targets that blend in sRGB, then those for linear light.
pub const SOURCES: [Source; 6] = [
    Source {
        name: "paint",
        wgsl: concat!(
            include_str!("../../ruin/src/render/paint.wgsl"),
            include_str!("../../ruin/src/render/paths.wgsl"),
            include_str!("../../ruin/src/render/paint_wgpu.wgsl"),
            include_str!("../../ruin/src/render/picture_one.wgsl"),
            include_str!("../../ruin/src/render/blend_srgb.wgsl")
        ),
        vertex: "vs",
        fragments: PAINT,
    },
    Source {
        name: "paint_bindless",
        wgsl: concat!(
            "enable wgpu_binding_array;\n",
            include_str!("../../ruin/src/render/paint.wgsl"),
            include_str!("../../ruin/src/render/paths.wgsl"),
            include_str!("../../ruin/src/render/paint_wgpu.wgsl"),
            include_str!("../../ruin/src/render/picture_many.wgsl"),
            include_str!("../../ruin/src/render/blend_srgb.wgsl")
        ),
        vertex: "vs",
        fragments: PAINT,
    },
    Source {
        name: "fx",
        wgsl: concat!(
            include_str!("../../ruin-layout/src/fx/fx.wgsl"),
            include_str!("../../ruin-layout/src/fx/fx_wgpu.wgsl"),
            include_str!("../../ruin-layout/src/fx/blend_srgb.wgsl")
        ),
        vertex: "vs",
        fragments: &["fs"],
    },
    Source {
        name: "paint_linear",
        wgsl: concat!(
            include_str!("../../ruin/src/render/paint.wgsl"),
            include_str!("../../ruin/src/render/paths.wgsl"),
            include_str!("../../ruin/src/render/paint_wgpu.wgsl"),
            include_str!("../../ruin/src/render/picture_one.wgsl"),
            include_str!("../../ruin/src/render/blend_linear.wgsl")
        ),
        vertex: "vs",
        fragments: PAINT,
    },
    Source {
        name: "paint_bindless_linear",
        wgsl: concat!(
            "enable wgpu_binding_array;\n",
            include_str!("../../ruin/src/render/paint.wgsl"),
            include_str!("../../ruin/src/render/paths.wgsl"),
            include_str!("../../ruin/src/render/paint_wgpu.wgsl"),
            include_str!("../../ruin/src/render/picture_many.wgsl"),
            include_str!("../../ruin/src/render/blend_linear.wgsl")
        ),
        vertex: "vs",
        fragments: PAINT,
    },
    Source {
        name: "fx_linear",
        wgsl: concat!(
            include_str!("../../ruin-layout/src/fx/fx.wgsl"),
            include_str!("../../ruin-layout/src/fx/fx_wgpu.wgsl"),
            include_str!("../../ruin-layout/src/fx/blend_linear.wgsl")
        ),
        vertex: "vs",
        fragments: &["fs"],
    },
];
