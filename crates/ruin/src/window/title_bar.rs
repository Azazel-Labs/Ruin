//! The parts of a page that move its window (`window-drag: move`), as a system's title bar does: a press that moves
//! drags it, with a double click they maximize it or put it back, and a right click there opens the system's menu for it.
//! The page and its app hear nothing of those presses.

use winit::dpi::PhysicalPosition;
use winit::event::{MouseButton, WindowEvent};
use winit::event_loop::EventLoopProxy;
use winit::window::Window;

use super::pipeline::HostEvent;
use super::{Button, Page};

/// How soon a press follows the last to be a double click with it, and how near, in CSS pixels. A press that moves
/// further drags the window.
const DOUBLE_TIME: f64 = 0.5;
const NEAR: f32 = 4.0;

/// What a press on a title bar the page draws asks of the window. The window's own thread does it: Windows opens the
/// menu there alone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Asked {
    /// Move with the mouse until its button's let go.
    Drag,
    /// Maximize, or go back to the size before.
    Maximize,
    /// Open the system's menu for the window here, in window pixels.
    Menu(f32, f32),
}

/// The presses a page's title bar took.
#[derive(Default)]
pub(crate) struct TitleBar {
    /// The button whose press it took, until it's let go.
    held: Option<Button>,
    /// Where the window will be dragged from, in window pixels, once the mouse has moved off it.
    ready: Option<(f32, f32)>,
    /// When and where it was last pressed, for a double click, unless that dragged the window.
    last: Option<(f64, (f32, f32))>,
    to: Option<EventLoopProxy<HostEvent>>,
    #[cfg(test)]
    pub(crate) asked: Vec<Asked>,
}

impl TitleBar {
    /// Asks the window's thread from here on.
    pub(crate) fn send_to(&mut self, proxy: &EventLoopProxy<HostEvent>) {
        self.to = Some(proxy.clone());
    }

    fn ask(&mut self, asked: Asked) {
        #[cfg(test)]
        self.asked.push(asked);
        if let Some(to) = &self.to {
            _ = to.send_event(HostEvent::TitleBar(asked));
        }
    }

    /// The window lost the keyboard, and with it what was held.
    pub(crate) fn blur(&mut self) {
        self.held = None;
        self.ready = None;
    }
}

/// Whether `event` pressed the mouse's first button (`true`) or let it go.
pub(crate) fn primary(event: &WindowEvent) -> Option<bool> {
    match event {
        WindowEvent::MouseInput {
            state,
            button: MouseButton::Left,
            ..
        } => Some(state.is_pressed()),
        _ => None,
    }
}

/// Does what a title bar asked of its window. One that fills its screen stays there. `pressed` is whether the mouse's
/// first button is still down: once it isn't, there's nothing to drag with, and Windows would end the drag without a
/// word to winit, which waits for that and starts no other.
pub(crate) fn act(window: &Window, asked: Asked, pressed: bool) {
    if window.fullscreen().is_some() {
        return;
    }
    match asked {
        Asked::Drag if pressed => _ = window.drag_window(),
        Asked::Drag => {}
        Asked::Maximize if window.is_resizable() => window.set_maximized(!window.is_maximized()),
        Asked::Maximize => {}
        Asked::Menu(x, y) => window.show_window_menu(PhysicalPosition::new(x, y)),
    }
}

impl Page {
    /// Gives a mouse button to the page's title bar, if it has one there. Returns whether it took it: the page and
    /// its app don't hear of it then.
    pub(crate) fn title_bar_button(&mut self, button: Button, down: bool) -> bool {
        // A press begins anew: the system may have kept the last one's release to itself.
        let held = self.title_bar.held.take_if(|b| *b == button).is_some();
        if button == Button::Primary {
            self.title_bar.ready = None;
        }
        if !down {
            if let (true, Button::Secondary, Some((x, y))) = (held, button, self.cursor) {
                self.title_bar.ask(Asked::Menu(x, y));
            }
            return held;
        }
        let Some(at) = self.cursor else { return false };
        let (x, y) = self.on_page(at);
        if !matches!(button, Button::Primary | Button::Secondary) || !self.doc.window_drag_at(x, y) {
            return false;
        }
        self.title_bar.held = Some(button);
        if button == Button::Secondary {
            return true;
        }
        let now = self.now();
        let twice = self
            .title_bar
            .last
            .is_some_and(|(then, was)| now - then <= DOUBLE_TIME && !self.off(was, at));
        self.title_bar.last = (!twice).then_some((now, at));
        self.title_bar.ready = (!twice).then_some(at);
        if twice {
            self.title_bar.ask(Asked::Maximize);
        }
        true
    }

    /// The mouse moved to `at`, in window pixels: a title bar that's pressed drags the window from here on.
    pub(crate) fn title_bar_moved(&mut self, at: (f32, f32)) {
        if self.title_bar.ready.is_some_and(|from| self.off(from, at)) {
            self.title_bar.ready = None;
            self.title_bar.last = None;
            self.title_bar.ask(Asked::Drag);
        }
    }

    /// Whether two points of the window, in its pixels, are too far apart to be the same place.
    fn off(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).hypot(a.1 - b.1) > NEAR * self.scale
    }
}
