//! Translates Ruin's shaders to SPIR-V for RenderingDevice as the extension builds, so a game never does: their math
//! (the WGSL the wgpu renderer runs) with Godot's bindings (paint_godot.wgsl, fx_godot.wgsl). Each stage is a module
//! of its own whose entry point is `main`, as RenderingDevice's drivers look it up. src/shader.rs has the result.

use std::path::Path;
use std::{env, fs};

/// Ruin's paint math: what `ruin::render::SHADER_CORE` is made of.
const PAINT: [&str; 2] = [
    "../../crates/ruin/src/render/paint.wgsl",
    "../../crates/ruin/src/render/paths.wgsl",
];
/// Its effects': `ruin::fx::SHADER_CORE`.
const EFFECTS: [&str; 1] = ["../../crates/ruin-layout/src/fx/fx.wgsl"];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let mut hash = FNV;
    for (name, math, bindings) in [
        ("paint", &PAINT[..], "src/paint_godot.wgsl"),
        ("effects", &EFFECTS[..], "src/fx_godot.wgsl"),
        ("scene", &[], "src/scene_godot.wgsl"),
    ] {
        let math: String = math.iter().map(|path| read(path)).collect();
        // src/shader.rs's tests compare it with the math of the `ruin` this is built with.
        write(&format!("{name}.math.wgsl"), math.as_bytes());
        let source = format!("{math}\n{}", read(bindings));
        let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        for (stage, entry, extension) in [
            (naga::ShaderStage::Vertex, "vs", "vert"),
            (naga::ShaderStage::Fragment, "fs", "frag"),
        ] {
            let spirv = translate(&module, entry, stage);
            hash = fnv(hash, &spirv);
            write(&format!("{name}.{extension}.spv"), &spirv);
        }
    }
    // Names what was compiled from these shaders (src/baked.rs).
    println!("cargo::rustc-env=RUIN_SHADERS_HASH={hash:016x}");
}

/// Entry point `name` of `module` alone, renamed `main`, as SPIR-V.
fn translate(module: &naga::Module, name: &str, stage: naga::ShaderStage) -> Vec<u8> {
    let mut module = module.clone();
    module.entry_points.retain(|e| e.name == name && e.stage == stage);
    let entry = module.entry_points.first_mut();
    entry
        .unwrap_or_else(|| panic!("the shader has no {stage:?} entry point `{name}`"))
        .name = "main".to_owned();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::IMMEDIATES,
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string("")));
    let options = naga::back::spv::Options {
        // Godot's drivers take SPIR-V 1.0 to 1.3.
        lang_version: (1, 3),
        flags: naga::back::spv::WriterFlags::empty(),
        ..Default::default()
    };
    let pipeline = naga::back::spv::PipelineOptions {
        shader_stage: stage,
        entry_point: "main".to_owned(),
    };
    let words = naga::back::spv::write_vec(&module, &info, &options, Some(&pipeline))
        .unwrap_or_else(|e| panic!("naga can't write `{name}` as SPIR-V: {e}"));
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

fn read(path: &str) -> String {
    println!("cargo::rerun-if-changed={path}");
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn write(name: &str, bytes: &[u8]) {
    let folder = env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    fs::write(Path::new(&folder).join(name), bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
}

const FNV: u64 = 0xcbf2_9ce4_8422_2325;

/// FNV-1a, going on from `hash`.
fn fnv(hash: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(hash, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}
