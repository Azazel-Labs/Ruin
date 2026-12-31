//! Compiles the page with Ruin, on the computer that builds the program.
fn main() {
    println!("cargo::rerun-if-changed=page.html");
    let html = std::fs::read_to_string("page.html").expect("page.html");
    let g2 = std::env::var_os("CARGO_FEATURE_G2").is_some();
    let (width, height) = if g2 { (576, 288) } else { (600, 600) };
    let page = ruin_small_bake::compile(&html, width, height, ruin_small_bake::Format::Rgb565);
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("page.rs");
    std::fs::write(out, page).expect("page.rs");
}
