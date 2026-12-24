//! `cargo xtask android`: builds an app of Ruin's into an APK with the Android SDK's own tools, no Gradle and no Java
//! in the app, and opens it on a phone or emulator.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The sample app, built when no other is named.
const SAMPLE: &str = "examples/android";

/// The Android a build is linked for, which is the sample's `minSdkVersion`.
const API: u32 = 26;

/// A kind of processor Android runs on: what Android calls it, and what Rust does.
struct Abi {
    name: &'static str,
    target: &'static str,
}

const ABIS: [Abi; 2] = [
    Abi {
        name: "arm64-v8a",
        target: "aarch64-linux-android",
    },
    Abi {
        name: "x86_64",
        target: "x86_64-linux-android",
    },
];

fn abi(name: &str) -> Result<&'static Abi, String> {
    ABIS.iter()
        .find(|a| a.name == name)
        .ok_or_else(|| format!("no --abi {name}: use arm64-v8a (phones) or x86_64 (the emulator on a PC)"))
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    run: bool,
    abi: Option<String>,
    app: Option<PathBuf>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--run" => to.run = true,
            "--abi" => to.abi = Some(args.next().ok_or("--abi needs arm64-v8a or x86_64")?),
            _ if arg.starts_with('-') => return Err(format!("no option {arg}")),
            _ if to.app.is_some() => return Err(format!("one app at a time: what's {arg}?")),
            _ => to.app = Some(arg.into()),
        }
    }
    Ok(to)
}

pub(crate) fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let args = parse(args)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .ok_or("xtask isn't in a workspace")?;
    let app = args.app.unwrap_or_else(|| root.join(SAMPLE));
    let sdk = Sdk::find()?;
    let abi = match (&args.abi, args.run) {
        (Some(name), _) => abi(name)?,
        // The device's own.
        (None, true) => abi(said(sdk.adb().args(["shell", "getprop", "ro.product.cpu.abi"]))?.trim())?,
        (None, false) => &ABIS[0],
    };
    let (apk, package) = build(&sdk, &app, abi)?;
    println!("{}", apk.display());
    if args.run {
        ran(sdk.adb().args(["install", "-r"]).arg(&apk))?;
        let open = [
            "shell",
            "monkey",
            "-p",
            &package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ];
        said(sdk.adb().args(open))?;
    }
    Ok(())
}

/// The parts of the Android SDK a build needs, the newest installed of each.
struct Sdk {
    root: PathBuf,
    build_tools: PathBuf,
    /// The Android classes the manifest and resources are checked against.
    platform: PathBuf,
    /// The NDK's compiler, which links for Android.
    clang: PathBuf,
}

impl Sdk {
    fn find() -> Result<Sdk, String> {
        let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        let root = env("ANDROID_HOME")
            .or_else(|| env("ANDROID_SDK_ROOT"))
            .or_else(|| env("LOCALAPPDATA").map(|d| d.join("Android").join("Sdk")))
            .or_else(|| {
                let home = env("HOME")?;
                Some(match std::env::consts::OS {
                    "macos" => home.join("Library").join("Android").join("sdk"),
                    _ => home.join("Android").join("Sdk"),
                })
            })
            .filter(|d| d.is_dir())
            .ok_or("no Android SDK: install Android Studio, or set ANDROID_HOME to where the SDK is")?;
        let newest = |part: &str| {
            newest(&root.join(part)).ok_or_else(|| {
                format!(
                    "the Android SDK in {} has no {part}: add it with sdkmanager",
                    root.display()
                )
            })
        };
        let host = newest("ndk")?.join("toolchains").join("llvm").join("prebuilt");
        let host = self::newest(&host).ok_or_else(|| format!("{} has no compiler in it", host.display()))?;
        Ok(Sdk {
            build_tools: newest("build-tools")?,
            platform: newest("platforms")?.join("android.jar"),
            clang: host.join("bin").join(program("clang")),
            root,
        })
    }

    fn tool(&self, name: &str) -> Command {
        Command::new(self.build_tools.join(program(name)))
    }

    fn adb(&self) -> Command {
        Command::new(self.root.join("platform-tools").join(program("adb")))
    }
}

