//! Host preference inputs for media queries.
use super::*;
use crate::Change;

impl Document {
    /// Preferences used by media queries. Defaults to light and no reduced-motion preference.
    pub fn media_preferences(&self) -> MediaPreferences {
        self.media_preferences
    }

    /// Supply application/platform preferences. The next update reevaluates queries and restyles only
    /// when their effective results change, including normal transitions and named animation changes.
    /// This does not recolor controls or suppress animations unless the page's CSS requests it, but for
    /// `forced_colors`: with that on, the page's text, backgrounds and borders are in the player's own few colors, which
    /// [`Document::set_contrast_theme`] says, and shadows and gradients go. What the page has `forced-color-adjust: none`
    /// on keeps its own.
    pub fn set_media_preferences(&mut self, preferences: MediaPreferences) -> Change {
        if preferences.forced_colors {
            self.add_forced_styles();
        }
        Change::set(&mut self.media_preferences, preferences)
    }

    /// Primary and aggregate pointing capabilities supplied by the host, defaulting to no pointing devices.
    pub fn media_input(&self) -> MediaInput {
        self.media_input
    }

    /// Update pointing capabilities for the next update. Pointer events and :hover state remain independent.
    pub fn set_media_input(&mut self, input: MediaInput) -> Change {
        Change::set(&mut self.media_input, input)
    }

    /// Output resolution used by media queries and `image-set()`, defaulting to one output pixel per CSS pixel.
    pub fn media_resolution(&self) -> MediaResolution {
        self.media_resolution
    }

    /// Update output resolution for media queries and `image-set()`, without changing layout units or render scale.
    /// Hosts should supply the same pixel ratio they render at (or INFINITE for vector output).
    pub fn set_media_resolution(&mut self, resolution: MediaResolution) -> Change {
        Change::set(&mut self.media_resolution, resolution)
    }

    /// The screen media queries describe: how the app is displayed (`display-mode`, standalone unless set) and
    /// the screen's size (`device-width` and `device-height`, the viewport's unless set).
    pub fn media_screen(&self) -> MediaScreen {
        self.media_screen
    }

    /// Update the screen for media queries, from the next update.
    ///
    /// One that says it's a character grid, as a terminal is, has every page laid out in whole cells of 8 by 16 CSS
    /// pixels, its text in a font that's a cell a character.
    pub fn set_media_screen(&mut self, screen: MediaScreen) -> Change {
        if screen.grid != self.media_screen.grid {
            if screen.grid {
                self.engine.add_cells();
                self.add_grid_styles();
            }
            self.current = None;
        }
        Change::set(&mut self.media_screen, screen)
    }

    /// The environment variables `env()` reads: safe area insets, the title bar area, the virtual keyboard's
    /// rect and the user's text size. All zero, with no title bar area and text at its usual size, unless set.
    pub fn env_variables(&self) -> EnvVariables {
        self.env_variables
    }

    /// Update `env()`'s variables. The next update restyles what reads `env()` when they changed.
    pub fn set_env_variables(&mut self, variables: EnvVariables) -> Change {
        Change::set(&mut self.env_variables, variables)
    }

    /// The color CSS reads as `AccentColor`: what the host said, or else the usual one of the system the page is on
    /// ([`Document::platform`]).
    pub fn system_accent(&self) -> SystemAccent {
        self.accent
            .or_else(|| self.platform.map(Platform::accent))
            .unwrap_or_default()
    }

    /// Says which accent color the user picked in the system, for `AccentColor` and `AccentColorText`, which the
    /// native style's desktop looks draw their controls with. `None` for the system's usual one. The next update
    /// restyles what reads it. Ruin's window says it by itself, on Windows.
    pub fn set_system_accent(&mut self, accent: Option<SystemAccent>) -> Change {
        Change::set(&mut self.accent, accent)
    }

    /// The colors that `forced_colors` of [`Document::media_preferences`] puts on the page, if the host said.
    pub fn contrast_theme(&self) -> Option<ContrastTheme> {
        self.contrast_theme
    }

    /// Says which colors the player reads everything in, for while `forced_colors` of [`MediaPreferences`] is on. CSS
    /// reads them by name, as `Canvas`, `CanvasText` or `Highlight`. `None` for black on white, or white on black where the
    /// page is dark. Ruin's window says them by itself, on Windows ([`Document::set_user_settings`]).
    pub fn set_contrast_theme(&mut self, theme: Option<ContrastTheme>) -> Change {
        Change::set(&mut self.contrast_theme, theme)
    }

    /// Whether the page is on a canvas of its own, as in a browser, and not over anything else: a window of Ruin's, unless
    /// it's see-through. That's then in the player's color too where colors are forced.
    #[cfg(any(
        test,
        feature = "window",
        feature = "window-software",
        all(feature = "terminal", any(unix, windows))
    ))]
    pub(crate) fn set_on_canvas(&mut self, on: bool) {
        self.on_canvas = on;
        if self.media_preferences.forced_colors {
            self.add_forced_styles();
        }
    }

    pub(crate) fn media_environment(&self, viewport: Viewport) -> MediaEnvironment {
        MediaEnvironment {
            viewport: (viewport.width, viewport.height),
            preferences: self.media_preferences,
            input: self.media_input,
            resolution: self.media_resolution,
            screen: self.media_screen,
            variables: self.env_variables,
            accent: self.system_accent(),
            theme: self.contrast_theme,
        }
    }
}
