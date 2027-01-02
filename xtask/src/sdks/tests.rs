use super::list::{How, RustPart};
use super::*;

const SYSTEMS: [(&str, &str); 6] = [
    ("windows", "x86_64"),
    ("windows", "aarch64"),
    ("macos", "aarch64"),
    ("macos", "x86_64"),
    ("linux", "x86_64"),
    ("linux", "aarch64"),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
}

fn read(file: &str) -> String {
    std::fs::read_to_string(root().join(file)).unwrap_or_else(|e| panic!("{file}: {e}"))
}

fn args(line: &str) -> Result<Args, String> {
    parse(line.split_whitespace().map(str::to_owned))
}

#[test]
fn reads_what_to_do() {
    let a = args("install godot espflash --to D:/sdks --yes --accept playdate-sdk").unwrap();
    assert_eq!(a.task, Task::Install);
    assert_eq!(a.names, ["godot", "espflash"]);
    assert_eq!(a.to, Some("D:/sdks".into()));
    assert!(a.yes && !a.extras);
    assert_eq!(a.accept, ["playdate-sdk"]);
    assert_eq!(args("").unwrap().task, Task::Check);
    assert_eq!(args("android").unwrap().names, ["android"]);
    assert!(args("env --github").unwrap().github);
    assert!(args("--github").is_err());
    assert!(args("install --accept godot").is_err(), "Godot asks for nothing");
    assert!(args("install --to").is_err());
}

#[test]
fn every_name_in_the_list_is_a_tool_and_every_tool_is_needed() {
    let mut used = BTreeSet::new();
    for platform in PLATFORMS {
        // A name means the platform first, so what it brings has to include the tool.
        let brings = platform.needs().any(|t| t.name == platform.name);
        assert_eq!(tool(platform.name).is_some(), brings, "{} is two things", platform.name);
        for name in platform.needs.iter().copied().flatten().chain(platform.extras) {
            assert!(
                tool(name).is_some(),
                "{} needs {name}, which isn't a tool",
                platform.name
            );
            used.insert(*name);
        }
    }
    for tool in TOOLS {
        assert!(used.contains(tool.name), "nothing needs {}", tool.name);
        assert_eq!(TOOLS.iter().filter(|t| t.name == tool.name).count(), 1, "{}", tool.name);
    }
}

#[test]
fn every_tool_can_be_had_or_says_why_not() {
    for tool in TOOLS {
        for (os, arch) in SYSTEMS {
            if let Way::Elsewhere(why) = tool.way(os, arch) {
                assert!(!why.is_empty());
                assert_eq!(why, tool.elsewhere, "{} on {os} {arch} doesn't say why", tool.name);
            }
        }
        let How::Archive { from, files, .. } = tool.how else {
            continue;
        };
        assert!(from.starts_with("https://"), "{}", tool.name);
        for file in files {
            let digits = file.sum.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
            let checksum = digits && [40, 64, 128].contains(&file.sum.len());
            assert!(checksum || file.sum.starts_with('.'), "{} {}", tool.name, file.name);
        }
    }
}

/// What the repository says elsewhere is what's installed.
#[test]
fn versions_in_files_are_found() {
    for (name, part) in [
        ("rust", "1."),
        ("wasm-bindgen", "0.2."),
        ("unity", "6000."),
        ("unreal", "5."),
        ("mgba", "0."),
        ("melonds", "1."),
        ("openharmony-ability", "1."),
    ] {
        let version = tool(name).unwrap().wanted(root()).unwrap();
        assert!(version.starts_with(part), "{name} {version}");
    }
}

/// The versions that workflows have to write themselves are the list's.
#[test]
fn the_workflows_use_the_same_versions() {
    let wanted = |name: &str| tool(name).unwrap().wanted(root()).unwrap();
    let bindgen = format!("wasm-bindgen@{}", wanted("wasm-bindgen"));
    for file in ["ci.yml", "careful.yml", "pages.yml"] {
        let text = read(&format!(".github/workflows/{file}"));
        // (One that's read from the commit's own Cargo.lock is the commit's.)
        for line in text
            .lines()
            .filter(|l| l.contains("wasm-bindgen@") && !l.contains("wasm-bindgen@${{"))
        {
            assert!(line.contains(&bindgen), "{file} has {line}, not {bindgen}");
        }
    }
    let gba = format!("RUSTUP_TOOLCHAIN: {}", wanted("rust-for-gba"));
    for file in ["ci.yml", "nightly.yml"] {
        assert!(
            read(&format!(".github/workflows/{file}")).contains(&gba),
            "{file}: {gba}"
        );
    }
}

/// A new sample with a folder of its own is a platform in the list, or is named here as needing only Rust (and `lua`
/// and `luax` an interpreter, which their READMEs name).
#[test]
fn every_sample_with_a_folder_is_in_the_list() {
    let only_rust = [
        "audio-plugin",
        "backend3d",
        "binding",
        "c",
        "film",
        "fonts",
        "inventory",
        "lua",
        "luax",
        "lumina",
        "novel",
        "python",
        "rhai",
        "rune",
        "rust",
        "small",
    ];
    let missing: Vec<_> = std::fs::read_dir(root().join("examples"))
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().into_string().unwrap())
        .filter(|name| !only_rust.contains(&name.as_str()) && PLATFORMS.iter().all(|p| p.name != name))
        .collect();
    assert!(missing.is_empty(), "add to xtask/src/sdks/list.rs: {missing:?}");
}

