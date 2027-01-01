//! `cargo xtask kit` and `cargo xtask package`: Ruin's C API for a program that builds without Rust, in two parts. The kit
//! is what's public and the same everywhere: the header, the shaders, CMake rules and samples. A package is the library
//! compiled for one platform, by whoever has the tools for it, with a manifest that the kit's rules check before anything
//! links (docs/consoles.md has the format).

use std::path::{Component, Path, PathBuf};
use std::process::Command;

use crate::{get, ran, said};

pub(crate) const HELP: &str = "  kit [--to DIR]
      Puts together what a C++ game or engine needs to use Ruin without Rust or this repository: the header, the
      shaders, CMake rules, samples and an Unreal project, in target/ruin-kit-VERSION when no DIR is given. It has no library:
      a package has that.

  package [--features LIST] [--to DIR]
  package --library FILE --platform NAME --configuration NAME [--system-library NAME]... [--link-option OPTION]...
          [--to DIR]
      Makes the package that goes with the kit: the static library, and a manifest of what it is. The first form builds
      the library for this computer. The second takes one that's already built, such as a licensed studio's for a
      console: NAME is what the program that links it will ask for. What it was built with is read from the library.
        --features LIST        features to build with, with commas: emoji, math, screen, settings, threads and
                               word-breaks (none when not given)
        --system-library NAME  a system library that programs have to link too
        --link-option OPTION   an option that their linker needs

";

/// What the kit has, and where each is in the repository.
const FILES: &[(&str, &str)] = &[
    ("README.md", "crates/ruin-capi/kit/README.md"),
    ("LICENSE", "LICENSE"),
    ("Notices.md", "Notices.md"),
    ("cmake/RuinPackage.cmake", "crates/ruin-capi/kit/RuinPackage.cmake"),
    ("include/ruin.h", "crates/ruin-capi/include/ruin.h"),
    ("include/ruin.abi.json", "crates/ruin-capi/include/ruin.abi.json"),
    (BY_NAME, "crates/ruin-capi/include/ruin_by_name.hpp"),
    ("include/ruin_element.hpp", "crates/ruin-capi/include/ruin_element.hpp"),
    ("samples/CMakeLists.txt", "crates/ruin-capi/kit/CMakeLists.txt"),
    ("samples/first.c", "examples/c/first.c"),
    ("samples/first_files.h", "examples/c/first_files.h"),
    ("samples/jobs.c", "examples/c/jobs.c"),
    ("samples/main.c", "examples/c/main.c"),
    ("samples/menu.cpp", "examples/c/menu.cpp"),
    ("samples/backend.h", "examples/c/backend.h"),
    ("samples/by_name.cpp", "examples/c/by_name.cpp"),
    ("samples/element.cpp", "examples/c/element.cpp"),
];

/// Finds a page's values in the classes of an engine in C++.
const BY_NAME: &str = "include/ruin_by_name.hpp";

/// The Unreal project in the kit, and where each file is in the repository.
const UNREAL: &str = "crates/ruin-capi/kit/unreal/";
const UNREAL_FILES: &[&str] = &[
    ".gitignore",
    "Config/DefaultEngine.ini",
    "Config/DefaultGame.ini",
    "Plugins/RuinKit/RuinKit.uplugin",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinCoreFrame.cpp",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinCoreFrame.h",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinKeys.cpp",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinKeys.h",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinKitModule.cpp",
    "Plugins/RuinKit/Source/RuinKit/Private/RuinPage.cpp",
    "Plugins/RuinKit/Source/RuinKit/Private/SRuinPage.cpp",
    "Plugins/RuinKit/Source/RuinKit/Public/RuinPage.h",
    "Plugins/RuinKit/Source/RuinKit/Public/SRuinPage.h",
    "Plugins/RuinKit/Source/RuinKit/RuinKit.Build.cs",
    "RuinKitSample.uproject",
    "Source/RuinKitSample.Target.cs",
    "Source/RuinKitSample/Private/RuinKitSample.cpp",
    "Source/RuinKitSample/Private/RuinKitSelftest.cpp",
    "Source/RuinKitSample/Private/RuinMenu.cpp",
    "Source/RuinKitSample/Private/RuinMenu.h",
    "Source/RuinKitSample/Private/RuinShop.h",
    "Source/RuinKitSample/RuinKitSample.Build.cs",
    "Source/RuinKitSampleEditor.Target.cs",
];

