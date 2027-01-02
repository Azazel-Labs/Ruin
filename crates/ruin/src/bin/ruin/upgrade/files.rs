//! A project's files: which ones an upgrade reads, which are Ruin's own, and which Ruin they're for.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::cargo;
use super::code::Language;
use super::rules::{Version, version};

/// What a file holds, by its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Holds {
    Html,
    Css,
    Code(Language),
    Cargo,
    /// Nothing that can be read here, such as an Unreal project's.
    Nothing,
}

impl Holds {
    fn of(path: &Path) -> Option<Holds> {
        if path.file_name()? == "Cargo.toml" {
            return Some(Holds::Cargo);
        }
        Some(match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "html" | "htm" => Holds::Html,
            "css" => Holds::Css,
            "rs" => Holds::Code(Language::Rust),
            "c" | "h" | "cc" | "cpp" | "cxx" | "hpp" | "hh" | "inl" | "m" | "mm" => Holds::Code(Language::C),
            // Godot's scenes hold strings alone.
            "cs" | "swift" | "java" | "kt" | "tscn" | "tres" => Holds::Code(Language::CSharp),
            "lua" => Holds::Code(Language::Lua),
            "gd" | "py" => Holds::Code(Language::Hash),
            "js" | "mjs" | "ts" => Holds::Code(Language::Script),
            "uproject" => Holds::Nothing,
            _ => return None,
        })
    }
}

pub struct File {
    pub path: PathBuf,
    /// Its path in the project, with `/`.
    pub name: String,
    pub holds: Holds,
    pub text: String,
}

#[derive(Default)]
pub struct Project {
    pub files: Vec<File>,
    /// The oldest Ruin that something in it asks for.
    pub version: Option<Version>,
    /// Ruin's own files in it: engine plugins, and what goes with the C API.
    pub own: BTreeSet<String>,
    pub unread: Vec<String>,
    /// Whether git keeps it.
    pub git: bool,
}

impl Project {
    pub fn read(root: &Path) -> Project {
        let mut project = Project::default();
        let (paths, git) = in_folder(root);
        project.git = git;
        let mut versions = Vec::new();
        // Where Ruin's own crates are.
        let mut crates: Vec<PathBuf> = Vec::new();
        for path in paths {
            let name = (path.strip_prefix(root).unwrap_or(&path).display().to_string()).replace('\\', "/");
            let own = own(&name);
            if let Some(own) = own {
                project.own.insert(own.into());
                versions.extend(plugin(&path, &name));
            }
            let Some(holds) = Holds::of(&path) else { continue };
            // What a link leads to is elsewhere in the project, or not its own.
            if !std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                project.unread.push(name);
                continue;
            };
            let Ok(text) = String::from_utf8(bytes) else {
                if own.is_none() {
                    project.unread.push(name);
                }
                continue;
            };
            if holds == Holds::Cargo {
                versions.extend(cargo::asked(&text).into_iter().filter_map(|r| version(&text[r])));
                if cargo::is_ruins(&text) {
                    crates.extend(path.parent().map(Path::to_owned));
                    continue;
                }
            }
            if own.is_some() {
                continue;
            }
            if is_binding(&name, &text) {
                project.own.insert(name);
                continue;
            }
            project.files.push(File {
                path,
                name,
                holds,
                text,
            });
        }
        // A copy of Ruin's repository, or of a crate from it.
        project.files.retain(|f| !crates.iter().any(|c| f.path.starts_with(c)));
        let named = |c: &PathBuf| {
            c.strip_prefix(root)
                .unwrap_or(c)
                .display()
                .to_string()
                .replace('\\', "/")
        };
        project.own.extend(crates.iter().map(named));
        project.version = versions.into_iter().min();
        project
    }
}

/// The files of a project in the order of their names, and whether git keeps it, which then says which are its own.
pub(crate) fn in_folder(root: &Path) -> (Vec<PathBuf>, bool) {
    let kept = in_git(root);
    let git = kept.is_some();
    let mut paths = kept.unwrap_or_else(|| {
        let mut paths = Vec::new();
        walk(root, &mut paths);
        paths
    });
    paths.sort();
    paths.dedup();
    (paths, git)
}

