//! The least a program can do with Ruin: draw one page to pixels, once.
use ruin::{Document, Viewport};
use std::io::Write;

fn main() {
    let mut doc = Document::from_html("page.html", include_str!("../../../page.html"));
    let frame = doc.frame(Viewport { width: 320.0, height: 240.0, auto_height: false });
    let image = doc.render(&frame, 1.0);
    std::io::stdout().write_all(&image.pixels).unwrap();
}
