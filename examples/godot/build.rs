//! Translates Ruin's shaders to SPIR-V for RenderingDevice as the extension builds, so a game never does: their math
//! (the WGSL the wgpu renderer runs) with Godot's bindings (paint_godot.wgsl and the others beside it). Each stage is a module
//! of its own whose entry point is `main`, as RenderingDevice's drivers look it up. src/shader.rs has the result.

use std::path::Path;
use std::{env, fs};

/// Ruin's paint math: what `ruin::render::SHADER_CORE` is made of.
const PAINT: [&str; 2] = [
    "../../crates/ruin/src/render/paint.wgsl",
    "../../crates/ruin/src/render/paths.wgsl",
];
/// The same, and what draws a page into a 3D scene: `ruin::render::SHADER_CORE` and `ruin::render::WORLD_CORE`.
const IN_WORLD: [&str; 3] = [PAINT[0], PAINT[1], "../../crates/ruin/src/render/world.wgsl"];
/// Its effects': `ruin::fx::SHADER_CORE`.
const EFFECTS: [&str; 1] = ["../../crates/ruin-layout/src/fx/fx.wgsl"];

/// Its 3D views': `ruin::render::VIEW3D_SHADER`.
const VIEW3D: [&str; 1] = ["../../crates/ruin/src/render/view3d.wgsl"];

/// The name of a shader's modules, its math, its bindings, and its vertex and fragment entry points.
type Source = (
    &'static str,
    &'static [&'static str],
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
);

/// Each entry point is a module, `<name>.vert.spv` or `.frag.spv`, with the rest of the entry point's name after the
/// shader's when it has more than `vs` or `fs`.
const SHADERS: [Source; 6] = [
    (
        "paint",
        &PAINT,
        "src/paint_godot.wgsl",
        &["vs"],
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
    (
        WORLD,
        &IN_WORLD,
        "src/world_godot.wgsl",
        &["vs", "vs_mark", "vs_backdrop"],
        &[
            "fs",
            "fs_boxes",
            "fs_gradients",
            "fs_pictures",
            "fs_path",
            "fs_plain",
            "fs_plain_gradients",
            "fs_mark",
            "fs_backdrop",
        ],
    ),
    ("effects", &EFFECTS, "src/fx_godot.wgsl", &["vs"], &["fs"]),
    ("scene", &[], "src/scene_godot.wgsl", &["vs"], &["fs"]),
    ("depth", &[], "src/depth_godot.wgsl", &["vs"], &["fs"]),
    (
        VIEWS,
        &VIEW3D,
        "src/view3d_godot.wgsl",
        &["vs_round", "vs_block", "vs_mesh", "vs_stored_flat", "vs_stored_hidden"],
        &["fs_lit", "fs_flat"],
    ),
];

/// The shader of 3D views, whose vertices are in a clip space with y up.
const VIEWS: &str = "view3d";

/// The shader of pages in the 3D scene, which has the page shader's bindings too.
const WORLD: &str = "world";

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    let mut hash = FNV;
    for (name, math, bindings, vertices, fragments) in SHADERS {
        let math: String = math.iter().map(|path| read(path)).collect();
        // src/shader.rs's tests compare it with the math of the `ruin` this is built with.
        write(&format!("{name}.math.wgsl"), math.as_bytes());
        let math = match name {
            VIEWS => with_placements(&math),
            WORLD => math + &records(),
            _ => math,
        };
        let source = format!("{math}\n{}", read(bindings));
        write(&format!("{name}.wgsl"), source.as_bytes());
        let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
        let vertices = vertices.iter().map(|&entry| {
            let file = format!("{name}{}.vert.spv", entry.trim_start_matches("vs"));
            (entry, naga::ShaderStage::Vertex, file)
        });
        let fragments = fragments.iter().map(|&entry| {
            let file = format!("{name}{}.frag.spv", entry.trim_start_matches("fs"));
            (entry, naga::ShaderStage::Fragment, file)
        });
        for (entry, stage, file) in vertices.chain(fragments) {
            let spirv = translate(&module, entry, stage, name == VIEWS);
            hash = fnv(hash, &spirv);
            write(&file, &spirv);
        }
    }
    // Names what was compiled from these shaders (src/baked.rs).
    println!("cargo::rustc-env=RUIN_SHADERS_HASH={hash:016x}");
}

/// The shader of 3D views reading its uniforms from Godot's bindings (src/view3d_godot.wgsl).
fn with_placements(shader: &str) -> String {
    let uniforms = "@group(0) @binding(0) var<uniform> cam: Camera;";
    assert!(shader.contains(uniforms), "the 3D shader's uniforms have changed");
    shader
        .replace(uniforms, "")
        .replace("cam.", "placements[draw.placement].")
}

/// The page shader's bindings (src/paint_godot.wgsl), without its entry points, for the math that draws a page into a scene:
/// that has transforms and clips of its own, made of the page's, and blends in linear light.
fn records() -> String {
    let bindings = read("src/paint_godot.wgsl");
    let (bindings, _) = bindings.split_once("@vertex").expect("the bindings come first");
    let mut out = bindings.to_owned();
    for (was, is) in [
        ("fn ruin_clip(", "fn ruin_clip_record("),
        ("fn ruin_xform(", "fn ruin_xform_record("),
        ("return false;", "return true;"),
    ] {
        assert!(out.matches(was).count() == 1, "the page's bindings have changed: {was}");
        out = out.replace(was, is);
    }
    out
}

/// Entry point `name` of `module` alone, renamed `main`, as SPIR-V. With `y_up`, a vertex's position is turned from a clip
/// space with y up into Vulkan's.
fn translate(module: &naga::Module, name: &str, stage: naga::ShaderStage, y_up: bool) -> Vec<u8> {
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
        naga::valid::Capabilities::IMMEDIATES | naga::valid::Capabilities::LINEAR_INTERPOLATION,
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string("")));
    let options = naga::back::spv::Options {
        // Godot's drivers take SPIR-V 1.0 to 1.3.
        lang_version: (1, 3),
        flags: if y_up {
            naga::back::spv::WriterFlags::ADJUST_COORDINATE_SPACE
        } else {
            naga::back::spv::WriterFlags::empty()
        },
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