#[test]
fn every_target_the_samples_name_is_in_the_list() {
    for (sample, target) in [
        ("examples/esp32/board/.cargo/config.toml", "riscv32imc-unknown-none-elf"),
        (
            "examples/epaper/board/.cargo/config.toml",
            "riscv32imc-unknown-none-elf",
        ),
        ("examples/pico/board/.cargo/config.toml", "thumbv6m-none-eabi"),
        ("examples/flipper/board/.cargo/config.toml", "thumbv7em-none-eabihf"),
        ("examples/apple-watch/README.md", "aarch64-apple-watchos"),
        ("examples/wear/README.md", "armv7-linux-androideabi"),
        ("examples/ios/README.md", "aarch64-apple-ios-sim"),
        ("examples/harmony/README.md", "aarch64-unknown-linux-ohos"),
        ("examples/tv/README.md", "aarch64-apple-tvos-sim"),
    ] {
        assert!(read(sample).contains(target), "{sample}");
        assert!(matches!(tool(target).unwrap().how, How::Rust(RustPart::Target)));
    }
}

#[test]
fn a_platform_brings_its_tools_and_a_tool_only_itself() {
    let names = |line: &str, extras| -> Vec<_> {
        let names: Vec<_> = line.split_whitespace().map(str::to_owned).collect();
        chosen(&names, extras).unwrap().iter().map(|t| t.name).collect()
    };
    assert_eq!(names("espflash", true), ["espflash"]);
    assert_eq!(names("godot csharp", false), ["godot", "dotnet"]);
    assert!(!names("android", false).contains(&"android-emulator"));
    assert!(names("android", true).contains(&"android-emulator"));
    assert_eq!(names("", false).contains(&"xcode"), cfg!(target_os = "macos"));
    assert!(chosen(&["amiga".to_owned()], false).is_err_and(|e| e.contains("godot")));
}

#[test]
fn an_older_version_is_old_and_another_one_can_be() {
    let found = |version: &str| Found {
        version: version.into(),
        at: "here".into(),
        ours: false,
    };
    let will_do = |name: &str, here: &str, wanted: &str| Places::will_do(tool(name).unwrap(), &found(here), wanted);
    assert!(will_do("godot", "4.10", "4.7.2"));
    assert!(!will_do("godot", "4.7.1", "4.7.2"));
    assert!(will_do("chrome", "", ""));
    assert!(will_do("wasm-bindgen", "0.2.130", "0.2.130"));
    assert!(!will_do("wasm-bindgen", "0.2.131", "0.2.130"));
}

#[test]
fn a_platform_with_older_tools_is_ready_and_one_without_them_isnt() {
    let row = |name: &str, state| Row {
        tool: tool(name).unwrap(),
        wanted: String::new(),
        way: Way::Hand(""),
        state,
    };
    let here = || Found {
        version: "1".into(),
        at: "here".into(),
        ours: false,
    };
    let csharp = PLATFORMS.iter().find(|p| p.name == "csharp").unwrap();
    assert_eq!(stands(csharp, &[row("dotnet", State::Ready(here()))]), "✓ ready");
    assert_eq!(
        stands(csharp, &[row("dotnet", State::Old(here()))]),
        "✓ ready (older: dotnet)"
    );
    assert_eq!(stands(csharp, &[row("dotnet", State::Missing)]), "✗ needs dotnet");
}

#[test]
fn shells_get_paths_whole() {
    assert_eq!(set(true, "MGBA", "D:\\it's here"), "$env:MGBA = 'D:\\it''s here'");
    assert_eq!(set(false, "MGBA", "/it's here"), "export MGBA='/it'\\''s here'");
    assert!(add_to_path(true, "D:\\a b").starts_with("$env:PATH = 'D:\\a b;' + "));
}

#[test]
fn finds_the_newest_version_where_vendors_say_it() {
    for (address, version) in [
        ("https://github.com/esp-rs/espflash/releases/tag/v4.7.0", "4.7.0"),
        (
            "https://github.com/godotengine/godot/releases/tag/4.7.2-stable",
            "4.7.2",
        ),
        (
            "https://github.com/adoptium/temurin21-binaries/releases/tag/jdk-21.0.13.1%2B2",
            "21.0.13.1",
        ),
        (
            "https://download.panic.com/playdate_sdk/Linux/PlaydateSDK-3.1.2.tar.gz",
            "3.1.2",
        ),
    ] {
        assert_eq!(version_in(address), version);
    }
    let package = |channel: u32, minor: u32| {
        format!(
            "<remotePackage path=\"emulator\"><revision>\n<major>37</major>\n<minor>{minor}</minor></revision>\
             <channelRef ref=\"channel-{channel}\"/></remotePackage>"
        )
    };
    let index = package(2, 4) + &package(0, 3);
    assert_eq!(android_newest(&index, "emulator"), Some("37.3".into()));
    assert_eq!(android_newest(&index, "ndk"), None);
}

#[test]
fn sizes_read_as_a_person_says_them() {
    assert_eq!(size(7_763_057), "8 MB");
    assert_eq!(size(1_895_447_397), "1.9 GB");
    assert_eq!(size(1_270_000_000_000), "1270 GB");
}
