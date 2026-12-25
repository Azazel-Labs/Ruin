//! `cargo xtask ios`: builds an app of Ruin's for the iOS simulator with Rust and Xcode's command line tools, no Xcode
//! project, and opens it in the simulator that's running.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::ran;

/// The sample app, built when no other is named.
const SAMPLE: &str = "examples/ios";

#[derive(Debug, Default, PartialEq)]
struct Args {
    run: bool,
    /// Whether `ruin inspect` on this Mac can look into the app.
    inspect: bool,
    app: Option<PathBuf>,
}

fn parse(args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    for arg in args {
        match arg.as_str() {
            "--run" => to.run = true,
            "--inspect" => to.inspect = true,
            _ if arg.starts_with('-') => return Err(format!("no option {arg}")),
            _ if to.app.is_some() => return Err(format!("one app at a time: what's {arg}?")),
            _ => to.app = Some(arg.into()),
        }
    }
    Ok(to)
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = parse(args)?;
    if std::env::consts::OS != "macos" {
        return Err("iOS apps build on a Mac with Xcode only".into());
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask isn't in a workspace")?;
    let (bundle, id) = build(&args.app.unwrap_or_else(|| root.join(SAMPLE)), args.inspect)?;
    println!("{}", bundle.display());
    if args.run {
        let simctl = || {
            let mut xcrun = Command::new("xcrun");
            xcrun.arg("simctl");
            xcrun
        };
        ran(simctl().args(["install", "booted"]).arg(&bundle))
            .map_err(|e| format!("{e}: is a simulator running? Open the Simulator app first"))?;
        ran(simctl().args(["launch", "--terminate-running-process", "booted", &id]))?;
        if args.inspect {
            println!("look into it with `ruin inspect 127.0.0.1:7878`");
        }
    }
    Ok(())
}

/// Builds the app in `app` for the simulator on this Mac, with its feature `inspect` or not, and returns its bundle and the bundle's identifier.
fn build(app: &Path, inspect: bool) -> Result<(PathBuf, String), String> {
    let plist = app.join("Info.plist");
    let xml = std::fs::read_to_string(&plist).map_err(|e| format!("can't read {}: {e}", plist.display()))?;
    let named = |key: &str| string(&xml, key).ok_or_else(|| format!("{} has no {key}", plist.display()));
    let (id, program) = (named("CFBundleIdentifier")?, named("CFBundleExecutable")?);
    let triple = match std::env::consts::ARCH {
        "aarch64" => "aarch64-apple-ios-sim",
        _ => "x86_64-apple-ios",
    };
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut build = Command::new(cargo);
    build.current_dir(app).args(["build", "--release", "--target", triple]);
    build.args(inspect.then_some("--features=inspect"));
    if let Some(oldest) = string(&xml, "MinimumOSVersion") {
        build.env("IPHONEOS_DEPLOYMENT_TARGET", oldest);
    }
    ran(&mut build)?;
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| app.join("target"), PathBuf::from);

    // A bundle is a folder with the program and what it says of itself.
    let bundle = target.join(triple).join("release").join(format!("{program}.app"));
    _ = std::fs::remove_dir_all(&bundle);
    let failed = |e: std::io::Error| format!("{}: {e}", bundle.display());
    std::fs::create_dir_all(&bundle).map_err(failed)?;
    std::fs::copy(target.join(triple).join("release").join(program), bundle.join(program)).map_err(failed)?;
    std::fs::copy(&plist, bundle.join("Info.plist")).map_err(failed)?;
    // For this Mac only: a phone wants a developer's signature.
    ran(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&bundle))?;
    Ok((bundle, id.to_owned()))
}

/// The string `key` has in a property list.
fn string<'a>(xml: &'a str, key: &str) -> Option<&'a str> {
    let (_, after) = xml.split_once(&format!("<key>{key}</key>"))?;
    after.trim_start().strip_prefix("<string>")?.split('<').next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_to_build() {
        let parse = |s: &str| parse(s.split_whitespace().map(str::to_owned));
        let all = parse("--run --inspect my/app").unwrap();
        assert_eq!((all.run, all.inspect, all.app), (true, true, Some("my/app".into())));
        assert!(parse("--fast").is_err());
        assert!(parse("one two").is_err());
    }

    #[test]
    fn the_sample_says_its_name_and_program() {
        let app = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(SAMPLE);
        let xml = std::fs::read_to_string(app.join("Info.plist")).unwrap();
        assert_eq!(string(&xml, "CFBundleIdentifier"), Some("labs.azazel.ruin.sample"));
        let cargo = std::fs::read_to_string(app.join("Cargo.toml")).unwrap();
        let program = string(&xml, "CFBundleExecutable").unwrap();
        assert!(cargo.contains(&format!("name = \"{program}\"")));
        assert_eq!(string(&xml, "UILaunchScreen"), None, "it's not a string");
    }
}
