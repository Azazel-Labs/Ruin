//! Says which build of Ruin's parser this is: `RUIN_CSS_BUILD`, a hash of its own code. A page cooked ahead is read by
//! the very same parser alone (`src/cook`), so a fix to it, whatever the version says, leaves nothing old in use.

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
    let mut hash = Hash(0x6c62_272e_07bb_0142_62b8_2175_6295_c58d);
    hash.add(std::env::var("CARGO_PKG_VERSION").expect("cargo sets it").as_bytes());
    for (name, file) in files {
        hash.add(name.as_bytes());
        // A checkout on Windows may have other line ends, and is the same code.
        let text = std::fs::read(&file).unwrap_or_else(|e| panic!("can't read {}: {e}", file.display()));
        hash.add(&text.into_iter().filter(|&b| b != b'\r').collect::<Vec<u8>>());
    }
    println!("cargo::rustc-env=RUIN_CSS_BUILD={:032x}", hash.0);
}

fn name(root: &Path, file: &Path) -> String {
    let parts = file.strip_prefix(root).expect("a file of src").components();
    let parts: Vec<_> = parts.map(|c| c.as_os_str().to_string_lossy()).collect();
    parts.join("/")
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
    fn add(&mut self, bytes: &[u8]) {
        for b in bytes.iter().copied().chain((bytes.len() as u64).to_le_bytes()) {
            self.0 = (self.0 ^ u128::from(b)).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
        }
    }
}
