//! Copying a plugin into a game, and over the one an earlier release left there.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The list of what was copied into a folder, kept in it: a later release's plugin takes away the files it no longer has,
/// and no other. Unity passes over a name that starts with a dot.
const LIST: &str = ".ruin-files";

/// Every file under `folder`, as paths from it, without what a build leaves there.
fn all(folder: &Path) -> Result<BTreeSet<PathBuf>, String> {
    let mut out = BTreeSet::new();
    let mut waiting = vec![PathBuf::new()];
    while let Some(at) = waiting.pop() {
        let here = folder.join(&at);
        let entries = fs::read_dir(&here).map_err(|e| format!("{}: {e}", here.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| e.to_string())?;
            let path = at.join(entry.file_name());
            if !entry.path().is_dir() {
                out.insert(path);
            } else if entry.file_name() != "target" {
                waiting.push(path);
            }
        }
    }
    Ok(out)
}

/// Makes the plugin in `to` the one in `from`. What the engine and the game's own people put there stays.
pub(crate) fn replace(from: &Path, to: &Path) -> Result<(), String> {
    let new = all(from)?;
    let list = to.join(LIST);
    let old = fs::read_to_string(&list).unwrap_or_default();
    for gone in old.lines().map(PathBuf::from) {
        let inside = gone.components().all(|c| matches!(c, std::path::Component::Normal(_)));
        if inside && !new.contains(&gone) {
            // It may be gone already, and that's as good.
            let _ = fs::remove_file(to.join(&gone));
        }
    }
    for path in &new {
        copy(&from.join(path), &to.join(path))?;
    }
    let lines: Vec<_> = new
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/") + "\n")
        .collect();
    write(&list, lines.concat().as_bytes())
}

/// Copies the file `from` to `to`, unless it's there already: the engine builds again what changed.
pub(crate) fn copy(from: &Path, to: &Path) -> Result<(), String> {
    let bytes = fs::read(from).map_err(|e| format!("{}: {e}", from.display()))?;
    write(to, &bytes)
}

pub(crate) fn write(to: &Path, bytes: &[u8]) -> Result<(), String> {
    if fs::read(to).is_ok_and(|there| there == bytes) {
        return Ok(());
    }
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    fs::write(to, bytes).map_err(|e| {
        format!(
            "{}: {e}. If the engine is open, close it: it keeps the library it has loaded",
            to.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_update_takes_away_only_what_the_plugin_brought() {
        let folder = std::env::temp_dir().join(format!("ruin-setup-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let (from, to) = (folder.join("bundle"), folder.join("game"));
        write(&from.join("src/kept.cpp"), b"1").unwrap();
        write(&from.join("src/dropped.cpp"), b"1").unwrap();
        write(&from.join("target/built.lib"), b"1").unwrap();
        replace(&from, &to).unwrap();
        assert!(to.join("src/dropped.cpp").exists() && !to.join("target").exists());

        write(&to.join("src/theirs.cpp"), b"1").unwrap();
        fs::remove_file(from.join("src/dropped.cpp")).unwrap();
        write(&from.join("src/kept.cpp"), b"2").unwrap();
        replace(&from, &to).unwrap();
        assert_eq!(fs::read(to.join("src/kept.cpp")).unwrap(), b"2");
        assert!(!to.join("src/dropped.cpp").exists());
        assert!(to.join("src/theirs.cpp").exists());
        fs::remove_dir_all(&folder).unwrap();
    }
}
