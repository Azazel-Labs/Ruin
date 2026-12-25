//! What UIKit knows that winit doesn't pass on: whether the app is shown dark, how much of it the keyboard covers, and
//! the user's text size. It's asked through `objc2-ui-kit`, with only the calls that crate has as safe, on the window's
//! thread, which is the one UIKit answers on.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, available};
use objc2_ui_kit::{UIApplication, UITraitCollection, UITraitEnvironment, UIUserInterfaceStyle, UIView, UIWindowScene};

use crate::document::ColorScheme;

#[cfg(feature = "window")]
mod look;
#[cfg(feature = "window")]
pub(super) use look::{Ready, before_frame, look_changed, show_together};

/// What UIKit says of the app's window now.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reading {
    pub(super) scheme: Option<ColorScheme>,
    /// How far down the window the keyboard's top is, or the system's bar's without one, in points. `None` before
    /// iOS 15, and before the window is laid out.
    pub(super) above_keyboard: Option<f64>,
    /// The user's text size over the usual one.
    pub(super) text_scale: f32,
}

pub(super) fn reading() -> Reading {
    let mut reading = Reading {
        scheme: None,
        above_keyboard: None,
        text_scale: 1.0,
    };
    // winit calls the window's code on the main thread alone.
    let Some(main) = MainThreadMarker::new() else {
        return reading;
    };
    let app = UIApplication::sharedApplication(main);
    reading.text_scale = super::system::text_scale(&app.preferredContentSizeCategory().to_string());
    if let Some(view) = view(&app) {
        reading.scheme = scheme(&view.traitCollection());
        if available!(ios = 15.0) {
            let frame = view.keyboardLayoutGuide().layoutFrame();
            // Nothing's there until the view was first laid out.
            reading.above_keyboard = (frame.size.width > 0.0).then_some(frame.origin.y);
        }
    }
    reading
}

/// The view that fills the app's window, which is the one winit draws in.
fn view(app: &UIApplication) -> Option<Retained<UIView>> {
    app.connectedScenes()
        .iter()
        .filter_map(|scene| scene.downcast::<UIWindowScene>().ok())
        .flat_map(|scene| scene.windows().to_vec())
        // The keyboard and the system's menus have windows of their own, which are never the key one.
        .find(|window| window.isKeyWindow())?
        .rootViewController()?
        .view()
}

/// Whether `traits` are light or dark.
#[expect(
    deprecated,
    reason = "the getter that replaces it is one objc2 can't call safe, and iOS still answers this"
)]
fn scheme(traits: &UITraitCollection) -> Option<ColorScheme> {
    let has = |style| {
        let style = UITraitCollection::traitCollectionWithUserInterfaceStyle(style);
        traits.containsTraitsInCollection(Some(&style))
    };
    if has(UIUserInterfaceStyle::Dark) {
        Some(ColorScheme::Dark)
    } else if has(UIUserInterfaceStyle::Light) {
        Some(ColorScheme::Light)
    } else {
        None
    }
}
