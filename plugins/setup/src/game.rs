//! What it takes to put the plugin into each engine's game.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::{Bundle, Options, call, files};

/// An engine Ruin has a plugin for.
pub(crate) struct Kind {
    name: &'static str,
    pub(crate) engine: &'static str,
    /// What the plugin goes into, and how its folder is known.
    pub(crate) into: &'static str,
    pub(crate) folder: &'static str,
    /// The options that mean something to it, for --help.
    pub(crate) options: &'static str,
    pub(crate) install: fn(&Bundle, &Options, &Path) -> Result<(), String>,
}

const KINDS: [Kind; 6] = [
    Kind {
        name: "unreal",
        engine: "Unreal Engine",
        into: "a project, or an engine you build from source",
        folder: "the folder with your .uproject in it, or your engine's, which has Engine in it",
        options: "",
        install: unreal,
    },
    Kind {
        name: "unity",
        engine: "Unity",
        into: "a project",
        folder: "your project's folder, which has Assets and ProjectSettings in it",
        options: "  --no-inspector   Leave Ruin's inspector out of the library, for the game you ship\n  \
                    --no-emoji       Leave out Google's emoji font, 5 MB\n",
        install: unity,
    },
    Kind {
        name: "godot",
        engine: "Godot",
        into: "a project",
        folder: "the folder with your project.godot in it",
        options: "  --no-inspector   Leave Ruin's inspector out of the library, for the game you ship\n  \
                    --debug          A build without optimizations\n  \
                    --no-emoji       Leave out Google's emoji font, 5 MB\n",
        install: godot,
    },
    Kind {
        name: "bevy",
        engine: "Bevy",
        into: "a game",
        folder: "your game's folder, with its Cargo.toml in it",
        options: "",
        install: |bundle, _, game| add_crate(bundle, game, "bevy_ruin"),
    },
    Kind {
        name: "macroquad",
        engine: "macroquad",
        into: "a game",
        folder: "your game's folder, with its Cargo.toml in it",
        options: "",
        install: |bundle, _, game| add_crate(bundle, game, "macroquad_ruin"),
    },
    Kind {
        name: "lumina",
        engine: "Lumina",
        into: "a checkout of the engine",
        folder: "the engine's folder, which has Engine and LuminaBuild.bat in it",
        options: "  --no-inspector   Leave Ruin's inspector out of the library\n  \
                    --no-emoji       Leave out Google's emoji font, 5 MB\n",
        install: lumina,
    },
];

pub(crate) fn kind(name: &str) -> Result<&'static Kind, String> {
    let kind = KINDS.iter().find(|k| k.name == name);
    kind.ok_or(format!("there's no plugin called {name}"))
}

fn unreal(bundle: &Bundle, _: &Options, game: &Path) -> Result<(), String> {
    const ENGINE: &str = "Engine/Build/Build.version";
    // The .uproject itself is as good as its folder.
    let game = if game.is_file() {
        game.parent().unwrap_or(game)
    } else {
        game
    };
    let project = first_with(game, "uproject")?;
    let plugins = if project.is_some() {
        game.join("Plugins")
    } else if game.join(ENGINE).is_file() {
        if game.join("Engine/Build/InstalledBuild.txt").is_file() {
            return Err(format!(
                "{} is an engine from Epic's launcher, which doesn't build plugins of its own: give your project's folder",
                game.display()
            ));
        }
        game.join("Engine/Plugins/Runtime")
    } else {
        return Err(format!("there's no .uproject in {}, and no {ENGINE}", game.display()));
    };
    let plugin = plugins.join("RuinUnreal");
    let first = !plugin.exists();
    files::replace(&bundle.from.join("RuinUnreal"), &plugin)?;
    // Unreal's build runs Cargo, and shows nothing until it's done: this is where a download is seen to work.
    let rust = plugin.join("Rust");
    call(cargo(&rust).args(["fetch", "--locked"]))?;
    println!("\nRuin is in {}.", shown(&plugin));
    match project {
        None => println!("Turn the plugin RuinUnreal on in the projects that use it."),
        Some(_) if !game.join("Source").is_dir() => println!(
            "This project has no C++ yet, and Unreal builds plugins only in one that has: add an empty class \
             (Tools > New C++ Class), and it does."
        ),
        Some(_) => {}
    }
    // One of the project's own pages: an engine has none.
    let page = game.join("Pages/first_page.html");
    let starter = bundle.from.join("first-page/page.html");
    if first && project.is_some() && starter.is_file() && !page.exists() {
        files::copy(&starter, &page)?;
        println!(
            "Pages/first_page.html is a page to start from. README.md, where this setup is, says how a level shows it, in \
             Blueprint or C++."
        );
    }
    println!(
        "Build your editor as you always do. Unreal runs Cargo for the plugin, 5 to 10 minutes the first time.\n\
         If Rust was only now installed, open Visual Studio, Rider or your terminal anew first, so that they find it."
    );
    Ok(())
}

