//! Compiles the page of each screen with Ruin, on the computer that builds the program.
use ruin_small_bake::{Format, compile};

fn main() {
    let out = std::env::var_os("OUT_DIR").expect("OUT_DIR");
    for name in ["top", "touch"] {
        let page = format!("pages/{name}.html");
        println!("cargo::rerun-if-changed={page}");
        let html = std::fs::read_to_string(&page).expect("the page");
        let page = compile(&html, 256, 192, Format::Bgr555);
        std::fs::write(std::path::Path::new(&out).join(format!("{name}.rs")), page).expect("the compiled page");
    }
}