/// What its plugin has from the one that's written in Rust: the renderer, which is C++ in both.
const RENDERER: &str = "examples/unreal/Plugins/RuinUnreal/";
const RENDERER_FILES: &[&str] = &[
    "Shaders/Private/RuinFx.usf",
    "Shaders/Private/RuinPaint.usf",
    "Shaders/Private/RuinView3D.usf",
    "Source/RuinRender/Private/RuinEffects.cpp",
    "Source/RuinRender/Private/RuinEffects.h",
    "Source/RuinRender/Private/RuinRenderModule.cpp",
    "Source/RuinRender/Private/RuinRenderer.cpp",
    "Source/RuinRender/Private/RuinShaders.h",
    "Source/RuinRender/Private/RuinViews.cpp",
    "Source/RuinRender/Private/RuinViews.h",
    "Source/RuinRender/Public/RuinCanvas.h",
    "Source/RuinRender/Public/RuinRenderer.h",
    "Source/RuinRender/RuinRender.Build.cs",
];

/// What Unreal's reflection says to `BY_NAME`, which both plugins ask.
const REFLECTION: (&str, &str) = (
    "Source/RuinKit/Private/RuinByName.h",
    "examples/unreal/Plugins/RuinUnreal/Source/RuinUnreal/Private/RuinByName.h",
);

/// The shaders it includes, by the names Unreal compiles.
const UNREAL_MATH: &[(&str, &str)] = &[
    ("RuinPaintMath.ush", "shaders/ruin_paint.hlsl"),
    ("RuinWorldMath.ush", "shaders/ruin_world.hlsl"),
    ("RuinFxMath.ush", "shaders/ruin_fx.hlsl"),
    ("RuinView3DMath.ush", "shaders/ruin_view3d.hlsl"),
];

/// The shaders, and the function of the library that returns the same text.
const SHADERS: &[(&str, &str)] = &[
    ("shaders/ruin_paint.hlsl", "ruin_shader_hlsl"),
    ("shaders/ruin_paint_bindings.hlsl", "ruin_shader_hlsl_bindings"),
    ("shaders/ruin_world.hlsl", "ruin_world_shader_hlsl"),
    ("shaders/ruin_fx.hlsl", "ruin_fx_shader_hlsl"),
    ("shaders/ruin_fx_bindings.hlsl", "ruin_fx_shader_hlsl_bindings"),
    ("shaders/ruin_view3d.hlsl", "ruin_view3d_shader_hlsl"),
];

/// The manifests' format. A kit reads only its own: raise it when they change.
const FORMAT: u32 = 1;

/// The features to build a package with. The C API's others are for development.
const FEATURES: [&str; 6] = ["emoji", "math", "screen", "settings", "threads", "word-breaks"];

/// The features that `api` in ruin-capi's Cargo.toml stands for: a kit's header declares the functions of all of them.
const API: [&str; 7] = ["bind", "components", "gpu", "im", "jpeg", "lottie", "views3d"];

