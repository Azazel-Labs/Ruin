//! What a phone's system does its own way, or tells an app and winit doesn't pass on: how Android starts one, how much
//! of the window its bars, cutouts and keyboard cover, whether it's in dark mode, how large the user wants text, what
//! hiding the app takes from it, and how it ends.

use std::sync::Arc;

use crate::document::{
    ColorScheme, Contrast, EdgeInsets, EnvVariables, MediaPreferences, MediaScreen, Platform, UpdateRate, User,
};
use winit::dpi::PhysicalSize;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::Window;

use crate::window::input::Input;
use crate::window::pipeline::HostEvent;
use crate::window::settings::Settings;
use crate::window::{Options, Page, density};

/// How far the field being typed in stays from what covers the page above and below it, in CSS pixels.
const TYPING_GAP: f32 = 8.0;

/// The event loop the window runs in, made from the activity on Android.
pub(crate) fn event_loop(options: &Options) -> Result<EventLoop<HostEvent>, String> {
    let mut builder = EventLoop::<HostEvent>::with_user_event();
    #[cfg(target_os = "android")]
    {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        let app = options
            .android_app
            .clone()
            .ok_or("Options::android_app isn't set: give it the AndroidApp that android_main was given")?;
        crate::window::android::start(app.clone());
        builder.with_android_app(app);
    }
    #[cfg(not(target_os = "android"))]
    let _ = options;
    // A test has a thread of its own, which these let run the window's events.
    #[cfg(all(test, windows))]
    winit::platform::windows::EventLoopBuilderExtWindows::with_any_thread(&mut builder, true);
    #[cfg(all(test, target_os = "linux"))]
    {
        winit::platform::x11::EventLoopBuilderExtX11::with_x11(&mut builder);
        winit::platform::x11::EventLoopBuilderExtX11::with_any_thread(&mut builder, true);
    }
    builder.build().map_err(|e| e.to_string())
}

/// Whether hiding the app takes its window's surface, as on Android. On iOS it stays, and the app only stops drawing.
pub(crate) const TAKES_SURFACE: bool = !cfg!(target_os = "ios");

/// The size of all of `window` that the page fills. winit's inner size on iOS leaves out what the system's bars cover.
pub(crate) fn size(window: &Window) -> PhysicalSize<u32> {
    if cfg!(target_os = "ios") {
        window.outer_size()
    } else {
        window.inner_size()
    }
}

/// Ends the app: its page closed, or it can't go on because of `error`. iOS has no end to an app's event loop, so the
/// process ends here, after saying why, where [`run`](crate::window::run) would have returned.
pub(crate) fn exit(event_loop: &ActiveEventLoop, error: Option<&str>) {
    if cfg!(target_os = "ios") {
        if let Some(error) = error {
            eprintln!("{error}");
        }
        std::process::exit(i32::from(error.is_some()));
    }
    event_loop.exit();
}

/// The window as the system has it now, where winit doesn't tell when it changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Now {
    pub(crate) size: (u32, u32),
    pub(crate) scale: f32,
    /// How far in from each edge the system's bars and cutouts reach, in device pixels.
    pub(crate) covered: EdgeInsets,
    pub(crate) scheme: Option<ColorScheme>,
    /// The user's text size over the usual one.
    pub(crate) text_scale: f32,
    /// The screen is round, as a watch's is.
    pub(crate) round: bool,
    /// The screen is dimmed and seldom drawn, as a watch's is while nobody uses it.
    pub(crate) dimmed: bool,
}

