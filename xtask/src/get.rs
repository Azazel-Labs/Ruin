//! Fetching from the web with what every system has: curl, tar, and a program that makes checksums.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ran;

/// Downloads `url` to `file`, and says how it's getting on.
pub(crate) fn download(url: &str, file: &Path) -> Result<(), String> {
    ran(Command::new("curl")
        .args(["--fail", "--location", "--progress-bar", "--retry", "3", "--output"])
        .arg(file)
        .arg(url))
}

/// Puts what's at `url` in `file`, and fails unless its checksum is `sum`. It's copied from the folder that the variable
/// RUIN_DOWNLOADS names when it's there already, and kept there otherwise.
pub(crate) fn checked(url: &str, file: &Path, sum: &str) -> Result<(), String> {
    kept_or_new(std::env::var_os("RUIN_DOWNLOADS").map(PathBuf::from), url, file, sum)
}

fn kept_or_new(folder: Option<PathBuf>, url: &str, file: &Path, sum: &str) -> Result<(), String> {
    let kept = folder
        .zip(url.rsplit('/').next())
        .map(|(folder, name)| folder.join(name));
    if let Some(kept) = kept.as_ref().filter(|k| k.is_file())
        && checksum(kept, sum.len()).is_ok_and(|found| found == sum)
    {
        println!("It's in {} already", kept.display());
        return std::fs::copy(kept, file)
            .map(drop)
            .map_err(|e| format!("{}: {e}", file.display()));
    }
    download(url, file)?;
    verify(file, sum)?;
    if let Some(kept) = kept {
        // Only a help for the next time.
        _ = kept.parent().map(std::fs::create_dir_all);
        _ = std::fs::copy(file, kept);
    }
    Ok(())
}

/// What's at `url`, when it's text.
pub(crate) fn text(url: &str) -> Result<String, String> {
    crate::said(Command::new("curl").args(["--fail", "--silent", "--show-error", "--location", "--retry", "3", url]))
}

/// Where `url` sends whoever asks for it.
pub(crate) fn leads_to(url: &str) -> Result<String, String> {
    let nowhere = if cfg!(windows) { "NUL" } else { "/dev/null" };
    crate::said(
        Command::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--head",
                "--output",
                nowhere,
            ])
            .args(["--write-out", "%{url_effective}", url]),
    )
}

/// Fails, and deletes `file`, unless its checksum is `expected`: a SHA-1, SHA-256 or SHA-512, by its length.
pub(crate) fn verify(file: &Path, expected: &str) -> Result<(), String> {
    let found = checksum(file, expected.len())?;
    if found == expected {
        return Ok(());
    }
    _ = std::fs::remove_file(file);
    Err(format!(
        "{}'s checksum is {found}, not {expected}: it's deleted, and nothing was unpacked",
        file.display()
    ))
}

/// A file's checksum of `digits` hex digits, by the system's own tool.
pub(crate) fn checksum(file: &Path, digits: usize) -> Result<String, String> {
    let bits = match digits {
        40 => "1",
        64 => "256",
        128 => "512",
        _ => return Err(format!("no checksum has {digits} digits")),
    };
    let mut cmd;
    match std::env::consts::OS {
        "windows" => {
            cmd = Command::new("certutil");
            cmd.arg("-hashfile").arg(file).arg(format!("SHA{bits}"));
        }
        "macos" => {
            cmd = Command::new("shasum");
            cmd.args(["-a", bits]).arg(file);
        }
        _ => {
            cmd = Command::new(format!("sha{bits}sum"));
            cmd.arg(file);
        }
    }
    let program = cmd.get_program().to_string_lossy().into_owned();
    let out = cmd.output().map_err(|e| format!("{program}: {e}"))?;
    hash_in(&String::from_utf8_lossy(&out.stdout), digits).ok_or_else(|| format!("{program} printed no checksum"))
}