/// What git has of the folder, or would take.
fn in_git(root: &Path) -> Option<Vec<PathBuf>> {
    let found = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let names = String::from_utf8(found.stdout).ok()?;
    let paths = names.split('\0').filter(|n| !n.is_empty()).map(|n| root.join(n));
    // One that git still has and the folder doesn't.
    Some(paths.filter(|p| p.symlink_metadata().is_ok()).collect())
}

/// All that's in a folder, but for the folders that builds fill.
fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    const BUILT: [&str; 7] = [
        "target",
        "node_modules",
        "Library",
        "Intermediate",
        "Binaries",
        "Saved",
        "DerivedDataCache",
    ];
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        match entry.file_type() {
            Ok(t) if t.is_dir() && !name.starts_with('.') && !BUILT.contains(&&*name) => walk(&entry.path(), out),
            Ok(t) if t.is_file() => out.push(entry.path()),
            _ => {}
        }
    }
}

/// The folder of Ruin's own that `name` is in, if it's in one: an engine plugin, which its new bundle replaces.
fn own(name: &str) -> Option<&str> {
    ["RuinUnreal", "RuinKit", "com.azazel-labs.ruin", "addons/ruin"]
        .iter()
        .find_map(|own| {
            let ends = |i: usize| i + own.len();
            let whole = |i: usize| (i == 0 || name[..i].ends_with('/')) && name[ends(i)..].starts_with('/');
            name.match_indices(own)
                .find(|(i, _)| whole(*i))
                .map(|(i, _)| &name[..ends(i)])
        })
}

/// The release that a file of an engine plugin says it's of.
fn plugin(path: &Path, name: &str) -> Option<Version> {
    let field = match name.rsplit('/').next()? {
        "RuinUnreal.uplugin" | "RuinKit.uplugin" => "\"VersionName\"",
        "package.json" if name.ends_with("com.azazel-labs.ruin/package.json") => "\"version\"",
        _ => return None,
    };
    let text = std::fs::read_to_string(path).ok()?;
    let value = text[text.find(field)? + field.len()..].trim_start().strip_prefix(':')?;
    let value = value.trim_start().strip_prefix('"')?;
    // One copied out of Ruin's repository has a number of its own, which is less than any bundle's.
    version(&value[..value.find('"')?]).filter(|v| *v >= [0, 219, 0])
}

/// Whether a file is one of those that go with the C API: its header, or what C# and Lua call it through.
fn is_binding(name: &str, text: &str) -> bool {
    const BINDINGS: [&str; 22] = [
        "ruin.h",
        "ruin_by_name.hpp",
        "ruin_element.hpp",
        "ruin_kit.h",
        "ruin.lua",
        "ruin_native.lua",
        "Ruin.cs",
        "Ruin.g.cs",
        "ByName.cs",
        "Charts3D.cs",
        "Curves3D.cs",
        "Drawing.cs",
        "Element.cs",
        "Element.g.cs",
        "RuinElement.swift",
        "Follow.cs",
        "Gizmos3D.cs",
        "Model.cs",
        "Narrator.cs",
        "Show3D.cs",
        "Solids3D.cs",
        "View3D.cs",
    ];
    let file = name.rsplit('/').next().unwrap_or(name);
    BINDINGS.contains(&file) && text.lines().take(3).any(|l| l.contains(&format!("{file}: ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruins_own() {
        assert_eq!(own("Plugins/RuinUnreal/Source/a.cpp"), Some("Plugins/RuinUnreal"));
        assert_eq!(own("addons/ruin/RuinPage.cs"), Some("addons/ruin"));
        assert_eq!(own("addons/ruins/a.cs"), None);
        assert_eq!(own("MyRuinUnreal/a.cpp"), None);
        assert!(is_binding("lib/ruin.h", "// ruin.h: Ruin's C API.\n"));
        assert!(!is_binding("Game/Model.cs", "using System;\n"));
    }
}