/// What the window is now, or `None` where winit tells of every change, or while there's no surface to size.
#[cfg(target_os = "android")]
fn now(window: &Window, reading: Option<crate::window::android::Reading>) -> Option<Now> {
    use winit::platform::android::WindowExtAndroid;
    use winit::platform::android::activity::ndk::configuration::UiModeNight;
    let size = window.inner_size();
    if size.width == 0 || size.height == 0 {
        return None;
    }
    let size = (size.width, size.height);
    // An app for Android 15 or later is always drawn edge to edge, and its content rectangle is all of the window.
    let covered = reading.and_then(|r| r.covered).unwrap_or_else(|| {
        let rect = window.content_rect();
        covered(size, (rect.left, rect.top, rect.right, rect.bottom))
    });
    Some(Now {
        size,
        scale: window.scale_factor() as f32,
        covered,
        scheme: match window.config().ui_mode_night() {
            UiModeNight::Yes => Some(ColorScheme::Dark),
            UiModeNight::No => Some(ColorScheme::Light),
            _ => None,
        },
        text_scale: reading.map_or(1.0, |r| r.text_scale),
        round: reading.is_some_and(|r| r.round),
        dimmed: reading.is_some_and(|r| r.dimmed),
    })
}

/// What the window is now, or `None` before it has a size.
#[cfg(target_os = "ios")]
fn now(window: &Window) -> Option<Now> {
    let (all, clear) = (size(window), window.inner_size());
    if all.width == 0 || all.height == 0 {
        return None;
    }
    let (Ok(outer), Ok(inner)) = (window.outer_position(), window.inner_position()) else {
        return None;
    };
    let (left, top) = (inner.x - outer.x, inner.y - outer.y);
    let size = (all.width, all.height);
    let scale = window.scale_factor();
    let told = super::uikit::reading();
    let bottom = top + clear.height as i32;
    let bottom = told
        .above_keyboard
        .map_or(bottom, |points| bottom.min((points * scale).round() as i32));
    let content = (left, top, left + clear.width as i32, bottom);
    Some(Now {
        size,
        scale: scale as f32,
        covered: covered(size, content),
        scheme: told.scheme,
        text_scale: told.text_scale,
        round: false,
        dimmed: false,
    })
}

/// How far in from the edges of a window of `size` its `content` (left, top, right, bottom) starts. A content
/// rectangle with nothing in it isn't known yet, and covers nothing.
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub(crate) fn covered(size: (u32, u32), content: (i32, i32, i32, i32)) -> EdgeInsets {
    let (left, top, right, bottom) = content;
    if right <= left || bottom <= top {
        return EdgeInsets::default();
    }
    let past = |edge: u32, at: i32| (i64::from(edge) - i64::from(at)).max(0) as f32;
    EdgeInsets {
        top: top.max(0) as f32,
        right: past(size.0, right),
        bottom: past(size.1, bottom),
        left: left.max(0) as f32,
    }
}

/// The user's text size over the usual one, from the name iOS has for it (`UIContentSizeCategory`): what its body text
/// measures in points at each, over the usual 17. A name that isn't known is the usual size.
#[cfg(any(target_os = "ios", test))]
pub(crate) fn text_scale(category: &str) -> f32 {
    let points = match category.strip_prefix("UICTContentSizeCategory").unwrap_or_default() {
        "XS" => 14.0,
        "S" => 15.0,
        "M" => 16.0,
        "XL" => 19.0,
        "XXL" => 21.0,
        "XXXL" => 23.0,
        "AccessibilityM" => 28.0,
        "AccessibilityL" => 33.0,
        "AccessibilityXL" => 40.0,
        "AccessibilityXXL" => 47.0,
        "AccessibilityXXXL" => 53.0,
        _ => 17.0,
    };
    points / 17.0
}

/// What the page was last told of the window, to tell it only what changed.
#[derive(Debug, Default)]
pub(crate) struct Heard {
    told: Option<Now>,
    #[cfg(target_os = "android")]
    watch: Option<crate::window::android::Watch>,
    settings: Option<crate::window::settings::Watch>,
    #[cfg(target_os = "ios")]
    marks: super::uikit::Marks,
    /// Whether the window was in front when it was last asked about.
    #[cfg(target_os = "macos")]
    in_front: bool,
}

