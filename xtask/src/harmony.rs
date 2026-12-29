//! `cargo xtask harmony`: builds an app of Ruin's into a HAP, the package HarmonyOS installs, with OpenHarmony's own SDK
//! and nothing of Huawei's, and opens it on a device or emulator.
//!
//! The SDK's pieces are usually run by hvigor, a build tool that's Huawei's and closed. Here they're run one by one: its
//! resource compiler, its compiler of the few pages in ArkTS (`harmony/pages.config.js`), and its packer.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::sdks::{self, exe};
use crate::{ran, said};

/// The sample app, built when no other is named.
const SAMPLE: &str = "examples/harmony";

/// How the SDK's page compiler is run.
const PAGES: &str = include_str!("harmony/pages.config.js");

/// The parts of openharmony-ability a window needs, in its repository, and what they're imported as.
const LIBRARY: [(&str, &str); 7] = [
    ("native_ability", "ability"),
    ("plugins/window", "ability-plugin-window"),
    ("plugins/clipboard", "ability-plugin-clipboard"),
    ("plugins/url", "ability-plugin-url"),
    ("plugins/files", "ability-plugin-files"),
    ("plugins/app-control", "ability-plugin-app-control"),
    ("plugins/permission", "ability-plugin-permission"),
];

/// A kind of processor HarmonyOS runs on: what it calls it, and what Rust and clang do.
#[derive(Debug)]
struct Abi {
    name: &'static str,
    arch: &'static str,
}

