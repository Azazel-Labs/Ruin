//! What UIKit knows that winit doesn't pass on: whether the app is shown dark, how much of it the keyboard covers, and
//! the user's text size; and what winit doesn't tell UIKit: where the page's controls are. It's asked through
//! `objc2-ui-kit`, with only the calls that crate has as safe, on the window's thread, which is the one UIKit answers on.

use objc2::rc::Retained;
use objc2::{MainThreadMarker, available};
use objc2_ui_kit::{
    UIApplication, UIDevice, UIHoverStyle, UIImpactFeedbackGenerator, UIImpactFeedbackStyle, UIShape,
    UITraitCollection, UITraitEnvironment, UIUserInterfaceIdiom, UIUserInterfaceStyle, UIView, UIWindowScene,
};

use crate::document::ColorScheme;

use super::hover::Control;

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

thread_local! {
    /// What ticks the phone's motor, kept so that the next tick comes at once.
    static MOTOR: std::cell::OnceCell<Retained<UIImpactFeedbackGenerator>> = const { std::cell::OnceCell::new() };
}

/// Ticks the phone's motor, unless the user has that off.
// DEBT(until iOS 17.5 is the oldest Ruin runs on): this makes the motor's generator the old way.
#[expect(deprecated, reason = "what replaces it came with iOS 17.5")]
pub(super) fn tick() {
    let Some(main) = MainThreadMarker::new() else { return };
    MOTOR.with(|motor| {
        let motor =
            motor.get_or_init(|| UIImpactFeedbackGenerator::initWithStyle(main.alloc(), UIImpactFeedbackStyle::Light));
        motor.impactOccurred();
        motor.prepare();
    });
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

/// Whether this device lights up what the user looks at or points at: an iPad, which an Apple Vision Pro running an
/// iPad app says it is, or a Vision Pro.
pub(super) fn lights_up() -> bool {
    let Some(main) = MainThreadMarker::new() else {
        return false;
    };
    let idiom = UIDevice::currentDevice(main).userInterfaceIdiom();
    available!(ios = 17.0) && matches!(idiom, UIUserInterfaceIdiom::Pad | UIUserInterfaceIdiom::Vision)
}

/// The clear views over the page's controls, which UIKit lights up. A touch on one goes on to the view under it,
/// winit's, as a view that doesn't take touches itself passes them up.
#[derive(Debug, Default)]
pub(super) struct Marks(Vec<(Retained<UIView>, Control)>);

impl Marks {
    /// Puts a view over each of `controls`, and takes away those there are too many of.
    pub(super) fn place(&mut self, controls: &[Control]) {
        let Some(main) = MainThreadMarker::new() else { return };
        for (gone, _) in self.0.drain(controls.len().min(self.0.len())..) {
            gone.removeFromSuperview();
        }
        for ((view, was), now) in self.0.iter_mut().zip(controls) {
            if was != now {
                cover(view, now);
                if was.radius != now.radius {
                    view.setHoverStyle(Some(&style(now, main)));
                }
                *was = *now;
            }
        }
        if self.0.len() == controls.len() {
            return;
        }
        let Some(page) = view(&UIApplication::sharedApplication(main)) else {
            return;
        };
        for now in &controls[self.0.len()..] {
            let view = UIView::new(main);
            cover(&view, now);
            view.setHoverStyle(Some(&style(now, main)));
            // Two fingers on one control are two touches, as they are beside it.
            view.setMultipleTouchEnabled(true);
            page.addSubview(&view);
            self.0.push((view, *now));
        }
    }
}

fn cover(view: &UIView, c: &Control) {
    let mut frame = view.frame();
    (frame.origin.x, frame.origin.y) = (c.x.into(), c.y.into());
    (frame.size.width, frame.size.height) = (c.w.into(), c.h.into());
    view.setFrame(frame);
}

/// The system's own highlight, as round as the control.
fn style(c: &Control, main: MainThreadMarker) -> Retained<UIHoverStyle> {
    let shape = UIShape::rectShapeWithCornerRadius(c.radius.into());
    UIHoverStyle::styleWithShape(Some(&shape), main)
}
