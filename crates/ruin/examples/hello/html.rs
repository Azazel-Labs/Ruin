//! A window with a page of HTML and CSS in it, `hello.html`, that shows a Rust struct's values and calls its methods.
//! Edit the page while it runs, and the window shows it as you save.
//!
//! `cargo run -p ruin --features window,derive --example hello_html`

use std::path::Path;

use ruin::bind::{Bind, calls};
use ruin::window::{Options, run_game};

/// What the page shows: `{{clicks}}`.
#[derive(Bind)]
struct Hello {
    clicks: u32,
}

/// What the page calls: `data-on-activated="add()"`.
#[calls]
impl Hello {
    fn add(&mut self) {
        self.clicks += 1;
    }
}

fn main() -> Result<(), String> {
    let page = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/hello/hello.html"));
    // The closure runs each frame, for what your app does by itself.
    run_game(page, Options::default(), Hello { clicks: 0 }, |_hello, _frame| {})
}
