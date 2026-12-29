//! What the user set in their system, which every page follows: less motion, more contrast, bigger text.
use super::*;
use crate::Change;

/// What the user set in the system for every program: see [`Document::set_user_settings`]. `None` for what the system
/// doesn't say.
///
/// ```
/// # use ruin::{Document, UserSettings};
/// # let mut doc = Document::from_html("menu.html", "<p>Hi</p>");
/// let mut user = UserSettings::default();
/// user.reduced_motion = Some(true);
/// doc.set_user_settings(user);
/// assert!(doc.media_preferences().reduced_motion);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct UserSettings {
    /// Whether things should move less: `prefers-reduced-motion`.
    pub reduced_motion: Option<bool>,
    /// Whether the user wants more contrast, or less: `prefers-contrast`.
    pub contrast: Option<Contrast>,
    /// Light or dark, which only a page with the native style ([`NATIVE_STYLE`]) follows: one that never had a dark look
    /// tried would come up in half of one.
    pub color_scheme: Option<ColorScheme>,
    /// The accent color the user picked: `AccentColor`.
    pub accent: Option<SystemAccent>,
    /// Whether the user reads everything in a few colors of their own, as with a contrast theme of Windows:
    /// `forced-colors`.
    pub forced_colors: Option<bool>,
    /// Those colors, where the system says them.
    pub contrast_theme: Option<ContrastTheme>,
    /// The user's text size over the usual one: `env(preferred-text-scale)`.
    pub text_scale: Option<f32>,
}

/// What a page was last told of the user's settings, to know what the game or app set in place of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Told {
    reduced_motion: bool,
    contrast: Contrast,
    color_scheme: ColorScheme,
    accent: Option<SystemAccent>,
    forced_colors: bool,
    contrast_theme: Option<ContrastTheme>,
    text_scale: f32,
    /// Light or dark, for once the page has the native style.
    waiting: Option<ColorScheme>,
}

impl Default for Told {
    fn default() -> Told {
        let preferences = MediaPreferences::default();
        Told {
            reduced_motion: preferences.reduced_motion,
            contrast: preferences.contrast,
            color_scheme: preferences.color_scheme,
            accent: None,
            forced_colors: preferences.forced_colors,
            contrast_theme: None,
            text_scale: EnvVariables::default().text_scale,
            waiting: None,
        }
    }
}

/// Sets `on`, which was last told `told`, to what the user says now. What it is by now otherwise, the game or app set,
/// and that stays.
fn follow<T: Copy + PartialEq>(on: &mut T, told: &mut T, now: Option<T>) {
    if let Some(now) = now
        && *on == *told
    {
        *on = now;
        *told = now;
    }
}

impl Document {
    /// Tells the page what the user set in their system, as Ruin's window does by itself. From the next update its CSS
    /// has it: `prefers-reduced-motion`, `prefers-contrast`, `forced-colors`, `AccentColor` and `env(preferred-text-scale)`, and
    /// `prefers-color-scheme` on a page with the native style.
    ///
    /// What a game or app set itself to something else than the page was last told stays: less motion from its own menu,
    /// through [`Document::set_media_preferences`], or a text size of its own, through [`Document::set_env_variables`]. So
    /// does what `now` has no word of. Call it again when a setting changes, or each frame.
    pub fn set_user_settings(&mut self, now: UserSettings) -> Change {
        let before = (
            self.media_preferences,
            self.env_variables,
            self.accent,
            self.contrast_theme,
        );
        let told = &mut self.told;
        follow(
            &mut self.media_preferences.reduced_motion,
            &mut told.reduced_motion,
            now.reduced_motion,
        );
        follow(&mut self.media_preferences.contrast, &mut told.contrast, now.contrast);
        follow(
            &mut self.media_preferences.forced_colors,
            &mut told.forced_colors,
            now.forced_colors,
        );
        if now.contrast_theme.is_some() {
            follow(
                &mut self.contrast_theme,
                &mut told.contrast_theme,
                Some(now.contrast_theme),
            );
        }
        follow(&mut self.env_variables.text_scale, &mut told.text_scale, now.text_scale);
        // A preview of another system's look has that system's accent.
        if now.accent.is_some() && self.platform == Platform::here() {
            follow(&mut self.accent, &mut told.accent, Some(now.accent));
        }
        if self.media_preferences.forced_colors {
            self.add_forced_styles();
        }
        let told = &mut self.told;
        told.waiting = now.color_scheme.or(told.waiting);
        self.follow_color_scheme();
        if before
            == (
                self.media_preferences,
                self.env_variables,
                self.accent,
                self.contrast_theme,
            )
        {
            Change::Unchanged
        } else {
            Change::Changed
        }
    }

    /// Makes the page light or dark as the user has it, once it has the native style.
    pub(crate) fn follow_color_scheme(&mut self) {
        if self.told.waiting.is_some() && self.has_native_style() {
            let now = self.told.waiting.take();
            follow(
                &mut self.media_preferences.color_scheme,
                &mut self.told.color_scheme,
                now,
            );
        }
    }

    /// Keeps the page to what the user set in the system this program runs on, as [`Document::set_user_settings`] tells it.
    /// For a host with a window of its own, such as a game engine: call it each frame, before the update. It asks the
    /// system once a second, for all the pages that call it. Ruin's window does this by itself.
    ///
    /// | | Less motion | More contrast | Contrast theme | Text size | Accent color | Light or dark |
    /// |---|---|---|---|---|---|---|
    /// | Windows | yes | with a contrast theme | yes | yes | yes | yes |
    /// | macOS | yes | yes | the system has none | the system has none | yes | no |
    /// | Linux, where the desktop has a settings portal | yes | yes | no | on GNOME | yes | yes |
    ///
    /// Elsewhere it changes nothing: a host on a phone or a console asks the system itself and calls
    /// [`Document::set_user_settings`]. Ruin's own window asks Android and iOS for the text size, and for light or dark.
    #[cfg(feature = "settings")]
    pub fn follow_user_settings(&mut self) -> Change {
        let follows = self
            .follows
            .get_or_insert_with(|| crate::settings::Shared::join().map(|shared| (shared, 0)));
        let Some((shared, told)) = follows else {
            return Change::Unchanged;
        };
        let (now, reading) = shared.latest();
        if std::mem::replace(told, reading) == reading {
            return Change::Unchanged;
        }
        self.set_user_settings(now)
    }
}
