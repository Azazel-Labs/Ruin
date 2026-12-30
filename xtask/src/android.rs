//! `cargo xtask android`: builds an app of Ruin's into an APK with the Android SDK's own tools, no Gradle and no Java
//! in the app, and opens it on a phone or emulator.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{ran, said, version};

/// The sample app, built when no other is named.
const SAMPLE: &str = "examples/android";

/// The Android a build is linked for, which is the sample's `minSdkVersion`.
const API: u32 = 26;

/// Where an app built with the feature `inspect` listens: `ruin::remote::PORT`.
const INSPECT: &str = "tcp:7878";

/// A kind of processor Android runs on: what Android calls it, and what Rust does.
struct Abi {
    name: &'static str,
    target: &'static str,
}

const ABIS: [Abi; 3] = [
    Abi {
        name: "arm64-v8a",
        target: "aarch64-linux-android",
    },
    Abi {
        name: "x86_64",
        target: "x86_64-linux-android",
    },
    Abi {
        name: "armeabi-v7a",
        target: "armv7-linux-androideabi",
    },
];

fn abi(name: &str) -> Result<&'static Abi, String> {
    ABIS.iter().find(|a| a.name == name).ok_or_else(|| {
        format!("no --abi {name}: use arm64-v8a (phones), armeabi-v7a (many watches) or x86_64 (the emulator on a PC)")
    })
}

#[derive(Debug, Default, PartialEq)]
struct Args {
    run: bool,
    /// Whether `ruin inspect` on this computer can look into the app.
    inspect: bool,
    abi: Option<String>,
    app: Option<PathBuf>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--run" => to.run = true,
            "--inspect" => to.inspect = true,
            "--abi" => to.abi = Some(args.next().ok_or("--abi needs arm64-v8a, armeabi-v7a or x86_64")?),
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
    let (apk, package) = build(&sdk, &app, abi, args.inspect)?;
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
            // A TV's.
            "-c",
            "android.intent.category.LEANBACK_LAUNCHER",
            "1",
        ];
        said(sdk.adb().args(open))?;
        if args.inspect {
            // This computer's port leads to the phone's own, over the cable.
            said(sdk.adb().args(["forward", INSPECT, INSPECT]))?;
            println!("look into it with `ruin inspect 127.0.0.1:7878`");
        }
    }
    Ok(())
}

