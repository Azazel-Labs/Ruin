//! The one list of what Ruin's samples and engine integrations build with: which tools, at which version, from where.
//! `cargo xtask sdks` checks and installs from it, on a developer's machine and in the nightly. A new sample gets a
//! [`Platform`] here, and what it needs that nothing else did gets a [`Tool`].
//!
//! `cargo xtask sdks --newer` says what has a newer version than the list. After raising one, change its files' sizes
//! and checksums with it: they're from the vendor's own page or package index, or from GitHub's list of a release.

/// A sample or integration, and the tools it takes.
pub(crate) struct Platform {
    pub(crate) name: &'static str,
    pub(crate) what: &'static str,
    /// The names of the [`Tool`]s it's built with.
    pub(crate) needs: &'static [&'static [&'static str]],
    /// Those it can do without, such as an emulator, which are large: installed when named, or with `--extras`.
    pub(crate) extras: &'static [&'static str],
}

pub(crate) struct Tool {
    pub(crate) name: &'static str,
    pub(crate) title: &'static str,
    pub(crate) version: Version,
    pub(crate) how: How,
    /// What a person does where `how` has nothing, such as the vendor's own installer or an account: by system (any,
    /// when it's empty).
    pub(crate) by_hand: &'static [(&'static str, &'static str)],
    /// Why it can't be had on the other systems.
    pub(crate) elsewhere: &'static str,
    /// The disk space it takes, in megabytes, or about that.
    pub(crate) disk: u64,
    pub(crate) found_by: FoundBy,
    /// The license to agree to before it's downloaded, when nothing else asks.
    pub(crate) license: Option<&'static str>,
    pub(crate) newest: Newest,
}

