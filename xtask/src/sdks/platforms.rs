//! Ruin's samples and engine integrations, and which of the list's tools each is built with. A new sample gets a
//! [`Platform`] here, and what it needs that nothing else did gets a `Tool` in `list.rs`.

/// A sample or integration, and the tools it takes.
pub(crate) struct Platform {
    pub(crate) name: &'static str,
    pub(crate) what: &'static str,
    /// The names of the `Tool`s it's built with.
    pub(crate) needs: &'static [&'static [&'static str]],
    /// Those it can do without, such as an emulator, which are large: installed when named, or with `--extras`.
    pub(crate) extras: &'static [&'static str],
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
    platform("apple-tv", "Apple TV", &[&["xcode", "aarch64-apple-tvos-sim"]], NONE),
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
    platform("unreal", "Unreal Engine", &[&["unreal"]], &["dxc"]),
    platform("unity", "Unity", &[&["unity"]], &["dxc", "dotnet"]),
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
        &["esp-qemu-riscv32", "wokwi-cli"],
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
        &["esp-qemu-riscv32", "wokwi-cli"],
    ),
    platform(
        "papers3",
        "The M5Stack PaperS3, on an ESP32-S3",
        &[&["rust", "rust-for-esp32-s3", "espflash"]],
        &["esp-qemu-xtensa", "wokwi-cli"],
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
