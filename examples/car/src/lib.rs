//! A game for a car's own screen, drawn by Ruin: pairs, for when it's parked. It runs on Android Automotive OS, the
//! Android that is the car's own system, by touch or by the knob some cars have instead.
//! `cargo xtask android --run examples/car` builds it and opens it on the car emulator that's running.

pub mod game;

#[cfg(target_os = "android")]
mod app {
    use ruin::window::winit::platform::android::activity::AndroidApp;
    use ruin::window::{AppInput, Options, run_app};

    use crate::game::{self, Game};

    /// What the system's NativeActivity runs, on a thread of its own, when the app opens: see examples/android.
    #[unsafe(no_mangle)]
    fn android_main(app: AndroidApp) {
        let doc = game::page();
        // A car closes a covered app when it needs the memory, so the game is kept after every tile.
        let file = app.internal_data_path().map(|dir| dir.join("game.txt"));
        let options = Options {
            android_app: Some(app),
            system_fonts: true,
            event_driven: true,
            ..Options::default()
        };
        let ran = run_app(
            "Rest Stop",
            doc,
            options,
            Box::new(move |doc, _| {
                let kept = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
                let mut game = Game::new(doc, kept.as_deref(), seed());
                Box::new(move |doc, frame| {
                    if game.update(doc)
                        && let Some(file) = &file
                        && let Err(e) = std::fs::write(file, game.kept())
                    {
                        eprintln!("can't keep the game: {e}");
                    }
                    let back =
                        |i: &AppInput| matches!(i, AppInput::Key { key, down: false, .. } if key == "BrowserBack");
                    if frame.input().iter().any(back) {
                        frame.close();
                    }
                })
            }),
        );
        if let Err(e) = &ran {
            eprintln!("{e}");
        }
        // See examples/android.
        signal_hook::low_level::exit(i32::from(ran.is_err()))
    }

    /// Another deal each time.
    fn seed() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64)
    }
}
