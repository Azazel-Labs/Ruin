//! Finding what's already installed, wherever it is. Nothing here changes anything.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::list::{FoundBy, How, RustPart, Tool, Version, Way};
use super::openharmony;
use crate::{android, newer, said, version};

/// Where to look.
pub(crate) struct Places {
    /// The repository.
    pub(crate) root: PathBuf,
    /// The folder tools are installed in, once one was chosen.
    pub(crate) sdks: Option<PathBuf>,
    /// The Android SDK, there or where Android Studio put it.
    pub(crate) android: Option<PathBuf>,
    rust: Option<Rust>,
}

struct Rust {
    version: String,
    sysroot: PathBuf,
    host: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    /// Its version, or nothing when it doesn't matter.
    pub(crate) version: String,
    /// The program, or its folder.
    pub(crate) at: PathBuf,
    /// It's in the folder for them, where a build finds it by a variable or the PATH.
    pub(crate) ours: bool,
}

fn found(version: impl Into<String>, at: PathBuf) -> Option<Found> {
    Some(Found {
        version: version.into(),
        at,
        ours: false,
    })
}

impl Places {
    pub(crate) fn new(root: &Path, sdks: Option<PathBuf>) -> Places {
        Places {
            android: android::root(sdks.as_deref()),
            rust: rust(root),
            root: root.to_owned(),
            sdks,
        }
    }

    /// The best there is of a tool: the wanted version itself, or else the newest.
    pub(crate) fn find(&self, tool: &'static Tool, wanted: &str) -> Option<Found> {
        // What a variable says is what a build takes, whatever else there is.
        if let Some(it) = self.named(tool) {
            return Some(it);
        }
        let exactly = matches!(tool.version, Version::Exactly(..));
        self.elsewhere(tool)
            .into_iter()
            .chain(self.ours(tool))
            .max_by_key(|f| (exactly && f.version == wanted, version(&f.version)))
    }

    /// The one that its variable names, when that's set.
    fn named(&self, tool: &'static Tool) -> Option<Found> {
        let (FoundBy::Folder(name) | FoundBy::Program(name)) = tool.found_by else {
            return None;
        };
        let at = env(name)?;
        let version = match tool.name {
            "java" => return java(&at.join("bin").join(exe("java"))),
            "mgba" => mgba(&at)?,
            "melonds" => melonds(&at)?,
            "openfpga-sdk" => openfpga(&at)?,
            "openharmony-sdk" => openharmony::sdk(&at)?,
            "playdate-sdk" => playdate(&at)?,
            // Its name has it.
            "godot" => number(&at.file_name()?.to_string_lossy()),
            "dxc" => dxc(&said(Command::new(&at).arg("--version")).ok()?)?,
            _ => says(&at)?,
        };
        found(version, at)
    }

    /// The ones in the folder for them: `FOLDER/NAME/VERSION`.
    fn ours(&self, tool: &'static Tool) -> Vec<Found> {
        let How::Archive { program, .. } = tool.how else {
            let version: fn(&Path) -> Option<String> = match tool.name {
                "mgba" => mgba,
                "melonds" => melonds,
                "openharmony-sdk" => openharmony::sdk,
                "openharmony-ability" => openharmony::ability,
                _ => return vec![],
            };
            let Some(dir) = &self.sdks else { return vec![] };
            let dir = dir.join(tool.name);
            let all = folders(&dir).into_iter().chain([dir]);
            let known = |at: PathBuf| {
                Some(Found {
                    version: version(&at)?,
                    at,
                    ours: true,
                })
            };
            return all.filter_map(known).collect();
        };
        let Some(dir) = &self.sdks else { return vec![] };
        let known = |dir: PathBuf| {
            let program = inside(&dir, program)?;
            Some(Found {
                version: number(&dir.file_name()?.to_string_lossy()),
                at: match tool.found_by {
                    FoundBy::Folder(_) => program.parent()?.parent()?.to_owned(),
                    _ => program,
                },
                ours: true,
            })
        };
        folders(&dir.join(tool.name)).into_iter().filter_map(known).collect()
    }