#[derive(Debug, Default, PartialEq)]
struct Args {
    library: Option<PathBuf>,
    platform: Option<String>,
    configuration: Option<String>,
    features: Vec<String>,
    system_libraries: Vec<String>,
    link_options: Vec<String>,
    to: Option<PathBuf>,
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut to = Args::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--library" => to.library = Some(value()?.into()),
            "--platform" => to.platform = Some(value()?),
            "--configuration" => to.configuration = Some(value()?),
            "--features" => {
                let list = value()?;
                to.features = list.split(',').filter(|f| !f.is_empty()).map(str::to_owned).collect();
            }
            "--system-library" => to.system_libraries.push(value()?),
            "--link-option" => to.link_options.push(value()?),
            "--to" => to.to = Some(value()?.into()),
            _ => return Err(format!("no option {arg}\n\n{HELP}")),
        }
    }
    if to.library.is_some() && !to.features.is_empty() {
        return Err("--library has the features it was built with: leave out --features".into());
    }
    if let Some(f) = to.features.iter().find(|f| !FEATURES.contains(&f.as_str())) {
        return Err(format!("a package has no feature {f}, only {}", FEATURES.join(", ")));
    }
    to.features.sort();
    to.features.dedup();
    if to.library.is_some() {
        if to.platform.is_none() || to.configuration.is_none() {
            return Err(
                "--library needs --platform and --configuration: what it was built for can't be read from it".into(),
            );
        }
    } else if to.platform.is_some()
        || to.configuration.is_some()
        || !to.system_libraries.is_empty()
        || !to.link_options.is_empty()
    {
        return Err(
            "without --library, the package is this computer's: only a library that's given can be another's".into(),
        );
    }
    Ok(to)
}

pub(crate) fn kit(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let to = match (args.next().as_deref(), args.next(), args.next()) {
        (None, ..) => None,
        (Some("--to"), Some(dir), None) => Some(PathBuf::from(dir)),
        _ => return Err(format!("kit takes --to DIR and nothing else\n\n{HELP}")),
    };
    let root = root()?;
    let is = Interface::of(&root)?;
    let to = to.unwrap_or_else(|| root.join(format!("target/ruin-kit-{}", is.ruin)));
    fresh(&to)?;
    for (name, from) in FILES {
        write(&to.join(name), text(&root.join(from))?.as_bytes())?;
    }
    for (name, _) in SHADERS {
        write(&to.join(name), text(&shader(&root, name))?.as_bytes())?;
    }
    let check = check_header(&root)?;
    write(&to.join("include/ruin_kit.h"), check.as_bytes())?;
    let mut json = Json::default();
    is.write(&mut json);
    let json = json.done();
    write(&to.join("ruin-kit.json"), json.as_bytes())?;

    // Whole by itself, as a studio copies the project or its plugin into its own.
    let unreal = to.join("unreal");
    for name in UNREAL_FILES {
        write(&unreal.join(name), text(&root.join(UNREAL).join(name))?.as_bytes())?;
    }
    let plugin = unreal.join("Plugins/RuinKit");
    for name in RENDERER_FILES {
        write(&plugin.join(name), text(&root.join(RENDERER).join(name))?.as_bytes())?;
    }
    let (name, from) = REFLECTION;
    write(&plugin.join(name), text(&root.join(from))?.as_bytes())?;
    for (name, from) in UNREAL_MATH {
        write(
            &plugin.join("Shaders/Private").join(name),
            text(&shader(&root, from))?.as_bytes(),
        )?;
    }
    for name in ["LICENSE", "Notices.md"] {
        write(&plugin.join(name), text(&root.join(name))?.as_bytes())?;
    }
    let header = text(&root.join("crates/ruin-capi/include/ruin.h"))?;
    write(&plugin.join("Kit/include/ruin.h"), header.as_bytes())?;
    write(&plugin.join("Kit/include/ruin_kit.h"), check.as_bytes())?;
    let by_name = text(&root.join("crates/ruin-capi").join(BY_NAME))?;
    write(&plugin.join("Kit").join(BY_NAME), by_name.as_bytes())?;
    write(&plugin.join("Kit/ruin-kit.json"), json.as_bytes())?;
    println!("{}", to.display());
    Ok(())
}

