//! Tells the bench what the Sprig it's built against has: the harness is laid over earlier releases too
//! (bench/history/overlay.sh), which may not have every API the stages run (--stages) uses.
//!
//! - `sprig_stages`: `Document::update_timings`, an update's time stage by stage.
//! - `sprig_delta`: `Document::record_delta` and `Mirror`, a frame handed from the page thread to the render thread.

use std::path::Path;

fn main() {
    println!("cargo::rustc-check-cfg=cfg(sprig_stages)");
    println!("cargo::rustc-check-cfg=cfg(sprig_delta)");
    let src = Path::new("../crates/sprig-document/src");
    println!("cargo::rerun-if-changed={}", src.display());
    let mut text = String::new();
    for entry in std::fs::read_dir(src).into_iter().flatten().flatten() {
        if entry.path().extension().is_some_and(|e| e == "rs") {
            text += &std::fs::read_to_string(entry.path()).unwrap_or_default();
        }
    }
    if text.contains("pub fn update_timings(") {
        println!("cargo::rustc-cfg=sprig_stages");
    }
    if text.contains("pub fn record_delta(") {
        println!("cargo::rustc-cfg=sprig_delta");
    }
}