impl Heard {
    /// Nothing told yet, and from now on `proxy`'s event loop wakes when there may be news that no event brings.
    pub(crate) fn from(proxy: &EventLoopProxy<HostEvent>) -> Heard {
        #[cfg(target_os = "android")]
        let reader = proxy.clone();
        let proxy = proxy.clone();
        Heard {
            told: None,
            #[cfg(target_os = "android")]
            watch: crate::window::android::Watch::new(move || _ = reader.send_event(HostEvent::News)),
            settings: crate::window::settings::Watch::new(move || _ = proxy.send_event(HostEvent::News)),
            #[cfg(target_os = "macos")]
            in_front: false,
            #[cfg(target_os = "ios")]
            marks: super::uikit::Marks::default(),
        }
    }

    /// Tells UIKit where the page's controls are.
    #[cfg(target_os = "ios")]
    pub(crate) fn controls(&mut self, controls: &[super::hover::Control]) {
        self.marks.place(controls);
    }

    /// What changed about `window` since the last call that the system's events don't say.
    pub(crate) fn news(&mut self, window: &Arc<Window>) -> impl Iterator<Item = Input> + use<> {
        #[cfg(target_os = "android")]
        let now = now(window, self.watch.as_ref().and_then(|w| w.reading()));
        #[cfg(target_os = "ios")]
        let now = now(window);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        let now = None;
        #[cfg(target_os = "macos")]
        if window.has_focus() != std::mem::replace(&mut self.in_front, window.has_focus())
            && self.in_front
            && let Some(settings) = &self.settings
        {
            settings.back();
        }
        let settings = self.settings.as_ref().and_then(|s| s.news());
        now.map(|now| self.changes(now, density::of_window(window)))
            .into_iter()
            .flatten()
            .flatten()
            .chain(settings.map(Input::Settings))
    }

    /// The inputs that bring the page from what it was last told to `now`.
    pub(crate) fn changes(&mut self, now: Now, density: crate::document::ScreenDensity) -> [Option<Input>; 5] {
        let was = self.told.replace(now);
        let sized = was.is_none_or(|w| (w.size, w.scale) != (now.size, now.scale));
        [
            sized.then_some(Input::Resized {
                size: now.size,
                scale: now.scale,
                density,
            }),
            // In device pixels, so another scale makes them other lengths on the page.
            (sized || was.is_none_or(|w| w.covered != now.covered)).then_some(Input::SafeArea(now.covered)),
            now.scheme
                .filter(|_| was.is_none_or(|w| w.scheme != now.scheme))
                .map(Input::Scheme),
            was.is_none_or(|w| w.text_scale != now.text_scale)
                .then_some(Input::TextScale(now.text_scale)),
            was.is_none_or(|w| (w.round, w.dimmed) != (now.round, now.dimmed))
                .then_some(Input::Screen {
                    round: now.round,
                    dimmed: now.dimmed,
                }),
        ]
    }
}

impl Page {
    /// What the system's settings are now. CSS that asks for the accent color or the text size has them at once.
    pub(super) fn hear_settings(&mut self, now: Settings) {
        // A preview of another system's look has that system's accent.
        if now.accent.is_some() && self.doc.platform() == Platform::here() {
            self.doc.set_system_accent(now.accent);
        }
        if let Some(text_scale) = now.text_scale {
            let variables = self.doc.env_variables();
            self.doc.set_env_variables(EnvVariables {
                text_scale,
                ..variables
            });
        }
        self.still = now.reduced_motion.or(self.still);
        self.scheme = now.scheme.or(self.scheme);
        self.more_contrast = now.more_contrast.or(self.more_contrast);
        self.redraw = true;
    }

    /// A page with the native style is light or dark, and still or moving, as the system is, unless the options say,
    /// and the icons on a phone's bars, which are over the page, are dark on a light one.
    pub(super) fn follow_scheme(&mut self) {
        self.take_preferences();
        #[cfg(target_os = "android")]
        if self.doc.has_native_style() {
            let scheme = self.doc.media_preferences().color_scheme;
            if self.bars.replace(scheme) != Some(scheme) {
                crate::window::android::dark_bar_icons(scheme == ColorScheme::Light);
            }
        }
    }

