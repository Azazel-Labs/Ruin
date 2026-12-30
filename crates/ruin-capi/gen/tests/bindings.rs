//! Keep foreign bindings checked when the shared shader's accessor contract changes.

#[test]
fn shared_math_validates_with_portable_and_godot_bindings() {
    let paint = concat!(
        include_str!("../../../ruin/src/render/paint.wgsl"),
        include_str!("../../../ruin/src/render/paths.wgsl")
    );
    let effects = include_str!("../../../ruin-layout/src/fx/fx.wgsl");
    for (name, math, bindings) in [
        (
            "wgpu paint",
            paint,
            concat!(
                include_str!("../../../ruin/src/render/paint_wgpu.wgsl"),
                include_str!("../../../ruin/src/render/picture_one.wgsl"),
                include_str!("../../../ruin/src/render/blend_srgb.wgsl")
            ),
        ),
        (
            "wgpu effects",
            effects,
            concat!(
                include_str!("../../../ruin-layout/src/fx/fx_wgpu.wgsl"),
                include_str!("../../../ruin-layout/src/fx/blend_srgb.wgsl")
            ),
        ),
        (
            "Godot paint",
            paint,
            include_str!("../../../../examples/godot/src/paint_godot.wgsl"),
        ),
        (
            "Godot effects",
            effects,
            include_str!("../../../../examples/godot/src/fx_godot.wgsl"),
        ),
    ] {
        let source = format!("{math}\n{bindings}");
        let module =
            naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&source)));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::IMMEDIATES,
        )
        .validate(&module)
        .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&source)));
    }
}