    /// The one that's installed as its vendor does it.
    fn elsewhere(&self, tool: &'static Tool) -> Option<Found> {
        if let How::Rust(part) = tool.how {
            return self.rust(tool.name, part);
        }
        if let Way::Android(part, _) = tool.way(std::env::consts::OS, std::env::consts::ARCH) {
            return android_part(self.android.as_deref()?, part);
        }
        let home = home();
        let os = std::env::consts::OS;
        match tool.name {
            "android-tools" => {
                let all = folders(&self.android.as_ref()?.join("cmdline-tools"));
                all.into_iter()
                    .filter(|d| inside(d, "bin/sdkmanager").is_some())
                    .filter_map(|d| found(revision(&d)?, d))
                    .max_by_key(|f| version(&f.version))
            }
            "java" => java(&on_path("java")?),
            "dotnet" => dotnet(&on_path("dotnet")?),
            "playdate-sdk" => {
                let at = match os {
                    "windows" => home?.join("Documents").join("PlaydateSDK"),
                    "macos" => home?.join("Developer").join("PlaydateSDK"),
                    _ => home?.join("PlaydateSDK"),
                };
                found(playdate(&at)?, at)
            }
            "chrome" => {
                let at = env("CHROME").or_else(|| {
                    // Where the web checks look (scripts/web-draws.mjs).
                    [
                        "C:/Program Files/Google/Chrome/Application/chrome.exe",
                        "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
                        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                        "/usr/bin/google-chrome",
                        "/usr/bin/chromium",
                    ]
                    .map(PathBuf::from)
                    .into_iter()
                    .find(|p| p.is_file())
                });
                found("", at?)
            }
            "xcode" if os == "macos" => {
                let at = said(Command::new("xcode-select").arg("-p")).ok()?;
                found(
                    number(&said(Command::new("xcodebuild").arg("-version")).ok()?),
                    at.trim().into(),
                )
            }
            "unity" => {
                let editors = match os {
                    "windows" => env("ProgramFiles")?.join("Unity"),
                    "macos" => PathBuf::from("/Applications/Unity"),
                    _ => home?.join("Unity"),
                };
                newest(&editors.join("Hub").join("Editor"))
            }
            "unreal" => unreals()
                .into_iter()
                .filter_map(|at| found(unreal(&at)?, at))
                .max_by_key(|f| version(&f.version)),
            "pebble-tool" => {
                let at = on_path("pebble").or_else(|| {
                    let at = home?.join(".local").join("bin").join("pebble");
                    at.is_file().then_some(at)
                })?;
                found(says(&at)?, at)
            }
            "pebble-sdk" => {
                let all = match os {
                    "macos" => home?.join("Library").join("Application Support").join("Pebble SDK"),
                    _ => home?.join(".local").join("share").join("pebble-sdk"),
                };
                newest(&all.join("SDKs"))
            }
            "rust-for-esp32-s3" => {
                // `espup` calls it that.
                let all = said(Command::new("rustup").args(["toolchain", "list"])).ok()?;
                all.lines()
                    .any(|t| t.split_whitespace().next() == Some("esp"))
                    .then_some(())?;
                let says = |arg: &[&str]| said(Command::new("rustc").arg("+esp").args(arg)).ok();
                found(
                    number(&says(&["--version"])?),
                    says(&["--print", "sysroot"])?.trim().into(),
                )
            }
            "linux-screen" if os == "linux" => {
                let libraries = ["--exists", "libinput", "libudev", "libseat", "xkbcommon"];
                said(Command::new("pkg-config").args(libraries)).ok()?;
                found("", "/usr".into())
            }
            "linux-vm" if os == "linux" => {
                on_path("cloud-localds")?;
                found("", on_path("qemu-system-x86_64")?)
            }
            "qemu" => {
                let at = on_path("qemu-system-x86_64")?;
                found(says(&at)?, at)
            }
            "mgba"
            | "melonds"
            | "godot"
            | "openfpga-sdk"
            | "linux-screen"
            | "linux-vm"
            | "openharmony-ability"
            | "openharmony-sdk"
            | "oniro-emulator"
            | "xcode" => None,
            // The rest are programs of their own name.
            name => {
                let at = on_path(name)?;
                found(says(&at)?, at)
            }
        }
    }