/// Where the Android SDK is: where it says, where Android Studio puts it, or in the folder for SDKs.
pub(crate) fn root(sdks: Option<&Path>) -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let studio = match std::env::consts::OS {
        "windows" => env("LOCALAPPDATA").map(|d| d.join("Android").join("Sdk")),
        "macos" => env("HOME").map(|d| d.join("Library").join("Android").join("sdk")),
        _ => env("HOME").map(|d| d.join("Android").join("Sdk")),
    };
    let ours = sdks.map(|d| d.join("android-sdk"));
    [env("ANDROID_HOME"), env("ANDROID_SDK_ROOT"), studio, ours]
        .into_iter()
        .flatten()
        .find(|d| d.is_dir())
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
        let sdks = crate::sdks::folder();
        let root = root(sdks.as_deref()).ok_or("no Android SDK: `cargo xtask sdks install android` gets it")?;
        let newest = |part: &str| {
            newest(&root.join(part)).ok_or_else(|| {
                format!(
                    "the Android SDK in {} has no {part}: `cargo xtask sdks install android` adds it",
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
pub(crate) fn newest(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .max_by_key(|p| version(&p.file_name().unwrap_or_default().to_string_lossy()))
}

/// The manifest `xml` with the permission that Android wants of an app that listens, even on the phone alone.
fn listening(xml: &str) -> String {
    const NETWORK: &str = "android.permission.INTERNET";
    if xml.contains(NETWORK) {
        return xml.to_owned();
    }
    let with = format!("<uses-permission android:name=\"{NETWORK}\"/>\n  <application");
    xml.replacen("<application", &with, 1)
}

/// Builds the app in `app` for `abi`, with its feature `inspect` or not, and returns its APK and its package's name.
fn build(sdk: &Sdk, app: &Path, abi: &Abi, inspect: bool) -> Result<(PathBuf, String), String> {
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
        .args(["build", "--lib", "--release", "--target", abi.target])
        .args(inspect.then_some("--features=inspect"))
        .env(format!("CARGO_TARGET_{variable}_LINKER"), &sdk.clang)
        .env(
            format!("CARGO_TARGET_{variable}_RUSTFLAGS"),
            // The NDK's name for 32-bit ARM has an `a` in it that Rust's hasn't.
            format!("-Clink-arg=--target={}{API}", abi.target.replace("armv7-", "armv7a-")),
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
    let manifest = if inspect {
        let listens = out.join("AndroidManifest.xml");
        std::fs::write(&listens, listening(&xml)).map_err(failed)?;
        listens
    } else {
        manifest
    };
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
    // Uncompressed (`-0` with no ending is for every file), on 16 KB pages, so Android runs the library from the APK as
    // it is.
    ran(sdk
        .tool("aapt")
        .current_dir(&out)
        .args(["add", "-0", "", "bare.apk", &inside]))?;
    let aligned = out.join("aligned.apk");
    ran(sdk
        .tool("zipalign")
        .args(["-f", "-P", "16", "4"])
        .arg(&bare)
        .arg(&aligned))?;
    let apk = out.join("app.apk");
    let java = crate::sdks::java().ok_or("no Java: `cargo xtask sdks install java` gets it")?;
    ran(Command::new(java.join("bin").join(program("java")))
        .arg("-jar")
        .arg(sdk.build_tools.join("lib").join("apksigner.jar"))
        .arg("sign")
        .arg("--ks")
        .arg(debug_key(&java)?)
        .args(["--ks-pass", "pass:android", "--out"])
        .arg(&apk)
        .arg(&aligned))?;
    Ok((apk, package.to_owned()))
}

/// The key Android's tools sign apps with while they're being made, which is made here if they never did. It's the same
/// everywhere but for its owner, and its password is no secret: a store takes no app signed with it.
fn debug_key(java: &Path) -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("no home directory")?;
    let dir = Path::new(&home).join(".android");
    let key = dir.join("debug.keystore");
    if !key.is_file() {
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        ran(Command::new(java.join("bin").join(program("keytool")))
            .args(["-genkeypair", "-keystore"])
            .arg(&key)
            .args([
                "-storepass",
                "android",
                "-keypass",
                "android",
                "-alias",
                "androiddebugkey",
            ])
            .args(["-keyalg", "RSA", "-keysize", "2048", "-validity", "10000"])
            .args(["-dname", "CN=Android Debug,O=Android,C=US"]))?;
    }
    Ok(key)
}

/// The quoted value after `name` in `xml`.
fn value<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    xml.split_once(name)?.1.strip_prefix('"')?.split('"').next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_to_build() {
        let parse = |s: &str| parse(s.split_whitespace().map(str::to_owned));
        let all = parse("--run --inspect --abi x86_64 my/app").unwrap();
        assert_eq!((all.run, all.inspect, all.abi.as_deref()), (true, true, Some("x86_64")));
        assert_eq!(all.app, Some("my/app".into()));
        assert!(parse("--abi").is_err());
        assert!(parse("--fast").is_err());
        assert!(parse("one two").is_err());
        assert!(abi("mips").is_err());
    }

    #[test]
    fn the_sample_says_its_package_and_library() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(SAMPLE);
        let xml = std::fs::read_to_string(path.join("AndroidManifest.xml")).unwrap();
        assert_eq!(value(&xml, "package="), Some("labs.azazel.ruin.sample"));
        let (_, rest) = xml.split_once("\"android.app.lib_name\"").unwrap();
        assert_eq!(value(rest, "android:value="), Some("ruin_android"));
        assert!(xml.contains(&format!("minSdkVersion=\"{API}\"")));
        // Only one to be looked into asks for the network.
        assert!(!xml.contains("INTERNET"));
        let listens = listening(&xml);
        assert_eq!(listens.matches("android.permission.INTERNET").count(), 1);
        assert_eq!(listening(&listens), listens);
    }

    /// Without it, a phone unpacks a second copy of the library, though the APK has it uncompressed.
    #[test]
    fn the_samples_run_their_library_from_the_apk() {
        for app in ["android", "car", "wear"] {
            let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples").join(app);
            let xml = std::fs::read_to_string(path.join("AndroidManifest.xml")).unwrap();
            assert_eq!(value(&xml, "android:extractNativeLibs="), Some("false"), "{app}");
        }
    }
}
