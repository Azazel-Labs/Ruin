//! `cargo xtask bundle` builds Phosphor and puts `Phosphor.vst3` and `Phosphor.clap` in `target/bundled`: a release build,
//! or with `--debug` one that reads its page from `phosphor/ui`. What else comes after `bundle` goes to `cargo build`.

use std::path::Path;

/// nice-plug's own `main` takes the outermost folder with a `Cargo.toml` for the workspace, which is Ruin's here.
fn main() -> nice_plug_xtask::Result<()> {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() != Some("bundle") {
        eprintln!("usage: cargo xtask bundle [--debug] [what cargo build takes]");
        std::process::exit(2);
    }
    let mut args: Vec<String> = args.collect();
    match args.iter().position(|arg| arg == "--debug") {
        Some(debug) => _ = args.remove(debug),
        None if args
            .iter()
            .any(|arg| arg.starts_with("--profile") || arg == "--release") => {}
        None => args.push("--release".into()),
    }
    std::env::set_current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))?;
    nice_plug_xtask::build(&["phosphor".into()], &args)?;
    nice_plug_xtask::bundle(Path::new("target"), "phosphor", &args, false)
}
