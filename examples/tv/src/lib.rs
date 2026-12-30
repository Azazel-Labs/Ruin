//! An app for a TV, drawn by Ruin and used from the couch with a remote: what's on, in rows, and a player. It runs on
//! Android TV and Google TV, and on Apple TV. `cargo xtask android --run examples/tv` builds it and opens it on the TV or
//! the TV emulator that's connected, and `cargo xtask ios --run examples/tv` does with Apple TV's simulator, on a Mac.

#[cfg(target_os = "tvos")]
pub mod apple;
#[cfg(any(test, target_os = "tvos"))]
mod buttons;
mod shows;
pub mod tv;

#[cfg(target_os = "android")]
mod app {
    use ruin::window::winit::platform::android::activity::{AndroidApp, WindowManagerFlags};
    use ruin::window::{AppInput, Options, RepaintHandle, run_app};

    use crate::tv::{self, Tv};

    /// What the system's NativeActivity runs, on a thread of its own, when the app opens: see examples/android.
    #[unsafe(no_mangle)]
    fn android_main(app: AndroidApp) {
        let repaint = RepaintHandle::new();
        let file = app.internal_data_path().map(|dir| dir.join("watched.txt"));
        let options = Options {
            android_app: Some(app.clone()),
            system_fonts: true,
            event_driven: true,
            repaint: Some(repaint.clone()),
            ..Options::default()
        };
        let ran = run_app(
            "Lamplight",
            tv::page(),
            options,
            Box::new(move |doc, _| {
                let kept = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok());
                let mut tv = Tv::new(doc, kept.as_deref());
                let mut last = doc.time();
                let mut playing = false;
                Box::new(move |doc, frame| {
                    let mut on = true;
                    for input in frame.input() {
                        // A key that's held goes on moving, and does nothing else again.
                        if let AppInput::Key {
                            key,
                            down: true,
                            repeat,
                            ..
                        } = input
                            && (!repeat || key.starts_with("Arrow"))
                        {
                            on &= tv.key(doc, key);
                        }
                    }
                    if !on {
                        frame.close();
                    }
                    let seconds = doc.time() - last;
                    last = doc.time();
                    tv.frame(doc, seconds);
                    if tv.is_playing() {
                        repaint.request();
                    }
                    if playing != tv.is_playing() {
                        playing = !playing;
                        // The TV would turn to its screen saver in the middle of a show.
                        let on = WindowManagerFlags::KEEP_SCREEN_ON;
                        let off = WindowManagerFlags::empty();
                        app.set_window_flags(if playing { on } else { off }, if playing { off } else { on });
                        // Kept as a show starts and stops: a TV closes an app that's left whenever it likes.
                        if let Some(file) = &file
                            && let Err(e) = std::fs::write(file, tv.kept())
                        {
                            eprintln!("can't keep what was watched: {e}");
                        }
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
}
