
use super::*;

#[test]
fn a_stage_has_what_it_uses_and_nothing_else() {
    let wgsl = "enable f16;
struct Out { @builtin(position) at: vec4f, }
struct Unused { a: f32 } // } fn vs
@group(0) @binding(1) var<storage, read> sizes: array<f32>;
const HALF: f32 = 0.5; const LEFT = 2.0;
fn half(a: f32) -> f32 { if a > 1.0 { return HALF; } return a * HALF; }
fn seen() -> f32 { return LEFT; }
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out { return Out(vec4f(half(sizes[i]))); }
@fragment fn fs() -> @location(0) vec4f {
    return vec4f(seen()); // half(1.0)
}
";
    let vertex = of_stage(wgsl, "@vertex");
    let names = |code: &str| {
        declarations(code)
            .iter()
            .filter_map(|d| name(d).map(str::to_owned))
            .collect::<Vec<_>>()
    };
    assert_eq!(names(&vertex), ["Out", "sizes", "HALF", "half", "vs"]);
    assert_eq!(names(&of_stage(wgsl, "@fragment")), ["LEFT", "seen", "fs"]);
    assert!(vertex.starts_with("enable f16;\n"), "a directive stays, in front");
}
