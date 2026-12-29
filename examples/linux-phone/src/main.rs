//! A garden plot's diary, for a Linux phone: Ruin's own Linux window, with the phone's look, keyboard and fonts.

mod diary;

use diary::{APP_ID, Diary};
use ruin::window::{Options, run_app};

fn main() -> Result<(), String> {
    let options = Options {
        app_id: Some(APP_ID.to_owned()),
        // What a desktop opens it at. A phone gives it the screen.
        size: (360.0, 648.0),
        // The phone's fonts, for other scripts and emoji.
        system_fonts: true,
        // A still page draws nothing, which saves the battery.
        event_driven: true,
        ..Options::default()
    };
    run_app(
        "Plot 14",
        diary::page(),
        options,
        Box::new(|doc, _| {
            let mut diary = Diary::new(doc);
            Box::new(move |doc, _| diary.update(doc))
        }),
    )
}