fn program(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

/// The folder in `dir` with the highest version for a name (`36.0.0`, `android-36`).
fn newest(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .max_by_key(|p| version(&p.file_name().unwrap_or_default().to_string_lossy()))
}

/// The numbers in a name, to compare as numbers: 9 is older than 10.
fn version(name: &str) -> Vec<u32> {
    name.split(|c: char| !c.is_ascii_digit())
        .filter_map(|n| n.parse().ok())
        .collect()
}

/// Builds the app in `app` for `abi`, and returns its APK and its package's name.
fn build(sdk: &Sdk, app: &Path, abi: &Abi) -> Result<(PathBuf, String), String> {
    let manifest = app.join("AndroidManifest.xml");
    let xml = std::fs::read_to_string(&manifest).map_err(|e| format!("can't read {}: {e}", manifest.display()))?;
    let package = value(&xml, "package=").ok_or("the manifest has no package")?;
    let library = xml
        .split_once("\"android.app.lib_name\"")
        .and_then(|(_, rest)| value(rest, "android:value="))
        .ok_or("the manifest doesn't name its library (android.app.lib_name)")?;
    let library = format!("lib{library}.so");

    let variable = abi.target.replace('-', "_").to_uppercase();
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    ran(Command::new(cargo)
        .current_dir(app)
        .args(["build", "--release", "--target", abi.target])
        .env(format!("CARGO_TARGET_{variable}_LINKER"), &sdk.clang)
        .env(
            format!("CARGO_TARGET_{variable}_RUSTFLAGS"),
            format!("-Clink-arg=--target={}{API}", abi.target),
        ))?;
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| app.join("target"), PathBuf::from);

    // An APK is a zip: the manifest and resources, then the library where Android looks for it.
    let out = target.join("apk").join(abi.name);
    _ = std::fs::remove_dir_all(&out);
    let failed = |e: std::io::Error| format!("{}: {e}", out.display());
    let inside = format!("lib/{}/{library}", abi.name);
    std::fs::create_dir_all(out.join("lib").join(abi.name)).map_err(failed)?;
    std::fs::copy(
        target.join(abi.target).join("release").join(&library),
        out.join(&inside),
    )
    .map_err(failed)?;
    let resources = out.join("resources.zip");
    ran(sdk
        .tool("aapt2")
        .args(["compile", "--dir"])
        .arg(app.join("res"))
        .arg("-o")
        .arg(&resources))?;
    let bare = out.join("bare.apk");
    ran(sdk
        .tool("aapt2")
        .args(["link", "--debug-mode", "--manifest"])
        .arg(&manifest)
        .arg("-I")
        .arg(&sdk.platform)
        .arg("-o")
        .arg(&bare)
        .arg(&resources))?;
    // Uncompressed, on 16 KB pages, so Android runs the library from the APK as it is.
    ran(sdk
        .tool("aapt")
        .current_dir(&out)
        .args(["add", "-0", "so", "bare.apk", &inside]))?;
    let aligned = out.join("aligned.apk");
    ran(sdk
        .tool("zipalign")
        .args(["-f", "-P", "16", "4"])
        .arg(&bare)
        .arg(&aligned))?;
    let apk = out.join("app.apk");
    ran(Command::new("java")
        .arg("-jar")
        .arg(sdk.build_tools.join("lib").join("apksigner.jar"))
        .arg("sign")
        .arg("--ks")
        .arg(debug_key()?)
        .args(["--ks-pass", "pass:android", "--out"])
        .arg(&apk)
        .arg(&aligned))?;
    Ok((apk, package.to_owned()))
}

/// The key Android's tools sign apps with while they're being made. It's the same everywhere but for its owner, and
/// its password is no secret: a store takes no app signed with it.
fn debug_key() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("no home directory")?;
    let key = Path::new(&home).join(".android").join("debug.keystore");
    key.is_file()
        .then_some(key)
        .ok_or_else(|| "no ~/.android/debug.keystore: Android Studio makes one with the first app it builds".into())
}

/// The quoted value after `name` in `xml`.
fn value<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    xml.split_once(name)?.1.strip_prefix('"')?.split('"').next()
}

/// Runs `cmd`, whose own output says what went wrong.
fn ran(cmd: &mut Command) -> Result<(), String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    let status = cmd.status().map_err(|e| format!("can't run {name}: {e}"))?;
    status
        .success()
        .then_some(())
        .ok_or(format!("{name} failed ({status})"))
}

/// Runs `cmd` and returns what it printed.
fn said(cmd: &mut Command) -> Result<String, String> {
    let name = cmd.get_program().to_string_lossy().into_owned();
    let out = cmd.output().map_err(|e| format!("can't run {name}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{name}: {}", String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_to_build() {
        let parse = |s: &str| parse(s.split_whitespace().map(str::to_owned));
        let all = parse("--run --abi x86_64 my/app").unwrap();
        assert_eq!((all.run, all.abi.as_deref()), (true, Some("x86_64")));
        assert_eq!(all.app, Some("my/app".into()));
        assert!(parse("--abi").is_err());
        assert!(parse("--fast").is_err());
        assert!(parse("one two").is_err());
        assert!(abi("mips").is_err());
    }

    #[test]
    fn a_later_version_is_newer_than_an_earlier_one_with_a_bigger_digit() {
        assert!(version("android-36") > version("android-9"));
        assert!(version("30.0.16248370") > version("29.1.99999999"));
    }

    #[test]
    fn the_sample_says_its_package_and_library() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(SAMPLE);
        let xml = std::fs::read_to_string(path.join("AndroidManifest.xml")).unwrap();
        assert_eq!(value(&xml, "package="), Some("labs.azazel.ruin.sample"));
        let (_, rest) = xml.split_once("\"android.app.lib_name\"").unwrap();
        assert_eq!(value(rest, "android:value="), Some("ruin_android"));
        assert!(xml.contains(&format!("minSdkVersion=\"{API}\"")));
    }
}