const ABIS: [Abi; 2] = [
    Abi {
        name: "arm64-v8a",
        arch: "aarch64",
    },
    Abi {
        name: "x86_64",
        arch: "x86_64",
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
    let app = std::path::absolute(args.app.unwrap_or_else(|| root.join(SAMPLE))).map_err(|e| e.to_string())?;
    let sdk = Sdk::find()?;
    let abi = match (&args.abi, args.run) {
        (Some(name), _) => abi(name)?,
        // The device's own.
        (None, true) => abi(sdk.shell("param get const.product.cpu.abilist")?.trim())?,
        (None, false) => &ABIS[0],
    };
    let built = build(&sdk, &app, abi)?;
    println!("{}", built.hap.display());
    if args.run {
        // It says that it failed in words, and exits as if it hadn't.
        let done = said(sdk.hdc().args(["install", "-r"]).arg(&built.hap))?;
        if !done.contains("successfully") {
            return Err(format!("it wasn't installed: {}", done.trim()));
        }
        let done = sdk.shell(&format!("aa start -b {} -a {}", built.bundle, built.ability))?;
        if !done.contains("successfully") {
            return Err(format!("it wasn't opened: {}", done.trim()));
        }
    }
    Ok(())
}

/// What a build takes from elsewhere.
struct Sdk {
    /// OpenHarmony's SDK, with its `native`, `ets` and `toolchains`.
    root: PathBuf,
    /// openharmony-ability's repository, whose pages in ArkTS give the Rust library its window.
    library: PathBuf,
    java: PathBuf,
}

impl Sdk {
    fn find() -> Result<Sdk, String> {
        let need = |name: &str| sdks::at(name).ok_or("`cargo xtask sdks install harmony` gets what's missing");
        let missing = |what: &'static str| move |how: &str| format!("no {what}: {how}");
        Ok(Sdk {
            root: need("openharmony-sdk").map_err(missing("OpenHarmony SDK"))?,
            library: need("openharmony-ability").map_err(missing("openharmony-ability"))?,
            java: need("java").map_err(missing("Java"))?,
        })
    }

    fn tool(&self, path: &str) -> PathBuf {
        self.root.join(exe(path))
    }

    /// Talks to the device: the one that's connected, or the one HDC names (`127.0.0.1:55555`).
    fn hdc(&self) -> Command {
        let mut hdc = Command::new(self.tool("toolchains/hdc"));
        if let Some(device) = std::env::var_os("HDC").filter(|d| !d.is_empty()) {
            hdc.arg("-t").arg(device);
        }
        hdc
    }

    fn shell(&self, line: &str) -> Result<String, String> {
        said(self.hdc().args(["shell", line]))
    }
}

struct Built {
    hap: PathBuf,
    bundle: String,
    ability: String,
}

fn build(sdk: &Sdk, app: &Path, abi: &Abi) -> Result<Built, String> {
    let manifest = app.join("module.json");
    let module = read(&manifest)?;
    let cargo = read(&app.join("Cargo.toml"))?;
    let (_, package) = cargo.split_once("[package]").ok_or("Cargo.toml has no [package]")?;
    let library = package
        .split_once("name = \"")
        .and_then(|(_, rest)| rest.split('"').next())
        .ok_or("Cargo.toml doesn't name the package")?;
    let library = format!("lib{}.so", library.replace('-', "_"));
    let bundle = value(&module, "bundleName").ok_or("module.json has no bundleName")?;
    let ability = value(&module, "mainElement").ok_or("module.json has no mainElement")?;

    let target = compile(sdk, app, abi)?;
    let out = target.join("hap").join(abi.name);
    let failed = |e: std::io::Error| format!("{}: {e}", out.display());
    _ = std::fs::remove_dir_all(&out);
    let main = out.join("project/entry/src/main");
    std::fs::create_dir_all(&main).map_err(failed)?;

    // The app's own pages, and the library's among them.
    copy(&app.join("ets"), &main.join("ets")).map_err(failed)?;
    copy(&app.join("resources"), &main.join("resources")).map_err(failed)?;
    add_library(&sdk.library, &main.join("ets")).map_err(failed)?;

    let resources = out.join("res");
    std::fs::create_dir_all(&resources).map_err(failed)?;
    // Each `-i` is a folder that has a folder `resources`.
    ran(Command::new(sdk.tool("toolchains/restool"))
        .arg("-i")
        .arg(&main)
        .arg("-i")
        .arg(sdk.library.join("native_ability/src/main"))
        .arg("-j")
        .arg(&manifest)
        .args(["-p", bundle, "-f", "-o"])
        .arg(&resources)
        .arg("-r")
        .arg(out.join("ResourceTable.txt")))?;
    pages(sdk, &out, &main)?;

    let libraries = out.join("libs").join(abi.name);
    std::fs::create_dir_all(&libraries).map_err(failed)?;
    ran(Command::new(sdk.tool("native/llvm/bin/llvm-strip"))
        .args(["--strip-all", "-o"])
        .arg(libraries.join(&library))
        .arg(target.join(rust(abi)).join("release").join(&library)))?;
    let runtime = "libc++_shared.so";
    let from = format!("native/llvm/lib/{}-linux-ohos/{runtime}", abi.arch);
    std::fs::copy(sdk.root.join(from), libraries.join(runtime)).map_err(failed)?;

    let info = out.join("pack.info");
    std::fs::write(&info, pack_info(&module)?).map_err(failed)?;
    let hap = out.join("app.hap");
    ran(Command::new(sdk.java.join("bin").join(exe("java")))
        .arg("-jar")
        .arg(sdk.root.join("toolchains/lib/app_packing_tool.jar"))
        .args(["--mode", "hap", "--force", "true", "--json-path"])
        .arg(resources.join("module.json"))
        .arg("--resources-path")
        .arg(resources.join("resources"))
        .arg("--index-path")
        .arg(resources.join("resources.index"))
        .arg("--ets-path")
        .arg(out.join("pages/ets"))
        .arg("--lib-path")
        .arg(out.join("libs"))
        .arg("--pack-info-path")
        .arg(&info)
        .arg("--out-path")
        .arg(&hap))?;
    Ok(Built {
        hap,
        bundle: bundle.to_owned(),
        ability: ability.to_owned(),
    })
}

fn rust(abi: &Abi) -> String {
    format!("{}-unknown-linux-ohos", abi.arch)
}

/// Has cargo build the app's library, and returns the folder that it builds in.
fn compile(sdk: &Sdk, app: &Path, abi: &Abi) -> Result<PathBuf, String> {
    let (target, clang) = (rust(abi), sdk.tool("native/llvm/bin/clang"));
    let (small, large) = (target.replace('-', "_"), target.replace('-', "_").to_uppercase());
    // Paths in flags are cut at spaces, but for those cargo keeps apart with this.
    let flags = |to: &str| {
        let sysroot = sdk.root.join("native/sysroot");
        [
            format!("{to}--target={}-linux-ohos", abi.arch),
            format!("{to}--sysroot={}", sysroot.display()),
        ]
    };
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    ran(Command::new(cargo)
        .current_dir(app)
        .args(["build", "--release", "--target", &target])
        .env("OHOS_NDK_HOME", &sdk.root)
        .env(format!("CARGO_TARGET_{large}_LINKER"), &clang)
        .env("CARGO_ENCODED_RUSTFLAGS", flags("-Clink-arg=").join("\u{1f}"))
        .env(format!("CC_{small}"), &clang)
        .env(format!("AR_{small}"), sdk.tool("native/llvm/bin/llvm-ar"))
        .env(format!("CFLAGS_{small}"), flags("").join(" ")))?;
    Ok(std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| app.join("target"), PathBuf::from))
}

