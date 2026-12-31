//! A Wear OS app drawn by Ruin: a world clock, `page.html`, that the crown scrolls. `cargo xtask android --run
//! examples/wear` builds it and opens it on the watch or emulator that's connected.

pub mod clock;

/// The page, for the app and its tests.
pub const PAGE: &str = include_str!("../page.html");

#[cfg(target_os = "android")]
mod app {
    use std::path::PathBuf;

    use jiff::Timestamp;
    use jiff::tz::TimeZone;
    use ruin::Document;
    use ruin::window::winit::platform::android::activity::AndroidApp;
    use ruin::window::{AppInput, Options, RepaintHandle, run_app};

    use crate::clock::{Choice, Clock, next_minute};

    /// What the system's NativeActivity runs, on a thread of its own, when the app opens. It's found by this name,
    /// which is all that `unsafe(no_mangle)` keeps: every Rust app on Android has the line, and nothing else here is
    /// unsafe.
    #[unsafe(no_mangle)]
    fn android_main(app: AndroidApp) {
        let kept: Option<PathBuf> = app.internal_data_path().map(|dir| dir.join("choice"));
        let doc = Document::from_html("page.html", crate::PAGE);
        // Wakes the page as each minute starts. Otherwise it draws only when it's touched or scrolled.
        let wake = RepaintHandle::new();
        let options = Options {
            android_app: Some(app),
            event_driven: true,
            repaint: Some(wake.clone()),
            ..Options::default()
        };
        let ran = run_app(
            "World clock",
            doc,
            options,
            Box::new(move |doc, _| {
                let line = kept.as_ref().and_then(|file| std::fs::read_to_string(file).ok());
                let choice = Choice::read(line.as_deref().unwrap_or_default());
                let mut clock = Clock::new(doc, TimeZone::system(), choice);
                Box::new(move |doc, frame| {
                    let now = Timestamp::now();
                    if clock.update(doc, now)
                        && let Some(file) = &kept
                        && let Err(e) = std::fs::write(file, clock.choice().line())
                    {
                        eprintln!("can't keep what was chosen: {e}");
                    }
                    wake.request_after(next_minute(now));
                    // A watch goes back with a swipe to the right, or its button. This app has one page, so it closes.
                    let back =
                        |i: &AppInput| matches!(i, AppInput::Key { key, down: false, .. } if key == "BrowserBack");
                    if frame.input().iter().any(back) {
                        frame.close();
                    }
                })
            }),
        );
        // Standard output and errors go to logcat.
        if let Err(e) = &ran {
            eprintln!("{e}");
        }
        // Android keeps a closed app's process to open it again in, but winit runs one event loop in a process, so
        // this one ends. `std::process::exit` would first tear down what Android's own drawing threads still use.
        signal_hook::low_level::exit(i32::from(ran.is_err()))
    }
}
