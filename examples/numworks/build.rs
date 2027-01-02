//! Compiles the page with Ruin, on the computer that builds the program.
fn main() {
    println!("cargo::rerun-if-changed=page.html");
    let html = std::fs::read_to_string("page.html").expect("page.html");
    let page = ruin_small_bake::compile(&html, 320, 240, ruin_small_bake::Format::Rgb565);
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("page.rs");
    std::fs::write(out, page).expect("page.rs");
}
