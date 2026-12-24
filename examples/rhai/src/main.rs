//! Opens a sample page with its Rhai script running: `cargo run` the counter, `cargo run shopping` the list. Edit
//! `page/counter.rhai` while it runs: the block reloads and keeps its count.

use std::path::Path;

use ruin::window::{Options, ScriptSetup};
use ruin_rhai::Rhai;

fn main() {
    let name = std::env::args().nth(1).unwrap_or_else(|| "counter".to_owned());
    let page = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("page/{name}.html"));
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
