//! Lighting up what the user looks at. visionOS never tells an app where that is: it draws the highlight itself, over
//! the views the app marked, so the window tells it where the page's controls are. On an iPad, the pointer of a mouse
//! or trackpad settles on the same views.

use crate::document::TapArea;
#[cfg(target_os = "ios")]
use crate::document::{Damage, User};
#[cfg(target_os = "ios")]
use crate::layout::Rect;

/// A control's place in the window, in points, and its corners' radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Control {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
    pub(crate) radius: f32,
}

/// Where `area` is in a window whose page is scrolled by `scroll`. The system's shapes have one radius for every corner:
/// the least of them, as a highlight that's too square covers all of the control, and one too round doesn't.
pub(crate) fn control(area: &TapArea, scroll: f32) -> Control {
    let r = area.rect;
    Control {
        x: r.x,
        y: r.y - scroll,
        w: r.w,
        h: r.h,
        radius: area.radii.into_iter().flatten().fold(f32::INFINITY, f32::min),
    }
}

/// What the window's thread was last told of the page's controls.
#[cfg(target_os = "ios")]
#[derive(Debug, Default)]
pub(crate) struct Told {
    /// The window's thread, which alone may ask UIKit things.
    window: Option<winit::event_loop::EventLoopProxy<super::HostEvent>>,
    /// The same, on a device that lights up controls.
    to: Option<winit::event_loop::EventLoopProxy<super::HostEvent>>,
    controls: Vec<Control>,
    scroll: f32,
}

#[cfg(target_os = "ios")]
impl Told {
    /// From now on the event loop of `proxy` hears where the controls are, if this device can light them up. Called on
    /// the window's thread.
    pub(crate) fn send_to(&mut self, proxy: &winit::event_loop::EventLoopProxy<super::HostEvent>) {
        self.to = super::uikit::lights_up().then(|| proxy.clone());
        self.window = Some(proxy.clone());
    }

    /// Has the phone's motor tick.
    pub(super) fn tick(&self) {
        if let Some(window) = &self.window {
            _ = window.send_event(super::HostEvent::Tick);
        }
    }
}

#[cfg(target_os = "ios")]
impl super::Page {
    /// Tells the window's thread where the page's controls are, when the frame that `damage` made moved any.
    pub(super) fn tell_controls(&mut self, damage: &Damage) {
        let scroll = self.shown_scroll();
        let Some(to) = &self.hover.to else { return };
        if matches!(damage, Damage::None) && scroll == self.hover.scroll {
            return;
        }
        profiling::scope!("ruin controls to light up");
        let shown = Rect::new(0.0, scroll, self.size.0 as f32 / self.scale, self.height());
        let areas = self.doc.tap_areas(User::FIRST, shown);
        let controls: Vec<_> = areas.iter().map(|a| control(a, scroll)).collect();
        self.hover.scroll = scroll;
        if controls != self.hover.controls {
            // A loop that ended needs none.
            _ = to.send_event(super::HostEvent::Controls(controls.clone()));
            self.hover.controls = controls;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Document, NodeId};
    use crate::layout::Rect;

    #[test]
    fn a_control_is_where_the_window_shows_it() {
        let node: NodeId = Document::from_html("a.html", "<p id=a>a").element_by_id("a").unwrap();
        let area = TapArea {
            node,
            rect: Rect::new(20.0, 640.0, 100.0, 44.0),
            radii: [[12.0, 12.0], [12.0, 12.0], [12.0, 4.0], [12.0, 12.0]],
        };
        let expected = Control {
            x: 20.0,
            y: 40.0,
            w: 100.0,
            h: 44.0,
            radius: 4.0,
        };
        assert_eq!(control(&area, 600.0), expected);
    }
}