pub(crate) fn package(args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut args = parse(args)?;
    let root = root()?;
    let is = Interface::of(&root)?;
    let library = match args.library.take() {
        Some(library) => library,
        None => {
            args.platform = Some(format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH));
            args.configuration = Some("release".into());
            build(&root, &mut args)?
        }
    };
    let (platform, configuration) = (
        args.platform.unwrap_or_default(),
        args.configuration.unwrap_or_default(),
    );
    for name in [&platform, &configuration] {
        plain(name)?;
    }
    let bytes = std::fs::read(&library).map_err(|e| format!("{}: {e}", library.display()))?;
    if !bytes.starts_with(b"!<arch>\n") {
        return Err(format!("{} isn't a static library", library.display()));
    }
    let built = Built::read(&bytes).ok_or_else(|| {
        format!(
            "{} isn't a Ruin library that says what it was built as: it has no `ruin-build` in it",
            library.display()
        )
    })?;
    if built.version != is.ruin {
        return Err(format!(
            "{} is Ruin {}, and this repository {}: make the package where the library was built",
            library.display(),
            built.version,
            is.ruin
        ));
    }
    if built.panic != "unwind" {
        return Err(format!(
            "{} was built with panic = \"{}\", which would end the game where \"unwind\" fails one call",
            library.display(),
            built.panic
        ));
    }
    let missing: Vec<_> = API
        .into_iter()
        .filter(|f| !built.features.iter().any(|b| b == f))
        .collect();
    if !missing.is_empty() {
        return Err(format!(
            "{} was built without {}, whose functions the kit's header declares: build it with --features api",
            library.display(),
            missing.join(", ")
        ));
    }
    let to = args
        .to
        .unwrap_or_else(|| root.join(format!("target/ruin-package-{}-{platform}-{configuration}", is.ruin)));
    // Before the folder is emptied, in case the library is in it.
    let file = library
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("the library has no name")?;
    fresh(&to)?;
    let inside = format!("lib/{file}");
    write(&to.join(&inside), &bytes)?;
    write(&to.join("LICENSE"), text(&root.join("LICENSE"))?.as_bytes())?;
    write(&to.join("Notices.md"), text(&root.join("Notices.md"))?.as_bytes())?;
    if built.features.iter().any(|f| f == "emoji") {
        // The font in it asks for its license wherever it goes.
        let license = text(&root.join("crates/ruin-emoji/OFL.txt"))?;
        write(&to.join("NotoColorEmoji-OFL.txt"), license.as_bytes())?;
    }

    let mut json = Json::default();
    is.write(&mut json);
    json.text("platform", &platform);
    json.text("configuration", &configuration);
    json.text("library", &inside);
    json.text("library_sha256", &get::checksum(&to.join(&inside), 64)?);
    json.list("system_libraries", &args.system_libraries);
    json.list("link_options", &args.link_options);
    json.text("target", &built.target);
    json.list("features", &built.features);
    json.text("panic", &built.panic);
    write(&to.join("ruin-package.json"), json.done().as_bytes())?;
    println!("{}", to.display());
    Ok(())
}

/// The lean static library for this computer, and what rustc says that programs link beside it.
fn build(root: &Path, args: &mut Args) -> Result<PathBuf, String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    // A folder of its own, as the usual one can have a dynamic library beside it that a linker would rather take.
    let target = root.join("target/package");
    let needs = target.join("native-static-libs.txt");
    let features: Vec<_> = ["api"]
        .into_iter()
        .chain(args.features.iter().map(String::as_str))
        .collect();
    let mut cmd = Command::new(cargo);
    cmd.args([
        "rustc",
        "--locked",
        "-p",
        "ruin-capi",
        "--release",
        "--no-default-features",
    ])
    .args(["--crate-type", "staticlib", "--features", &features.join(",")])
    .arg("--target-dir")
    .arg(&target)
    .arg("--")
    .arg(format!("--print=native-static-libs={}", needs.display()))
    .current_dir(root);
    ran(&mut cmd)?;
    let needs = std::fs::read_to_string(&needs).map_err(|e| format!("{}: {e}", needs.display()))?;
    (args.system_libraries, args.link_options) = native(&needs);
    let name = if cfg!(target_env = "msvc") {
        "ruin_capi.lib"
    } else {
        "libruin_capi.a"
    };
    Ok(target.join("release").join(name))
}

