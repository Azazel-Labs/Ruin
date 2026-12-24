//! Ruin's development tasks, run as `cargo xtask TASK` (an alias in .cargo/config.toml). They use what a developer's
//! machine has (cargo, curl, tar) and no crates, so they build in a moment.

mod android;
mod tracy;

use std::process::ExitCode;

const HELP: &str = "\
cargo xtask TASK

  android [--run] [--abi ABI] [APP]
      Builds an Android app drawn by Ruin into an APK, with the Android SDK's tools (its build-tools, platform and
      NDK), Java and Rust's target for the ABI. APP is a folder with a Cargo.toml, an AndroidManifest.xml and a res:
      examples/android when it isn't given.
        --run             install it on the phone or emulator that's connected, and open it
        --abi ABI         arm64-v8a (phones) or x86_64 (the emulator on a PC); the connected one's with --run

  tracy [--fetch | --capture FILE [--seconds N]] [PAGE [VIEW OPTIONS]]
      Opens Tracy, the profiler, downloading the version Ruin's markers talk to the first time (about 16 MB, from
      its GitHub releases, into target/tracy). It connects to a program on this machine built with Ruin's
      `tracy` feature, now or once one starts. With a PAGE, builds `ruin view` with the feature and shows the page
      in it too; what follows the page goes to `ruin view`.
        --fetch           only download it, and print where it is
        --capture FILE    record to FILE instead of opening the viewer, till the program closes
        --seconds N       stop recording after N seconds (and close the page)

  For example:  cargo xtask tracy examples/map.html
";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let done = match args.next().as_deref() {
        Some("android") => android::run(args),
        Some("tracy") => tracy::run(args),
        None | Some("help" | "-h" | "--help") => {
            print!("{HELP}");
            Ok(())
        }
        Some(other) => Err(format!("no task '{other}'\n\n{HELP}")),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}
