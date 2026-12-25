//! An iOS app drawn by Ruin: `examples/native.html`, whose `ruin:native` style is iOS's own look here.
//! `cargo xtask ios --run` builds it and opens it in the simulator that's running.

use ruin::Document;
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    let mut doc = Document::from_html("native.html", include_str!("../../native.html"));
    // The page's one link is `ruin:native`, which Ruin has. An app with files of its own reads them from its bundle
    // here, the folder its program is in.
    doc.load_links_with(|href| Err(format!("{href} isn't in the app")));
    let options = Options {
        // The phone's San Francisco, and its fonts for other scripts.
        system_fonts: true,
        // A still page draws nothing, which saves the battery.
        event_driven: true,
        // The simulator shares the Mac's own address, and no other computer gets there.
        #[cfg(feature = "inspect")]
        remote: Some(ruin::remote::Listen::Here(ruin::remote::PORT)),
        ..Options::default()
    };
    // iOS ends the app itself, so this returns only when it couldn't start.
    run_app("Settings", doc, options, Box::new(|_, _| Box::new(|_, _| {})))
}
