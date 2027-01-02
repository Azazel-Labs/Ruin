//! Ruin's development tasks, run as `cargo xtask TASK` (an alias in .cargo/config.toml). They use what a developer's
//! machine has (cargo, curl, tar) and no crates, so they build in a moment.

mod android;
mod get;
mod harmony;
mod ios;
mod kit;
mod sdks;
mod tracy;

use std::process::{Command, ExitCode};

const HELP: &str = "\
cargo xtask TASK

  android [--run] [--inspect] [--abi ABI] [APP]
      Builds an Android app drawn by Ruin into an APK, with the Android SDK's tools (its build-tools, platform and
      NDK), Java and Rust's target for the ABI. APP is a folder with a Cargo.toml, an AndroidManifest.xml and a res:
      examples/android when it isn't given.
        --run             install it on the phone or emulator that's connected, and open it
        --inspect         build it with its feature `inspect`, for `ruin inspect` to look into over the USB cable
        --abi ABI         arm64-v8a (phones), armeabi-v7a (many watches) or x86_64 (the emulator on a PC); the
                          connected one's with --run

  ios [--run] [--inspect] [APP]
      Builds an iOS app drawn by Ruin for the simulator, on a Mac with Xcode and Rust's target for its simulator.
      APP is a folder with a Cargo.toml and an Info.plist: examples/ios when it isn't given.
        --run             install it in the simulator that's running, and open it
        --inspect         build it with its feature `inspect`, for `ruin inspect` to look into

  harmony [--run] [--abi ABI] [APP]
      Builds a HarmonyOS app drawn by Ruin into a HAP, with OpenHarmony's SDK, Java, Node.js and Rust's target for the
      ABI, and no account. APP is a folder with a Cargo.toml, a module.json, an ets and a resources: examples/harmony
      when it isn't given.
        --run             install it on the device or emulator that hdc finds (the variable HDC can name one), and open
                          it. A real phone takes only what's signed with a Huawei account
        --abi ABI         arm64-v8a (phones) or x86_64 (the emulator on a PC); the connected one's with --run

  own-sheets
      Parses Ruin's own style sheets into crates/ruin-css/src/cook/own.bin, which Ruin carries so that no page has to.
      Commit it with the change that made it old: a test says when it is.

  tracy [--fetch | --capture FILE [--seconds N]] [PAGE [VIEW OPTIONS]]
      Opens Tracy, the profiler, downloading the version Ruin's markers talk to the first time (about 16 MB, from
      its GitHub releases, into target/tracy). It connects to a program on this machine built with Ruin's
      `tracy` feature, now or once one starts. With a PAGE, builds `ruin view` with the feature and shows the page
      in it too; what follows the page goes to `ruin view`.
        --fetch           only download it, and print where it is
        --capture FILE    record to FILE instead of opening the viewer, till the program closes
        --seconds N       stop recording after N seconds (and close the page)

  For example:  cargo xtask tracy examples/map.html

  wrappers [FILE [--check | --no-library]]
      Builds the C library with only the features an app needs, and writes the header and the wrappers that go with it.
      FILE is the app's ruin.toml, which names the features and the languages (docs/wrappers.md). Without one, it
      lists them.
        --check           write nothing, and fail when what's there isn't current
        --no-library      only write the text, and don't build the library

";

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let done = match args.next().as_deref() {
        Some("android") => android::run(args),
        Some("harmony") => harmony::run(args),
        Some("ios") => ios::run(args),
        Some("kit") => kit::kit(args),
        Some("own-sheets") => own_sheets(),
        Some("package") => kit::package(args),
        Some("sdks") => sdks::run(args),
        Some("tracy") => tracy::run(args),
        Some("wrappers") => wrappers(args),
        None | Some("help" | "-h" | "--help") => {
            print!("{HELP}{}{}", kit::HELP, sdks::HELP);
            Ok(())
        }
        Some(other) => Err(format!("no task '{other}'\n\n{HELP}{}{}", kit::HELP, sdks::HELP)),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The C API's generator does it, as it reads the C API's sources.
fn wrappers(args: impl Iterator<Item = String>) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut cmd = Command::new(cargo);
    cmd.args([
        "run",
        "--quiet",
        "--manifest-path",
        concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml"),
    ])
    .args(["-p", "ruin-capi-gen", "--", "wrappers"])
    .args(args);
    let status = cmd.status().map_err(|e| format!("can't run cargo: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or("the wrappers aren't made".to_owned())
}

/// A test of `ruin-css` does it, as it has the parser. With `inspect`, which keeps more of a sheet than other builds do.
fn own_sheets() -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let test = |bless: bool| {
        let mut cmd = Command::new(&cargo);
        cmd.args([
            "test",
            "--quiet",
            "--manifest-path",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../Cargo.toml"),
        ])
        .args([
            "-p",
            "ruin-css",
            "--features",
            "inspect",
            "--lib",
            "ruins_own_sheets_are_cooked",
        ]);
        if bless {
            cmd.env("RUIN_BLESS", "1");
        } else {
            cmd.env_remove("RUIN_BLESS");
        }
        ran(&mut cmd)
    };
    test(true)?;
    // Again with the new file in it, to see that it reads as what it was made from.
    test(false)?;
    println!("crates/ruin-css/src/cook/own.bin is up to date: commit it if it changed");
    Ok(())
}

/// Runs `cmd`, whose own output says what went wrong.
pub(crate) fn ran(cmd: &mut Command) -> Result<(), String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    let status = cmd.status().map_err(|e| format!("can't run {name}: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or(format!("{name} failed ({status})"))
}

/// Runs `cmd` and returns what it printed.
pub(crate) fn said(cmd: &mut Command) -> Result<String, String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    let out = cmd.output().map_err(|e| format!("can't run {name}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{name}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The numbers in a name, to compare as numbers: 9 is older than 10.
pub(crate) fn version(name: &str) -> Vec<u32> {
    name.split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// Whether version `a` is newer than `b`. One that says less is no older: 5.8 is as good as 5.8.0.
pub(crate) fn newer(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (version(a), version(b));
    let parts = a.len().max(b.len());
    a.resize(parts, 0);
    b.resize(parts, 0);
    a > b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert!(newer("android-36", "android-9"));
        assert!(newer("30.0.16248370", "29.1.99999999"));
        assert!(newer("6000.7.1f1", "6000.7.0f9"));
        assert!(!newer("5.8", "5.8.0"));
        assert!(!newer("22", "22.11.0"));
    }
}
