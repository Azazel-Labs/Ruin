//! `cargo xtask wrappers`: the C library, its header and its wrappers for one app, with only the features the app names in
//! its `ruin.toml` (docs/wrappers.md).
//!
//! The features say which of the C API's modules there are, as in a build of the library: the header, the description and
//! each language's declarations are made of those alone. What's written by hand for a language is in `LANGUAGES`, each
//! file with the feature it needs.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::features::Features;
use crate::toml::{self, Table, Value};
use crate::{Module, abi, cpp, csharp, lua, swift};

/// A language there are wrappers for.
struct Language {
    /// Its table in `ruin.toml`, and its folder, here and in what's written.
    key: &'static str,
    name: &'static str,
    /// How a comment starts.
    comment: &'static str,
    /// The files that are made of the API's description, its declarations first.
    made: &'static [&'static str],
    /// What's written by hand over those, in `crates/ruin-capi/bindings`.
    parts: &'static [Part],
}

/// A file that's written by hand for a language.
struct Part {
    file: &'static str,
    /// The feature of the library whose functions it calls, if it calls any feature's.
    needs: Option<&'static str>,
    /// It's only there when the app asks for it, by this name, with what it's for.
    extra: Option<(&'static str, &'static str)>,
}

const fn part(file: &'static str, needs: Option<&'static str>) -> Part {
    Part {
        file,
        needs,
        extra: None,
    }
}

const LANGUAGES: [Language; 3] = [
    Language {
        key: "csharp",
        name: "C#",
        comment: "//",
        made: &["Ruin.g.cs", "Element.g.cs"],
        parts: &[
            part("Ruin.cs", None),
            part("Element.cs", None),
            part("Model.cs", Some("bind")),
            part("ByName.cs", Some("bind")),
            part("View3D.cs", Some("views3d")),
            part("Show3D.cs", Some("views3d")),
            part("Charts3D.cs", Some("views3d")),
            part("Solids3D.cs", Some("views3d")),
            part("Curves3D.cs", Some("views3d")),
            part("Gizmos3D.cs", Some("views3d")),
            part("Drawing.cs", Some("gpu")),
            part("Narrator.cs", None),
            part("Translation.cs", Some("bind")),
            Part {
                file: "Follow.cs",
                needs: Some("bind"),
                extra: Some((
                    "mvvm",
                    "a page follows a view model: properties, collections and commands (INotifyPropertyChanged, \
                     ICommand)",
                )),
            },
        ],
    },
    Language {
        key: "lua",
        name: "Lua",
        comment: "--",
        made: &["ruin_native.lua"],
        parts: &[part("ruin.lua", Some("bind"))],
    },
    Language {
        key: "swift",
        name: "Swift",
        comment: "//",
        made: &[swift::FILE],
        parts: &[],
    },
];

/// The C# project that's written beside the C# files, for the app's own to refer to.
const PROJECT: &str = r#"<Project Sdk="Microsoft.NET.Sdk">
  <!-- Ruin for C#. {made} -->
  <PropertyGroup>
    <TargetFramework>netstandard2.1</TargetFramework>
    <LangVersion>9.0</LangVersion>
    <AllowUnsafeBlocks>true</AllowUnsafeBlocks>
    <Nullable>disable</Nullable>
    <AssemblyName>Ruin</AssemblyName>
    <RootNamespace>Ruin</RootNamespace>
    <EnableDefaultItems>false</EnableDefaultItems>
  </PropertyGroup>
  <ItemGroup>
{files}  </ItemGroup>
  <!-- The library goes beside the program that refers to this project. -->
  <ItemGroup>
    <None Include="../lib/*.dll;../lib/*.so;../lib/*.dylib" Link="%(Filename)%(Extension)" CopyToOutputDirectory="PreserveNewest" />
  </ItemGroup>
</Project>
"#;