/// The libraries and the other options in what `--print native-static-libs` says, each once.
fn native(said: &str) -> (Vec<String>, Vec<String>) {
    let (mut libraries, mut options) = (Vec::new(), Vec::new());
    let mut words = said.split_whitespace();
    while let Some(word) = words.next() {
        let (list, word) = if word == "-framework" {
            (
                &mut libraries,
                format!("-framework {}", words.next().unwrap_or_default()),
            )
        } else if let Some(name) = word.strip_prefix("-l") {
            (&mut libraries, name.to_owned())
        } else if word.starts_with(['-', '/']) {
            (&mut options, word.to_owned())
        } else {
            (&mut libraries, word.to_owned())
        };
        if !list.contains(&word) {
            list.push(word);
        }
    }
    (libraries, options)
}

/// What a kit and a package have to agree on: the version, the C API, and the files made from this checkout.
struct Interface {
    ruin: String,
    abi: u32,
    /// The commit, for people. Nothing compares it.
    commit: String,
    /// Each file of the kit's that has to be the library's own, and its SHA-256.
    files: Vec<(&'static str, String)>,
}

impl Interface {
    fn of(root: &Path) -> Result<Interface, String> {
        let header = text(&root.join("crates/ruin-capi/include/ruin.h"))?;
        let abi = header
            .lines()
            .find_map(|l| {
                l.strip_prefix("#define RUIN_ABI_VERSION ")?
                    .trim_end_matches('u')
                    .parse()
                    .ok()
            })
            .ok_or("ruin.h has no RUIN_ABI_VERSION")?;
        let mut files = vec![("include/ruin.h", sha256(root, &header)?)];
        for (name, _) in SHADERS {
            files.push((name, sha256(root, &text(&shader(root, name))?)?));
        }
        let git = |args: &[&str]| said(Command::new("git").args(args).current_dir(root)).unwrap_or_default();
        let mut commit = git(&["rev-parse", "HEAD"]).trim().to_owned();
        if !git(&["status", "--porcelain", "--untracked-files=no"]).is_empty() {
            commit.push_str(" with changes");
        }
        Ok(Interface {
            ruin: env!("CARGO_PKG_VERSION").to_owned(),
            abi,
            commit,
            files,
        })
    }

    fn write(&self, to: &mut Json) {
        to.number("format", FORMAT);
        to.text("ruin", &self.ruin);
        to.number("abi", self.abi);
        to.text("commit", &self.commit);
        let mut files = Json::default();
        for (name, sum) in &self.files {
            files.text(name, sum);
        }
        to.0.push(("interface".into(), files.object("  ")));
    }
}

/// `ruin_kit.h`: the check that a program makes as it starts, which a manifest can't make for it.
fn check_header(root: &Path) -> Result<String, String> {
    let mut checks = String::new();
    for (name, function) in SHADERS {
        let text = text(&shader(root, name))?;
        checks += &format!(
            "    if (ruin_kit_hash({function}()) != 0x{:016x}u) {{\n        return \"the library's {} isn't the kit's\";\n    }}\n",
            hash(text.as_bytes()),
            name.trim_start_matches("shaders/"),
        );
    }
    Ok(text(&root.join("crates/ruin-capi/kit/ruin_kit.h"))?.replace("    /* the shaders */\n", &checks))
}

/// FNV-1a, as `ruin_kit.h` has it.
fn hash(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3)
    })
}

fn shader(root: &Path, name: &str) -> PathBuf {
    root.join("crates/ruin-capi").join(name)
}

fn root() -> Result<PathBuf, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent();
    Ok(root.ok_or("xtask isn't in a workspace")?.to_owned())
}

/// A text file with LF alone, as every checkout's checksums need it.
fn text(file: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(text.replace("\r\n", "\n"))
}

fn sha256(root: &Path, text: &str) -> Result<String, String> {
    let file = root.join(format!("target/ruin-kit-{}.sum", std::process::id()));
    write(&file, text.as_bytes())?;
    let sum = get::checksum(&file, 64);
    _ = std::fs::remove_file(&file);
    sum
}

fn write(file: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", file.display());
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(failed)?;
    }
    std::fs::write(file, bytes).map_err(failed)
}