fn unity(bundle: &Bundle, options: &Options, game: &Path) -> Result<(), String> {
    const PACKAGE: &str = "com.azazel-labs.ruin";
    if !game.join("ProjectSettings/ProjectVersion.txt").is_file() {
        return Err(format!(
            "{} isn't a Unity project: it has no ProjectSettings/ProjectVersion.txt",
            game.display()
        ));
    }
    let library = library(bundle, options)?;
    let package = game.join("Packages").join(PACKAGE);
    let first = !package.exists();
    files::replace(&bundle.from.join(PACKAGE), &package)?;
    let plugins = package.join("Runtime/Plugins");
    files::copy(&library, &plugins.join(name_of(&library)))?;
    emoji_license(&bundle.from.join("ruin/crates"), options, &plugins)?;
    println!("\nRuin is in {}.", shown(&package));
    if first && first_page(bundle, &game.join("Assets/FirstPage"), "first_page.html", |_| true)? {
        println!(
            "Open the project, then the scene FirstPage in Assets/FirstPage, and press Play: that's a page of yours, with its \
             script beside it."
        );
    }
    println!("For a page of your own, make a script that inherits RuinPage, with an HTML file of its name beside it.");
    println!("Ctrl+Shift+W in the game opens Ruin's inspector.");
    Ok(())
}

fn lumina(bundle: &Bundle, options: &Options, game: &Path) -> Result<(), String> {
    if !game.join("LuminaBuild.bat").is_file() {
        return Err(format!(
            "{} isn't a checkout of Lumina: it has no LuminaBuild.bat",
            game.display()
        ));
    }
    let library = library(bundle, options)?;
    let demo = game.join("Engine/Applications/RuinDemo");
    files::replace(&bundle.from.join("RuinDemo"), &demo)?;
    // As they lie in a checkout of Ruin, which RuinDemo.Build.cs takes this folder for.
    let ruin = demo.join("Ruin");
    files::replace(
        &bundle.from.join("ruin/crates/ruin-capi/include"),
        &ruin.join("crates/ruin-capi/include"),
    )?;
    files::copy(&library, &ruin.join("target/release").join(name_of(&library)))?;
    emoji_license(&bundle.from.join("ruin/crates"), options, &demo)?;
    let import = library.with_extension("dll.lib");
    if import.is_file() {
        files::copy(&import, &ruin.join("target/release").join(name_of(&import)))?;
    }
    // Beside the demo, as only you know which game it's for. It's there anew each time: the game has its own copy.
    first_page(bundle, &demo.join("FirstPage"), "first_page.html", |_| true)?;
    println!(
        "\nRuin's demo is in {}. In the engine's folder, build it and run it:",
        shown(&demo)
    );
    println!("  git apply Engine/Applications/RuinDemo/nonuniform-capability.patch   (once)");
    println!("  LuminaBuild.bat Build RuinDemo -Configuration=Development");
    println!("  Binaries\\Windows64\\RuinDemo-Editor-Development.exe");
    println!(
        "For your own game, FirstPage in there is a page to start from: README.md, where this setup is, says how your game \
         shows it."
    );
    Ok(())
}

/// The arguments that have Cargo build with the emoji font and the inspector, or without.
fn features(inspector: bool, options: &Options) -> Vec<&'static str> {
    let both = [("emoji", !options.no_emoji), ("inspector", inspector)];
    let wanted = both.iter().filter(|(_, wanted)| *wanted);
    wanted.flat_map(|(name, _)| ["--features", name]).collect()
}

/// Puts the license of the emoji font, whose crate is in the folder `crates`, in `to`: a game that has the font ships it.
fn emoji_license(crates: &Path, options: &Options, to: &Path) -> Result<(), String> {
    if options.no_emoji {
        return Ok(());
    }
    files::copy(&crates.join("ruin-emoji/OFL.txt"), &to.join("NotoColorEmoji-OFL.txt"))
}

/// Builds Ruin's C library, whose source is in the bundle's folder `ruin`, and says where it is.
fn library(bundle: &Bundle, options: &Options) -> Result<PathBuf, String> {
    let folder = bundle.from.join("ruin");
    let mut build = cargo(&folder);
    // The shared library alone, optimized across crates, as Ruin's own `cargo library` makes it.
    build.args(["rustc", "--locked", "--release", "-p", "ruin-capi", "--lib"]);
    build.args(["--crate-type", "cdylib", "--config", "profile.release.lto='fat'"]);
    // Only a development build of the game opens the inspector.
    build.args(features(options.inspector.unwrap_or(true), options));
    println!("Building Ruin: 5 to 10 minutes the first time, and seconds after that.");
    call(&mut build)?;
    built(&folder, "release", "ruin_capi")
}

