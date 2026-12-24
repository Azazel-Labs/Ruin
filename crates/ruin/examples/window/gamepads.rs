//! Every gamepad's buttons and sticks as the window reads them, with the page that draws the buttons: a way to see
//! that a gamepad works. Each thing one does is a line on the terminal, so `scripts/gamepad-linux.py` can check it with a
//! gamepad that isn't there.
//!
//! `cargo run -p ruin --features window --example window_gamepads`

use ruin::document::{Document, User};
use ruin::window::{AppFrame, AppInput, FrameFn, Options, run_app};

const PAGE: &str = include_str!("../../../../examples/gamepad.html");

fn main() -> Result<(), String> {
    let options = Options {
        title: Some("Gamepads".into()),
        escape_closes: true,
        // A Steam Deck's screen.
        size: (1280.0, 800.0),
        event_driven: true,
        ..Options::default()
    };
    // The page, with a line under its title for what was pressed last.
    let html = PAGE.replacen("</h1>", "</h1>\n<h2 id=\"did\">Press something</h2>", 1);
    let doc = Document::from_html("gamepad.html", &html);
    run_app("gamepads", doc, options, Box::new(|_, _| -> FrameFn { Box::new(tell) }))
}

fn tell(doc: &mut Document, frame: &mut AppFrame<'_>) {
    let mut last = None;
    for input in frame.input() {
        let did = match input {
            AppInput::PadButton { user, button, down, .. } => {
                let does = if *down { "pressed" } else { "let go of" };
                format!("player {} {does} {button:?}", user.number())
            }
            AppInput::PadAxis { user, axis, value, .. } => format!("player {} {axis:?} {value:.2}", user.number()),
            AppInput::PadChanged { user, kind: Some(kind) } => format!("player {} has {}", user.number(), kind.name()),
            AppInput::PadChanged { user, kind: None } => format!("player {} has no gamepad", user.number()),
            AppInput::Focused(on) => format!("focused {on}"),
            _ => continue,
        };
        let with = doc.playing_with(User::FIRST).map_or("the keyboard", |k| k.name());
        println!("{did}\nplayer 1 plays with {with}");
        last = Some(format!("{did} (player 1 plays with {with})"));
    }
    if let Some(did) = last
        && let Some(line) = doc.element_by_id("did")
    {
        doc.set_text(line, &did);
    }
}
