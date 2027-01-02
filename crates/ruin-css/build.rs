//! Says which build of Ruin's parser this is: `RUIN_CSS_BUILD`, a hash of its own code. A page cooked ahead is read by
//! the very same parser alone (`src/cook`), so a fix to it, whatever the version says, leaves nothing old in use.
//!
//! And which types a sheet is written as: `RUIN_CSS_TYPES`, a hash of every `wire!` list. Ruin's own sheets are cooked
//! once for many builds (`src/cook/own.bin`), and are read by those with the same lists alone.

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=src");
    let root = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it")).join("src");
    let mut files = Vec::new();
    find(&root, &mut files);
    let mut files: Vec<(String, PathBuf)> = files.into_iter().map(|f| (name(&root, &f), f)).collect();
    // By name, as a folder's order is the file system's.
    files.sort();
    let mut hash = Hash::new();
    hash.add(std::env::var("CARGO_PKG_VERSION").expect("cargo sets it").as_bytes());
    // Of the lists alone: a new version leaves them as they are.
    let mut types = Hash::new();
    let mut lists = 0;
    for (name, file) in files {
        hash.add(name.as_bytes());
        // A checkout on Windows may have other line ends, and is the same code.
        let text = std::fs::read(&file).unwrap_or_else(|e| panic!("can't read {}: {e}", file.display()));
        let text: Vec<u8> = text.into_iter().filter(|&b| b != b'\r').collect();
        hash.add(&text);
        for list in lists_of(&String::from_utf8_lossy(&text)) {
            types.add(list.as_bytes());
            lists += 1;
        }
    }
    assert!(
        lists > 0,
        "the lists of what a sheet is made of are in src/cook/types.rs"
    );
    println!("cargo::rustc-env=RUIN_CSS_BUILD={:032x}", hash.0);
    println!("cargo::rustc-env=RUIN_CSS_TYPES={:032x}", types.0);
}

fn name(root: &Path, file: &Path) -> String {
    let parts = file.strip_prefix(root).expect("a file of src").components();
    let parts: Vec<_> = parts.map(|c| c.as_os_str().to_string_lossy()).collect();
    parts.join("/")
}

/// What's in the braces of each `wire! { ... }` in `text`, its spaces and line breaks as one.
fn lists_of(text: &str) -> Vec<String> {
    let mut lists = Vec::new();
    for part in text.split("wire! {").skip(1) {
        let mut depth = 1;
        let end = part.find(|c| {
            depth += i32::from(c == '{') - i32::from(c == '}');
            depth == 0
        });
        let list = part[..end.unwrap_or(part.len())].split_whitespace();
        lists.push(list.collect::<Vec<_>>().join(" "));
    }
    lists
}

/// The crate's code, without its tests, which aren't published.
fn find(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("can't read {}: {e}", dir.display()));
    for path in entries.map(|e| e.expect("a file of src").path()) {
        let stem = path.file_stem().unwrap_or_default().to_string_lossy();
        if stem == "tests" || stem.starts_with("tests_") || stem.ends_with("_tests") || stem.ends_with("_test") {
            continue;
        }
        if path.is_dir() {
            find(&path, out);
        } else {
            out.push(path);
        }
    }
}

/// FNV-1a, of 128 bits: the same in every version of Rust, as the standard library's needn't be.
struct Hash(u128);

impl Hash {
    fn new() -> Hash {
        Hash(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d)
    }

    fn add(&mut self, bytes: &[u8]) {
        for b in bytes.iter().copied().chain((bytes.len() as u64).to_le_bytes()) {
            self.0 = (self.0 ^ u128::from(b)).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
        }
    }
}