fn godot(bundle: &Bundle, options: &Options, game: &Path) -> Result<(), String> {
    if !game.join("project.godot").is_file() {
        return Err(format!("there's no project.godot in {}", game.display()));
    }
    // In a bundle the crate has a folder of its own; in Ruin's repository it's what --from says.
    let source = match bundle.from.join("ruin-godot") {
        folder if folder.is_dir() => folder,
        _ => bundle.from.clone(),
    };
    let mut build = cargo(&source);
    build.args(["build", "--locked", "--no-default-features"]);
    if !options.debug {
        build.arg("--release");
    }
    build.args(features(options.inspector.unwrap_or(true), options));
    println!("Building Ruin: 5 to 10 minutes the first time, and seconds after that.");
    call(&mut build)?;
    let library = built(&source, if options.debug { "debug" } else { "release" }, "ruin_godot")?;

    let addon = game.join("addons/ruin");
    let first = !addon.exists();
    let (system, machine) = match (std::env::consts::OS, std::env::consts::ARCH) {
        (system, "aarch64") => (system, "arm64"),
        both => both,
    };
    let file = PathBuf::from(name_of(&library));
    let (stem, extension) = (
        file.file_stem().unwrap_or_default(),
        file.extension().unwrap_or_default(),
    );
    let name = format!(
        "{}.{system}.{machine}.{}",
        stem.to_string_lossy(),
        extension.to_string_lossy()
    );
    files::copy(&library, &addon.join("bin").join(name))?;
    // In Ruin's repository it's with the other crates.
    let crates = match source.join("ruin-emoji") {
        folder if folder.is_dir() => source.clone(),
        _ => source.join("../../crates"),
    };
    emoji_license(&crates, options, &addon)?;
    let project = source.join("project");
    for script in names_in(&project.join("addons/ruin"))? {
        if script.ends_with(".cs") {
            files::copy(&project.join("addons/ruin").join(&script), &addon.join(&script))?;
        }
    }

    // Every library that's there, so that one folder serves each system this was run on.
    let configuration = project.join("ruin.gdextension");
    let configuration = fs::read_to_string(&configuration).map_err(|e| format!("{}: {e}", configuration.display()))?;
    let configuration = gdextension(&configuration, &names_in(&addon.join("bin"))?);
    files::write(&addon.join("ruin.gdextension"), configuration.as_bytes())?;

    // DEBT(until the oldest Godot this takes has a fix for https://github.com/godotengine/godot/issues/111048): this lists the
    // extension itself. Godot lists those it finds as it first scans a project, and up to 4.8 it crashes when it then quits
    // at once, as `--import` does. One that's listed already is fine.
    let list = game.join(".godot/extension_list.cfg");
    let listed = fs::read_to_string(&list).unwrap_or_default();
    let extension = "res://addons/ruin/ruin.gdextension";
    if !listed.lines().any(|l| l == extension) {
        let lines: Vec<_> = listed.lines().chain([extension]).collect();
        files::write(&list, (lines.join("\n") + "\n").as_bytes())?;
    }
    println!("\nRuin is in {}.", shown(&addon));
    // A project that has a C# solution is written in C#.
    let sharp = first_with(game, "csproj")?.is_some();
    let ours = |name: &str| name.contains("FirstPage") == sharp;
    if first && first_page(bundle, &game.join("first_page"), "first_page.html", ours)? {
        let scene = if sharp { "FirstPage.tscn" } else { "first_page.tscn" };
        let build = if sharp { ", build it once" } else { "" };
        println!(
            "Open the project{build}, open first_page/{scene} and press F6: that's a page of yours, with its script beside it."
        );
    }
    println!("For a page of your own, the node is RuinView in GDScript, and RuinPage in C#.");
    println!("Ctrl+Shift+W in the game opens Ruin's inspector.");
    println!("For the other systems you ship on, run this there too: each adds its library to addons/ruin/bin.");
    Ok(())
}

/// Puts the page to start from in the folder `to`, as `html`, with what goes with it in this engine that's `ours`. Returns
/// whether it did: a folder that's there stays as it is. Only the first setup of a game does this, so that one who has
/// taken the page away doesn't get it back with an update.
fn first_page(bundle: &Bundle, to: &Path, html: &str, ours: impl Fn(&str) -> bool) -> Result<bool, String> {
    let from = bundle.from.join("first-page");
    if to.exists() || !from.is_dir() {
        return Ok(false);
    }
    for name in names_in(&from)? {
        let named = if name.contains("page.html") {
            name.replace("page.html", html)
        } else if ours(&name) {
            name.clone()
        } else {
            continue;
        };
        files::copy(&from.join(&name), &to.join(named))?;
    }
    Ok(true)
}

