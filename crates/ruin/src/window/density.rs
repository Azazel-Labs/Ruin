//! The density of the screen the window is on: measured from the screen's own report of its size where the system
//! gives one (`ruin::screen` asks it), guessed where it doesn't.

use crate::document::ScreenDensity;
use winit::monitor::MonitorHandle;
use winit::window::Window;

/// The CSS pixels in an inch where the system doesn't say how big the screen is: what the scale it picks aims at,
/// which is CSS's inch on a desktop and 160 on Android.
const GUESS: f32 = if cfg!(target_os = "android") {
    160.0
} else {
    ScreenDensity::CSS_INCH
};

/// The density of the screen `window` is on: measured if the screen says how big it is, else a guess.
pub(crate) fn of_window(window: &Window) -> ScreenDensity {
    let scale = window.scale_factor() as f32;
    window
        .current_monitor()
        .and_then(|m| {
            let size = m.size();
            ScreenDensity::of_size((size.width, size.height), crate::screen::size_mm(&name(&m))?, scale)
        })
        .unwrap_or_else(|| ScreenDensity::guessed(GUESS))
}

/// The name `ruin::screen` knows `monitor` by: its display id on macOS, its name elsewhere.
#[cfg(target_os = "macos")]
fn name(monitor: &MonitorHandle) -> String {
    use winit::platform::macos::MonitorHandleExtMacOS;
    monitor.native_id().to_string()
}

/// The name `ruin::screen` knows `monitor` by: its display id on macOS, its name elsewhere.
#[cfg(not(target_os = "macos"))]
fn name(monitor: &MonitorHandle) -> String {
    monitor.name().unwrap_or_default()
}