pub(crate) enum Version {
    /// This one or a later one.
    Is(&'static str),
    /// The one a file in the repository has after some words, so that it's written down once, or a later one.
    In(&'static str, &'static str),
    /// The same as the file's, and no later one.
    Exactly(&'static str, &'static str),
    /// It has none that matters.
    Any,
}

pub(crate) enum How {
    /// A file to download.
    Archive {
        /// The address its name goes after, with `{v}` for the version, as in its name.
        from: &'static str,
        files: &'static [File],
        /// The program to look for in it, as [`super::find::inside`] does.
        program: &'static str,
    },
    /// A part of Rust, by rustup.
    Rust(RustPart),
    /// A part of the Android SDK, by its sdkmanager, which shows the license and asks: for which processor (any, when
    /// it's empty), its name there, and the bytes to download.
    Android(&'static [(&'static str, &'static str, u64)]),
    /// A few commands of its own (`install::own`), on these systems, and the bytes they download.
    Own(&'static [&'static str], u64),
    /// By nobody but a person: see [`Tool::by_hand`].
    Hand,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RustPart {
    Itself,
    Target,
    Component,
    Toolchain,
}

/// A download for one system.
pub(crate) struct File {
    /// As `std::env::consts` has them. With no processor, it runs on each.
    pub(crate) os: &'static str,
    pub(crate) arch: &'static str,
    pub(crate) name: &'static str,
    /// Its checksum, or what the vendor adds to its address for the file that has it.
    pub(crate) sum: &'static str,
    pub(crate) bytes: u64,
}

/// How a build finds a tool that's in the folder for them.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum FoundBy {
    /// This variable has its folder.
    Folder(&'static str),
    /// This variable has the program.
    Program(&'static str),
    Path,
    /// It has a place of its own.
    Itself,
}

/// Who knows of a newer version.
#[derive(Clone, Copy)]
pub(crate) enum Newest {
    /// The address that leads to it, which ends in the version, or in a file with it in its name.
    LeadsTo(&'static str),
    /// The address of a file that says it.
    Says(&'static str),
    /// Android's package index, under this name.
    Android(&'static str),
    Unknown,
}

const WINDOWS: &str = "windows";
const MAC: &str = "macos";
const LINUX: &str = "linux";
const X64: &str = "x86_64";
const ARM64: &str = "aarch64";

const fn file(os: &'static str, arch: &'static str, bytes: u64, name: &'static str, sum: &'static str) -> File {
    File {
        os,
        arch,
        name,
        sum,
        bytes,
    }
}

/// What a tool is when it doesn't say.
const TOOL: Tool = Tool {
    name: "",
    title: "",
    version: Version::Any,
    how: How::Hand,
    by_hand: &[],
    elsewhere: "",
    disk: 0,
    found_by: FoundBy::Itself,
    license: None,
    newest: Newest::Unknown,
};

const fn target(name: &'static str, title: &'static str) -> Tool {
    Tool {
        name,
        title,
        how: How::Rust(RustPart::Target),
        disk: 150,
        ..TOOL
    }
}

const ANDROID: &[&str] = &[
    "java",
    "android-tools",
    "android-platform-tools",
    "android-build-tools",
    "android-platform",
    "android-ndk",
];
const SMALL_CHIPS: &[&str] = &["rust-src", "llvm-tools"];
const NONE: &[&str] = &[];

const fn platform(
    name: &'static str,
    what: &'static str,
    needs: &'static [&'static [&'static str]],
    extras: &'static [&'static str],
) -> Platform {
    Platform {
        name,
        what,
        needs,
        extras,
    }
}

const PPSSPP: &str = if cfg!(windows) { "PPSSPPWindows64" } else { "PPSSPPSDL" };

pub(crate) const PLATFORMS: &[Platform] = &[
    platform(
        "web",
        "The playground, in a browser",
        &[&["wasm32-unknown-unknown", "wasm-bindgen", "node", "chrome"]],
        NONE,
    ),
    platform(
        "cloud-phone",
        "Cloud Phone, a browser on a server for phones with buttons",
        &[&["wasm32-unknown-unknown", "wasm-bindgen", "node", "chrome"]],
        NONE,
    ),
    platform(
        "android",
        "Android phones and tablets",
        &[ANDROID, &["aarch64-linux-android"]],
        &["x86_64-linux-android", "android-emulator", "android-phone-image"],
    ),
    platform(
        "harmony",
        "HarmonyOS phones and tablets",
        &[&[
            "aarch64-unknown-linux-ohos",
            "openharmony-sdk",
            "openharmony-ability",
            "java",
            "node",
        ]],
        &["x86_64-unknown-linux-ohos", "oniro-emulator", "qemu"],
    ),
    platform(
        "wear",
        "Wear OS watches",
        &[ANDROID, &["armv7-linux-androideabi"]],
        &["x86_64-linux-android", "android-emulator", "android-watch-image"],
    ),
    platform(
        "car",
        "Android Automotive, the Android built into cars",
        &[ANDROID, &["x86_64-linux-android"]],
        &["android-emulator", "android-car-image"],
    ),
    platform(
        "tv",
        "Android TV and Google TV",
        &[ANDROID, &["x86_64-linux-android"]],
        &["android-emulator", "android-tv-image"],
    ),
    platform(
        "ios",
        "iPhone and iPad",
        &[&["xcode", "aarch64-apple-ios", "aarch64-apple-ios-sim"]],
        NONE,
    ),
    platform(
        "apple-watch",
        "Apple Watch",
        &[&["xcode", "aarch64-apple-watchos", "aarch64-apple-watchos-sim"]],
        NONE,
    ),
    platform(
        "linux-phone",
        "Linux phones, with Phosh or Plasma Mobile",
        &[&["rust"]],
        &["linux-phone-vm"],
    ),
    platform("unreal", "Unreal Engine", &[&["unreal"]], NONE),
    platform("unity", "Unity", &[&["unity"]], NONE),
    platform("godot", "Godot, with GDScript and C#", &[&["godot", "dotnet"]], NONE),
    platform("bevy", "Bevy", &[&["rust"]], NONE),
    platform(
        "macroquad",
        "macroquad, also in a browser",
        &[&["rust", "wasm32-unknown-unknown"]],
        NONE,
    ),
    platform("csharp", "The C# bindings", &[&["dotnet"]], NONE),
    platform("playdate", "Playdate", &[SMALL_CHIPS, &["playdate-sdk"]], NONE),
    platform("gba", "Game Boy Advance", &[SMALL_CHIPS, &["rust-for-gba"]], &["mgba"]),
    platform(
        "pocket",
        "Analogue Pocket, on openfpgaOS",
        &[&[
            "riscv32imafc-unknown-none-elf",
            "openfpga-sdk",
            "riscv64-unknown-elf-gcc",
        ]],
        NONE,
    ),
    platform("nds", "Nintendo DS", &[&["rust-for-gba"]], &["melonds"]),
    platform("3ds", "Nintendo 3DS", &[&["rust-for-gba", "devkitarm"]], &["azahar"]),
    platform(
        "vita",
        "PS Vita",
        &[&["rust-for-vita", "vitasdk", "cargo-vita"]],
        &["vita3k"],
    ),
    platform("psp", "Sony PSP", &[&["rust-for-psp", "cargo-psp"]], &["ppsspp"]),
    platform(
        "esp32",
        "ESP32-C3",
        &[&["riscv32imc-unknown-none-elf", "llvm-tools", "espflash"]],
        &["wokwi-cli"],
    ),
    platform(
        "pico",
        "Raspberry Pi Pico",
        &[&["thumbv6m-none-eabi", "llvm-tools", "picotool"]],
        &["node"],
    ),
    platform(
        "flipper",
        "Flipper Zero",
        &[&["thumbv7em-none-eabihf"]],
        &["flipper-emulator"],
    ),
    platform(
        "calculator",
        "TI-89",
        &[SMALL_CHIPS, &["calculator-assembler"]],
        &["mame"],
    ),
    platform(
        "numworks",
        "NumWorks calculators",
        &[&["thumbv7em-none-eabihf", "node", "arm-gcc"]],
        &["epsilon-simulator"],
    ),
    platform(
        "epaper",
        "Electronic paper, on an ESP32-C3",
        &[&["riscv32imc-unknown-none-elf", "llvm-tools", "espflash"]],
        &["wokwi-cli"],
    ),
    platform(
        "papers3",
        "The M5Stack PaperS3, on an ESP32-S3",
        &[&["rust", "rust-for-esp32-s3", "espflash"]],
        &["wokwi-cli"],
    ),
    platform(
        "pebble",
        "Pebble Time 2",
        &[SMALL_CHIPS, &["clang", "uv", "pebble-tool", "pebble-sdk"]],
        NONE,
    ),
    platform(
        "installer",
        "Linux with no desktop",
        &[&["linux-screen"]],
        &["linux-vm"],
    ),
    platform(
        "handheld",
        "A Linux retro handheld",
        &[&["linux-buttons"]],
        &["linux-vm"],
    ),
    platform(
        "ereader",
        "A reMarkable or a Kobo",
        &[&["armv7-unknown-linux-gnueabihf", "docker"]],
        NONE,
    ),
    platform("terminal", "A terminal", &[&["rust"]], &["linux-terminals"]),
    platform("streamdeck", "A Stream Deck", &[&["rust", "linux-usb"]], &[]),
    platform(
        "glasses",
        "Smart glasses: Meta Ray-Ban Display and the Even Realities G2",
        &[&["wasm32-unknown-unknown", "wasm-bindgen", "node"]],
        &["chrome"],
    ),
];

pub(crate) const TOOLS: &[Tool] = &[
    Tool {
        name: "rust",
        title: "Rust",
        // Of all the samples, Bevy asks for the newest.
        version: Version::In("examples/bevy/Cargo.toml", "\nrust-version = \""),
        how: How::Rust(RustPart::Itself),
        disk: 1200,
        ..TOOL
    },
    target("wasm32-unknown-unknown", "Rust for the web"),
    target("aarch64-linux-android", "Rust for Android phones"),
    target("armv7-linux-androideabi", "Rust for 32-bit Android, as on many watches"),
    target("x86_64-linux-android", "Rust for the Android emulator on a PC"),
    target("aarch64-unknown-linux-ohos", "Rust for HarmonyOS phones"),
    target("x86_64-unknown-linux-ohos", "Rust for the HarmonyOS emulator on a PC"),
    target("aarch64-apple-ios", "Rust for iPhone"),
    target("aarch64-apple-ios-sim", "Rust for the iPhone simulator"),
    target("aarch64-apple-watchos", "Rust for Apple Watch"),
    target("aarch64-apple-watchos-sim", "Rust for the Apple Watch simulator"),
    target("riscv32imc-unknown-none-elf", "Rust for the ESP32-C3"),
    target(
        "riscv32imafc-unknown-none-elf",
        "Rust for the Analogue Pocket's openfpgaOS",
    ),
    target("thumbv6m-none-eabi", "Rust for the Raspberry Pi Pico"),
    target(
        "thumbv7em-none-eabihf",
        "Rust for the Flipper Zero and NumWorks calculators",
    ),
    target("armv7-unknown-linux-gnueabihf", "Rust for e-readers"),
    Tool {
        name: "rust-src",
        title: "The source of Rust's library, to build it for small chips",
        how: How::Rust(RustPart::Component),
        disk: 60,
        ..TOOL
    },
    Tool {
        name: "llvm-tools",
        title: "Rust's linker and object tools",
        how: How::Rust(RustPart::Component),
        disk: 200,
        ..TOOL
    },
    Tool {
        name: "rust-for-gba",
        title: "The Rust that the samples for the Game Boy Advance, the Nintendo DS and the 3DS build with",
        version: Version::Is("1.100.0"),
        how: How::Rust(RustPart::Toolchain),
        disk: 1000,
        ..TOOL
    },
    Tool {
        name: "rust-for-vita",
        title: "The Rust that the PS Vita's sample builds with",
        version: Version::In("examples/vita/game/rust-toolchain.toml", "\nchannel = \""),
        how: How::Rust(RustPart::Toolchain),
        disk: 1000,
        ..TOOL
    },
    Tool {
        name: "rust-for-psp",
        title: "The Rust that the PSP's standard library is written against",
        version: Version::In("examples/psp/game/rust-toolchain.toml", "\nchannel = \""),
        how: How::Rust(RustPart::Toolchain),
        disk: 1000,
        ..TOOL
    },
    Tool {
        name: "rust-for-esp32-s3",
        title: "Espressif's Rust, for chips that Rust itself doesn't compile for",
        version: Version::In("examples/papers3/board/Cargo.toml", "\nrust-version = \""),
        by_hand: &[(
            "",
            "Install espup as its page says (https://github.com/esp-rs/espup), run `espup install --targets esp32s3`, \
             and set the variables it names",
        )],
        ..TOOL
    },
    Tool {
        name: "wasm-bindgen",
        title: "wasm-bindgen",
        // The tool and the crate must match.
        version: Version::Exactly("Cargo.lock", "\nname = \"wasm-bindgen\"\nversion = \""),
        how: How::Archive {
            from: "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/{v}/wasm-bindgen-{v}-",
            files: &[
                file(WINDOWS, "", 8_000_000, "x86_64-pc-windows-msvc.tar.gz", ".sha256sum"),
                file(MAC, ARM64, 8_000_000, "aarch64-apple-darwin.tar.gz", ".sha256sum"),
                file(MAC, X64, 8_500_000, "x86_64-apple-darwin.tar.gz", ".sha256sum"),
                file(LINUX, X64, 11_900_000, "x86_64-unknown-linux-musl.tar.gz", ".sha256sum"),
                file(
                    LINUX,
                    ARM64,
                    11_700_000,
                    "aarch64-unknown-linux-musl.tar.gz",
                    ".sha256sum",
                ),
            ],
            program: "wasm-bindgen",
        },
        disk: 35,
        found_by: FoundBy::Path,
        ..TOOL
    },
    Tool {
        name: "node",
        title: "Node.js, for the web checks, the Pico's emulator, the glasses and NumWorks' app builder",
        version: Version::Is("22"),
        by_hand: &[("", "Install version 22 or later: https://nodejs.org/en/download")],
        ..TOOL
    },
    Tool {
        name: "chrome",
        title: "Chrome, for the web checks and the glasses'",
        by_hand: &[(
            "",
            "Install it from https://www.google.com/chrome/, or set CHROME to a Chromium you have",
        )],
        ..TOOL
    },
    Tool {
        name: "java",
        title: "Java, for Android's tools",
        version: Version::Is("21.0.13.1"),
        how: How::Archive {
            from: "https://github.com/adoptium/temurin21-binaries/releases/download/jdk-{v}%2B2/OpenJDK21U-jdk_",
            files: &[
                file(
                    WINDOWS,
                    "",
                    205_447_663,
                    "x64_windows_hotspot_{v}_2.zip",
                    "bbebea1469996b276683c9299c227b294f85c847039c82633218186a4ad4fbf2",
                ),
                file(
                    MAC,
                    ARM64,
                    199_772_678,
                    "aarch64_mac_hotspot_{v}_2.tar.gz",
                    "48067f2b7c958ed104a9d8a5749be7d25220b0a356b4d2d1bcfaab3e16ad0b14",
                ),
                file(
                    MAC,
                    X64,
                    193_986_883,
                    "x64_mac_hotspot_{v}_2.tar.gz",
                    "1b5eff1741bb83d32e2e19aade71452bb42e40f047c01d3e178d438304c9a26d",
                ),
                file(
                    LINUX,
                    X64,
                    207_869_899,
                    "x64_linux_hotspot_{v}_2.tar.gz",
                    "bb8a93f9ae6e7a693b2b721e85dbeff26ae1a77447985a8d7afcdd9c7cf6222e",
                ),
                file(
                    LINUX,
                    ARM64,
                    206_031_041,
                    "aarch64_linux_hotspot_{v}_2.tar.gz",
                    "8c72816a6b308842d5ed1f13e5826b69c567da4784f7238d7e800efa71fe54b1",
                ),
            ],
            program: "bin/java",
        },
        disk: 330,
        found_by: FoundBy::Folder("JAVA_HOME"),
        newest: Newest::LeadsTo("https://github.com/adoptium/temurin21-binaries/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "android-tools",
        title: "Android's command-line tools",
        version: Version::Is("24.0"),
        how: How::Archive {
            from: "https://dl.google.com/android/repository/commandlinetools-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    148_405_829,
                    "win-17093898_latest.zip",
                    "967ec3b35648fec8bb5720e2745b04073767a1ce",
                ),
                file(
                    MAC,
                    ARM64,
                    148_818_148,
                    "mac_arm64-17093898_latest.zip",
                    "5b48dd166df0f8c1fd468a2420f1b763df069a9c",
                ),
                file(
                    MAC,
                    X64,
                    149_016_571,
                    "mac_x86_64-17093898_latest.zip",
                    "cb496b3939f2e07eb999cf766d5201641c485d2f",
                ),
                file(
                    LINUX,
                    "",
                    172_115_615,
                    "linux-17093898_latest.zip",
                    "004febf4fc1c08a429c3a8bb9811ce5b48c69652",
                ),
            ],
            program: "bin/sdkmanager",
        },
        disk: 175,
        license: Some("https://developer.android.com/studio/terms"),
        newest: Newest::Android("cmdline-tools;latest"),
        ..TOOL
    },
    Tool {
        name: "android-platform-tools",
        title: "Android's adb",
        version: Version::Is("37.0.3"),
        how: How::Android(&[("", "platform-tools", 9_000_000)]),
        disk: 17,
        newest: Newest::Android("platform-tools"),
        ..TOOL
    },
    Tool {
        name: "android-build-tools",
        title: "Android's build tools",
        version: Version::Is("36.0.0"),
        how: How::Android(&[("", "build-tools;36.0.0", 64_000_000)]),
        disk: 140,
        ..TOOL
    },
    Tool {
        name: "android-platform",
        title: "Android 16, to build against",
        version: Version::Is("36"),
        how: How::Android(&[("", "platforms;android-36", 66_000_000)]),
        disk: 140,
        ..TOOL
    },
    Tool {
        name: "android-ndk",
        title: "Android's NDK, its C compiler",
        version: Version::Is("30.0.16248370"),
        how: How::Android(&[("", "ndk;30.0.16248370", 739_000_000)]),
        disk: 2100,
        ..TOOL
    },
    Tool {
        name: "android-emulator",
        title: "Android's emulator",
        version: Version::Is("37.3.10"),
        how: How::Android(&[("", "emulator", 457_000_000)]),
        disk: 1100,
        newest: Newest::Android("emulator"),
        ..TOOL
    },
    Tool {
        name: "android-phone-image",
        title: "A phone with Android 16, for the emulator",
        how: How::Android(&[
            (X64, "system-images;android-36;google_apis;x86_64", 1_895_447_397),
            (ARM64, "system-images;android-36;google_apis;arm64-v8a", 1_872_691_175),
        ]),
        disk: 4400,
        ..TOOL
    },
    Tool {
        name: "android-watch-image",
        title: "A watch with Wear OS 6, for the emulator",
        how: How::Android(&[
            (
                X64,
                "system-images;android-36;android-wear-signed;x86_64",
                1_115_294_480,
            ),
            (
                ARM64,
                "system-images;android-36;android-wear-signed;arm64-v8a",
                1_138_277_876,
            ),
        ]),
        disk: 2100,
        ..TOOL
    },
    Tool {
        name: "android-car-image",
        title: "A car with Android 16, for the emulator",
        how: How::Android(&[
            (
                X64,
                "system-images;android-36.1;android-automotive;x86_64",
                1_536_986_492,
            ),
            (
                ARM64,
                "system-images;android-36.1;android-automotive;arm64-v8a",
                1_488_356_452,
            ),
        ]),
        disk: 5800,
        ..TOOL
    },
    Tool {
        name: "android-tv-image",
        title: "A Google TV with Android 16, for the emulator",
        how: How::Android(&[
            (X64, "system-images;android-36;google-tv;x86_64", 1_010_386_331),
            (ARM64, "system-images;android-36;google-tv;arm64-v8a", 995_232_986),
        ]),
        disk: 8400,
        ..TOOL
    },
    Tool {
        name: "xcode",
        title: "Xcode",
        version: Version::Is("26"),
        by_hand: &[(
            MAC,
            "Install it from the App Store, which wants an Apple account, open it once to read its license, and add iOS \
             and watchOS in Settings > Components",
        )],
        elsewhere: "Apple has its SDKs for a Mac only",
        ..TOOL
    },
    Tool {
        name: "unreal",
        title: "Unreal Engine",
        version: Version::In("examples/unreal/RuinUnreal.uproject", "\"EngineAssociation\": \""),
        by_hand: &[
            (
                LINUX,
                "Download it with an Epic account: https://www.unrealengine.com/linux",
            ),
            (
                "",
                "Install the Epic Games Launcher (https://www.unrealengine.com/download), sign in, and add this version in \
                 Unreal Engine > Library. Its options have the folder, and platforms to leave out",
            ),
        ],
        ..TOOL
    },
    Tool {
        name: "unity",
        title: "Unity",
        version: Version::In("examples/unity/ProjectSettings/ProjectVersion.txt", "m_EditorVersion: "),
        by_hand: &[(
            "",
            "Install Unity Hub (https://unity.com/download), sign in for a license, and add this version from \
             https://unity.com/releases/editor/archive. The Hub's settings have the folder",
        )],
        ..TOOL
    },
    Tool {
        name: "godot",
        title: "Godot with C#",
        version: Version::Is("4.7.2"),
        how: How::Archive {
            from: "https://github.com/godotengine/godot-builds/releases/download/{v}-stable/Godot_v{v}-stable_mono_",
            files: &[
                file(
                    WINDOWS,
                    X64,
                    116_582_061,
                    "win64.zip",
                    "79229fd112b0c9cbeab82363a4ef7be18ea70f1caf86bf912789335b136fbe7e01db0053a33461438c5da1c680c17bbb10040bd09bedc51221cd4423d0367757",
                ),
                file(
                    WINDOWS,
                    ARM64,
                    114_880_839,
                    "windows_arm64.zip",
                    "b458d0d9fd1b1f36081980dd07e402d71e667f042ab93c337d074ff03fbf3b2eccb3016f964155b7010051f67b928caefb9378fdaac00559e57167b9cf0466d1",
                ),
                file(
                    MAC,
                    "",
                    200_756_622,
                    "macos.universal.zip",
                    "0862c53d7158c7a67f745e2e46f90b68cf5343cbe8b95d6d4333c469e42ca104af9c121d1746a50e5d221a99d09d82ef7016495f8e0d09255842884ed0502795",
                ),
                file(
                    LINUX,
                    X64,
                    107_698_034,
                    "linux_x86_64.zip",
                    "1855960b27ee3ef5e66e5e228cced69d55637b24334a7411162687dcd077d8f9f645348cdb8eae984bec8135d49ed855a1e3a16476786b8bce60774fd8402d13",
                ),
                file(
                    LINUX,
                    ARM64,
                    106_869_118,
                    "linux_arm64.zip",
                    "4b8b700ea21bea16b1a2ed8bc3a266431604f0d6452c819e022bfadea33eb431269bd680b11cd9dab93fc1f487ae4a60d15ee511e5691a82c22a2753b428d263",
                ),
            ],
            program: GODOT,
        },
        disk: 320,
        found_by: FoundBy::Program("GODOT"),
        newest: Newest::LeadsTo("https://github.com/godotengine/godot/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "dotnet",
        title: "The .NET SDK",
        version: Version::Is("10.0.405"),
        how: How::Archive {
            from: "https://builds.dotnet.microsoft.com/dotnet/Sdk/{v}/dotnet-sdk-{v}-",
            files: &[
                file(
                    WINDOWS,
                    X64,
                    303_609_984,
                    "win-x64.zip",
                    "0f6f74b00a3a610520f722ae54ef00fdd5039df797eae23f42ed705a0d7d156759ca4aedbf888f5039d60d75e9a547e330e03e3f73a567a06c519fb09237c282",
                ),
                file(
                    WINDOWS,
                    ARM64,
                    293_823_643,
                    "win-arm64.zip",
                    "a96be4113967276934d3824b673339ed64eb1ec5420b101540453b7d47a235597885541de1cd0aba92d6b7ddb287d98681dbc9fa017cf431a66ec7dd20e6b8be",
                ),
                file(
                    MAC,
                    ARM64,
                    233_688_102,
                    "osx-arm64.tar.gz",
                    "4930fde3d05c805ea811953d18fdad639dc5b06d865a24a5cbfa19552ec136b5cd30795d73c9cac5df4ec7e3f8c9236df154d2edb3ee3adbee0156f674cf4543",
                ),
                file(
                    MAC,
                    X64,
                    241_733_781,
                    "osx-x64.tar.gz",
                    "7bfabbb3225bf94932bbc22e2bd736b4198c4411845de25e0f20c890acc018d3748932e243110a378d328e4fef46869e484d74078b180fbf596f5ded22db77e5",
                ),
                file(
                    LINUX,
                    X64,
                    243_163_691,
                    "linux-x64.tar.gz",
                    "04194d97c08e371b9a91fa0617ad23dc6b228d3f7c776201c01af1433d569f95f3f30c88c6617c3bbc70f54eb8b4c4333a8b02bdb3ec80fb684dce54e2a37da5",
                ),
                file(
                    LINUX,
                    ARM64,
                    235_455_556,
                    "linux-arm64.tar.gz",
                    "edd11c67120c01ca567547f5eaf018fbff6dad7f3bf09b2528b81f4e52c99aec931be3a486552578b988937ef3fabf7a097e9d9fdc91473c79503ae3cee8d7bb",
                ),
            ],
            program: "dotnet",
        },
        disk: 800,
        found_by: FoundBy::Path,
        newest: Newest::Says("https://builds.dotnet.microsoft.com/dotnet/Sdk/10.0/latest.version"),
        ..TOOL
    },
    Tool {
        name: "playdate-sdk",
        title: "The Playdate SDK",
        version: Version::Is("3.1.2"),
        // Panic publishes no checksum: this is the archive's when the nightly first had it.
        how: How::Archive {
            from: "https://download.panic.com/playdate_sdk/Linux/",
            files: &[file(
                LINUX,
                X64,
                33_810_967,
                "PlaydateSDK-{v}.tar.gz",
                "7e3d912611e82f79007afd2a3a9e68a19c8bfc7025b5f761805f21368470d793",
            )],
            program: "bin/pdc",
        },
        by_hand: &[(
            "",
            "Run Panic's installer, which shows its license and asks for the folder: https://play.date/dev/",
        )],
        disk: 120,
        found_by: FoundBy::Folder("PLAYDATE_SDK_PATH"),
        license: Some("https://play.date/dev/sdk-license/"),
        newest: Newest::LeadsTo("https://download.panic.com/playdate_sdk/Linux/PlaydateSDK-latest.tar.gz"),
        ..TOOL
    },
    Tool {
        name: "mgba",
        title: "mGBA, the Game Boy Advance emulator, built from its source",
        version: Version::In("examples/gba/mgba.sh", "\nversion="),
        how: How::Own(&[MAC, LINUX], 40_000_000),
        by_hand: &[(
            WINDOWS,
            "With CMake and WinLibs' gcc, run examples/gba/mgba.sh in Git's Bash, and set MGBA to where it is",
        )],
        disk: 120,
        found_by: FoundBy::Folder("MGBA"),
        newest: Newest::LeadsTo("https://github.com/mgba-emu/mgba/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "melonds",
        title: "melonDS, the Nintendo DS emulator, built from its source",
        version: Version::In("examples/nds/melonds.sh", "\nversion="),
        how: How::Own(&[MAC, LINUX], 40_000_000),
        by_hand: &[(
            WINDOWS,
            "With CMake and WinLibs' gcc, run examples/nds/melonds.sh in Git's Bash, and set MELONDS to where it is",
        )],
        disk: 200,
        found_by: FoundBy::Folder("MELONDS"),
        newest: Newest::LeadsTo("https://github.com/melonDS-emu/melonDS/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "openfpga-sdk",
        title: "openfpgaOS's SDK, with its emulator of the Analogue Pocket",
        version: Version::Is("1.0.0"),
        // The next ones run the Pocket's memory faster than its pins are known to stand. GitHub has no checksum of a tag's
        // archive: this is what it was when the sample was made.
        how: How::Archive {
            from: "https://github.com/openfpgaOS/openfpgaSDK/archive/refs/tags/",
            files: &[file(
                LINUX,
                "",
                11_828_046,
                "sdk-v{v}.tar.gz",
                "d4877fbb58b0e5dcf3423e9ac63474dd2d5e6f159d3271db98d0192fa8593038",
            )],
            program: "runtime/MANIFEST",
        },
        elsewhere: "Its emulator runs on Linux, and in WSL",
        disk: 40,
        found_by: FoundBy::Folder("OPENFPGA_SDK"),
        newest: Newest::LeadsTo("https://github.com/openfpgaOS/openfpgaSDK/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "riscv64-unknown-elf-gcc",
        title: "The C compiler for the Analogue Pocket's openfpgaOS",
        by_hand: &[(
            LINUX,
            "sudo apt-get install gcc-riscv64-unknown-elf, or your system's name for it",
        )],
        elsewhere: "On Windows, WSL has it: see examples/pocket/README.md",
        ..TOOL
    },
    Tool {
        name: "devkitarm",
        title: "devkitPro's tools and libraries for the Nintendo 3DS",
        by_hand: &[(
            "",
            "Install its group 3ds-dev as its page says (https://devkitpro.org/wiki/Getting_Started), and clang",
        )],
        found_by: FoundBy::Folder("DEVKITPRO"),
        ..TOOL
    },
    Tool {
        name: "azahar",
        title: "Azahar, the Nintendo 3DS emulator",
        version: Version::Is("2127.1.1"),
        how: How::Archive {
            from: "https://github.com/azahar-emu/azahar/releases/download/{v}/azahar",
            files: &[
                file(
                    WINDOWS,
                    "",
                    53_744_422,
                    "-windows-msvc-{v}.zip",
                    "8112649fa70d582d3df3659991b369b50278c37782cd2881d52cc462fbad22d1",
                ),
                file(
                    LINUX,
                    X64,
                    135_600_632,
                    ".AppImage",
                    "0338235f2391744ec4ce11b624e5d4b1ff59b344175f91d5e7d7c2c65fd59641",
                ),
            ],
            program: "azahar",
        },
        by_hand: &[(MAC, "Get it from https://azahar-emu.org")],
        elsewhere: "Azahar has no build for ARM computers with Linux",
        disk: 180,
        found_by: FoundBy::Program("AZAHAR"),
        newest: Newest::LeadsTo("https://github.com/azahar-emu/azahar/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "vitasdk",
        title: "VitaSDK, the tools and libraries for the PS Vita",
        by_hand: &[(
            "",
            "Install it as its page says (https://vitasdk.org), with its library sdl2",
        )],
        found_by: FoundBy::Folder("VITASDK"),
        ..TOOL
    },
    Tool {
        name: "cargo-vita",
        title: "cargo-vita, which packs a program for the PS Vita",
        version: Version::Is("0.2.2"),
        how: How::Archive {
            from: "https://github.com/vita-rust/cargo-vita/releases/download/v{v}/cargo-vita-v{v}-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    1_377_142,
                    "x86_64-pc-windows-msvc.zip",
                    "5cf5c79e6fcfb48d0fa6b9a9fc779c2355970ce017e30d0caef996a3f30084d7",
                ),
                file(
                    MAC,
                    ARM64,
                    1_563_227,
                    "aarch64-apple-darwin.tar.gz",
                    "337d098adfabeda268dc0794c6472b7dafc401d2652b0bebfec2e6b27edc2bb8",
                ),
                file(
                    MAC,
                    X64,
                    1_648_182,
                    "x86_64-apple-darwin.tar.gz",
                    "aa9e636f72dd4c9651fa219f6dba1b5c2bd17e9a7b89feebd12cf1a2dfb4c310",
                ),
                file(
                    LINUX,
                    X64,
                    1_580_315,
                    "x86_64-unknown-linux-musl.tar.gz",
                    "74d2489bd2a24a876993a7e475fa48c056b6ac600d1c69a474fe91c77214929c",
                ),
                file(
                    LINUX,
                    ARM64,
                    1_460_203,
                    "aarch64-unknown-linux-musl.tar.gz",
                    "e80919bf0146c4c3781fe73c75023b441f36bf5975a71bad67bd90a701319400",
                ),
            ],
            program: "cargo-vita",
        },
        disk: 5,
        found_by: FoundBy::Path,
        newest: Newest::LeadsTo("https://github.com/vita-rust/cargo-vita/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "vita3k",
        title: "Vita3K, the PS Vita emulator",
        version: Version::Is("4789"),
        how: How::Archive {
            from: "https://github.com/Vita3K/Vita3K-builds/releases/download/{v}/Vita3K-",
            files: &[
                file(
                    LINUX,
                    X64,
                    91_239_846,
                    "x86_64.AppImage",
                    "e03422f1d0de02fd768b770a26ab511aa8b46aa0bb5a20716a20625faa33eb9b",
                ),
                file(
                    LINUX,
                    ARM64,
                    91_687_143,
                    "aarch64.AppImage",
                    "111af38713199ffa5ad4f4e7bf881868d153803c8ae46cba45b1c273b885d247",
                ),
            ],
            program: "Vita3K",
        },
        by_hand: &[("", "Get it from https://vita3k.org")],
        disk: 100,
        found_by: FoundBy::Program("VITA3K"),
        newest: Newest::LeadsTo("https://github.com/Vita3K/Vita3K-builds/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "cargo-psp",
        title: "cargo-psp, which packs a program for the PSP",
        // The same release as the library in examples/psp/game/Cargo.toml.
        version: Version::Is("1.1.2"),
        how: How::Archive {
            from: "https://github.com/AndrewAltimit/rust-psp/releases/download/v{v}/rust-psp-tools-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    1_916_058,
                    "windows-x86_64.zip",
                    "64fb3bf8e783d85773d28b064c2aa39f540d7810f415c3e2a494c6420564f84d",
                ),
                file(
                    MAC,
                    ARM64,
                    2_224_368,
                    "macos-aarch64.tar.gz",
                    "f658fc89613fc140dd16f17a9e2c596e7bdd3c397f31a63934daebc72f381694",
                ),
                file(
                    MAC,
                    X64,
                    2_305_901,
                    "macos-x86_64.tar.gz",
                    "f2b82dc8cc21e8ed1f30a1afb68902dc3290ff1551fa35a90271051a024b0e1d",
                ),
                file(
                    LINUX,
                    X64,
                    2_723_451,
                    "linux-x86_64.tar.gz",
                    "eca5fe5f7c0a26e6d23c6a55296ab5aaaed20a27fe661aa36bcdfbdbaa0fd805",
                ),
                file(
                    LINUX,
                    ARM64,
                    2_641_844,
                    "linux-aarch64.tar.gz",
                    "ce870316f466d4b1a8cb39999ba3f83d8a8c891f880e6a797829742c9a199ef7",
                ),
            ],
            program: "cargo-psp",
        },
        disk: 10,
        found_by: FoundBy::Path,
        newest: Newest::LeadsTo("https://github.com/AndrewAltimit/rust-psp/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "ppsspp",
        title: "PPSSPP, the PSP emulator",
        version: Version::Is("2.0.2"),
        how: How::Archive {
            from: "https://github.com/hrydgard/ppsspp/releases/download/v{v}/PPSSPP-v{v}-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    20_742_586,
                    "Windows-x64.zip",
                    "2daea2ef643667d199978168d4a45d15dea50a37d0136a6f5283a68855250b0c",
                ),
                file(
                    LINUX,
                    X64,
                    61_331_557,
                    "anylinux-x86_64.AppImage",
                    "39c8fbfa9f36794d92f674213e02c5c5ba3a3accab1cb72c6c7c1eb4f2887298",
                ),
                file(
                    LINUX,
                    ARM64,
                    61_043_070,
                    "anylinux-aarch64.AppImage",
                    "c16bf0c39663395a30b84847a1e0dd001c0ca4241f436afb96fcd2828ab47202",
                ),
            ],
            program: PPSSPP,
        },
        by_hand: &[(MAC, "Get it from https://www.ppsspp.org/download")],
        disk: 80,
        found_by: FoundBy::Program("PPSSPP"),
        newest: Newest::LeadsTo("https://github.com/hrydgard/ppsspp/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "espflash",
        title: "espflash, which puts a program on the board",
        version: Version::Is("4.7.0"),
        how: How::Archive {
            from: "https://github.com/esp-rs/espflash/releases/download/v{v}/espflash-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    7_763_057,
                    "x86_64-pc-windows-msvc.zip",
                    "2b10333e4f4f1a26024259b0cc1942ba17f27b3c530621c6111f4c10ac70213e",
                ),
                file(
                    MAC,
                    ARM64,
                    7_928_264,
                    "aarch64-apple-darwin.zip",
                    "4313a4cf3e05036d4e1d8edeef938a11661eb5b9ba5759cabbf48ad4f6fbc180",
                ),
                file(
                    MAC,
                    X64,
                    8_059_620,
                    "x86_64-apple-darwin.zip",
                    "3e3ca415f15f58000d351ca8dd22137c2d04384a8153f65b831553074601ee03",
                ),
                file(
                    LINUX,
                    X64,
                    8_307_510,
                    "x86_64-unknown-linux-musl.zip",
                    "a9bf20c76ab42d0d4330bbc33707c4424d5541f5129149d889dbfa8dab476910",
                ),
                file(
                    LINUX,
                    ARM64,
                    7_971_289,
                    "aarch64-unknown-linux-musl.zip",
                    "a2081c002f6050a287007a93ba01cdd4c9d111181b69d5ddf7bdb71d33841c65",
                ),
            ],
            program: "espflash",
        },
        disk: 20,
        found_by: FoundBy::Path,
        newest: Newest::LeadsTo("https://github.com/esp-rs/espflash/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "picotool",
        title: "picotool, which puts a program on the Pico",
        version: Version::Is("2.3.1"),
        how: How::Archive {
            from: "https://github.com/raspberrypi/pico-sdk-tools/releases/download/v{v}-0/picotool-{v}-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    1_733_188,
                    "x64-win.zip",
                    "68730be0813f8f35be2cca147cf7f1572662d5dcf0f5ba468e02a6dd9e85db2b",
                ),
                file(
                    MAC,
                    "",
                    1_894_547,
                    "mac.zip",
                    "7bb3cea5d9f1b000fc758cf4b54774fda5c16a9899d342ef6b0c30138988793b",
                ),
                file(
                    LINUX,
                    X64,
                    1_027_494,
                    "x86_64-lin.tar.gz",
                    "878a1a1e7d8336b8be60300c7218f366d9790c0d3a211b181d6d172e80b1248e",
                ),
                file(
                    LINUX,
                    ARM64,
                    970_927,
                    "aarch64-lin.tar.gz",
                    "8cce5579c92e77c0439f34d4f49d37b1dc7d1e7c455233398f2e7b49599f67aa",
                ),
            ],
            program: "picotool",
        },
        disk: 10,
        found_by: FoundBy::Path,
        newest: Newest::LeadsTo("https://github.com/raspberrypi/picotool/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "calculator-assembler",
        title: "The assembler for the TI-89's chip",
        by_hand: &[(
            LINUX,
            "sudo apt-get install binutils-m68k-linux-gnu, or your system's name for it",
        )],
        elsewhere: "On Windows, WSL has it: see examples/calculator/README.md",
        ..TOOL
    },
    Tool {
        name: "mame",
        title: "MAME, which emulates the calculator",
        by_hand: &[(LINUX, "sudo apt-get install mame, or your system's name for it")],
        elsewhere: "The check runs on Linux, and in WSL",
        ..TOOL
    },
    Tool {
        name: "arm-gcc",
        title: "Arm's gcc, for the C half of the NumWorks app",
        by_hand: &[(
            LINUX,
            "sudo apt-get install gcc-arm-none-eabi, or your system's name for it",
        )],
        elsewhere: "On Windows, WSL has it: see examples/numworks/README.md",
        ..TOOL
    },
    Tool {
        name: "epsilon-simulator",
        title: "NumWorks' simulator of its calculators, built from its source",
        by_hand: &[(
            LINUX,
            "Run examples/numworks/simulator/get.sh, which says what it takes",
        )],
        elsewhere: "The check runs on Linux, and in WSL",
        ..TOOL
    },
    Tool {
        name: "wokwi-cli",
        title: "Wokwi's simulator of the board, on its servers, with a free account",
        version: Version::Is("0.29.1"),
        how: How::Archive {
            from: "https://github.com/wokwi/wokwi-cli/releases/download/v{v}/wokwi-cli-",
            files: &[
                file(
                    WINDOWS,
                    "",
                    46_728_248,
                    "win-x64.exe",
                    "45292e3c4f32ba4cfbcc7a457a6df48aad95fdb3269a218cb83423da9dc483b2",
                ),
                file(
                    MAC,
                    ARM64,
                    58_300_752,
                    "macos-arm64",
                    "94da96ee53af922506f0e4d3eb9bec0684a786c8fe27dc114cc84d27f653eb3d",
                ),
                file(
                    MAC,
                    X64,
                    62_118_736,
                    "macos-x64",
                    "27642917590f25f8d7671e5542cd9280a0397b9e326f336c14f72f4a26996cb3",
                ),
                file(
                    LINUX,
                    X64,
                    56_591_935,
                    "linuxstatic-x64",
                    "3c9d6da007d008a3822ab468318037285440055132c59fd659d7306e40f14258",
                ),
                file(
                    LINUX,
                    ARM64,
                    50_646_399,
                    "linuxstatic-arm64",
                    "ef442aad00f5cc2878dd239e77b1b3ca72c3f3292390b151b0d8818733b3eeee",
                ),
            ],
            program: "wokwi-cli",
        },
        disk: 60,
        found_by: FoundBy::Program("WOKWI_CLI"),
        newest: Newest::LeadsTo("https://github.com/wokwi/wokwi-cli/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "openharmony-sdk",
        title: "OpenHarmony's SDK, which makes apps for HarmonyOS",
        version: Version::Is("26.0.0.38"),
        how: How::Own(&[WINDOWS, LINUX], 3_384_355_680),
        elsewhere: "OpenHarmony's SDK for a Mac hasn't been tried",
        disk: 3400,
        found_by: FoundBy::Folder("OHOS_NDK_HOME"),
        ..TOOL
    },
    Tool {
        name: "openharmony-ability",
        title: "openharmony-ability, which gives a Rust library its window",
        // Its crate and its pages must match.
        version: Version::Exactly("examples/harmony/Cargo.toml", "\nopenharmony-ability = \"="),
        how: How::Own(&[WINDOWS, MAC, LINUX], 1_172_297),
        disk: 5,
        ..TOOL
    },
    Tool {
        name: "oniro-emulator",
        title: "Oniro's emulator of OpenHarmony",
        version: Version::Is("7.0.7"),
        how: How::Archive {
            from: "https://github.com/eclipse-oniro4openharmony/device_board_oniro/releases/download/v{v}/",
            files: &[
                file(WINDOWS, "", 966_031_088, "oniro_emulator.zip", ONIRO),
                file(MAC, "", 966_031_088, "oniro_emulator.zip", ONIRO),
                file(LINUX, "", 966_031_088, "oniro_emulator.zip", ONIRO),
            ],
            program: if cfg!(windows) { "run" } else { "run.sh" },
        },
        disk: 6000,
        newest: Newest::LeadsTo("https://github.com/eclipse-oniro4openharmony/device_board_oniro/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "qemu",
        title: "QEMU, which runs that emulator",
        by_hand: &[
            (
                WINDOWS,
                "Install it as its page says (https://www.qemu.org/download/), and add it to the PATH",
            ),
            (MAC, "brew install qemu"),
            (
                LINUX,
                "sudo apt-get install qemu-system-x86, or your system's name for it",
            ),
        ],
        ..TOOL
    },
    Tool {
        name: "flipper-emulator",
        title: "FlipperEmu, the Flipper Zero emulator, built from its source",
        by_hand: &[
            (LINUX, "Run examples/flipper/emulator/get.sh, which says what it takes"),
            (MAC, "Run examples/flipper/emulator/get.sh, which says what it takes"),
        ],
        elsewhere: "It runs on Linux and macOS, so run examples/flipper/emulator/get.sh in WSL",
        ..TOOL
    },
    Tool {
        name: "clang",
        title: "clang, for the Pebble's chip",
        by_hand: &[
            (MAC, "xcode-select --install"),
            (LINUX, "sudo apt-get install clang, or your system's name for it"),
        ],
        elsewhere: "Pebble has its tools for Linux and macOS, so use this command in WSL",
        ..TOOL
    },
    Tool {
        name: "uv",
        title: "uv, which installs Pebble's tool",
        by_hand: &[("", "Install it as its page says: https://docs.astral.sh/uv/")],
        ..TOOL
    },
    Tool {
        name: "pebble-tool",
        title: "Pebble's tool",
        version: Version::Is("5.5.1"),
        how: How::Own(&[MAC, LINUX], 60_000_000),
        elsewhere: "Pebble has its tools for Linux and macOS, so use this command in WSL",
        disk: 250,
        newest: Newest::LeadsTo("https://github.com/coredevices/pebble-tool/releases/latest"),
        ..TOOL
    },
    Tool {
        name: "pebble-sdk",
        title: "The Pebble SDK, with its emulator",
        version: Version::Is("4.44"),
        how: How::Own(&[MAC, LINUX], 200_000_000),
        elsewhere: "Pebble has its tools for Linux and macOS, so use this command in WSL",
        disk: 600,
        ..TOOL
    },
    Tool {
        name: "linux-screen",
        title: "The headers of Linux's screen and input libraries",
        by_hand: &[(
            LINUX,
            "sudo apt-get install libinput-dev libudev-dev libseat-dev libxkbcommon-dev, or your system's names for them",
        )],
        elsewhere: "Only Linux runs it with no desktop. Here it opens a window, and needs only Rust",
        ..TOOL
    },
    Tool {
        name: "linux-usb",
        title: "The headers of Linux's list of devices",
        by_hand: &[(LINUX, "sudo apt-get install libudev-dev, or your system's name for it")],
        elsewhere: "Only Linux needs it",
        ..TOOL
    },
    Tool {
        name: "linux-buttons",
        title: "The headers of the library that finds gamepads on Linux",
        by_hand: &[(LINUX, "sudo apt-get install libudev-dev, or your system's name for it")],
        elsewhere: "Only a handheld runs it with no desktop. Here it opens a window, and needs only Rust",
        ..TOOL
    },
    Tool {
        name: "linux-vm",
        title: "A virtual machine to try the installer and the handhelds' launcher in",
        by_hand: &[(
            LINUX,
            "sudo apt-get install qemu-system-x86 qemu-utils ovmf cloud-image-utils python3-pil, or your system's names \
             for them",
        )],
        elsewhere: "The machine runs on Linux",
        ..TOOL
    },
    Tool {
        name: "linux-phone-vm",
        title: "A virtual phone to try the sample on",
        by_hand: &[(
            LINUX,
            "sudo apt-get install qemu-system-x86 qemu-utils ovmf xz-utils python3-pil docker.io, or your system's names \
             for them",
        )],
        elsewhere: "The phone runs on Linux",
        ..TOOL
    },
    Tool {
        name: "docker",
        title: "Docker, to build for an e-reader's older system, and to emulate a reMarkable on Linux",
        by_hand: &[("", "Install it: https://docs.docker.com/get-started/get-docker")],
        ..TOOL
    },
    Tool {
        name: "linux-terminals",
        title: "Kitty and xterm on a screen of no one's, to try the sample in",
        by_hand: &[(
            LINUX,
            "sudo apt-get install kitty xterm xvfb xdotool imagemagick python3-pil openssh-server fonts-dejavu-core, or \
             your system's names for them",
        )],
        elsewhere: "The check runs on Linux; the sample runs in the terminal you have",
        ..TOOL
    },
];

const ONIRO: &str = "35ffe1c830e4e6bbdf9908a5c61c4a9df074b9c71da200b7c912ba7ced903b56";

const GODOT: &str = if cfg!(target_os = "macos") {
    "Godot_mono.app/Contents/MacOS/Godot"
} else {
    "Godot_v*mono_*"
};

/// What to do about a tool on one system.
pub(crate) enum Way {
    Archive(&'static File),
    Rust(RustPart),
    /// Its name in the Android SDK, and the bytes to download.
    Android(&'static str, u64),
    Own(u64),
    Hand(&'static str),
    /// Nothing: why.
    Elsewhere(&'static str),
}

impl Tool {
    pub(crate) fn way(&'static self, os: &str, arch: &str) -> Way {
        let way = match self.how {
            How::Archive { files, .. } => files
                .iter()
                .find(|f| f.os == os && (f.arch.is_empty() || f.arch == arch))
                .map(Way::Archive),
            How::Rust(part) => Some(Way::Rust(part)),
            How::Android(parts) => parts
                .iter()
                .find(|(a, ..)| a.is_empty() || *a == arch)
                .map(|(_, name, bytes)| Way::Android(name, *bytes)),
            How::Own(on, bytes) => on.contains(&os).then_some(Way::Own(bytes)),
            How::Hand => None,
        };
        let by_hand = || self.by_hand.iter().find(|(o, _)| o.is_empty() || *o == os);
        way.or_else(|| by_hand().map(|(_, steps)| Way::Hand(steps)))
            .unwrap_or(Way::Elsewhere(match self.elsewhere {
                "" => "there's none for this system",
                why => why,
            }))
    }

    /// The version to have, of the repository in `root`.
    pub(crate) fn wanted(&self, root: &std::path::Path) -> Result<String, String> {
        let (file, after) = match self.version {
            Version::Is(v) => return Ok(v.to_owned()),
            Version::Any => return Ok(String::new()),
            Version::In(file, after) | Version::Exactly(file, after) => (file, after),
        };
        let path = root.join(file);
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        text.replace("\r\n", "\n")
            .split_once(after)
            .and_then(|(_, rest)| rest.split(|c: char| c == '"' || c.is_whitespace()).next())
            .map(str::to_owned)
            .ok_or_else(|| format!("{file} doesn't say {}'s version", self.name))
    }
}

pub(crate) fn tool(name: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.name == name)
}
