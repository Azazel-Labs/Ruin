//! The native style: one style sheet a page links to as `ruin:native`, which has the look of the system the page is
//! on. The page's markup is the same everywhere; the sheet under it is the system's.
use crate::dom::SourceText;
use std::sync::OnceLock;

use super::*;
use crate::Change;
use crate::packed::{Packed, joined};
use crate::style::values::Color;

/// What a page links to for the native style: `<link rel="stylesheet" href="ruin:native">`.
pub const NATIVE_STYLE: &str = "ruin:native";

/// How style sheets that are Ruin's own, not files, are named.
const BUILTIN: &str = "ruin:";

/// The system a page is on, which the native style ([`NATIVE_STYLE`]) takes its look from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Platform {
    /// iPhones and iPads.
    Ios,
    Android,
    Windows,
    MacOs,
    /// Linux, with GNOME's look: GNOME and any desktop that has no look of its own here.
    Linux,
    /// KDE Plasma.
    Kde,
}

impl Platform {
    /// Every system, in the order a preview lists them.
    pub const ALL: [Platform; 6] = [
        Platform::Ios,
        Platform::Android,
        Platform::Windows,
        Platform::MacOs,
        Platform::Linux,
        Platform::Kde,
    ];

    /// The system this program was built for. `None` for one that isn't listed, and for the web, where the program
    /// can't tell: its host can, with [`Document::set_platform`].
    pub const fn current() -> Option<Platform> {
        if cfg!(target_os = "ios") {
            Some(Platform::Ios)
        } else if cfg!(target_os = "android") {
            Some(Platform::Android)
        } else if cfg!(windows) {
            Some(Platform::Windows)
        } else if cfg!(target_os = "macos") {
            Some(Platform::MacOs)
        } else if cfg!(target_os = "linux") {
            Some(Platform::Linux)
        } else {
            None
        }
    }

    /// The system this program is on: [`Platform::current`], and on Linux the desktop the user is signed in to
    /// (`XDG_CURRENT_DESKTOP`).
    pub fn here() -> Option<Platform> {
        let platform = Platform::current();
        if platform != Some(Platform::Linux) {
            return platform;
        }
        let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
        Some(Platform::of_desktop(&desktop))
    }

    /// A Linux desktop's, by the names it goes by, between colons.
    pub(super) fn of_desktop(names: &str) -> Platform {
        if names.split(':').any(|name| name.eq_ignore_ascii_case("kde")) {
            Platform::Kde
        } else {
            Platform::Linux
        }
    }

    /// Its name, as [`Platform::from_name`] reads it: `ios`, `android`, `windows`, `macos`, `linux` or `kde`.
    pub const fn name(self) -> &'static str {
        match self {
            Platform::Ios => "ios",
            Platform::Android => "android",
            Platform::Windows => "windows",
            Platform::MacOs => "macos",
            Platform::Linux => "linux",
            Platform::Kde => "kde",
        }
    }

    /// What `AccentColor` is there until the host says which one the user picked: the one the system comes with.
    pub(super) fn accent(self) -> SystemAccent {
        let (light, dark) = match self {
            Platform::Ios => (0x0088ff, 0x0091ff),
            Platform::Android => (0x6750a4, 0xd0bcff),
            Platform::Windows => (0x0067c0, 0x4cc2ff),
            Platform::MacOs => (0x007aff, 0x007aff),
            Platform::Linux => (0x3584e4, 0x3584e4),
            Platform::Kde => (0x3daee9, 0x3daee9),
        };
        SystemAccent {
            light: Color::from_hex(light),
            dark: Color::from_hex(dark),
        }
    }

    /// The system named `name`.
    pub fn from_name(name: &str) -> Option<Platform> {
        Platform::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// The native style's sheet on `platform`: where things go, then the system's look, or a neutral one
/// where Ruin can't tell the system.
fn sheet(platform: Option<Platform>) -> &'static str {
    static TEXTS: [OnceLock<String>; 7] = [const { OnceLock::new() }; 7];
    const BASE: Packed = crate::__packed!("native/base.css");
    let (at, look) = match platform {
        Some(Platform::Ios) => (0, crate::__packed!("native/ios.css")),
        Some(Platform::Android) => (1, crate::__packed!("native/material.css")),
        Some(Platform::Windows) => (2, crate::__packed!("native/windows.css")),
        Some(Platform::MacOs) => (3, crate::__packed!("native/macos.css")),
        Some(Platform::Linux) => (4, crate::__packed!("native/adwaita.css")),
        Some(Platform::Kde) => (5, crate::__packed!("native/breeze.css")),
        None => (6, crate::__packed!("native/plain.css")),
    };
    TEXTS[at].get_or_init(|| joined(&[BASE, look]))
}

/// Whether a `link`'s `href` names a sheet of Ruin's own.
pub(super) fn is_builtin(href: &str) -> bool {
    href.starts_with(BUILTIN)
}

/// What to do about a name that isn't one of Ruin's own sheets'.
pub(super) const BUILTIN_HELP: &str =
    "`ruin:native` is the native style and `ruin:touch` the touch controls' look; name a file without the `ruin:`";

/// The text of the sheet of Ruin's own that `href` names, on `platform`.
pub(super) fn builtin(platform: Option<Platform>, href: &str) -> Option<&'static str> {
    match href {
        NATIVE_STYLE => Some(sheet(platform)),
        TOUCH_STYLE => Some(input::TOUCH_SHEET),
        _ => None,
    }
}

impl Document {
    /// The system the native style looks like: the one the program is on ([`Platform::here`]), unless
    /// [`Document::set_platform`] said otherwise.
    pub fn platform(&self) -> Option<Platform> {
        self.platform
    }

    /// Gives the native style another system's look: for a preview while an app is made, or on the web, where the
    /// host knows the system and the program doesn't. `None` is the neutral look. An app has no need to call this:
    /// the look is already its system's.
    pub fn set_platform(&mut self, platform: Option<Platform>) -> Change {
        if self.platform == platform {
            return Change::Unchanged;
        }
        let same = std::ptr::eq(sheet(self.platform), sheet(platform));
        self.platform = platform;
        if !same && self.has_native_style() {
            self.set_built_in_stylesheet(NATIVE_STYLE, sheet(platform));
        }
        Change::Changed
    }

    /// Whether the page uses the native style: it links to [`NATIVE_STYLE`], or [`Document::use_native_style`] was
    /// called.
    pub fn has_native_style(&self) -> bool {
        self.has_stylesheet(NATIVE_STYLE)
    }

    /// Gives a page made without a `link` (built from Rust, say) the native style.
    pub fn use_native_style(&mut self) {
        self.set_built_in_stylesheet(NATIVE_STYLE, sheet(self.platform));
    }

    /// Adds the sheet of Ruin's own that `link` names, or reports that there's none by that name.
    pub(super) fn link_builtin(&mut self, link: &StyleLink) {
        if let Some(css) = builtin(self.platform, &link.href) {
            self.put_stylesheet(&link.href, SourceText::BuiltIn(css), Some(link), Origin::Author);
        } else {
            self.parse_diagnostics.push(
                Diagnostic::error(
                    "missing-stylesheet",
                    self.page,
                    link.span,
                    format!("Ruin has no style sheet `{}`", link.href),
                )
                .with_help(BUILTIN_HELP),
            );
        }
    }
}
