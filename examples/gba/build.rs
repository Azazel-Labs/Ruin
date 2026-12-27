//! Compiles the page with Ruin, on the computer that builds the game.
fn main() {
    println!("cargo::rerun-if-changed=page.html");
    let html = std::fs::read_to_string("page.html").expect("page.html");
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("page.rs");
    std::fs::write(
        out,
        ruin_small_bake::compile(&html, 240, 160, ruin_small_bake::Format::Bgr555),
    )
    .expect("page.rs");
}