/// The Swift package that's written around the Swift, for the app's own to refer to. Its first line has to be this one.
const PACKAGE: &str = r#"// swift-tools-version: 5.10
// Ruin for Swift. {made}
import PackageDescription

let package = Package(
    name: "Ruin",
    products: [.library(name: "Ruin", targets: ["Ruin"])],
    targets: [
        .systemLibrary(name: "CRuin"),
        .target(name: "Ruin", dependencies: ["CRuin"]),
    ]
)
"#;

/// What makes the C API a module for Swift.
const MODULE: &str = "\
// {made}
module CRuin [system] {
    header \"../../../include/ruin.h\"
    link \"ruin_capi\"
    export *
}
";

const USAGE: &str = "\
cargo xtask wrappers FILE [--check | --no-library]

FILE is the app's ruin.toml, with what it needs of Ruin:

  features = [\"bind\", \"math\"]    # of the C library, those below. The default ones when it's left out
  to = \"ruin\"                     # the folder to write, beside this file: \"ruin\" when it's left out

  [csharp]                        # a table for each language
  extras = [\"mvvm\"]

  --check         write nothing, and fail when a file isn't what this would write
  --no-library    don't build the library, only write the text
";

/// What an app's `ruin.toml` asks for.
struct App {
    /// The features it names.
    named: Vec<String>,
    /// All that are on.
    on: BTreeSet<String>,
    languages: Vec<(&'static Language, Vec<String>)>,
    /// Where it all goes, from the file's folder.
    to: PathBuf,
}

impl App {
    fn read(text: &str, features: &Features) -> Result<App, String> {
        let mut app = App {
            named: vec!["default".to_owned()],
            on: BTreeSet::new(),
            languages: Vec::new(),
            to: "ruin".into(),
        };
        for table in toml::read(text)? {
            if table.name.is_empty() {
                for e in table.entries {
                    match (e.key.as_str(), e.value) {
                        ("features", Value::List(named)) => app.named = named,
                        ("to", Value::Text(to)) if !to.is_empty() => app.to = to.into(),
                        ("features", _) => {
                            return Err(format!("line {}: features is a list, such as [\"bind\"]", e.line));
                        }
                        ("to", _) => return Err(format!("line {}: to is a folder, such as \"ruin\"", e.line)),
                        (key, _) => return Err(format!("line {}: there's no {key}, only features and to", e.line)),
                    }
                }
                app.on = features.on(app.named.iter().map(String::as_str))?;
            } else {
                app.languages.push(app.language(table)?);
            }
        }
        Ok(app)
    }

    /// A language's table, with its extras.
    fn language(&self, table: Table) -> Result<(&'static Language, Vec<String>), String> {
        let line = table.line;
        let Some(language) = LANGUAGES.iter().find(|l| l.key == table.name) else {
            if table.name == "python" {
                return Err(format!(
                    "line {line}: Python's wrapper isn't made of the C library: crates/ruin-app/bindings/python has it"
                ));
            }
            let known: Vec<_> = LANGUAGES.iter().map(|l| l.key).collect();
            let (last, others) = known.split_last().expect("there are some");
            return Err(format!(
                "line {line}: there are no wrappers for {}, only {}",
                table.name,
                format_args!("{} and {last}", others.join(", "))
            ));
        };
        let mut extras = Vec::new();
        for e in table.entries {
            match (e.key.as_str(), e.value) {
                ("extras", Value::List(names)) => extras = names,
                ("extras", _) => return Err(format!("line {}: extras is a list, such as [\"mvvm\"]", e.line)),
                (key, _) => return Err(format!("line {}: [{}] has no {key}, only extras", e.line, language.key)),
            }
            for name in &extras {
                let Some(part) = language
                    .parts
                    .iter()
                    .find(|p| p.extra.is_some_and(|(extra, _)| extra == name))
                else {
                    let all: Vec<_> = language.parts.iter().filter_map(|p| Some(p.extra?.0)).collect();
                    let only = if all.is_empty() {
                        "none".to_owned()
                    } else {
                        format!("only {}", all.join(", "))
                    };
                    return Err(format!(
                        "line {}: {} has no extra {name:?}, {only}",
                        e.line, language.name
                    ));
                };
                if let Some(needs) = part.needs.filter(|f| !self.on.contains(*f)) {
                    return Err(format!(
                        "line {}: {name} needs the feature {needs}: add it to features",
                        e.line
                    ));
                }
            }
        }
        Ok((language, extras))
    }

    /// What each file says of where it's from.
    fn made(&self, config: &str) -> String {
        let on: Vec<_> = self.on.iter().map(String::as_str).collect();
        let with = match on[..] {
            [] => "with none of its features".to_owned(),
            [one] => format!("with its feature {one}"),
            _ => format!("with its features {}", on.join(", ")),
        };
        format!(
            "Made by `cargo xtask wrappers` from {config}, for a ruin_capi library built {with}. Don't edit it: change \
             {config} and run that again."
        )
    }

    /// The hand-written files of `language` that go with its features and extras.
    fn parts(&self, language: &'static Language, extras: &[String]) -> impl Iterator<Item = &'static str> {
        language
            .parts
            .iter()
            .filter(|p| {
                p.needs.is_none_or(|f| self.on.contains(f))
                    && p.extra.is_none_or(|(name, _)| extras.iter().any(|e| e == name))
            })
            .map(|p| p.file)
    }

    /// Every file of text, by its path in the folder.
    fn files(&self, crate_dir: &Path, modules: Vec<Module>, config: &str) -> Result<Vec<(String, String)>, String> {
        let made = self.made(config);
        let modules = crate::built(modules, &self.on);
        let header = crate::header(&modules, Some(&made))?;
        let api = abi::description(&modules, Some(&self.on))?;
        let mut files = vec![
            ("include/ruin.h".to_owned(), header),
            ("include/ruin_element.hpp".to_owned(), cpp::element(&api, Some(&made))?),
            ("ruin.abi.json".to_owned(), api.file()),
        ];
        for (language, extras) in &self.languages {
            let folder = language.key;
            for file in language.made {
                let text = match *file {
                    "Ruin.g.cs" => csharp::bindings(&api, Some(&made))?,
                    "Element.g.cs" => csharp::element(&api, Some(&made))?,
                    swift::FILE => swift::element(&api, Some(&made))?,
                    _ => lua::bindings(&api, Some(&made))?,
                };
                files.push((format!("{folder}/{file}"), text));
            }
            for part in self.parts(language, extras) {
                let path = crate_dir.join("bindings").join(folder).join(part);
                let text = std::fs::read_to_string(&path).map_err(|e| format!("can't read {}: {e}", path.display()))?;
                let copied = format!(
                    "{} Copied by `cargo xtask wrappers`: change Ruin's own, not this one.\n",
                    language.comment
                );
                files.push((format!("{folder}/{part}"), copied + &text.replace("\r\n", "\n")));
            }
            if folder == "swift" {
                files.push(("swift/Package.swift".to_owned(), PACKAGE.replace("{made}", &made)));
                files.push((
                    "swift/Sources/CRuin/module.modulemap".to_owned(),
                    MODULE.replace("{made}", &made),
                ));
            }
            if folder == "csharp" {
                let mut compiled = String::new();
                for (path, _) in &files {
                    if let Some(name) = path.strip_prefix("csharp/") {
                        let _ = writeln!(compiled, "    <Compile Include=\"{name}\" />");
                    }
                }
                let project = PROJECT.replace("{made}", &made).replace("{files}", &compiled);
                files.push(("csharp/Ruin.csproj".to_owned(), project));
            }
        }
        Ok(files)
    }
}

/// Every file of text that this can write.
fn ever_written() -> Vec<String> {
    let mut all = vec![
        "include/ruin.h".to_owned(),
        "include/ruin_element.hpp".to_owned(),
        "ruin.abi.json".to_owned(),
        "csharp/Ruin.csproj".to_owned(),
        "swift/Package.swift".to_owned(),
        "swift/Sources/CRuin/module.modulemap".to_owned(),
    ];
    for l in &LANGUAGES {
        all.extend(l.made.iter().map(|f| format!("{}/{f}", l.key)));
        all.extend(l.parts.iter().map(|p| format!("{}/{}", l.key, p.file)));
    }
    all
}

/// The library's file, and the one a C program for Windows links to use it.
fn library() -> &'static [&'static str] {
    if cfg!(all(windows, target_env = "msvc")) {
        &["ruin_capi.dll", "ruin_capi.dll.lib"]
    } else if cfg!(windows) {
        &["ruin_capi.dll", "libruin_capi.dll.a"]
    } else if cfg!(target_os = "macos") {
        &["libruin_capi.dylib"]
    } else {
        &["libruin_capi.so"]
    }
}

/// The features a library says it was built with (`ruin_build` in the C API).
fn built_with(library: &[u8]) -> Option<BTreeSet<String>> {
    const START: &[u8] = b"ruin-build version=";
    let at = library.windows(START.len()).position(|w| w == START)?;
    let said = library[at..].split(|b| *b == 0).next()?;
    let words = std::str::from_utf8(said).ok()?.split(' ');
    Some(
        words
            .filter_map(|w| w.strip_prefix("feature="))
            .map(str::to_owned)
            .collect(),
    )
}

/// Runs `cargo xtask wrappers` with `args`, for the library at `crate_dir`.
pub fn run(crate_dir: &Path, args: &[String]) -> Result<(), String> {
    let features = Features::of(crate_dir)?;
    let (mut check, mut build, mut file) = (false, true, None);
    for arg in args {
        match arg.as_str() {
            "--check" => check = true,
            "--no-library" => build = false,
            "-h" | "--help" => {
                print!("{}", help(&features));
                return Ok(());
            }
            _ if arg.starts_with('-') => return Err(format!("no option {arg}\n\n{USAGE}")),
            _ if file.is_some() => return Err(format!("one ruin.toml at a time\n\n{USAGE}")),
            _ => file = Some(PathBuf::from(arg)),
        }
    }
    let Some(file) = file else {
        print!("{}", help(&features));
        return Ok(());
    };
    let text = std::fs::read_to_string(&file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
    let app = App::read(&text, &features).map_err(|e| format!("{}: {e}", file.display()))?;
    let config = file.file_name().and_then(|n| n.to_str()).unwrap_or("ruin.toml");
    let files = app.files(crate_dir, crate::modules(&crate_dir.join("src"))?, config)?;
    let to = file.parent().unwrap_or(Path::new("")).join(&app.to);
    let left_over: Vec<_> = ever_written()
        .into_iter()
        .filter(|name| files.iter().all(|(f, _)| f != name))
        .map(|name| to.join(name))
        .filter(|path| path.is_file())
        .collect();
    if check {
        return checked(&app, &files, &left_over, &to);
    }
    for (name, contents) in &files {
        write(&to.join(name), contents.as_bytes())?;
    }
    for path in &left_over {
        std::fs::remove_file(path).map_err(|e| format!("can't remove {}: {e}", path.display()))?;
        println!("removed {}, which these features don't have", path.display());
    }
    if build {
        let made = compile(crate_dir, &app)?;
        for name in library() {
            let (from, to) = (made.join(name), to.join("lib").join(name));
            let bytes = std::fs::read(&from).map_err(|e| format!("can't read {}: {e}", from.display()))?;
            write(&to, &bytes)?;
        }
        let license = to.join("lib/NotoColorEmoji-OFL.txt");
        if app.on.contains("emoji") {
            // The font in it asks for its license wherever it goes.
            let from = crate_dir.join("../ruin-emoji/OFL.txt");
            let text = std::fs::read(&from).map_err(|e| format!("can't read {}: {e}", from.display()))?;
            write(&license, &text)?;
        } else if license.is_file() {
            std::fs::remove_file(&license).map_err(|e| format!("can't remove {}: {e}", license.display()))?;
        }
    }
    println!("{}", to.display());
    Ok(())
}

/// Fails when a file isn't what this writes. The library is asked only what it was built with, where there is one: it's
/// often built where it's used rather than kept with the app.
fn checked(app: &App, files: &[(String, String)], left_over: &[PathBuf], to: &Path) -> Result<(), String> {
    let mut wrong = Vec::new();
    for (name, contents) in files {
        let path = to.join(name);
        let there = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
        if there != *contents {
            wrong.push(format!("{} isn't current", path.display()));
        }
    }
    for path in left_over {
        wrong.push(format!("{} is from other features", path.display()));
    }
    let path = to.join("lib").join(library()[0]);
    if let Ok(bytes) = std::fs::read(&path)
        && built_with(&bytes).as_ref() != Some(&app.on)
    {
        wrong.push(format!("{} was built with other features", path.display()));
    }
    if wrong.is_empty() {
        println!("{} is current", to.display());
        return Ok(());
    }
    Err(format!(
        "{}\nrun `cargo xtask wrappers` without --check",
        wrong.join("\n")
    ))
}

/// Builds the library, and returns the folder it's in: one of its own, as the usual one has the library with other features.
fn compile(crate_dir: &Path, app: &App) -> Result<PathBuf, String> {
    let root = crate_dir.join("../..");
    let target = root.join("target/wrappers");
    let mut cargo = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo
        .args(["rustc", "--locked", "-p", "ruin-capi", "--lib", "--release"])
        .args(["--no-default-features", "--features", &app.named.join(",")])
        .args(["--config", "profile.release.lto='fat'"])
        .args(["--crate-type", "cdylib", "--target-dir"])
        .arg(&target)
        .current_dir(&root);
    let status = cargo.status().map_err(|e| format!("can't run cargo: {e}"))?;
    if !status.success() {
        return Err(format!("the library didn't build ({status})"));
    }
    Ok(target.join("release"))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("can't write {}: {e}", path.display());
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(failed)?;
    }
    // One that's the same keeps its time, so that nothing is built again for it.
    if std::fs::read(path).is_ok_and(|there| there == bytes) {
        return Ok(());
    }
    std::fs::write(path, bytes).map_err(failed)
}

/// How it's used, with the features and extras there are.
fn help(features: &Features) -> String {
    let mut out = format!("{USAGE}\nFeatures (* is on by default):\n\n");
    let default = features.default().unwrap_or_default();
    for f in features.iter().filter(|f| f.name != "default") {
        let star = if f.group || !default.contains(&f.name) {
            ' '
        } else {
            '*'
        };
        let _ = writeln!(out, "{star} {}", f.name);
        for line in lines(&f.about, 112) {
            let _ = writeln!(out, "      {line}");
        }
    }
    for l in &LANGUAGES {
        let _ = writeln!(out, "\n[{}] is {}", l.key, l.name);
        for p in l.parts {
            if let Some((name, about)) = p.extra {
                let _ = writeln!(out, "  extra {name}, which needs {}:", p.needs.unwrap_or("nothing"));
                for line in lines(about, 112) {
                    let _ = writeln!(out, "      {line}");
                }
            }
        }
    }
    out
}

/// `text` in lines of at most `width` bytes, where a word fits.
pub(crate) fn lines(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut().filter(|l| l.len() + 1 + word.len() <= width) {
            Some(line) => {
                line.push(' ');
                line.push_str(word);
            }
            None => lines.push(word.to_owned()),
        }
    }
    lines
}

#[cfg(test)]
#[path = "app_tests.rs"]
mod tests;
