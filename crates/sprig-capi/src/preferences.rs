//! ## Host preferences for CSS media queries
//! Supply application or platform settings explicitly. Defaults are light and no reduced-motion preference.
//! These values select CSS branches; they do not recolor controls or suppress animations on their own.

use crate::document::SprigDocument;
use crate::ffi::{Fail, SprigStatus, with, with_status};
use sprig::{ColorScheme, MediaPreferences};

/// Preferred color scheme for `prefers-color-scheme` queries.
pub type SprigColorScheme = u32;
/// Light scheme, also used when the user has expressed no preference.
pub const SPRIG_COLOR_SCHEME_LIGHT: SprigColorScheme = 0;
/// Dark scheme.
pub const SPRIG_COLOR_SCHEME_DARK: SprigColorScheme = 1;

/// Host preferences shared by `@media` and style/link media attributes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SprigMediaPreferences {
    /// `SPRIG_COLOR_SCHEME_LIGHT` or `SPRIG_COLOR_SCHEME_DARK`.
    pub color_scheme: SprigColorScheme,
    /// True selects `prefers-reduced-motion: reduce`; false selects `no-preference`.
    pub reduced_motion: bool,
}

/// Changes media-query inputs for the next document update. Invalid color schemes leave both preferences
/// unchanged and return `SPRIG_ERROR_RANGE`. Existing layout, animation and transition rules apply normally.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_set_media_preferences(
    doc: *mut SprigDocument,
    preferences: SprigMediaPreferences,
) -> SprigStatus {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_status(doc, |d| {
            let color_scheme = match preferences.color_scheme {
                SPRIG_COLOR_SCHEME_LIGHT => ColorScheme::Light,
                SPRIG_COLOR_SCHEME_DARK => ColorScheme::Dark,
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
/// Live reload through `sprig_document_keep_state_from` carries these preferences to the replacement document.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sprig_document_media_preferences(doc: *mut SprigDocument) -> SprigMediaPreferences {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with(doc, SprigMediaPreferences::default(), |d| {
            let preferences = d.doc.media_preferences();
            Ok(SprigMediaPreferences {
                color_scheme: match preferences.color_scheme {
                    ColorScheme::Light => SPRIG_COLOR_SCHEME_LIGHT,
                    ColorScheme::Dark => SPRIG_COLOR_SCHEME_DARK,
                },
                reduced_motion: preferences.reduced_motion,
            })
        })
    }
}
