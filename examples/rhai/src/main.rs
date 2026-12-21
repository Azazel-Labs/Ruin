//! Opens the sample page, `page/counter.html`, with its Rhai script running. Edit `page/counter.rhai` while it
//! runs: the block reloads and keeps its count.

use std::path::Path;

use ruin::window::{Options, ScriptSetup};
use ruin_rhai::Rhai;

fn main() {
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join("page/counter.html");
    let options = Options {
        scripts: Some(ScriptSetup::new(|scripts| {
            scripts.register(&["text/rhai"], Rhai::new())
        })),
        ..Options::default()
    };
    if let Err(e) = ruin::window::run(&page, options) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
