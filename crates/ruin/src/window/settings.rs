//! What the user set in the system that a page can follow: the accent color, the text size, and whether things move.
//! winit tells of light and dark alone, and Android tells these its own way (`window/android.rs`).

use crate::document::{ColorScheme, SystemAccent};
#[cfg(any(windows, target_os = "macos", target_os = "linux"))]
use crate::style::values::Color;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The settings as the system has them. `None` for what it doesn't say.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Settings {
    pub(crate) accent: Option<SystemAccent>,
    /// The user's text size over the usual one.
    pub(crate) text_scale: Option<f32>,
    /// Whether the user turned the system's animations off.
    pub(crate) reduced_motion: Option<bool>,
    /// Light or dark, where winit doesn't tell it.
    pub(crate) scheme: Option<ColorScheme>,
    /// Whether the user asked for more contrast.
    pub(crate) more_contrast: Option<bool>,
}

/// Reads the settings, and hears when one changes.
pub(crate) struct Watch {
    system: System,
    /// Set when there's something to read that wasn't yet: at first, and since a change.
    changed: Arc<AtomicBool>,
}

impl std::fmt::Debug for Watch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Watch").finish_non_exhaustive()
    }
}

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
            system: System::new(Arc::new(tell))?,
            changed,
        })
    }

    /// The settings, if they may have changed since the last call.
    pub(crate) fn news(&self) -> Option<Settings> {
        self.changed.swap(false, Ordering::Acquire).then(|| self.system.read())
    }

    /// The user is back from another window, which may have been the system's settings: they're read again,
    /// as the Mac doesn't tell of a change.
    #[cfg(target_os = "macos")]
    pub(crate) fn back(&self) {
        self.changed.store(true, Ordering::Release);
    }
}

/// Windows' settings, through its `UISettings`, which tells of changes for as long as it's kept.
#[cfg(windows)]
struct System(windows::UI::ViewManagement::UISettings);

#[cfg(windows)]
impl System {
    fn new(tell: Arc<dyn Fn() + Send + Sync>) -> Option<System> {
        use windows::Foundation::TypedEventHandler;
        let settings = windows::UI::ViewManagement::UISettings::new().ok()?;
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
        Some(System(settings))
    }

    fn read(&self) -> Settings {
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
        Settings {
            accent,
            text_scale: self.0.TextScaleFactor().ok().map(|scale| scale as f32),
            reduced_motion: self.0.AnimationsEnabled().ok().map(|on| !on),
            ..Settings::default()
        }
    }
}

/// The Mac's, through AppKit. It has no text size of its own, and a window hears of a change when it's back in front:
/// see [`Watch::back`].
#[cfg(target_os = "macos")]
struct System;

#[cfg(target_os = "macos")]
impl System {
    fn new(_: Arc<dyn Fn() + Send + Sync>) -> Option<System> {
        Some(System)
    }

    fn read(&self) -> Settings {
        use objc2_app_kit::{NSColor, NSColorSpace, NSWorkspace};
        let accent = NSColor::controlAccentColor()
            .colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
            .map(|c| {
                let [r, g, b] = [c.redComponent(), c.greenComponent(), c.blueComponent()].map(|v| v as f32);
                SystemAccent::both(Color::rgba(r, g, b, 1.0))
            });
        let workspace = NSWorkspace::sharedWorkspace();
        Settings {
            accent,
            reduced_motion: Some(workspace.accessibilityDisplayShouldReduceMotion()),
            more_contrast: Some(workspace.accessibilityDisplayShouldIncreaseContrast()),
            ..Settings::default()
        }
    }
}

/// A Linux desktop's, through its settings portal, which GNOME, KDE and others have. It's asked, and heard, from a
/// thread of its own: the portal may have to start first.
#[cfg(target_os = "linux")]
struct System(Arc<std::sync::Mutex<Settings>>);

#[cfg(target_os = "linux")]
impl System {
    fn new(tell: Arc<dyn Fn() + Send + Sync>) -> Option<System> {
        let found = Arc::new(std::sync::Mutex::new(Settings::default()));
        let kept = Arc::downgrade(&found);
        std::thread::Builder::new()
            .name("ruin settings".into())
            .spawn(move || {
                // No session bus or no portal: the page keeps its usual colors and sizes.
                let Ok(portal) = portal::Portal::open() else { return };
                portal.follow(|now| {
                    let Some(found) = kept.upgrade() else { return false };
                    *found.lock().unwrap_or_else(|e| e.into_inner()) = now;
                    tell();
                    true
                });
            })
            .ok()?;
        Some(System(found))
    }

    fn read(&self) -> Settings {
        *self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

#[cfg(target_os = "linux")]
pub(crate) mod portal {
    use super::*;
    use zbus::blocking::{Connection, Proxy};
    use zbus::zvariant::OwnedValue;

    const APPEARANCE: &str = "org.freedesktop.appearance";
    const GNOME: &str = "org.gnome.desktop.interface";

    /// The desktop's settings portal.
    pub(super) struct Portal(Proxy<'static>);

    impl Portal {
        pub(super) fn open() -> zbus::Result<Portal> {
            Proxy::new(
                &Connection::session()?,
                "org.freedesktop.portal.Desktop",
                "/org/freedesktop/portal/desktop",
                "org.freedesktop.portal.Settings",
            )
            .map(Portal)
        }

        /// Gives `hear` the settings, and again whenever one changes, until it returns false.
        pub(super) fn follow(&self, mut hear: impl FnMut(Settings) -> bool) {
            // Listened for before they're read, so that no change is missed.
            let changes = self.0.receive_signal("SettingChanged");
            if !hear(self.read()) {
                return;
            }
            for change in changes.into_iter().flatten() {
                let ours = change
                    .body()
                    .deserialize::<(String, String, OwnedValue)>()
                    .is_ok_and(|(group, _, _)| group == APPEARANCE || group == GNOME);
                if ours && !hear(self.read()) {
                    return;
                }
            }
        }

        fn read(&self) -> Settings {
            let accent = self.get::<(f64, f64, f64)>(APPEARANCE, "accent-color").and_then(accent);
            let still = self
                .get::<u32>(APPEARANCE, "reduced-motion")
                .map(|v| v == 1)
                .or_else(|| self.get::<bool>(GNOME, "enable-animations").map(|on| !on));
            Settings {
                accent,
                text_scale: self.get::<f64>(GNOME, "text-scaling-factor").map(|scale| scale as f32),
                reduced_motion: still,
                scheme: self.get::<u32>(APPEARANCE, "color-scheme").map(|v| match v {
                    1 => ColorScheme::Dark,
                    _ => ColorScheme::Light,
                }),
                more_contrast: self.get::<u32>(APPEARANCE, "contrast").map(|v| v == 1),
            }
        }

        /// One setting; `None` for one the desktop doesn't have.
        fn get<T: TryFrom<OwnedValue>>(&self, group: &str, key: &str) -> Option<T> {
            let value: OwnedValue = self.0.call("ReadOne", &(group, key)).ok()?;
            value.try_into().ok()
        }
    }

    /// The accent color the portal tells: one outside 0 to 1 is for none picked.
    pub(crate) fn accent((r, g, b): (f64, f64, f64)) -> Option<SystemAccent> {
        [r, g, b]
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
            .then(|| SystemAccent::both(Color::rgba(r as f32, g as f32, b as f32, 1.0)))
    }
}

/// The systems that aren't asked.
#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
enum System {}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
impl System {
    fn new(_: Arc<dyn Fn() + Send + Sync>) -> Option<System> {
        None
    }

    fn read(&self) -> Settings {
        match *self {}
    }
}