/// Puts openharmony-ability's pages in `ets`, beside the app's own, as `ohos_rs`: the compiler knows no packages without
/// hvigor, so each import of one becomes the path to it.
fn add_library(library: &Path, ets: &Path) -> std::io::Result<()> {
    let ours = ets.join("ohos_rs");
    for (from, name) in LIBRARY {
        let (from, to) = (library.join(from), ours.join(name));
        copy(&from.join("src/main/ets"), &to)?;
        let index = std::fs::read_to_string(from.join("index.ets"))?;
        std::fs::write(to.join("index.ets"), index.replace("./src/main/ets/", "./"))?;
    }
    // Only Huawei's SDK has this kit. The library asks the device whether it does before it uses it.
    let files = ours.join("ability-plugin-files/FilesPlugin.ets");
    let text = std::fs::read_to_string(&files)?;
    let kit = "import { fileManagerService } from \"@kit.FileManagerServiceKit\";";
    let without = "const fileManagerService: ESObject = undefined;\nconst FILE_MANAGER_SERVICE_SYSCAP";
    let text = text
        .replace(kit, "")
        .replacen("const FILE_MANAGER_SERVICE_SYSCAP", without, 1);
    std::fs::write(&files, text)?;
    each_file(ets, &mut |file, depth| {
        let text = std::fs::read_to_string(file)?;
        std::fs::write(file, with_paths(&text, depth))
    })
}

/// `text`, of a file `depth` folders down in `ets`, with the paths of what it imports from openharmony-ability.
fn with_paths(text: &str, depth: usize) -> String {
    const PACKAGE: &str = "\"@ohos-rs/";
    let up = if depth == 0 {
        "./".to_owned()
    } else {
        "../".repeat(depth)
    };
    let mut parts = text.split(PACKAGE);
    let mut to = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (name, rest) = part.split_once('"').unwrap_or((part, ""));
        to += &format!("\"{up}ohos_rs/{name}/index\"{rest}");
    }
    to
}

/// Calls `then` with each file in `dir`, and how many folders down it is.
fn each_file(dir: &Path, then: &mut impl FnMut(&Path, usize) -> std::io::Result<()>) -> std::io::Result<()> {
    fn go(dir: &Path, depth: usize, then: &mut impl FnMut(&Path, usize) -> std::io::Result<()>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            match path.is_dir() {
                true => go(&path, depth + 1, then)?,
                false => then(&path, depth)?,
            }
        }
        Ok(())
    }
    go(dir, 0, then)
}

fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let path = entry?.path();
        let to = to.join(path.file_name().unwrap_or_default());
        match path.is_dir() {
            true => copy(&path, &to)?,
            false => _ = std::fs::copy(&path, &to)?,
        }
    }
    Ok(())
}

/// Compiles the pages in `main` to `out/pages/ets/modules.abc`.
fn pages(sdk: &Sdk, out: &Path, main: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", out.display());
    let (to, cache) = (out.join("pages"), out.join("cache"));
    std::fs::create_dir_all(&to).map_err(failed)?;
    std::fs::create_dir_all(&cache).map_err(failed)?;
    let config = out.join("pages.config.js");
    std::fs::write(&config, PAGES).map_err(failed)?;
    // What hvigor tells the compiler.
    let project = out.join("project");
    let json = |path: &Path| format!("\"{}\"", path.display().to_string().replace('\\', "\\\\"));
    let told = out.join("loader.json");
    let text = format!(
        "{{\"modulePathMap\":{{\"entry\":{}}},\"compileMode\":\"esmodule\",\"projectRootPath\":{},\
         \"nodeModulesPath\":{},\"packageManagerType\":\"ohpm\",\"pandaMode\":\"es2abc\",\"harNameOhmMap\":{{}},\
         \"hspNameOhmMap\":{{}},\"isOhosTest\":false,\"apPath\":\"\",\"anBuildMode\":\"type\",\"moduleName\":\"entry\"}}",
        json(&project.join("entry")),
        json(&project),
        json(&out.join("node_modules")),
    );
    std::fs::write(&told, text).map_err(failed)?;
    let resources = out.join("res");
    let module = read(&resources.join("module.json"))?;
    let api = value(&module, "minAPIVersion").unwrap_or("26");
    let version = value(&module, "compileSdkVersion").ok_or("module.json has no compileSdkVersion")?;
    let loader = sdk.root.join("ets/build-tools/ets-loader");
    ran(Command::new("node")
        .current_dir(&loader)
        .arg(loader.join("node_modules/webpack-cli/bin/cli.js"))
        .arg("--config")
        .arg(&config)
        // In this order: the compiler goes by their places.
        .args(["--env", "buildMode=release", "--env", "compilerType=ark"])
        .args(["--env", "sourceMap=none", "--node-env", "production"])
        .env("aceModuleRoot", main.join("ets"))
        .env("aceModuleBuild", to.join("ets"))
        .env("aceModuleJsonPath", resources.join("module.json"))
        .env("aceProfilePath", resources.join("resources/base/profile"))
        .env("cachePath", &cache)
        .env("aceBuildJson", &told)
        .env("appResource", out.join("ResourceTable.txt"))
        .env("compileMode", "esmodule")
        .env("runtimeOS", "OpenHarmony")
        .env("sdkInfo", format!("false:{api}:{version}:Beta1"))
        .env("bundleType", "app")
        .env("hashProjectPath", "")
        .env("ETS_LOADER", &loader))?;
    // It may say what's wrong and exit as if nothing were.
    match to.join("ets/modules.abc").is_file() {
        true => Ok(()),
        false => Err("the pages in ets weren't compiled: what's wrong is said above".to_owned()),
    }
}

