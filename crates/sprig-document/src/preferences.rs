//! Host preference inputs for media queries.
use super::*;

impl Document {
    /// Preferences used by media queries. Defaults to light and no reduced-motion preference.
    pub fn media_preferences(&self) -> MediaPreferences {
        self.media_preferences
    }

    /// Supply application/platform preferences. The next update reevaluates queries and restyles only
    /// when their effective results change, including normal transitions and named animation changes.
    /// This does not recolor controls or suppress animations unless the page's CSS requests it.
    pub fn set_media_preferences(&mut self, preferences: MediaPreferences) {
        self.media_preferences = preferences;
    }

    pub(crate) fn media_environment(&self, viewport: Viewport) -> MediaEnvironment {
        MediaEnvironment {
            viewport: (viewport.width, viewport.height),
            preferences: self.media_preferences,
        }
    }
}