    fn rust(&self, name: &str, part: RustPart) -> Option<Found> {
        let rust = self.rust.as_ref()?;
        let libraries = rust.sysroot.join("lib").join("rustlib");
        let at = match (part, name) {
            (RustPart::Itself, _) => return found(&rust.version, rust.sysroot.clone()),
            (RustPart::Target, target) => libraries.join(target).join("lib"),
            (RustPart::Component, "rust-src") => libraries.join("src").join("rust").join("library"),
            (RustPart::Component, _) => libraries.join(&rust.host).join("bin").join(exe("llvm-objcopy")),
            (RustPart::Toolchain, _) => {
                let How::Rust(_) = super::list::tool(name)?.how else {
                    return None;
                };
                let wanted = super::list::tool(name)?.wanted(&self.root).ok()?;
                if rust.version == wanted {
                    return found(wanted, rust.sysroot.clone());
                }
                let all = said(Command::new("rustup").args(["toolchain", "list"])).ok()?;
                all.lines()
                    .any(|t| t.starts_with(&format!("{wanted}-")))
                    .then_some(())?;
                let sysroot = said(Command::new("rustc").args([&format!("+{wanted}"), "--print", "sysroot"])).ok()?;
                return found(wanted, sysroot.trim().into());
            }
        };
        at.exists().then(|| found("", at))?
    }

    /// Whether a tool that was found will do.
    pub(crate) fn will_do(tool: &Tool, found: &Found, wanted: &str) -> bool {
        match tool.version {
            Version::Exactly(..) => found.version == wanted,
            _ => !newer(wanted, &found.version),
        }
    }
}

/// The Rust that builds the repository.
fn rust(root: &Path) -> Option<Rust> {
    let rustc = |arg: &[&str]| said(Command::new("rustc").current_dir(root).args(arg)).ok();
    let about = rustc(&["-vV"])?;
    Some(Rust {
        version: number(&about),
        host: about.lines().find_map(|l| l.strip_prefix("host: "))?.trim().to_owned(),
        sysroot: rustc(&["--print", "sysroot"])?.trim().into(),
    })
}

/// A part of the Android SDK in `sdk`, by its name for sdkmanager.
fn android_part(sdk: &Path, part: &str) -> Option<Found> {
    let mut names = part.split(';');
    let folder = sdk.join(names.next()?);
    match (names.next(), names.next()) {
        // `platform-tools`
        (None, _) => found(revision(&folder)?, folder),
        // `ndk;30.0.1`: the newest is the one a build takes.
        (Some(_), None) => newest(&folder),
        // `system-images;android-36;google_apis;x86_64`
        _ => {
            let at = part.split(';').fold(sdk.to_owned(), |at, name| at.join(name));
            at.join("source.properties").is_file().then(|| found("", at))?
        }
    }
}

/// The version that a folder of the Android SDK says it is.
fn revision(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("source.properties")).ok()?;
    let (_, after) = text
        .split_once("Pkg.Revision=")
        .or(text.split_once("Pkg.Revision = "))?;
    after.split_whitespace().next().map(str::to_owned)
}

/// The Java that `program` starts, as it may be one that only starts another.
fn java(program: &Path) -> Option<Found> {
    let out = Command::new(program)
        .args(["-XshowSettings:properties", "-version"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stderr).into_owned();
    let property = |name: &str| {
        let (_, after) = text.split_once(&format!(" {name} = "))?;
        after.lines().next().map(str::trim)
    };
    found(property("java.version")?, property("java.home")?.into())
}

fn dotnet(program: &Path) -> Option<Found> {
    let all = said(Command::new(program).arg("--list-sdks")).ok()?;
    let newest = all.lines().map(number).max_by_key(|v| version(v))?;
    found(newest, program.to_owned())
}

fn playdate(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("VERSION.txt")).ok()?;
    Some(text.trim().to_owned())
}

