//! An asset browser with tens of thousands of tiles under headings that nest, close and stick.
//!
//! cargo run -p ruin --example asset_tiles --features widgets,window-software
//! cargo test -p ruin --example asset_tiles --features widgets,window-software

use ruin::Document;
use ruin::window::{Options, RepaintHandle, run_app};

#[path = "../playground/asset_tiles.rs"]
mod asset_tiles;
#[cfg(test)]
#[path = "asset_tiles/tests.rs"]
mod tests;

fn main() -> Result<(), String> {
    let wake = RepaintHandle::new();
    let options = Options {
        size: (980.0, 720.0),
        repaint: Some(wake.clone()),
        event_driven: true,
        ..Options::default()
    };
    run_app(
        "Assets",
        Document::new(),
        options,
        Box::new(move |doc, _| {
            let mut tiles = asset_tiles::Tiles::new(doc);
            let mut size = None;
            Box::new(move |doc, frame| {
                tiles.update(doc);
                // The tiles are laid out to the width of the last frame, so a new size takes one more.
                if size != Some(frame.size()) {
                    size = Some(frame.size());
                    wake.request();
                }
            })
        }),
    )
}
