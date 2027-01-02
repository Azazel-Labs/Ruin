//! OpenHarmony's SDK and openharmony-ability, which `cargo xtask harmony` builds with.

use std::path::Path;

use crate::{get, ran};

/// openharmony-rs keeps OpenHarmony's own release on GitHub, split where GitHub's files may be no larger.
const SDK: &str =
    "https://github.com/openharmony-rs/ohos-sdk/releases/download/v7.0/ohos-sdk-windows_linux-public.tar.gz";
const PARTS: [(&str, &str); 2] = [
    ("aa", "e75e3c63e62bc0ca696f44205566fbd9b55f7cac34cd2e697e2c55a7d0a69621"),
    ("ab", "ec4457844ae794487078050cfd5ac3d3d5ff56da638fbae5c7220e1b98697436"),
];
/// What a build takes of it: the previewer, and the older pages in JavaScript, stay packed.
const USED: [&str; 3] = ["native", "ets", "toolchains"];

const ABILITY: &str = "https://github.com/harmony-contrib/openharmony-ability/archive/refs/tags/openharmony-ability-v";
const ABILITY_SUM: &str = "6f3be3f64fd44182798beeb2018294ed44abc1eed701f0c316c13f837ecba490";

/// The version of the SDK in `dir`.
pub(super) fn sdk(dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("native").join("oh-uni-package.json")).ok()?;
    let (_, after) = text.split_once("\"version\":")?;
    after.split('"').nth(1).map(str::to_owned)
}

/// The version of openharmony-ability in `dir`, which its folder is called.
pub(super) fn ability(dir: &Path) -> Option<String> {
    let there = dir.join("native_ability").join("index.ets").is_file();
    there.then(|| dir.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

pub(super) fn install_ability(version: &str, to: &Path) -> Result<(), String> {
    let archive = to.with_extension("tar.gz");
    std::fs::create_dir_all(to.parent().unwrap_or(to)).map_err(|e| format!("{}: {e}", to.display()))?;
    get::download(&format!("{ABILITY}{version}.tar.gz"), &archive)?;
    get::verify(&archive, ABILITY_SUM)?;
    get::unpack(&archive, to)?;
    std::fs::remove_file(&archive).map_err(|e| format!("{}: {e}", archive.display()))
}

pub(super) fn install_sdk(version: &str, to: &Path) -> Result<(), String> {
    let system = if cfg!(windows) { "windows" } else { "linux" };
    let aside = to.with_file_name(format!("{version}.downloading"));
    let failed = |e: std::io::Error| format!("{}: {e}", aside.display());
    std::fs::create_dir_all(&aside).map_err(failed)?;
    let whole = aside.join("sdk.tar.gz");
    let mut joined = std::fs::File::create(&whole).map_err(failed)?;
    for (part, sum) in PARTS {
        let file = aside.join(part);
        get::download(&format!("{SDK}.{part}"), &file)?;
        get::verify(&file, sum)?;
        let mut part = std::fs::File::open(&file).map_err(failed)?;
        std::io::copy(&mut part, &mut joined).map_err(failed)?;
        drop(part);
        std::fs::remove_file(&file).map_err(failed)?;
    }
    drop(joined);
    let zip = |part: &str| format!("ohos-sdk/{system}/{part}-{system}-x64-{version}-Beta.zip");
    ran(get::tar()
        .arg("-xzf")
        .arg(&whole)
        .arg("-C")
        .arg(&aside)
        .args(USED.map(zip)))?;
    std::fs::remove_file(&whole).map_err(failed)?;
    std::fs::create_dir_all(to).map_err(failed)?;
    for part in USED {
        get::unpack(&aside.join(zip(part)), &to.join(part))?;
    }
    std::fs::remove_dir_all(&aside).map_err(failed)
}