/// What a store or launcher reads of a package without opening the rest: module.json, in other words.
fn pack_info(module: &str) -> Result<String, String> {
    let of = |name: &str| value(module, name).ok_or_else(|| format!("module.json has no {name}"));
    let devices = module
        .split_once("\"deviceTypes\":")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| format!("{}]", list.trim()))
        .ok_or("module.json has no deviceTypes")?;
    let (bundle, ability, label) = (of("bundleName")?, of("mainElement")?, of("label")?);
    let (code, name) = (of("versionCode")?, of("versionName")?);
    let (least, target, kind) = (of("minAPIVersion")?, of("targetAPIVersion")?, of("apiReleaseType")?);
    Ok(format!(
        r#"{{"summary":{{"app":{{"bundleName":"{bundle}","bundleType":"app","version":{{"code":{code},"name":"{name}"}}}},
"modules":[{{"mainAbility":"{ability}","deviceType":{devices},"abilities":[{{"name":"{ability}","label":"{label}"}}],
"distro":{{"deliveryWithInstall":true,"installationFree":false,"moduleName":"entry","moduleType":"entry"}},
"apiVersion":{{"compatible":{least},"target":{target},"releaseType":"{kind}"}}}}]}},
"packages":[{{"deviceType":{devices},"deliveryWithInstall":true,"moduleType":"entry","name":"entry-default"}}]}}
"#
    ))
}

fn read(file: &Path) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("can't read {}: {e}", file.display()))
}

/// The first value called `name` in `json`: a string's text, or a number as it's written.
fn value<'a>(json: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = json.split_once(&format!("\"{name}\""))?;
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    match rest.strip_prefix('"') {
        Some(text) => text.split('"').next(),
        None => rest.split([',', '}', '\n']).next().map(str::trim),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(file: &str) -> String {
        read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(SAMPLE).join(file)).unwrap()
    }

    #[test]
    fn reads_what_to_build() {
        let parse = |s: &str| parse(s.split_whitespace().map(str::to_owned));
        let all = parse("--run --abi x86_64 my/app").unwrap();
        assert_eq!((all.run, all.abi.as_deref()), (true, Some("x86_64")));
        assert_eq!(all.app, Some("my/app".into()));
        assert!(parse("--abi").is_err());
        assert!(parse("--fast").is_err());
        assert!(parse("one two").is_err());
        assert!(abi("armeabi-v7a").is_err());
    }

    #[test]
    fn a_package_says_what_the_samples_module_does() {
        let info = pack_info(&sample("module.json")).unwrap();
        for part in [
            r#""bundleName":"dev.ruin.market""#,
            r#""version":{"code":1,"name":"1.0.0"}"#,
            r#""deviceType":["default", "tablet"],"#,
            r#""label":"$string:app_name""#,
            r#""compatible":26,"#,
        ] {
            assert!(info.contains(part), "{part} isn't in {info}");
        }
        assert_eq!(info.matches('{').count(), info.matches('}').count());
    }

    /// The app is compiled for the SDK that's installed for it.
    #[test]
    fn the_sample_is_for_the_sdk_in_the_list() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let sdk = sdks::wanted("openharmony-sdk", root).unwrap();
        assert_eq!(value(&sample("module.json"), "compileSdkVersion"), Some(&*sdk));
    }

    #[test]
    fn packages_become_paths() {
        let line = "import { A } from \"@ohos-rs/ability\";\nimport b from \"./b\";";
        assert_eq!(
            with_paths(line, 0),
            "import { A } from \"./ohos_rs/ability/index\";\nimport b from \"./b\";"
        );
        assert!(with_paths(line, 2).starts_with("import { A } from \"../../ohos_rs/ability/index\";"));
        // All that the sample imports of the library is copied.
        let ability = sample("ets/entryability/EntryAbility.ets");
        for part in ability.split("\"@ohos-rs/").skip(1) {
            let name = part.split('"').next().unwrap();
            assert!(LIBRARY.iter().any(|(_, n)| *n == name), "{name}");
        }
    }
}