/// The extension's configuration for a game, from the sample's `configuration`, with the `libraries` in its folder bin.
fn gdextension(configuration: &str, libraries: &[String]) -> String {
    let start = configuration.split("[libraries]").next().unwrap_or_default();
    // Only the sample loads it again as it's built.
    let mut out = start.replace("reloadable = true\n", "") + "[libraries]\n\n";
    for file in libraries {
        let name = file.strip_prefix("lib").unwrap_or(file);
        if let ["ruin_godot", system, machine, "dll" | "so" | "dylib"] = name.split('.').collect::<Vec<_>>()[..] {
            for kind in ["debug", "release"] {
                out += &format!("{system}.{kind}.{machine} = \"bin/{file}\"\n");
            }
        }
    }
    out
}

fn add_crate(bundle: &Bundle, game: &Path, name: &str) -> Result<(), String> {
    let manifest = game.join("Cargo.toml");
    let text = fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    if !text.lines().any(|l| l.trim() == "[package]") {
        return Err(format!(
            "{} is a workspace: give the folder of the package in it that's your game",
            manifest.display()
        ));
    }
    let to = Path::new("crates").join(name);
    let first = !game.join(&to).exists();
    files::replace(&bundle.from.join(name), &game.join(&to))?;
    call(cargo(game).args(["add", name, "--path", &format!("crates/{name}")]))?;
    println!("\nRuin is in {}, and your Cargo.toml has it.", shown(&game.join(to)));
    let page = game.join("assets/first_page.html");
    let example = game.join("examples/first_page.rs");
    let starter = bundle.from.join("first-page");
    if first && starter.is_dir() && !page.exists() && !example.exists() {
        files::copy(&starter.join("page.html"), &page)?;
        files::copy(&starter.join("first_page.rs"), &example)?;
        let watch = if name == "bevy_ruin" {
            " --features bevy/file_watcher"
        } else {
            ""
        };
        println!(
            "Run this in your game's folder for a first page: cargo run --example first_page{watch}\nIt's \
             examples/first_page.rs, which shows assets/first_page.html. The first build takes some minutes."
        );
    }
    Ok(())
}

/// Cargo, run in `folder`, whose own settings it then goes by.
fn cargo(folder: &Path) -> Command {
    let mut cargo = Command::new("cargo");
    // What `cargo run` told this program isn't about what it builds.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("CARGO_PKG_")
            || name == "CARGO_MANIFEST_DIR"
            || name == "CARGO_MANIFEST_PATH"
        {
            cargo.env_remove(name);
        }
    }
    cargo.current_dir(folder);
    cargo
}

/// The shared library `name` that a build in `folder` made.
fn built(folder: &Path, profile: &str, name: &str) -> Result<PathBuf, String> {
    let target = std::env::var_os("CARGO_TARGET_DIR").map_or(folder.join("target"), |t| folder.join(t));
    let file = format!("{}{name}{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX);
    let library = target.join(profile).join(file);
    if library.is_file() {
        Ok(library)
    } else {
        Err(format!("Cargo built no {}", library.display()))
    }
}

/// A path to read, with this system's own slashes throughout.
fn shown(path: &Path) -> String {
    path.display().to_string().replace('/', std::path::MAIN_SEPARATOR_STR)
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// What's in `folder`, by name, in order.
fn names_in(folder: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    let mut names: Vec<_> = entries
        .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    names.sort();
    Ok(names)
}

/// The first file in `folder` with this extension.
fn first_with(folder: &Path, extension: &str) -> Result<Option<String>, String> {
    let ends = format!(".{extension}");
    Ok(names_in(folder)?.into_iter().find(|n| n.ends_with(&ends)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gdextension_names_every_library_there() {
        let sample = "[configuration]\n\nentry_symbol = \"x\"\nreloadable = true\n\n[libraries]\n\nwindows = \"res://../target\"\n";
        let there = [
            "libruin_godot.linux.x86_64.so",
            "notes.txt",
            "ruin_godot.windows.x86_64.dll",
        ];
        assert_eq!(
            gdextension(sample, &there.map(str::to_owned)),
            "[configuration]\n\nentry_symbol = \"x\"\n\n[libraries]\n\n\
             linux.debug.x86_64 = \"bin/libruin_godot.linux.x86_64.so\"\n\
             linux.release.x86_64 = \"bin/libruin_godot.linux.x86_64.so\"\n\
             windows.debug.x86_64 = \"bin/ruin_godot.windows.x86_64.dll\"\n\
             windows.release.x86_64 = \"bin/ruin_godot.windows.x86_64.dll\"\n"
        );
    }
}