/// Makes the folder `to`, empty. One that has something else in it than a kit or a package is left alone.
fn fresh(to: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    let ours = ["ruin-kit.json", "ruin-package.json"]
        .iter()
        .any(|f| to.join(f).is_file());
    let empty = std::fs::read_dir(to).map_or(true, |mut d| d.next().is_none());
    if !ours && !empty {
        return Err(format!("{} has other files in it: name a new folder", to.display()));
    }
    if ours {
        std::fs::remove_dir_all(to).map_err(failed)?;
    }
    std::fs::create_dir_all(to).map_err(failed)
}

/// A name that's part of a folder's name too.
fn plain(name: &str) -> Result<(), String> {
    let one = Path::new(name).components().eq([Component::Normal(name.as_ref())]);
    let known = name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    if one && known {
        return Ok(());
    }
    Err(format!("{name:?} has to be letters, digits, '-', '_' and '.'"))
}

/// What a library says it was built as (`ruin_build` in the C API), read from its file: it may be for a machine that this
/// one can't run.
#[derive(Debug, Default, PartialEq)]
struct Built {
    version: String,
    target: String,
    panic: String,
    features: Vec<String>,
}

impl Built {
    fn read(library: &[u8]) -> Option<Built> {
        const START: &[u8] = b"ruin-build version=";
        let at = library.windows(START.len()).position(|w| w == START)?;
        let said = library[at..].split(|b| *b == 0).next()?;
        let mut built = Built::default();
        for word in std::str::from_utf8(said).ok()?.split(' ').skip(1) {
            let (name, value) = word.split_once('=')?;
            match name {
                "version" => built.version = value.into(),
                "target" => built.target = value.into(),
                "panic" => built.panic = value.into(),
                "feature" => built.features.push(value.into()),
                // Something newer says more.
                _ => {}
            }
        }
        Some(built)
    }
}

/// An object to write as JSON: each name, and its value as JSON.
#[derive(Default)]
struct Json(Vec<(String, String)>);

impl Json {
    fn text(&mut self, name: &str, value: &str) {
        self.0.push((name.into(), quoted(value)));
    }

    fn number(&mut self, name: &str, value: u32) {
        self.0.push((name.into(), value.to_string()));
    }

    fn list(&mut self, name: &str, values: &[String]) {
        let values: Vec<_> = values.iter().map(|v| quoted(v)).collect();
        self.0.push((name.into(), format!("[{}]", values.join(", "))));
    }

    fn object(&self, indent: &str) -> String {
        let lines: Vec<_> = self
            .0
            .iter()
            .map(|(name, value)| format!("{indent}  {}: {value}", quoted(name)))
            .collect();
        format!("{{\n{}\n{indent}}}", lines.join(",\n"))
    }

    fn done(&self) -> String {
        self.object("") + "\n"
    }
}

fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c < ' ' => out += &format!("\\u{:04x}", u32::from(c)),
            c => out.push(c),
        }
    }
    out + "\""
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(line: &str) -> Result<Args, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn a_desktop_build_cant_be_called_something_else() {
        assert!(args("--platform somewhere").is_err());
        assert!(args("--system-library m").is_err());
        assert!(args("--library ruin.lib").unwrap_err().contains("--platform"));
        let a = args("--library ruin.a --platform a --configuration b --system-library m").unwrap();
        assert_eq!(a.system_libraries, ["m"]);
        assert_eq!(args("--features threads,math").unwrap().features, ["math", "threads"]);
        assert!(args("--features inspector").is_err());
        assert!(args("--library ruin.a --platform a --configuration b --features math").is_err());
    }

    #[test]
    fn a_library_says_what_it_was_built_as() {
        let said = b"\x7f\0junkruin-build version=1.2.3 target=windows-x86_64 panic=abort new=1 feature=math\0more";
        let want = Built {
            version: "1.2.3".into(),
            target: "windows-x86_64".into(),
            panic: "abort".into(),
            features: vec!["math".into()],
        };
        assert_eq!(Built::read(said), Some(want));
        assert_eq!(Built::read(b"!<arch>\n"), None);
    }

    #[test]
    fn a_package_has_every_function_of_the_header() {
        let toml = text(&root().unwrap().join("crates/ruin-capi/Cargo.toml")).unwrap();
        let api = toml.lines().find_map(|l| l.strip_prefix("api = ")).unwrap();
        assert_eq!(api, format!("{API:?}"));
    }

    #[test]
    fn what_rustc_says_is_needed_becomes_lists() {
        let (libraries, options) = native("-lgcc_s -lc -lm -lc\n");
        assert_eq!(libraries, ["gcc_s", "c", "m"]);
        assert!(options.is_empty());
        let (libraries, options) = native("kernel32.lib ntdll.lib kernel32.lib /defaultlib:msvcrt");
        assert_eq!(libraries, ["kernel32.lib", "ntdll.lib"]);
        assert_eq!(options, ["/defaultlib:msvcrt"]);
        assert_eq!(native("-framework Metal -lobjc").0, ["-framework Metal", "objc"]);
    }

    #[test]
    fn manifests_are_json() {
        let mut inner = Json::default();
        inner.text("a", "say \"hi\"\\\n");
        let mut json = Json::default();
        json.number("n", 1);
        json.list("l", &["x".into(), "y".into()]);
        json.0.push(("o".into(), inner.object("  ")));
        let want =
            "{\n  \"n\": 1,\n  \"l\": [\"x\", \"y\"],\n  \"o\": {\n    \"a\": \"say \\\"hi\\\"\\\\\\u000a\"\n  }\n}\n";
        assert_eq!(json.done(), want);
    }

    #[test]
    fn names_stay_in_their_folder() {
        assert!(plain("windows-x86_64").is_ok());
        for bad in ["", "..", "a/b", "a b", "C:"] {
            assert!(plain(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_folder_of_someone_elses_is_left_alone() {
        let dir = std::env::temp_dir().join(format!("ruin-xtask-kit-{}", std::process::id()));
        write(&dir.join("thesis.txt"), b"years of work").unwrap();
        assert!(fresh(&dir).is_err());
        assert!(dir.join("thesis.txt").is_file());
        write(&dir.join("ruin-kit.json"), b"{}").unwrap();
        fresh(&dir).unwrap();
        assert!(!dir.join("ruin-kit.json").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn every_file_of_the_kit_is_there() {
        let root = root().unwrap();
        for (_, from) in FILES {
            assert!(root.join(from).is_file(), "{from}");
        }
        assert!(root.join(REFLECTION.1).is_file(), "{}", REFLECTION.1);
        for (folder, files) in [(UNREAL, UNREAL_FILES), (RENDERER, RENDERER_FILES)] {
            for name in files {
                assert!(root.join(folder).join(name).is_file(), "{folder}{name}");
            }
        }
        // The plugin's build checks that each copy of a shader is still the kit's.
        let build = text(
            &root
                .join(UNREAL)
                .join("Plugins/RuinKit/Source/RuinKit/RuinKit.Build.cs"),
        )
        .unwrap();
        for (name, from) in UNREAL_MATH {
            let copy = format!("case \"{from}\": return Path.Combine(Kit, \"Shaders\", \"Private\", \"{name}\");");
            assert!(build.contains(&copy), "{copy}");
        }
        // A new file of the renderer's or the plugin's is in the kit too.
        for (folder, files, code) in [
            (UNREAL, UNREAL_FILES, "Plugins/RuinKit/Source/RuinKit/Private"),
            (UNREAL, UNREAL_FILES, "Plugins/RuinKit/Source/RuinKit/Public"),
            (UNREAL, UNREAL_FILES, "Source/RuinKitSample/Private"),
            (RENDERER, RENDERER_FILES, "Source/RuinRender/Private"),
            (RENDERER, RENDERER_FILES, "Source/RuinRender/Public"),
        ] {
            for file in std::fs::read_dir(root.join(folder).join(code)).unwrap() {
                let file = file.unwrap().file_name().into_string().unwrap();
                // The demo's canvas is what a game would draw itself.
                let known = file.starts_with("RuinDemoCanvas") || files.contains(&&*format!("{code}/{file}"));
                assert!(known, "{folder}{code}/{file}");
            }
        }
        let header = check_header(&root).unwrap();
        for (_, function) in SHADERS {
            assert!(header.contains(&format!("({function}())")), "{function}");
        }
    }
}
