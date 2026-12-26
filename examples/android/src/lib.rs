//! An Android app drawn by Ruin: `examples/native.html`, whose `ruin:native` style is Material here.
//! `cargo xtask android --run` builds it and opens it on the phone or emulator that's connected.
#![cfg(target_os = "android")]

use ruin::Document;
use ruin::window::winit::platform::android::activity::AndroidApp;
use ruin::window::{AppInput, Options, run_app};

/// What the system's NativeActivity runs, on a thread of its own, when the app opens. It's found by this name, which
/// is all that `unsafe(no_mangle)` keeps: every Rust app on Android has the line, and nothing else here is unsafe.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let mut doc = Document::from_html("native.html", include_str!("../../native.html"));
    // The page's one link is `ruin:native`, which Ruin has. An app with files of its own reads them from its assets
    // here (`AndroidApp::asset_manager`).
    doc.load_links_with(|href| Err(format!("{href} isn't in the app")));
    let options = Options {
        android_app: Some(app),
        // The phone's Roboto, and its fonts for other scripts and emoji.
        system_fonts: true,
        // A still page draws nothing, which saves the battery.
        event_driven: true,
        // On the phone alone: the computer gets there over the USB cable (`adb forward`), so no network can.
        #[cfg(feature = "inspect")]
        remote: Some(ruin::remote::Listen::Here(ruin::remote::PORT)),
        ..Options::default()
    };
    let ran = run_app(
        "Settings",
        doc,
        options,
        Box::new(|_, _| {
            Box::new(|_, frame| {
                // The phone's back gesture and button. This app has one page, so it closes.
                let back = |i: &AppInput| matches!(i, AppInput::Key { key, down: false, .. } if key == "BrowserBack");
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
    // Android keeps a closed app's process to open it again in, but winit runs one event loop in a process, so this
    // one ends. `std::process::exit` would first tear down what Android's own drawing threads still use.
    signal_hook::low_level::exit(i32::from(ran.is_err()))
}