/// The version of openfpgaOS's SDK in `dir`, which its list of files has in its first line.
fn openfpga(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("runtime").join("MANIFEST")).ok()?;
    let (_, after) = text.lines().next()?.split_once("SDK ")?;
    Some(number(after))
}

/// The version of mGBA whose library was built in `dir`: its list of changes starts with it.
fn mgba(dir: &Path) -> Option<String> {
    dir.join("build").join("libmgba.a").is_file().then_some(())?;
    let changes = std::fs::read_to_string(dir.join("src").join("CHANGES")).ok()?;
    Some(number(changes.split(':').next()?))
}

fn melonds(dir: &Path) -> Option<String> {
    dir.join("build")
        .join("src")
        .join("libcore.a")
        .is_file()
        .then_some(())?;
    let project = std::fs::read_to_string(dir.join("src").join("CMakeLists.txt")).ok()?;
    Some(number(
        project.split_once("project(melonDS")?.1.split_once("VERSION ")?.1,
    ))
}

/// Where Unreal Engines may be: where the launcher puts them, and where Windows' registry says.
fn unreals() -> Vec<PathBuf> {
    let mut all = Vec::new();
    match std::env::consts::OS {
        "windows" => {
            all.extend(
                env("ProgramFiles")
                    .map(|p| folders(&p.join("Epic Games")))
                    .unwrap_or_default(),
            );
            for key in [
                "HKLM\\SOFTWARE\\EpicGames\\Unreal Engine",
                "HKCU\\Software\\Epic Games\\Unreal Engine\\Builds",
            ] {
                let said = said(Command::new("reg").args(["query", key, "/s"])).unwrap_or_default();
                all.extend(
                    said.lines()
                        .filter_map(|l| Some(l.split_once("REG_SZ")?.1.trim().into())),
                );
            }
        }
        "macos" => all = folders(Path::new("/Users/Shared/Epic Games")),
        _ => all.extend(home().map(|h| folders(&h)).unwrap_or_default()),
    }
    all
}

/// The version of the Unreal Engine in `dir`.
fn unreal(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("Engine").join("Build").join("Build.version")).ok()?;
    let part = |name: &str| {
        let (_, after) = text.split_once(&format!("\"{name}\":"))?;
        after.split([',', '}']).next().map(str::trim)
    };
    Some(format!(
        "{}.{}.{}",
        part("MajorVersion")?,
        part("MinorVersion")?,
        part("PatchVersion")?
    ))
}

/// The version in what dxc says of itself: `dxcompiler.dll: 1.10(5607-b6a4228f)(1.10.2611.19) - 1.10.2611.19 (b6a4228f9)`.
fn dxc(text: &str) -> Option<String> {
    let (_, version) = text.split_once(" - ")?;
    Some(number(version))
}

/// The version that a program says it is.
fn says(program: &Path) -> Option<String> {
    let version = number(&said(Command::new(program).arg("--version")).ok()?);
    (!version.is_empty()).then_some(version)
}

/// The first word of `text` that is a version, or has one after its name: `v0.29.1`, `1.100.0`, `4.7.2-mono`.
pub(crate) fn number(text: &str) -> String {
    text.split(|c: char| c.is_whitespace() || matches!(c, '_' | '/' | '(' | ')'))
        .map(|w| w.trim_start_matches("jdk-").trim_start_matches('v'))
        .find(|w| w.starts_with(|c: char| c.is_ascii_digit()))
        .map(|w| w.split(['-', '+']).next().unwrap_or(w).to_owned())
        .unwrap_or_default()
}

/// The folder in `dir` that has the highest version for a name.
fn newest(dir: &Path) -> Option<Found> {
    let at = android::newest(dir)?;
    let name = at.file_name()?.to_string_lossy().into_owned();
    let from = name.find(|c: char| c.is_ascii_digit())?;
    found(&name[from..], at)
}

fn folders(dir: &Path) -> Vec<PathBuf> {
    let inside = std::fs::read_dir(dir).into_iter().flatten().flatten();
    inside.map(|e| e.path()).filter(|p| p.is_dir()).collect()
}

