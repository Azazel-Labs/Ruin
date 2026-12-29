//! ## Host preferences for CSS media queries
//! Supply application or platform settings explicitly. Defaults are light, no reduced-motion or contrast preference
//! and no forced colors.
//! These values select CSS branches; they do not recolor controls or suppress animations on their own.

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinChange, with, with_change};
use ruin::document::SystemAccent;
use ruin::style::values::Color;
use ruin::{ColorScheme, Contrast, MediaPreferences};

/// Preferred color scheme for `prefers-color-scheme` queries.
pub type RuinColorScheme = u32;
/// Light scheme, also used when the user has expressed no preference.
pub const RUIN_COLOR_SCHEME_LIGHT: RuinColorScheme = 0;
/// Dark scheme.
pub const RUIN_COLOR_SCHEME_DARK: RuinColorScheme = 1;

/// The user's contrast preference for `prefers-contrast` queries.
pub type RuinContrast = u32;
/// No contrast preference.
pub const RUIN_CONTRAST_NO_PREFERENCE: RuinContrast = 0;
/// More contrast.
pub const RUIN_CONTRAST_MORE: RuinContrast = 1;
/// Less contrast.
pub const RUIN_CONTRAST_LESS: RuinContrast = 2;
/// A palette of the user's own that is neither (`prefers-contrast: custom`).
pub const RUIN_CONTRAST_CUSTOM: RuinContrast = 3;

/// Host preferences shared by `@media` and style/link media attributes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinMediaPreferences {
    /// `RUIN_COLOR_SCHEME_LIGHT` or `RUIN_COLOR_SCHEME_DARK`.
    pub color_scheme: RuinColorScheme,
    /// True selects `prefers-reduced-motion: reduce`; false selects `no-preference`.
    pub reduced_motion: bool,
    /// One of the `RUIN_CONTRAST_*` constants.
    pub contrast: RuinContrast,
    /// True selects `forced-colors: active` (Ruin doesn't force colors itself).
    pub forced_colors: bool,
}

/// Changes media-query inputs for the next document update. A color scheme or a contrast that isn't one fails with
/// `RUIN_ERROR_RANGE` and changes neither. Existing layout, animation and transition rules apply normally.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_media_preferences(
    doc: *mut RuinDocument,
    preferences: RuinMediaPreferences,
) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            let color_scheme = match preferences.color_scheme {
                RUIN_COLOR_SCHEME_LIGHT => ColorScheme::Light,
                RUIN_COLOR_SCHEME_DARK => ColorScheme::Dark,
                _ => return Err(Fail::range("unknown media color scheme")),
            };
            let contrast = match preferences.contrast {
                RUIN_CONTRAST_NO_PREFERENCE => Contrast::NoPreference,
                RUIN_CONTRAST_MORE => Contrast::More,
                RUIN_CONTRAST_LESS => Contrast::Less,
                RUIN_CONTRAST_CUSTOM => Contrast::Custom,
                _ => return Err(Fail::range("unknown media contrast preference")),
            };
            Ok(d.doc.set_media_preferences(MediaPreferences {
                color_scheme,
                reduced_motion: preferences.reduced_motion,
                contrast,
                forced_colors: preferences.forced_colors,
            }))
        })
    }
}

/// Keeps the page to what the user set in their system: less motion (`prefers-reduced-motion`), more contrast
/// (`prefers-contrast`), the text size (`env(preferred-text-scale)`) and the accent color (`AccentColor`), and light or dark
/// (`prefers-color-scheme`) on a page with the native style. Call it each frame, before `ruin_document_update`: it asks the
/// system once a second, for all the documents that call it.
///
/// Windows tells all of them but contrast, macOS less motion, contrast and the accent color, and a Linux desktop what its
/// settings portal has. Elsewhere, and in a library built without the feature `settings`, it changes nothing: ask the system
/// yourself, and use `ruin_document_set_media_preferences` and `ruin_document_set_env_variables`. What you set with those
/// to something else than the system says stays. A game with settings of its own for all of this needn't call it.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_follow_user_settings(doc: *mut RuinDocument) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |_d| {
            #[cfg(feature = "settings")]
            let change = _d.doc.follow_user_settings();
            #[cfg(not(feature = "settings"))]
            let change = ruin::Change::Unchanged;
            Ok(change)
        })
    }
}

/// Reads the document's host preferences. On error returns defaults and sets the thread's last status.
/// Live reload through `ruin_document_keep_state_from` carries these preferences to the replacement document.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails("the defaults"))]
pub unsafe extern "C" fn ruin_document_media_preferences(doc: *mut RuinDocument) -> RuinMediaPreferences {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with(doc, RuinMediaPreferences::default(), |d| {
            let preferences = d.doc.media_preferences();
            Ok(RuinMediaPreferences {
                color_scheme: match preferences.color_scheme {
                    ColorScheme::Light => RUIN_COLOR_SCHEME_LIGHT,
                    ColorScheme::Dark => RUIN_COLOR_SCHEME_DARK,
                },
                reduced_motion: preferences.reduced_motion,
                contrast: match preferences.contrast {
                    Contrast::NoPreference => RUIN_CONTRAST_NO_PREFERENCE,
                    Contrast::More => RUIN_CONTRAST_MORE,
                    Contrast::Less => RUIN_CONTRAST_LESS,
                    Contrast::Custom => RUIN_CONTRAST_CUSTOM,
                },
                forced_colors: preferences.forced_colors,
            })
        })
    }
}

/// Says which accent color the user picked in the system, as `0xRRGGBB`: the shade it has on light pages and the one
/// on dark pages (the same one twice where the system has one). CSS reads it as `AccentColor`, and the native style's
/// desktop looks draw their controls with it. A page that wasn't told has the system's usual one. The next update
/// restyles what reads it, and `ruin_document_keep_state_from` carries it over. Fails with `RUIN_ERROR_RANGE` for a
/// color over `0xFFFFFF`.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_system_accent(doc: *mut RuinDocument, light: u32, dark: u32) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            if light.max(dark) > 0xff_ffff {
                return Err(Fail::range("an accent color is 0xRRGGBB"));
            }
            Ok(d.doc.set_system_accent(Some(SystemAccent {
                light: Color::from_hex(light),
                dark: Color::from_hex(dark),
            })))
        })
    }
}
