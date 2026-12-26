//! The phone going from light to dark or back. The system fades from a picture of the app's old look once the app is done
//! with the change, and it waits for what the app changes through UIKit. A frame drawn on the GPU is on the screen as soon
//! as it's drawn, so the new look would flash up before the fade. The first frame of the new look goes along with UIKit's
//! own changes instead, which only the window's thread can have it do.

use std::cell::Cell;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_quartz_core::CAMetalLayer;
use objc2_ui_kit::UIApplication;

/// The longest the window's thread waits for the new look to be drawn: a page that takes longer flashes. The system
/// shows a still picture meanwhile.
const LONGEST: Duration = Duration::from_millis(500);

/// When the frames that the window's own thread draws reach the screen.
#[derive(Clone, Copy, PartialEq)]
enum Shown {
    /// As soon as they're drawn.
    AtOnce,
    /// The next one goes with what UIKit changes in this turn of the event loop.
    NextWithUIKit,
    /// The last one did, and the next is as ever.
    LastWithUIKit,
}

thread_local! {
    static SHOWN: Cell<Shown> = const { Cell::new(Shown::AtOnce) };
}

/// The look changed, and this thread, the window's, draws the page: the next frame goes with UIKit's changes.
pub(in crate::window) fn look_changed() {
    SHOWN.set(Shown::NextWithUIKit);
}

/// Before a frame is drawn on the GPU: has it shown as it should be.
pub(in crate::window) fn before_frame() {
    let (with_uikit, then) = match SHOWN.get() {
        Shown::AtOnce => return,
        Shown::NextWithUIKit => (true, Shown::LastWithUIKit),
        Shown::LastWithUIKit => (false, Shown::AtOnce),
    };
    if let Some(layer) = layer() {
        layer.setPresentsWithTransaction(with_uikit);
        SHOWN.set(then);
    }
}

/// A frame that another thread drew, which is shown when this is dropped, wherever that is, so none is lost.
pub(in crate::window) struct Ready(Option<Box<dyn FnOnce() + Send>>);

impl Ready {
    pub(in crate::window) fn new(show: impl FnOnce() + Send + 'static) -> Ready {
        Ready(Some(Box::new(show)))
    }
}

impl Drop for Ready {
    fn drop(&mut self) {
        if let Some(show) = self.0.take() {
            show();
        }
    }
}

/// The look changed, and other threads draw the page. `ask` passes them a sender, and says whether they're there. What
/// draws the first frame of the new look sends it, and it's shown from here; if there's no such frame the sender is
/// dropped, which ends the wait.
pub(in crate::window) fn show_together(ask: impl FnOnce(Sender<Ready>) -> bool) {
    let Some(layer) = layer() else { return };
    let (drawn, ready) = mpsc::channel();
    layer.setPresentsWithTransaction(true);
    if ask(drawn) {
        drop(ready.recv_timeout(LONGEST));
    }
    layer.setPresentsWithTransaction(false);
}

/// The layer wgpu draws in. It fills the view's, so it's the one in the middle.
fn layer() -> Option<Retained<CAMetalLayer>> {
    let view = super::view(&UIApplication::sharedApplication(MainThreadMarker::new()?))?;
    view.layer().hitTest(view.center())?.downcast().ok()
}
