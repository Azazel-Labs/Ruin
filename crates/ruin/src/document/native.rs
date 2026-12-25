//! The native style: one style sheet a page links to as `ruin:native`, which has the look of the system the page is
//! on. The page's markup is the same everywhere; the sheet under it is the system's.
use super::*;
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
    Linux,
}

impl Platform {
    /// Every system, in the order a preview lists them.
    pub const ALL: [Platform; 5] = [
        Platform::Ios,
        Platform::Android,
        Platform::Windows,
        Platform::MacOs,
        Platform::Linux,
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

    /// Its name, as [`Platform::from_name`] reads it: `ios`, `android`, `windows`, `macos` or `linux`.
    pub const fn name(self) -> &'static str {
        match self {
            Platform::Ios => "ios",
            Platform::Android => "android",
            Platform::Windows => "windows",
            Platform::MacOs => "macos",
            Platform::Linux => "linux",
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
    match platform {
        Some(Platform::Ios) => concat!(include_str!("native/base.css"), include_str!("native/ios.css")),
        Some(Platform::Android) => concat!(include_str!("native/base.css"), include_str!("native/material.css")),
        Some(Platform::Windows) => concat!(include_str!("native/base.css"), include_str!("native/windows.css")),
        Some(Platform::MacOs) => concat!(include_str!("native/base.css"), include_str!("native/macos.css")),
        Some(Platform::Linux) => concat!(include_str!("native/base.css"), include_str!("native/adwaita.css")),
        None => concat!(include_str!("native/base.css"), include_str!("native/plain.css")),
    }
}

/// Whether a `link`'s `href` names a sheet of Ruin's own.
pub(super) fn is_builtin(href: &str) -> bool {
    href.starts_with(BUILTIN)
}

impl Document {
    /// The system the native style looks like: the one the program was built for, unless
    /// [`Document::set_platform`] said otherwise.
    pub fn platform(&self) -> Option<Platform> {
        self.platform
    }

    /// Gives the native style another system's look: for a preview while an app is made, or on the web, where the
    /// host knows the system and the program doesn't. `None` is the neutral look. An app has no need to call this:
    /// the look is already its system's.
    pub fn set_platform(&mut self, platform: Option<Platform>) {
        if self.platform == platform {
            return;
        }
        let same = std::ptr::eq(sheet(self.platform), sheet(platform));
        self.platform = platform;
        if !same && self.has_native_style() {
            self.set_stylesheet(NATIVE_STYLE, sheet(platform));
        }
    }

    /// Whether the page uses the native style: it links to [`NATIVE_STYLE`], or [`Document::use_native_style`] was
    /// called.
    pub fn has_native_style(&self) -> bool {
        self.has_stylesheet(NATIVE_STYLE)
    }

    /// Gives a page made without a `link` (built from Rust, or [`Document::from_html`]'s) the native style.
    pub fn use_native_style(&mut self) {
        self.set_stylesheet(NATIVE_STYLE, sheet(self.platform));
    }

    /// Adds the sheet of Ruin's own that `link` names, or reports that there's none by that name.
    pub(super) fn link_builtin(&mut self, link: &StyleLink) {
        if link.href == NATIVE_STYLE {
            self.put_stylesheet(NATIVE_STYLE, sheet(self.platform), Some(link.node), Origin::Author);
        } else {
            self.parse_diagnostics.push(
                Diagnostic::error(
                    "missing-stylesheet",
                    self.page,
                    link.span,
                    format!("Ruin has no style sheet `{}`", link.href),
                )
                .with_help("`ruin:native` is the native style; name a file without the `ruin:`"),
            );
        }
    }
}
