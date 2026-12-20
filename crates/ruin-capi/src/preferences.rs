//! ## Host preferences for CSS media queries
//! Supply application or platform settings explicitly. Defaults are light and no reduced-motion preference.
//! These values select CSS branches; they do not recolor controls or suppress animations on their own.

use crate::document::RuinDocument;
use crate::ffi::{Fail, RuinStatus, with, with_status};
use ruin::{ColorScheme, MediaPreferences};

/// Preferred color scheme for `prefers-color-scheme` queries.
pub type RuinColorScheme = u32;
/// Light scheme, also used when the user has expressed no preference.
pub const RUIN_COLOR_SCHEME_LIGHT: RuinColorScheme = 0;
/// Dark scheme.
pub const RUIN_COLOR_SCHEME_DARK: RuinColorScheme = 1;

/// Host preferences shared by `@media` and style/link media attributes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RuinMediaPreferences {
    /// `RUIN_COLOR_SCHEME_LIGHT` or `RUIN_COLOR_SCHEME_DARK`.
    pub color_scheme: RuinColorScheme,
    /// True selects `prefers-reduced-motion: reduce`; false selects `no-preference`.
    pub reduced_motion: bool,
}

/// Changes media-query inputs for the next document update. Invalid color schemes leave both preferences
/// unchanged and return `RUIN_ERROR_RANGE`. Existing layout, animation and transition rules apply normally.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_media_preferences(
    doc: *mut RuinDocument,
    preferences: RuinMediaPreferences,
) -> RuinStatus {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_status(doc, |d| {
            let color_scheme = match preferences.color_scheme {
                RUIN_COLOR_SCHEME_LIGHT => ColorScheme::Light,
                RUIN_COLOR_SCHEME_DARK => ColorScheme::Dark,
                _ => return Err(Fail::range("unknown media color scheme")),
            };
            d.doc.set_media_preferences(MediaPreferences {
                color_scheme,
                reduced_motion: preferences.reduced_motion,
            });
            Ok(())
        })
    }
}

/// Reads the document's host preferences. On error returns defaults and sets the thread's last status.
/// Live reload through `ruin_document_keep_state_from` carries these preferences to the replacement document.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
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
            })
        })
    }
}
