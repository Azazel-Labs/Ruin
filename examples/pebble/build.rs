//! Compiles the page with Ruin, on the computer that builds the app.
use ruin_small_bake::{Format, compile};

fn main() {
    println!("cargo::rerun-if-changed=page.html");
    let html = std::fs::read_to_string("page.html").expect("page.html");
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("page.rs");
    std::fs::write(out, compile(&html, 200, 228, Format::Argb2222)).expect("page.rs");
}
