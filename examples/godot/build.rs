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

/// Each shader: its name, its math, its bindings, and the fragment entry points a shader is made of each. A name is
/// `<shader>` or `<shader>_<entry point>`.
const SHADERS: [(&str, &[&str], &str, &[&str]); 3] = [
    (
        "paint",
        &PAINT,
        "src/paint_godot.wgsl",
        &[
            "fs_plain",
            "fs_path",
            "fs_filter",
            "fs_boxes",
            "fs_gradients",
            "fs_pictures",
            "fs_page",
            "fs_clipped",
            "fs_clipped_filter",
        ],
    ),
    ("effects", &EFFECTS, "src/fx_godot.wgsl", &["fs"]),
    ("scene", &[], "src/scene_godot.wgsl", &["fs"]),
];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let mut hash = FNV;
    for (name, math, bindings, fragments) in SHADERS {
        let math: String = math.iter().map(|path| read(path)).collect();
        // src/shader.rs's tests compare it with the math of the `ruin` this is built with.
        write(&format!("{name}.math.wgsl"), math.as_bytes());
        let source = format!("{math}\n{}", read(bindings));
        let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        let vertex = ("vs", naga::ShaderStage::Vertex, format!("{name}.vert.spv"));
        let fragments = fragments.iter().map(|&entry| {
            let file = format!("{name}{}.frag.spv", entry.trim_start_matches("fs"));
            (entry, naga::ShaderStage::Fragment, file)
        });
        for (entry, stage, file) in std::iter::once(vertex).chain(fragments) {
            let spirv = translate(&module, entry, stage);
            hash = fnv(hash, &spirv);
            write(&file, &spirv);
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
    // Without what the other entry points use.
    naga::compact::compact(&mut module, naga::compact::KeepUnused::No);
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
    stored(&words).iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// The SPIR-V `words` with each function's variables given their first values by a store rather than in their
/// declarations. Godot optimizes SPIR-V for Vulkan with re-spirv, which overlooks the value in a declaration: it reads a
/// variable stored to once, in a branch, as holding what that branch stores even where it isn't taken.
fn stored(words: &[u32]) -> Vec<u32> {
    const VARIABLE: u32 = 59;
    const STORE: u32 = 62;
    const LINE: u32 = 8;
    const NO_LINE: u32 = 317;
    const LABEL: u32 = 248;
    const IN_FUNCTION: u32 = 7;
    // The header's five words, then instructions, each starting with its length and its opcode.
    let (header, mut rest) = words.split_at(5);
    let mut out = header.to_vec();
    let mut stores = Vec::new();
    while let Some(&head) = rest.first() {
        let (instruction, after) = rest.split_at((head >> 16) as usize);
        rest = after;
        match (head & 0xffff, instruction) {
            (VARIABLE, &[_, of, id, IN_FUNCTION, value]) => {
                out.extend([4 << 16 | VARIABLE, of, id, IN_FUNCTION]);
                stores.extend([3 << 16 | STORE, id, value]);
            }
            (VARIABLE | LINE | NO_LINE | LABEL, _) => out.extend(instruction),
            // A function's variables all come first in it.
            _ => {
                out.append(&mut stores);
                out.extend(instruction);
            }
        }
    }
    out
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
