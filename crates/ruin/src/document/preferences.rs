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

    /// Primary and aggregate pointing capabilities supplied by the host, defaulting to no pointing devices.
    pub fn media_input(&self) -> MediaInput {
        self.media_input
    }

    /// Update pointing capabilities for the next update. Pointer events and :hover state remain independent.
    pub fn set_media_input(&mut self, input: MediaInput) {
        self.media_input = input;
    }

    /// Output resolution used by media queries, defaulting to one output pixel per CSS pixel.
    pub fn media_resolution(&self) -> MediaResolution {
        self.media_resolution
    }

    /// Update output resolution for media queries, without changing layout units or render scale.
    /// Hosts should supply the same pixel ratio they render at (or INFINITE for vector output).
    pub fn set_media_resolution(&mut self, resolution: MediaResolution) {
        self.media_resolution = resolution;
    }

    pub(crate) fn media_environment(&self, viewport: Viewport) -> MediaEnvironment {
        MediaEnvironment {
            viewport: (viewport.width, viewport.height),
            preferences: self.media_preferences,
            input: self.media_input,
            resolution: self.media_resolution,
        }
    }
}
