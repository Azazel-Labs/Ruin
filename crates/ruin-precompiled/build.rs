//! Compiles Ruin's shaders to DXIL, what Direct3D 12 drivers take: naga, wgpu's translator, writes each entry point as
//! HLSL with the registers wgpu gives its bindings, and Microsoft's compiler, DXC, makes DXIL of that.
//!
//! DXC comes with the Windows SDK. Without it the crate has no shaders, says so in a warning, and Ruin compiles
//! them as the program starts, as it does without this crate.

#[path = "src/key.rs"]
mod key;
#[path = "src/sources.rs"]
mod sources;

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use naga::back::hlsl;
use sources::{SOURCES, Source};

use key::key;

/// The oldest shader model with DXIL: every GPU that takes any takes it.
const MODEL: (hlsl::ShaderModel, &str) = (hlsl::ShaderModel::V6_0, "6_0");

type Result<T> = std::result::Result<T, String>;

/// One entry point to compile.
struct Shader {
    key: u128,
    entry: &'static str,
    /// `vs_6_0` or `ps_6_0`.
    profile: String,
    /// The HLSL, and what naga calls the entry point in it.
    hlsl: String,
    name: String,
    file: PathBuf,
}

fn main() {
    println!("cargo::rerun-if-env-changed=RUIN_DXC");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let mut list = String::from("&[\n");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        match compile(&out) {
            Ok(shaders) => {
                for s in shaders {
                    let _ = writeln!(list, "    ({}, {:?}, include_bytes!({:?})),", s.key, s.entry, s.file);
                }
            }
            Err(e) => println!(
                "cargo::warning=Ruin's shaders aren't compiled ahead, so they will be as the program starts: {}",
                e.replace('\n', " ")
            ),
        }
    }
    list.push(']');
    std::fs::write(out.join("shaders.rs"), list).expect("cargo's OUT_DIR can be written");
}

fn compile(out: &Path) -> Result<Vec<Shader>> {
    let dxc = dxc().ok_or("there's no dxc.exe. It comes with the Windows SDK, or name one in RUIN_DXC")?;
    let count = if std::env::var_os("CARGO_FEATURE_LINEAR").is_some() {
        6
    } else {
        3
    };
    let mut shaders = Vec::new();
    for source in &SOURCES[..count] {
        translate(source, out, &mut shaders)?;
    }
    // As many at once as cargo lets a build script run.
    let jobs = std::env::var("NUM_JOBS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(1usize);
    let left = Mutex::new(shaders.iter());
    let failed = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..jobs.clamp(1, shaders.len()) {
            s.spawn(|| {
                loop {
                    let Some(shader) = left.lock().ok().and_then(|mut l| l.next()) else {
                        return;
                    };
                    if let Err(e) = run(&dxc, shader)
                        && let Ok(mut failed) = failed.lock()
                    {
                        *failed = Some(e);
                    }
                }
            });
        }
    });
    match failed.into_inner() {
        Ok(None) => Ok(shaders),
        Ok(Some(e)) => Err(e),
        Err(_) => Err("a compile panicked".into()),
    }
}

/// `source`'s entry points as HLSL, into `out`.
fn translate(source: &Source, dir: &Path, out: &mut Vec<Shader>) -> Result<()> {
    let module = naga::front::wgsl::parse_str(source.wgsl).map_err(|e| e.emit_to_string(source.wgsl))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| format!("{e:?}"))?;
    let options = options(&module);
    // Every fragment shader takes the same inputs, so any of them says what the vertex shader hands on.
    let takes = hlsl::FragmentEntryPoint::new(&module, source.fragments[0]);
    let vertex = (naga::ShaderStage::Vertex, "vs", source.vertex);
    let fragments = source.fragments.iter().map(|f| (naga::ShaderStage::Fragment, "ps", *f));
    for (stage, short, entry) in std::iter::once(vertex).chain(fragments) {
        let pipeline = hlsl::PipelineOptions {
            entry_point: Some((stage, entry.to_owned())),
            // wgpu says so for a multisampled pipeline, and it changes only shaders that set a pixel's depth: none here.
            multisampled: false,
        };
        let mut text = String::new();
        let names = hlsl::Writer::new(&mut text, &options, &pipeline)
            .write(&module, &info, takes.as_ref().filter(|_| entry == source.vertex))
            .map_err(|e| format!("{e:?}"))?
            .entry_point_names;
        let name = names.into_iter().next().ok_or("naga wrote no entry point")?;
        out.push(Shader {
            key: key(source.wgsl),
            entry,
            profile: format!("{short}_{}", MODEL.1),
            hlsl: text,
            name: name.map_err(|e| format!("{e:?}"))?,
            file: dir.join(format!("{}-{entry}.dxil", source.name)),
        });
    }
    Ok(())
}