    fn take_preferences(&mut self) {
        if (self.scheme.is_none() && self.still.is_none() && self.more_contrast.is_none())
            || self.options.media_preferences.is_some()
            || !self.doc.has_native_style()
        {
            return;
        }
        let preferences = self.doc.media_preferences();
        self.doc.set_media_preferences(MediaPreferences {
            color_scheme: self.scheme.take().unwrap_or(preferences.color_scheme),
            reduced_motion: self.still.take().unwrap_or(preferences.reduced_motion),
            contrast: match self.more_contrast.take() {
                Some(true) => Contrast::More,
                Some(false) => Contrast::NoPreference,
                None => preferences.contrast,
            },
            ..preferences
        });
    }

    /// Scrolls the page when the field the user types in is out of sight, as when a phone's keyboard comes up over it:
    /// once for a field and the room there is, so they can scroll away from it. The keyboard takes from the window's
    /// height, or from its safe area. It waits for a finger to lift. The next frame shows it, as this
    /// one's fixed boxes are placed for where the page is.
    pub(super) fn keep_typing_in_sight(&mut self) {
        if self.touch_scroll.is_some() {
            return;
        }
        let typing = self.doc.text_input(User::FIRST);
        // Clear of the system's bars, and of the page's own that `scroll-padding` tells of.
        let (over, under) = self.doc.page_scroll_padding();
        let inset = self.doc.env_variables().safe_area_inset;
        let (over, under) = (over.max(inset.top), under.max(inset.bottom));
        let room = self.height() - over - under;
        let now = typing.map(|t| (t.field, room.round() as i32));
        if now == self.typed_in {
            return;
        }
        self.typed_in = now;
        let Some(t) = typing else { return };
        // One in a fixed box doesn't scroll.
        if self.doc.is_pinned(t.field) {
            return;
        }
        // All of the field, or its caret's line when it's too tall.
        let field = self.doc.scroll_into_view(t.field).unwrap_or(t.rect);
        let (top, bottom) = if field.h + 2.0 * TYPING_GAP <= room {
            (field.y - TYPING_GAP, field.bottom() + TYPING_GAP)
        } else {
            (t.caret.y, t.caret.bottom())
        };
        let to = self.scroll.max(bottom - self.height() + under).min(top - over);
        if (to - self.scroll).abs() >= 0.5 {
            self.scroll_next = Some(to);
            self.redraw = true;
        }
    }

    /// `@media (shape: round)` is a watch's round screen, and `(update: slow)` one that's dimmed.
    pub(super) fn follow_screen(&mut self, round: bool, dimmed: bool) {
        self.doc.set_media_screen(MediaScreen {
            round,
            update: if dimmed { UpdateRate::Slow } else { UpdateRate::Fast },
            ..self.doc.media_screen()
        });
    }

    /// `@media (dynamic-range: high)` doesn't hold after all, on this page or one that replaces it.
    pub(super) fn clip_at_white(&mut self) {
        if std::mem::take(&mut self.options.hdr) {
            self.doc.set_media_screen(MediaScreen {
                high_dynamic_range: false,
                ..self.doc.media_screen()
            });
            self.redraw = true;
        }
    }

    /// `env(safe-area-inset-*)` is what the system's bars and cutouts cover.
    pub(super) fn follow_safe_area(&mut self) {
        let Some(covered) = self.safe_area.take() else { return };
        let css = |px: f32| px / self.scale;
        let inset = EdgeInsets {
            top: css(covered.top),
            right: css(covered.right),
            bottom: css(covered.bottom),
            left: css(covered.left),
        };
        self.doc.set_env_variables(EnvVariables {
            safe_area_inset: inset,
            safe_area_max_inset: inset,
            ..self.doc.env_variables()
        });
    }
}
