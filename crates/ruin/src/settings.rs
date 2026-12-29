//! What the user set in the system this program runs on, that a page can follow: whether things move, contrast, a
//! contrast theme's colors, the text size, the accent color, and light or dark. Ruin's window tells its page by itself. A host with a window of its own,
//! such as a game engine, calls [`crate::Document::follow_user_settings`] each frame.
//! What each system tells is in its docs.

#[cfg(windows)]
use crate::document::ColorScheme;
#[cfg(any(windows, target_os = "macos"))]
use crate::document::Contrast;
#[cfg(windows)]
use crate::document::ContrastTheme;
#[cfg(any(windows, target_os = "macos"))]
use crate::document::SystemAccent;
use crate::document::UserSettings;
#[cfg(any(windows, target_os = "macos"))]
use crate::style::values::Color;
#[cfg(any(feature = "window", feature = "window-software"))]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};
use std::time::{Duration, Instant};

/// How often what the pages of a host's own window follow is read again.
const EVERY: Duration = Duration::from_secs(1);

/// The settings that the pages of a host with a window of its own follow, one reading for all of them. It's there for as long
/// as a page follows it: an engine may unload the library that Ruin is in, so no thread is left behind, nor anything that
/// the system would call. That's why it asks again now and then, rather than to be told.
#[derive(Debug)]
pub(crate) struct Shared(Mutex<Reading>);

struct Reading {
    system: System,
    now: UserSettings,
    /// How many times they changed: 0 before the first reading.
    changes: u64,
    read: Option<Instant>,
}

impl std::fmt::Debug for Reading {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Reading")
            .field("now", &self.now)
            .finish_non_exhaustive()
    }
}

impl Shared {
    /// The one that other pages follow already, or a new one. `None` where the system isn't asked.
    pub(crate) fn join() -> Option<Arc<Shared>> {
        static SHARED: Mutex<Weak<Shared>> = Mutex::new(Weak::new());
        let mut shared = SHARED.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(there) = shared.upgrade() {
            return Some(there);
        }
        let new = Arc::new(Shared(Mutex::new(Reading {
            system: System::new(None)?,
            now: UserSettings::default(),
            changes: 0,
            read: None,
        })));
        *shared = Arc::downgrade(&new);
        Some(new)
    }

    /// The settings, and a number that's another one once they change.
    pub(crate) fn latest(&self) -> (UserSettings, u64) {
        let mut latest = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if latest.read.is_none_or(|read| read.elapsed() >= EVERY) {
            latest.read = Some(Instant::now());
            let now = latest.system.read();
            if now != latest.now {
                latest.now = now;
                latest.changes += 1;
            }
        }
        (latest.now, latest.changes)
    }
}

/// What to call when a setting changes, from a thread of the system's.
type Tell = Arc<dyn Fn() + Send + Sync>;

/// Reads the settings, and hears when one changes.
#[cfg(any(feature = "window", feature = "window-software"))]
pub(crate) struct Watch {
    system: System,
    /// Set when there's something to read that wasn't yet: at first, and since a change.
    changed: Arc<AtomicBool>,
}

#[cfg(any(feature = "window", feature = "window-software"))]
impl std::fmt::Debug for Watch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watch").finish_non_exhaustive()
    }
}

#[cfg(any(feature = "window", feature = "window-software"))]
impl Watch {
    /// Calls `wake` when a setting changes, from a thread of the system's. `None` where the system has none to tell.
    pub(crate) fn new(wake: impl Fn() + Send + Sync + 'static) -> Option<Watch> {
        let changed = Arc::new(AtomicBool::new(true));
        let tell = {
            let changed = changed.clone();
            move || {
                changed.store(true, Ordering::Release);
                wake();
            }
        };
        Some(Watch {
            system: System::new(Some(Arc::new(tell)))?,
            changed,
        })
    }

    /// The settings, if they may have changed since the last call.
    pub(crate) fn news(&self) -> Option<UserSettings> {
        self.changed.swap(false, Ordering::Acquire).then(|| self.system.read())
    }

    /// The user is back from another window, which may have been the system's settings: they're read again,
    /// as the Mac doesn't tell of a change.
    #[cfg(target_os = "macos")]
    pub(crate) fn back(&self) {
        self.changed.store(true, Ordering::Release);
    }
}

/// Windows' settings, through its `UISettings`, which tells of changes for as long as it's kept, a contrast theme's
/// among them as other colors. Whether one is on is in its `AccessibilitySettings`.
#[cfg(windows)]
struct System(
    windows::UI::ViewManagement::UISettings,
    Option<windows::UI::ViewManagement::AccessibilitySettings>,
);

#[cfg(windows)]
impl System {
    fn new(tell: Option<Tell>) -> Option<System> {
        use windows::Foundation::TypedEventHandler;
        let settings = windows::UI::ViewManagement::UISettings::new().ok()?;
        let themes = windows::UI::ViewManagement::AccessibilitySettings::new().ok();
        let Some(tell) = tell else {
            return Some(System(settings, themes));
        };
        // A Windows too old for one of them still has the others.
        let told = tell.clone();
        _ = settings.ColorValuesChanged(&TypedEventHandler::new(move |_, _| {
            told();
            Ok(())
        }));
        let told = tell.clone();
        _ = settings.TextScaleFactorChanged(&TypedEventHandler::new(move |_, _| {
            told();
            Ok(())
        }));
        _ = settings.AnimationsEnabledChanged(&TypedEventHandler::new(move |_, _| {
            tell();
            Ok(())
        }));
        Some(System(settings, themes))
    }

