//! The app as a program, which it is on Apple TV. Android opens the library instead (`src/lib.rs`).

fn main() {
    #[cfg(target_os = "tvos")]
    ruin_tv::apple::run();
    #[cfg(not(target_os = "tvos"))]
    eprintln!("This is an app for a TV: see README.md, and `cargo test` to try it here.");
}
