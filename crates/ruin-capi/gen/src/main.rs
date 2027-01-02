//! `cargo run -p ruin-capi-gen` writes `crates/ruin-capi/include/ruin.h` and the API's description for generators,
//! `ruin.abi.json` beside it, from ruin-capi's sources; the bindings of C# (`crates/ruin-capi/bindings/csharp/Ruin.g.cs` and `Element.g.cs`)
//! and LuaJIT (`bindings/lua/ruin_native.lua`) from that description; and the HLSL math of the paint and effect
//! shaders, `crates/ruin-capi/shaders/ruin_paint.hlsl` and `ruin_fx.hlsl`, and 3D views' whole shader,
//! `ruin_view3d.hlsl`, from their WGSL.
//! `-- --check` writes nothing and fails when a committed file isn't what it would write.
//! `-- --list` prints the header's functions.
//! `-- wrappers` writes them for one app, with the features it needs: `cargo xtask wrappers` runs it.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((_, rest)) = args.split_first().filter(|(first, _)| *first == "wrappers") {
        return match ruin_capi_gen::app::run(&crate_dir, rest) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("wrappers: {e}");
                ExitCode::FAILURE
            }
        };
    }
    let outputs = match ruin_capi_gen::outputs(&crate_dir) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("ruin-capi-gen: {e}");
            return ExitCode::FAILURE;
        }
    };
    if args.iter().any(|a| a == "--list") {
        for f in ruin_capi_gen::functions(&outputs[0].1) {
            println!("{f}");
        }
        return ExitCode::SUCCESS;
    }
    let check = args.iter().any(|a| a == "--check");
    let mut failed = false;
    for (path, contents) in &outputs {
        if check {
            let committed = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
            if committed == *contents {
                println!("{} is current", path.display());
            } else {
                eprintln!(
                    "ruin-capi-gen: {} isn't what ruin-capi's sources make: run `cargo run -p ruin-capi-gen` and commit it",
                    path.display()
                );
                failed = true;
            }
            continue;
        }
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(path, contents));
        match written {
            Ok(()) => println!("wrote {}", path.display()),
            Err(e) => {
                eprintln!("ruin-capi-gen: can't write {}: {e}", path.display());
                failed = true;
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
