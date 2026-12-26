//! A window for a page.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use ruin::document::Document;
use ruin::window::{AppFrame, Options, RepaintHandle, run_app};

use crate::page::with;
use crate::{Page, PageError};

/// What an app does each time its window is about to be brought up to date: after input, and as an animation runs.
#[uniffi::export(with_foreign)]
pub trait Frame: Send + Sync {
    /// [`Page::take`]s what the input asks for and sets the values. False closes the window.
    fn frame(&self) -> Result<bool, PageError>;
}

#[uniffi::export]
impl Page {
    /// Opens the page in a window this many CSS pixels big, and returns when it's closed, which is the end of the
    /// page. `frame` is called whenever the page is about to be brought up to date. The window sleeps while nothing
    /// happens.
    ///
    /// A program opens one window in its life, as the system's event loop can't be started twice. On macOS the main thread
    /// has to call this.
    pub fn run(&self, title: &str, width: f32, height: f32, frame: Arc<dyn Frame>) -> Result<(), PageError> {
        let id = self.id;
        let doc = self.with(|p| {
            if p.running {
                return Err(PageError::NotNow {
                    reason: "the page is in a window already".to_owned(),
                });
            }
            p.bind()?;
            p.binds.flush(&mut p.doc);
            static OPENED: AtomicBool = AtomicBool::new(false);
            if OPENED.swap(true, Ordering::Relaxed) {
                return Err(PageError::NotNow {
                    reason: "a program can open one window, and this one has had it".to_owned(),
                });
            }
            p.running = true;
            Ok(std::mem::take(&mut p.doc))
        })?;
        let repaint = RepaintHandle::new();
        *self.repaint.lock().unwrap_or_else(PoisonError::into_inner) = repaint.clone();
        let failed: Arc<Mutex<Option<PageError>>> = Arc::default();
        let told = failed.clone();
        // The app is called once the window has laid the page out, so that it finds its elements where they are.
        let mut laid_out = false;
        let again = repaint.clone();
        let step = move |doc: &mut Document, window: &mut AppFrame<'_>| {
            if !std::mem::replace(&mut laid_out, true) {
                again.request();
                return;
            }
            let result = step(id, doc, &*frame);
            if !matches!(result, Ok(true)) {
                window.close();
            }
            if let Err(e) = result {
                told.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert(e);
            }
        };
        let options = Options {
            size: (width, height),
            // The page, and what the app does with it, stay on this thread.
            threads: false,
            event_driven: true,
            repaint: Some(repaint),
            ..Options::default()
        };
        let ran = run_app(title, doc, options, Box::new(move |_, _| Box::new(step)));
        self.with(|p| {
            p.over = true;
            Ok(())
        })?;
        if let Some(e) = failed.lock().unwrap_or_else(PoisonError::into_inner).take() {
            return Err(e);
        }
        ran.map_err(|reason| PageError::NotNow { reason })
    }

    /// Has the page's window call the app in this many seconds, or sooner if something happens before. Any thread may
    /// ask: to show what one has worked out, ask for 0 seconds. Returns false when the page isn't in a window any more.
    pub fn wake(&self, seconds: f64) -> bool {
        let Ok(delay) = Duration::try_from_secs_f64(seconds.max(0.0)) else {
            return false;
        };
        let repaint = self.repaint.lock().unwrap_or_else(PoisonError::into_inner);
        repaint.request_after(delay)
    }
}

/// One frame: the window's document is the page's while the app is called, so that all a page can do works then.
fn step(id: u64, doc: &mut Document, frame: &dyn Frame) -> Result<bool, PageError> {
    with(id, |p| {
        std::mem::swap(&mut p.doc, doc);
        Ok(())
    })?;
    let open = frame.frame();
    with(id, |p| {
        p.binds.flush(&mut p.doc);
        std::mem::swap(&mut p.doc, doc);
        Ok(())
    })?;
    open
}
