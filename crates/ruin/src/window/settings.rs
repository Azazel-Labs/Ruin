//! What the user set in the system that a page can follow: the accent color, the text size, and whether things move.
//! winit tells of light and dark alone, and Android tells these its own way (`window/android.rs`).

use crate::document::{ColorScheme, SystemAccent};
#[cfg(windows)]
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

/// The systems that aren't asked.
#[cfg(not(windows))]
enum System {}

#[cfg(not(windows))]
impl System {
    fn new(_: Arc<dyn Fn() + Send + Sync>) -> Option<System> {
        None
    }

    fn read(&self) -> Settings {
        match *self {}
    }
}
