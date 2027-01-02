//! ## The screen and environment variables
//! How the app is displayed and how big its screen is, for `display-mode` and `device-width`/`device-height`
//! queries, and the variables CSS `env()` reads: safe area insets, the title bar area and the virtual keyboard.
//! Both carry over through `ruin_document_keep_state_from`.

use crate::document::{RuinDocument, RuinRect};
use crate::ffi::{Fail, RuinChange, second, with, with_change};
use ruin::{DisplayMode, EdgeInsets, EnvRect, EnvVariables, MediaScreen, UpdateRate};

/// How the app is displayed, for `display-mode` queries.
pub type RuinDisplayMode = u32;
/// A window of its own with no browser interface (the default).
pub const RUIN_DISPLAY_MODE_STANDALONE: RuinDisplayMode = 0;
/// A browser tab or window.
pub const RUIN_DISPLAY_MODE_BROWSER: RuinDisplayMode = 1;
/// A window with a minimal set of navigation controls.
pub const RUIN_DISPLAY_MODE_MINIMAL_UI: RuinDisplayMode = 2;
/// The whole screen.
pub const RUIN_DISPLAY_MODE_FULLSCREEN: RuinDisplayMode = 3;
/// A floating window above others.
pub const RUIN_DISPLAY_MODE_PICTURE_IN_PICTURE: RuinDisplayMode = 4;
/// A window whose content goes under the title bar, beside the window controls.
pub const RUIN_DISPLAY_MODE_WINDOW_CONTROLS_OVERLAY: RuinDisplayMode = 5;

/// How often the screen can change what it shows, for `update` queries.
pub type RuinUpdateRate = u32;
/// As often as a monitor or a phone does (the default).
pub const RUIN_UPDATE_FAST: RuinUpdateRate = 0;
/// Seldom, as the dimmed screen of a watch nobody is using, or electronic paper.
pub const RUIN_UPDATE_SLOW: RuinUpdateRate = 1;
/// Never, as paper.
pub const RUIN_UPDATE_NONE: RuinUpdateRate = 2;

/// The screen media queries describe.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinMediaScreen {
    /// One of the `RUIN_DISPLAY_MODE_*` constants.
    pub display_mode: RuinDisplayMode,
    /// The screen's width and height in CSS pixels, or both zero for the viewport's.
    pub width: f32,
    pub height: f32,
}

/// Insets from each edge, in CSS pixels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinEdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// The variables `env()` reads, in CSS pixels. All zero by default, but the text scale.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuinEnvVariables {
    /// `safe-area-inset-*`.
    pub safe_area_inset: RuinEdgeInsets,
    /// `safe-area-max-inset-*`.
    pub safe_area_max_inset: RuinEdgeInsets,
    /// Whether there is a title bar area; without one `titlebar-area-*` are undefined, so `env()` takes its fallback.
    pub has_titlebar_area: bool,
    /// `titlebar-area-x`, `-y`, `-width` and `-height`.
    pub titlebar_area: RuinRect,
    /// The virtual keyboard's rect, for `keyboard-inset-*` (all zero when it's hidden).
    pub keyboard: RuinRect,
    /// `preferred-text-scale`: the size the user asks the system for text in, over its usual size. 0 stands for 1.
    pub text_scale: f32,
}

/// Supplies the screen for the next update. An unknown display mode, or a size that isn't finite and positive (or
/// both zero), fails with `RUIN_ERROR_RANGE` and changes nothing.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_media_screen(doc: *mut RuinDocument, screen: RuinMediaScreen) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            let display_mode = match screen.display_mode {
                RUIN_DISPLAY_MODE_STANDALONE => DisplayMode::Standalone,
                RUIN_DISPLAY_MODE_BROWSER => DisplayMode::Browser,
                RUIN_DISPLAY_MODE_MINIMAL_UI => DisplayMode::MinimalUi,
                RUIN_DISPLAY_MODE_FULLSCREEN => DisplayMode::Fullscreen,
                RUIN_DISPLAY_MODE_PICTURE_IN_PICTURE => DisplayMode::PictureInPicture,
                RUIN_DISPLAY_MODE_WINDOW_CONTROLS_OVERLAY => DisplayMode::WindowControlsOverlay,
                _ => return Err(Fail::range("unknown display mode")),
            };
            let size = match (screen.width, screen.height) {
                (0.0, 0.0) => None,
                (w, h) if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 => Some((w, h)),
                _ => return Err(Fail::range("a screen size must be finite and positive, or both zero")),
            };
            Ok(d.doc.set_media_screen(MediaScreen {
                display_mode,
                size,
                ..d.doc.media_screen()
            }))
        })
    }
}

