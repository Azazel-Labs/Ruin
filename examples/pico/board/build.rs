//! Puts the chip's memory where the linker finds it.
fn main() {
    println!("cargo::rerun-if-changed=memory.x");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    std::fs::copy("memory.x", out.join("memory.x")).expect("memory.x");
    println!("cargo::rustc-link-search={}", out.display());
}
