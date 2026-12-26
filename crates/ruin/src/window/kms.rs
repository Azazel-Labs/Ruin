//! The page straight on the screen where Linux has no window system (feature `linux-console-kms`): an installer, a
//! kiosk, a machine's own panel. The kernel's display interface (KMS) shows Ruin's CPU-drawn pictures, libinput reads the
//! mouse, keyboard and touch screen, xkbcommon knows the keyboard's layout, and libseat borrows them all from the
//! service that hands them to whoever's on the console, so an ordinary user can run it.
//!
//! The page is the window's own, on the same thread with the same input ([`page_thread`]): only what's around it
//! differs. This thread stands for the window's and the renderer's in one.
//!
//! [`page_thread`]: crate::window::pipeline::page_thread

#[cfg(any(target_os = "linux", test))]
mod arrow;
#[cfg(any(target_os = "linux", test))]
mod copy;
#[cfg(target_os = "linux")]
mod devices;
#[cfg(target_os = "linux")]
mod host;
#[cfg(target_os = "linux")]
mod keys;
#[cfg(target_os = "linux")]
mod screen;
#[cfg(target_os = "linux")]
mod seat;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

#[cfg(target_os = "linux")]
pub(crate) use host::run;

/// How the page is shown on Linux with no window system, in [`Options::kms`](crate::window::Options::kms).
///
/// By default the page takes the first screen plugged in, at the resolution the screen prefers, as large as its
/// density asks for, when there's no desktop to open a window on. The CPU draws it, whatever
/// [`Options::renderer`](crate::window::Options::renderer) says, and it always runs on a thread of its own.
/// What only a window has (a title, an icon, full screen, a locked cursor) does nothing here, and there's no screen
/// reader. Does nothing on other systems.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kms {
    /// When the page goes on the screen rather than in a window.
    pub host: KmsHost,
    /// The graphics card to show it on, such as `/dev/dri/card1`: the first with a screen, if none is given.
    pub card: Option<PathBuf>,
    /// The screen to show it on, by its connector as the kernel names it, such as `HDMI-A-1` or `eDP-1` (the names in
    /// `/sys/class/drm`, after the card's): the first plugged in, if none is given.
    pub output: Option<String>,
    /// The resolution, one the screen has: the one it prefers, if none is given.
    pub mode: Option<ScreenMode>,
    /// Device pixels per CSS pixel: picked by the screen's density, if none is given.
    pub scale: Option<f32>,
    /// The keyboard's layout, until the app picks another
    /// ([`AppFrame::set_keyboard_names`](crate::window::AppFrame::set_keyboard_names)).
    pub keyboard: KeyboardNames,
    /// Keeps the user on the page: Ctrl+Alt+F1 to F12, which show the other consoles, do nothing. For a kiosk.
    pub no_console_switch: bool,
}

/// When a page goes straight on the screen rather than in a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KmsHost {
    /// When there's no desktop: neither `WAYLAND_DISPLAY`, `WAYLAND_SOCKET` nor `DISPLAY` is set.
    #[default]
    Auto,
    /// Always. The desktop has the screen while its console is shown, so this is for one of its own.
    Always,
    /// Never: it's a window or an error.
    Never,
}

/// A resolution, in device pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenMode {
    pub width: u32,
    pub height: u32,
    /// Pictures a second, to the nearest whole number: the first the screen lists, if none is given.
    pub hz: Option<u32>,
}

/// A keyboard's layout, by the names XKB gives them (`localectl list-x11-keymap-layouts` lists them).
///
/// What's left empty is taken from the environment (`XKB_DEFAULT_LAYOUT`, `XKB_DEFAULT_VARIANT`,
/// `XKB_DEFAULT_MODEL`, `XKB_DEFAULT_OPTIONS`), and from XKB's defaults, a US keyboard, when it isn't there either.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyboardNames {
    /// The language's layout, such as `us`, `de` or `fr`; several with commas between them.
    pub layout: String,
    /// The layout's variant, such as `dvorak` or `nodeadkeys`.
    pub variant: String,
    /// The keyboard's model, such as `pc105`.
    pub model: String,
    /// Options, with commas between them, such as `compose:ralt` or `grp:alt_shift_toggle`.
    pub options: String,
}

impl KeyboardNames {
    /// The layout called `layout`, such as `de`.
    pub fn layout(layout: &str) -> KeyboardNames {
        KeyboardNames {
            layout: layout.to_owned(),
            ..Default::default()
        }
    }

    /// Whether there is such a keyboard.
    pub(crate) fn check(&self) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        keys::Keyboard::new(self)?;
        Ok(())
    }
}

/// What a frame asks of this host beside its picture.
#[derive(Default)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code, reason = "the host is Linux's"))]
pub(crate) struct Asks {
    /// The page's `cursor` is `none`, or the app hid it.
    pub(crate) no_arrow: bool,
    /// The app picked another keyboard.
    pub(crate) keyboard: Option<KeyboardNames>,
}

/// Whether the page goes straight on the screen: `set` says whether an environment variable is there.
#[cfg(any(target_os = "linux", test))]
fn wants(host: KmsHost, set: impl Fn(&str) -> bool) -> bool {
    match host {
        KmsHost::Always => true,
        KmsHost::Never => false,
        KmsHost::Auto => !["WAYLAND_DISPLAY", "WAYLAND_SOCKET", "DISPLAY"].into_iter().any(set),
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn wanted(options: &Kms) -> bool {
    wants(options.host, |name| {
        std::env::var_os(name).is_some_and(|v| !v.is_empty())
    })
}

/// The scale for a screen of `size` device pixels and `mm` millimeters: 1 on an ordinary monitor or a television,
/// and in halves up to 3 on a dense one, but never so much that less than 480 CSS pixels are left of its short side.
#[cfg(any(target_os = "linux", test))]
fn scale_for(size: (u32, u32), mm: Option<(u32, u32)>) -> f32 {
    use crate::document::ScreenDensity;
    // Screens that give their shape where their size goes, in the numbers they do it with.
    const SHAPES: [(u32, u32); 4] = [(160, 90), (160, 100), (16, 9), (16, 10)];
    let density = mm
        .filter(|mm| !SHAPES.contains(mm))
        .and_then(|mm| ScreenDensity::of_size(size, (mm.0 as f32, mm.1 as f32), 1.0));
    let Some(density) = density else { return 1.0 };
    let halves = |x: f32| (x * 2.0).floor() / 2.0;
    let dense = halves(density.css_px_per_inch / ScreenDensity::CSS_INCH);
    let room = halves(size.0.min(size.1) as f32 / 480.0);
    dense.min(room).clamp(1.0, 3.0)
}