/// Reads the document's screen. On error returns defaults and sets the thread's last status.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails("the defaults"))]
pub unsafe extern "C" fn ruin_document_media_screen(doc: *mut RuinDocument) -> RuinMediaScreen {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with(doc, RuinMediaScreen::default(), |d| {
            let screen = d.doc.media_screen();
            let (width, height) = screen.size.unwrap_or((0.0, 0.0));
            Ok(RuinMediaScreen {
                display_mode: match screen.display_mode {
                    DisplayMode::Standalone => RUIN_DISPLAY_MODE_STANDALONE,
                    DisplayMode::Browser => RUIN_DISPLAY_MODE_BROWSER,
                    DisplayMode::MinimalUi => RUIN_DISPLAY_MODE_MINIMAL_UI,
                    DisplayMode::Fullscreen => RUIN_DISPLAY_MODE_FULLSCREEN,
                    DisplayMode::PictureInPicture => RUIN_DISPLAY_MODE_PICTURE_IN_PICTURE,
                    DisplayMode::WindowControlsOverlay => RUIN_DISPLAY_MODE_WINDOW_CONTROLS_OVERLAY,
                },
                width,
                height,
            })
        })
    }
}

/// A screen's shape, for `shape` queries.
pub type RuinScreenShape = u32;
/// With corners (the default).
pub const RUIN_SCREEN_SHAPE_RECT: RuinScreenShape = 0;
/// Round, as many watches' are.
pub const RUIN_SCREEN_SHAPE_ROUND: RuinScreenShape = 1;

/// Says how often the screen updates (one of the `RUIN_UPDATE_*` constants), for `update` queries, and its
/// shape (one of the `RUIN_SCREEN_SHAPE_*`), for `shape`. An unknown rate or shape fails and changes nothing.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_screen_kind(
    doc: *mut RuinDocument,
    update: RuinUpdateRate,
    shape: RuinScreenShape,
) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            let update = match update {
                RUIN_UPDATE_FAST => UpdateRate::Fast,
                RUIN_UPDATE_SLOW => UpdateRate::Slow,
                RUIN_UPDATE_NONE => UpdateRate::None,
                _ => return Err(Fail::range("unknown update rate")),
            };
            Ok(d.doc.set_media_screen(MediaScreen {
                update,
                round: second(shape, "RuinScreenShape")?,
                ..d.doc.media_screen()
            }))
        })
    }
}

/// Says whether the screen shows colors brighter than white, for `@media (dynamic-range: high)`: at first it doesn't. Say
/// so too where they only glow, as the page may then use them. See
/// [`ruin_core_set_keeps_light`](crate::lights::ruin_core_set_keeps_light).
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_high_dynamic_range(doc: *mut RuinDocument, on: bool) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            Ok(d.doc.set_media_screen(MediaScreen {
                high_dynamic_range: on,
                ..d.doc.media_screen()
            }))
        })
    }
}

/// Supplies `env()`'s variables. The next update restyles what reads `env()` when they changed. A value that isn't
/// finite fails with `RUIN_ERROR_RANGE` and changes nothing.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ruin_document_set_env_variables(
    doc: *mut RuinDocument,
    variables: RuinEnvVariables,
) -> RuinChange {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with_change(doc, |d| {
            let insets = |e: RuinEdgeInsets| EdgeInsets {
                top: e.top,
                right: e.right,
                bottom: e.bottom,
                left: e.left,
            };
            let rect = |r: RuinRect| EnvRect {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
            };
            let v = EnvVariables {
                safe_area_inset: insets(variables.safe_area_inset),
                safe_area_max_inset: insets(variables.safe_area_max_inset),
                titlebar_area: variables.has_titlebar_area.then(|| rect(variables.titlebar_area)),
                keyboard: rect(variables.keyboard),
                text_scale: match variables.text_scale {
                    0.0 => 1.0,
                    scale => scale,
                },
            };
            let mut all = [variables.safe_area_inset, variables.safe_area_max_inset]
                .into_iter()
                .flat_map(|e| [e.top, e.right, e.bottom, e.left])
                .chain(
                    [variables.titlebar_area, variables.keyboard]
                        .into_iter()
                        .flat_map(|r| [r.x, r.y, r.width, r.height]),
                );
            if !all.all(f32::is_finite) {
                return Err(Fail::range("environment variables must be finite"));
            }
            if !v.text_scale.is_finite() || v.text_scale < 0.0 {
                return Err(Fail::range("the text scale must be finite and not negative"));
            }
            Ok(d.doc.set_env_variables(v))
        })
    }
}

/// Reads the document's environment variables. On error returns zeros and sets the thread's last status.
///
/// # Safety
/// `doc` is null or a live document.
#[unsafe(no_mangle)]
#[cfg_attr(abi, fails("the defaults"))]
pub unsafe extern "C" fn ruin_document_env_variables(doc: *mut RuinDocument) -> RuinEnvVariables {
    // SAFETY: the caller promises doc is null or live.
    unsafe {
        with(doc, RuinEnvVariables::default(), |d| {
            let v = d.doc.env_variables();
            let insets = |e: EdgeInsets| RuinEdgeInsets {
                top: e.top,
                right: e.right,
                bottom: e.bottom,
                left: e.left,
            };
            let rect = |r: EnvRect| RuinRect {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
            };
            Ok(RuinEnvVariables {
                safe_area_inset: insets(v.safe_area_inset),
                safe_area_max_inset: insets(v.safe_area_max_inset),
                has_titlebar_area: v.titlebar_area.is_some(),
                titlebar_area: v.titlebar_area.map(rect).unwrap_or_default(),
                keyboard: rect(v.keyboard),
                text_scale: v.text_scale,
            })
        })
    }
}