/// The registers wgpu gives `module`'s bindings (wgpu-hal's `create_pipeline_layout` for Direct3D 12), for bind groups
/// laid out as Ruin's: in order across the groups, uniforms, bound at dynamic offsets, are b0, b1..., and textures and
/// read-only buffers t0, t1..., an array taking as many as it has. Samplers are picked from one heap of them all: a group
/// with any has a buffer of their places there, after its textures. The constant buffer that says a draw's first vertex
/// and instance comes after the uniforms.
fn options(module: &naga::Module) -> hlsl::Options {
    let mut bindings: Vec<_> = module
        .global_variables
        .iter()
        .filter_map(|(_, v)| Some((v.binding?, v)))
        .collect();
    bindings.sort_by_key(|(at, _)| (at.group, at.binding));
    let (mut uniforms, mut views) = (0, 0);
    let mut binding_map = hlsl::BindingMap::default();
    let mut sampler_buffer_binding_map = hlsl::SamplerIndexBufferBindingMap::default();
    for group in bindings.chunk_by(|(a, _), (b, _)| a.group == b.group) {
        let mut samplers = 0;
        for &(at, var) in group {
            let uniform = var.space == naga::AddressSpace::Uniform;
            let (next, count) = match module.types[var.ty].inner {
                naga::TypeInner::Sampler { .. } => (&mut samplers, 1),
                naga::TypeInner::BindingArray {
                    size: naga::ArraySize::Constant(n),
                    ..
                } => (&mut views, n.get()),
                _ if uniform => (&mut uniforms, 1),
                _ => (&mut views, 1),
            };
            let target = hlsl::BindTarget {
                register: *next,
                restrict_indexing: uniform,
                ..Default::default()
            };
            *next += count;
            binding_map.insert(at, target);
        }
        if samplers > 0 {
            let places = hlsl::BindTarget {
                register: views,
                ..Default::default()
            };
            views += 1;
            let group = group[0].0.group;
            sampler_buffer_binding_map.insert(hlsl::SamplerIndexBufferKey { group }, places);
        }
    }
    hlsl::Options {
        shader_model: MODEL.0,
        binding_map,
        sampler_buffer_binding_map,
        sampler_heap_target: hlsl::SamplerHeapBindTargets {
            comparison_samplers: hlsl::BindTarget {
                register: 2048,
                ..Default::default()
            },
            ..Default::default()
        },
        fake_missing_bindings: false,
        special_constants_binding: Some(hlsl::BindTarget {
            register: uniforms,
            ..Default::default()
        }),
        // The rest is how wgpu translates shaders it's given as WGSL: with every check it adds to them.
        ..Default::default()
    }
}

/// Compiles `shader` to its file, with the options wgpu gives DXC.
fn run(dxc: &Path, shader: &Shader) -> Result<()> {
    let hlsl = shader.file.with_extension("hlsl");
    std::fs::write(&hlsl, &shader.hlsl).map_err(|e| format!("{}: {e}", hlsl.display()))?;
    let out = Command::new(dxc)
        .args(["-nologo", "-HV", "2018", "-no-warnings", "-Ges", "-T", &shader.profile])
        .args(["-E", &shader.name, "-Fo"])
        .arg(&shader.file)
        .arg(&hlsl)
        .output()
        .map_err(|e| format!("can't run {}: {e}", dxc.display()))?;
    match out.status.success() {
        true => Ok(()),
        false => Err(format!(
            "dxc on {}: {}",
            shader.entry,
            String::from_utf8_lossy(&out.stderr)
        )),
    }
}

/// The compiler: the one `RUIN_DXC` names, else the newest Windows SDK's, else one on the PATH.
fn dxc() -> Option<PathBuf> {
    if let Some(named) = std::env::var_os("RUIN_DXC") {
        return Some(named.into());
    }
    // An ARM PC runs x64's too.
    let kinds: &[&str] = if cfg!(target_arch = "aarch64") {
        &["arm64", "x64"]
    } else {
        &["x64"]
    };
    let sdks = std::env::var_os("ProgramFiles(x86)").map(|p| Path::new(&p).join("Windows Kits/10/bin"));
    let versions = sdks
        .and_then(|bin| std::fs::read_dir(bin).ok())
        .into_iter()
        .flatten()
        .flatten();
    let newest = versions
        .filter_map(|v| {
            let number: Option<Vec<u32>> = v.file_name().to_str()?.split('.').map(|n| n.parse().ok()).collect();
            let exe = kinds
                .iter()
                .map(|k| v.path().join(k).join("dxc.exe"))
                .find(|exe| exe.exists());
            Some((number?, exe?))
        })
        .max();
    if let Some((_, exe)) = newest {
        return Some(exe);
    }
    let found = Command::new("dxc").arg("--version").output();
    found.is_ok_and(|o| o.status.success()).then(|| "dxc".into())
}
