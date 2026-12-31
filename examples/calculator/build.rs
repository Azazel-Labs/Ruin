//! Compiles the page with Ruin, on the computer that builds the program.
use std::fmt::Write;

fn main() {
    println!("cargo::rerun-if-changed=page.html");
    let html = std::fs::read_to_string("page.html").expect("page.html");
    let mut page = ruin_small_bake::compile(&html, 160, 100, ruin_small_bake::Format::Dots);
    page.push_str("/// Each element's cell, from hydrogen's.\npub const CELLS: [usize; 118] = [");
    for z in 1..=118 {
        write!(page, "E{z}, ").unwrap();
    }
    page.push_str("];\n");
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("page.rs");
    std::fs::write(out, page).expect("page.rs");
}
