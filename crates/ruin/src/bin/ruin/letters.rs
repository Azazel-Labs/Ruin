//! `ruin check --words`: the translation files whose letters the page's fonts are checked for.

use std::path::{Path, PathBuf};

use ruin::Document;
use ruin::dom::diag::Diagnostic;

/// The kinds of files that translations are kept in, which are read out of a folder.
const KINDS: &[&str] = &[
    "po",
    "json",
    "ftl",
    "csv",
    "tsv",
    "txt",
    "xliff",
    "xlf",
    "xml",
    "resx",
    "strings",
    "properties",
    "yaml",
    "yml",
    "toml",
    "asset",
    "archive",
];

/// The warnings for the letters in `from`, files and folders, that no font of `doc` has.
pub(crate) fn lints(doc: &mut Document, from: &[PathBuf]) -> Result<Vec<Diagnostic>, String> {
    let mut out = Vec::new();
    for path in from {
        let mut files = Vec::new();
        if path.is_dir() {
            find(path, &mut files).map_err(|e| format!("can't read {}: {e}", path.display()))?;
            files.sort();
            if files.is_empty() {
                let kinds = KINDS.join(", ");
                return Err(format!(
                    "no translations in {}: it has no file of {kinds}",
                    path.display()
                ));
            }
        } else {
            files.push(path.clone());
        }
        for file in files {
            let bytes = std::fs::read(&file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
            let text = text(&bytes).ok_or_else(|| format!("{} isn't text in UTF-8 or UTF-16", file.display()))?;
            out.extend(doc.letter_lints(&file.to_string_lossy(), &text));
        }
    }
    Ok(out)
}

fn find(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            find(&path, files)?;
        } else if path
            .extension()
            .is_some_and(|e| KINDS.iter().any(|k| e.eq_ignore_ascii_case(k)))
        {
            files.push(path);
        }
    }
    Ok(())
}

/// A file's text: in UTF-8, or in UTF-16 with its mark, as Unreal writes its archives.
fn text(bytes: &[u8]) -> Option<String> {
    let units = |from: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..].as_chunks::<2>().0.iter().map(|b| from(*b)).collect();
        String::from_utf16(&units).ok()
    };
    match bytes {
        [0xff, 0xfe, ..] => units(u16::from_le_bytes),
        [0xfe, 0xff, ..] => units(u16::from_be_bytes),
        _ => std::str::from_utf8(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes))
            .ok()
            .map(str::to_owned),
    }
}

#[cfg(test)]
mod tests;
