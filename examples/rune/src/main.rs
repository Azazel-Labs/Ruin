//! Low Tide in a window: `cargo run`, then change a file in `ui` while it's open.

use std::path::{Path, PathBuf};

use ruin::Document;
use ruin::window::{FrameFn, Options, run_app};
use ruin_rune::game::{self, Game};
use ruin_rune::ui::Ui;
use rune::Value;

/// How much time may pass in a frame: after the computer slept, the boats go on from where they were.
const LONGEST: f64 = 0.25;

fn main() -> Result<(), String> {
    let options = Options {
        title: Some("Low Tide".into()),
        size: (1100.0, 720.0),
        // The panel of mistakes has the system's monospace, so that its carets are under what they're about.
        system_fonts: true,
        ..Options::default()
    };
    let doc = Document::open(files().join("page.html")).map_err(|e| e.to_string())?;
    run_app(
        "low-tide",
        doc,
        options,
        Box::new(|doc, frame| -> FrameFn {
            // Rune's code and Rust's have the same game, each for the moment that it uses it.
            let game: Value = rune::to_value(Game::default()).expect("the game is a value");
            let mut ui = Ui::open(doc, files().join("main.rnx"), game.clone(), game::types);
            let mut time = frame.time();
            let mut problems = String::new();
            Box::new(move |doc, frame| {
                let passed = (frame.time() - time).min(LONGEST);
                time = frame.time();
                if game
                    .borrow_mut::<Game>()
                    .expect("no code of Rune's runs now")
                    .tick(passed)
                {
                    ui.refresh();
                }
                ui.frame(doc);
                if ui.problems() != problems {
                    problems = ui.problems().to_owned();
                    eprint!("{problems}");
                }
            })
        }),
    )
}

/// The `ui` folder beside the program, as a game ships it, or this package's while it's being worked on.
fn files() -> PathBuf {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("ui")));
    beside
        .filter(|ui| ui.is_dir())
        .unwrap_or(Path::new(env!("CARGO_MANIFEST_DIR")).join("ui"))
}