    fn read(&self) -> UserSettings {
        use windows::UI::ViewManagement::UIColorType;
        let color = |kind| {
            let c = self.0.GetColorValue(kind).ok()?;
            let part = |v: u8| f32::from(v) / 255.0;
            Some(Color::rgba(part(c.R), part(c.G), part(c.B), 1.0))
        };
        // Windows fills its controls with a darker accent on a light page, and a lighter one on a dark page.
        let accent = color(UIColorType::AccentDark1)
            .zip(color(UIColorType::AccentLight2))
            .map(|(light, dark)| SystemAccent { light, dark });
        let forced_colors = self.1.as_ref().and_then(|s| s.HighContrast().ok());
        let contrast_theme = forced_colors.filter(|on| *on).and_then(|_| self.theme());
        UserSettings {
            accent,
            text_scale: self.0.TextScaleFactor().ok().map(|scale| scale as f32),
            reduced_motion: self.0.AnimationsEnabled().ok().map(|on| !on),
            // The color behind an app's text, which is black where the user picked dark.
            color_scheme: color(UIColorType::Background).map(|c| match c.r + c.g + c.b {
                sum if sum < 1.5 => ColorScheme::Dark,
                _ => ColorScheme::Light,
            }),
            forced_colors,
            contrast_theme,
            contrast: forced_colors.map(|_| contrast_theme.map_or(Contrast::NoPreference, |t| t.contrast())),
        }
    }

    /// The colors of the contrast theme that's on.
    fn theme(&self) -> Option<ContrastTheme> {
        use windows::UI::ViewManagement::UIElementType;
        let color = |kind| {
            let c = self.0.UIElementColor(kind).ok()?;
            let part = |v: u8| f32::from(v) / 255.0;
            Some(Color::rgba(part(c.R), part(c.G), part(c.B), 1.0))
        };
        Some(ContrastTheme {
            canvas: color(UIElementType::Window)?,
            canvas_text: color(UIElementType::WindowText)?,
            link_text: color(UIElementType::Hotlight)?,
            gray_text: color(UIElementType::GrayText)?,
            highlight: color(UIElementType::Highlight)?,
            highlight_text: color(UIElementType::HighlightText)?,
            button_face: color(UIElementType::ButtonFace)?,
            button_text: color(UIElementType::ButtonText)?,
        })
    }
}

/// The Mac's, through AppKit. It has no text size of its own, and a window hears of a change when it's back in front:
/// see [`Watch::back`].
#[cfg(target_os = "macos")]
struct System;

#[cfg(target_os = "macos")]
impl System {
    fn new(_: Option<Tell>) -> Option<System> {
        Some(System)
    }

    fn read(&self) -> UserSettings {
        use objc2_app_kit::{NSColor, NSColorSpace, NSWorkspace};
        let accent = NSColor::controlAccentColor()
            .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
            .map(|c| {
                let [r, g, b] = [c.redComponent(), c.greenComponent(), c.blueComponent()].map(|v| v as f32);
                SystemAccent::both(Color::rgba(r, g, b, 1.0))
            });
        let workspace = NSWorkspace::sharedWorkspace();
        UserSettings {
            accent,
            reduced_motion: Some(workspace.accessibilityDisplayShouldReduceMotion()),
            contrast: Some(if workspace.accessibilityDisplayShouldIncreaseContrast() {
                Contrast::More
            } else {
                Contrast::NoPreference
            }),
            ..UserSettings::default()
        }
    }
}

/// A Linux desktop's, through its settings portal, which GNOME, KDE and others have. It's asked, and heard, from a
/// thread of its own: the portal may have to start first.
#[cfg(target_os = "linux")]
struct System {
    found: Arc<Mutex<UserSettings>>,
    /// The bus the thread listens to, to hang up at the end.
    bus: std::os::unix::net::UnixStream,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[cfg(target_os = "linux")]
impl System {
    fn new(tell: Option<Tell>) -> Option<System> {
        // No session bus or no portal: the page keeps its usual colors and sizes.
        let bus = portal::connect().ok()?;
        let listens = bus.try_clone().ok()?;
        let found = Arc::new(Mutex::new(UserSettings::default()));
        let hears = found.clone();
        let thread = std::thread::Builder::new()
            .name("ruin settings".into())
            .spawn(move || {
                let Ok(portal) = portal::Portal::over(listens) else {
                    return;
                };
                portal.follow(|now| {
                    *hears.lock().unwrap_or_else(|e| e.into_inner()) = now;
                    if let Some(tell) = &tell {
                        tell();
                    }
                    true
                });
            })
            .ok()?;
        Some(System {
            found,
            bus,
            thread: Some(thread),
        })
    }

    fn read(&self) -> UserSettings {
        *self.found.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(target_os = "linux")]
impl Drop for System {
    fn drop(&mut self) {
        // Its thread's next read fails, which ends it.
        _ = self.bus.shutdown(std::net::Shutdown::Both);
        if let Some(thread) = self.thread.take() {
            _ = thread.join();
        }
    }
}

#[cfg(target_os = "linux")]
mod portal;

/// The systems that aren't asked.
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
enum System {}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
impl System {
    fn new(_: Option<Tell>) -> Option<System> {
        None
    }

    fn read(&self) -> UserSettings {
        match *self {}
    }
}

#[cfg(test)]
mod tests;
