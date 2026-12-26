//! Lays the page out on a computer, and writes down where everything is, so that the console starts with it done:
//! `cargo run --example start > src/start.rs`. A test says when that's out of date.
use menu::app::App;

fn main() {
    let app = App::starting_from(&[]);
    let places = app.places();
    println!("//! Where everything in the page starts. Written by `examples/start.rs`.\n");
    println!("#[rustfmt::skip]");
    println!("pub static START: [[f32; 4]; {}] = [", places.len());
    for p in places {
        println!("    {p:?},");
    }
    println!("];");
}