/// The checksum in what a tool printed, or a vendor published: its one word of so many hex digits.
pub(crate) fn hash_in(text: &str, digits: usize) -> Option<String> {
    text.split_whitespace()
        .find(|w| w.len() == digits && w.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
}

/// Unpacks `archive` (a zip or a tar) as the folder `to`, which appears once it's whole. An archive that is one folder
/// becomes `to` itself.
pub(crate) fn unpack(archive: &Path, to: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("{}: {e}", to.display());
    let mut name = to.file_name().unwrap_or_default().to_owned();
    name.push(".unpacking");
    let aside = to.with_file_name(name);
    _ = std::fs::remove_dir_all(&aside);
    std::fs::create_dir_all(&aside).map_err(failed)?;
    let mut cmd;
    if cfg!(target_os = "linux") && archive.extension().is_some_and(|e| e == "zip") {
        cmd = Command::new("unzip");
        cmd.arg("-q").arg(archive).arg("-d").arg(&aside);
    } else {
        cmd = tar();
        // -P unpacks through a link, as `target` can be; the archive is the one its checksum says.
        cmd.arg("-xPf").arg(archive).arg("-C").arg(&aside);
    }
    ran(&mut cmd)?;
    let whole = only_folder(&aside).unwrap_or_else(|| aside.clone());
    _ = std::fs::remove_dir_all(to);
    std::fs::rename(&whole, to).map_err(failed)?;
    _ = std::fs::remove_dir_all(&aside);
    Ok(())
}

/// Windows' own tar and macOS's read zips; another on the PATH (Git's) may not.
pub(crate) fn tar() -> Command {
    let windows = std::env::var_os("SystemRoot").map(|r| Path::new(&r).join("System32").join("tar.exe"));
    Command::new(windows.unwrap_or_else(|| "tar".into()))
}

/// The one folder that is all there is in `dir`. A Mac's app is a folder too, but one to keep.
fn only_folder(dir: &Path) -> Option<PathBuf> {
    let mut inside = std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path());
    let first = inside.next()?;
    let app = first.extension().is_some_and(|e| e == "app");
    (inside.next().is_none() && first.is_dir() && !app).then_some(first)
}

/// The bytes free where `dir` is, or will be.
pub(crate) fn free(dir: &Path) -> Option<u64> {
    let there = dir.ancestors().find(|d| d.is_dir())?;
    if cfg!(windows) {
        let ask = "[IO.DriveInfo]::new([IO.Path]::GetPathRoot($env:RUIN_DIR)).AvailableFreeSpace";
        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-Command", ask]).env("RUIN_DIR", there);
        return crate::said(cmd.stdin(Stdio::null())).ok()?.trim().parse().ok();
    }
    let df = crate::said(Command::new("df").arg("-Pk").arg(there)).ok()?;
    let kilobytes: u64 = df.lines().nth(1)?.split_whitespace().nth(3)?.parse().ok()?;
    Some(kilobytes * 1024)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checksums_are_found_in_each_tools_words() {
        let hash = "ab".repeat(32);
        for text in [
            format!(
                "SHA256 hash of a.zip:\r\n{}\r\nCertUtil: done.\r\n",
                hash.to_uppercase()
            ),
            format!("{hash}  target/tracy/a.zip\n"),
        ] {
            assert_eq!(hash_in(&text, 64), Some(hash.clone()));
            assert_eq!(hash_in(&text, 40), None);
        }
        assert_eq!(hash_in("CertUtil: The system cannot find the file", 64), None);
    }

    #[test]
    fn a_file_with_another_checksum_is_deleted() {
        let dir = std::env::temp_dir().join(format!("ruin-xtask-checksum-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("abc.txt");
        std::fs::write(&file, "abc").unwrap();
        verify(&file, "a9993e364706816aba3e25717850c26c9cd0d89d").unwrap();
        verify(
            &file,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        )
        .unwrap();
        assert!(verify(&file, &"0".repeat(128)).is_err());
        assert!(!file.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_download_that_was_kept_is_used_when_its_checksum_is_right() {
        let dir = std::env::temp_dir().join(format!("ruin-xtask-kept-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("kept")).unwrap();
        std::fs::write(dir.join("kept").join("a.txt"), "abc").unwrap();
        // Nothing answers there.
        let get = |sum| {
            kept_or_new(
                Some(dir.join("kept")),
                "http://127.0.0.1:1/a.txt",
                &dir.join("a.txt"),
                sum,
            )
        };
        get("a9993e364706816aba3e25717850c26c9cd0d89d").unwrap();
        assert_eq!(std::fs::read(dir.join("a.txt")).unwrap(), b"abc");
        assert!(get(&"0".repeat(40)).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn an_archive_that_is_one_folder_becomes_it() {
        let dir = std::env::temp_dir().join(format!("ruin-xtask-folder-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("jdk-21")).unwrap();
        assert_eq!(only_folder(&dir), Some(dir.join("jdk-21")));
        std::fs::write(dir.join("notice.txt"), "").unwrap();
        assert_eq!(only_folder(&dir), None);
        std::fs::remove_dir_all(&dir).unwrap();
        std::fs::create_dir_all(dir.join("Godot_mono.app")).unwrap();
        assert_eq!(only_folder(&dir), None);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
