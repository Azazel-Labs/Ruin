//! Lays the page out ahead of time, on the computer that builds the program.
fn main() {
    let app = elements::app::App::new();
    let places = app.places();
    let out = std::path::Path::new(&std::env::var_os("OUT_DIR").expect("OUT_DIR")).join("places.rs");
    let text = format!("static PLACES: [[f32; 4]; {}] = {places:?};\n", places.len());
    std::fs::write(out, text).expect("places.rs");
}