/// The program at `path` in `dir`, or in a folder of it, or in a folder of that. A `*` in it stands for anything.
pub(crate) fn inside(dir: &Path, path: &str) -> Option<PathBuf> {
    let mut level = vec![dir.to_owned()];
    for _ in 0..3 {
        if let Some(at) = level.iter().find_map(|d| at(d, path)) {
            return Some(at);
        }
        level = level.iter().flat_map(|d| folders(d)).collect();
    }
    None
}

fn at(dir: &Path, path: &str) -> Option<PathBuf> {
    let Some((folder, rest)) = path.split_once('/') else {
        let endings: &[&str] = if cfg!(windows) { &[".exe", ".bat"] } else { &[""] };
        let files = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path());
        return files
            .filter(|p| {
                let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                endings
                    .iter()
                    .filter_map(|e| name.strip_suffix(e))
                    .any(|n| matches(path, n))
                    && p.is_file()
            })
            // Beside Godot is one that opens a console with it, which has the longer name.
            .min_by_key(|p| p.as_os_str().len());
    };
    at(&dir.join(folder), rest)
}

/// Whether `name` is `pattern`, where a `*` stands for anything.
fn matches(pattern: &str, name: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == name,
        Some((start, rest)) => name
            .strip_prefix(start)
            .is_some_and(|n| (0..=n.len()).any(|i| n.is_char_boundary(i) && matches(rest, &n[i..]))),
    }
}

pub(crate) fn env(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

pub(crate) fn home() -> Option<PathBuf> {
    env("HOME").or_else(|| env("USERPROFILE"))
}

pub(crate) fn exe(name: &str) -> String {
    format!("{name}{}", std::env::consts::EXE_SUFFIX)
}

pub(crate) fn on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(exe(name)))
        .find(|p| p.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_found_in_what_programs_say() {
        for (text, version) in [
            ("espflash 4.7.0\n", "4.7.0"),
            ("v22.11.0", "22.11.0"),
            ("Wokwi CLI v0.29.1 (abcdef)", "0.29.1"),
            ("Pebble Tool v5.5.1 (active SDK: v4.44)", "5.5.1"),
            ("Xcode 26.2\nBuild version 17C52", "26.2"),
            ("rustc 1.100.0 (0ef1bc386 2026-11-09)\nbinary: rustc", "1.100.0"),
            ("10.0.405 [C:\\Program Files\\dotnet\\sdk]", "10.0.405"),
            ("4.7.2-mono", "4.7.2"),
            ("Godot_v4.7.2-stable_mono_win64.exe", "4.7.2"),
            ("jdk-21.0.13.1+2", "21.0.13.1"),
            ("no number here", ""),
        ] {
            assert_eq!(number(text), version, "{text}");
        }
        for text in [
            "dxcompiler.dll: 1.10(5607-b6a4228f)(1.10.2611.19) - 1.10.2611.19 (b6a4228f9)",
            "libdxcompiler.so: 1.10 - 1.10.2611.19 (b6a4228f9)",
        ] {
            assert_eq!(dxc(text).as_deref(), Some("1.10.2611.19"), "{text}");
        }
    }

    #[test]
    fn a_star_stands_for_anything() {
        assert!(matches("Godot_v*mono_*", "Godot_v4.7.2-stable_mono_win64"));
        assert!(!matches("Godot_v*mono_*", "Godot_v4.7.2-stable_win64"));
        assert!(matches("java", "java"));
        assert!(!matches("java", "javac"));
    }

    #[test]
    fn a_program_is_found_a_few_folders_down() {
        let dir = std::env::temp_dir().join(format!("ruin-xtask-inside-{}", std::process::id()));
        let bin = dir.join("jdk-21").join("Contents").join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join(exe("java")), "").unwrap();
        std::fs::write(bin.join(exe("javac")), "").unwrap();
        assert_eq!(inside(&dir, "bin/java"), Some(bin.join(exe("java"))));
        assert_eq!(inside(&dir, "bin/sdkmanager"), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
