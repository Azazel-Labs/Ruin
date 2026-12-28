//! App-owned wake requests. The host's existing event loop owns the timer.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

type Notify = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
struct State {
    deadline: Option<Instant>,
    notify: Option<Notify>,
    notified: bool,
    closed: bool,
}

/// Wakes an event-driven window for app-owned changes, from any thread.
///
/// Put a clone in [`crate::window::Options::repaint`] and keep another in a background worker or the app callback.
/// Publish the app data before requesting a frame; the callback reads that data and changes its document
/// on the page's owner thread. Requests never run the callback or touch the document on the caller's thread.
/// Deadlines coalesce to the earliest requested time. An ordinary input frame does not cancel a future
/// deadline, so an app timer is not lost when the user moves the mouse.
///
/// No thread is created. Without a pending deadline the host waits for events. Before the host starts,
/// requests are queued; after it closes they return false. One handle can serve only one running window.
#[derive(Clone, Default)]
pub struct RepaintHandle(Arc<Mutex<State>>);

impl fmt::Debug for RepaintHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let state = self.state();
        f.debug_struct("RepaintHandle")
            .field("deadline", &state.deadline)
            .field("connected", &state.notify.is_some())
            .field("closed", &state.closed)
            .finish()
    }
}

impl RepaintHandle {
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests an immediate frame. Returns false after the attached host has closed.
    pub fn request(&self) -> bool {
        self.request_at(Instant::now())
    }

    /// Requests a frame after `delay`, or sooner if another request already needs one.
    /// Returns false after close or if `delay` exceeds the platform clock's range.
    pub fn request_after(&self, delay: Duration) -> bool {
        Instant::now().checked_add(delay).is_some_and(|at| self.request_at(at))
    }

    /// Requests a frame at a monotonic deadline (an expired deadline requests an immediate frame).
    /// Later requests do not postpone an earlier one. Returns false after the attached host closes.
    pub fn request_at(&self, at: Instant) -> bool {
        let notify = {
            let mut state = self.state();
            if state.closed {
                return false;
            }
            if state.deadline.is_none_or(|old| at < old) {
                state.deadline = Some(at);
                Self::notification(&mut state)
            } else {
                None
            }
        };
        // Never call into the OS while holding the state lock.
        if let Some(notify) = notify {
            notify();
        }
        true
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn notification(state: &mut State) -> Option<Notify> {
        if state.notified {
            return None;
        }
        let notify = state.notify.clone()?;
        state.notified = true;
        Some(notify)
    }

    pub(crate) fn bind(&self, notify: impl Fn() + Send + Sync + 'static) -> Result<Binding, String> {
        let notification = {
            let mut state = self.state();
            if state.notify.is_some() {
                return Err("a repaint handle is already attached to a running window".into());
            }
            state.closed = false;
            state.notify = Some(Arc::new(notify));
            state.deadline.and_then(|_| Self::notification(&mut state))
        };
        if let Some(notify) = notification {
            notify();
        }
        Ok(Binding(self.clone()))
    }

    /// A queued notification reached the window thread. A subsequent earlier request may wake it again.
    pub(crate) fn acknowledge(&self) {
        self.state().notified = false;
    }

    pub(crate) fn deadline(&self) -> Option<Instant> {
        self.state().deadline
    }

    pub(crate) fn take_due(&self, now: Instant) -> bool {
        let mut state = self.state();
        if state.deadline.is_some_and(|at| at <= now) {
            state.deadline = None;
            true
        } else {
            false
        }
    }
}

pub(crate) struct Binding(RepaintHandle);

impl Drop for Binding {
    fn drop(&mut self) {
        let mut state = self.0.state();
        state.notify = None;
        state.deadline = None;
        state.notified = false;
        state.closed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn deadlines_coalesce_and_input_frames_do_not_consume_future_timers() {
        let repaint = RepaintHandle::new();
        let now = Instant::now();
        let early = now + Duration::from_secs(1);
        let late = now + Duration::from_secs(3);
        assert!(repaint.request_at(late)); // Before the window opens.
        let (send, receive) = mpsc::channel();
        let _binding = repaint
            .bind(move || {
                send.send(()).unwrap();
            })
            .unwrap();
        receive.try_recv().unwrap();
        assert!(repaint.request_at(early));
        assert!(receive.try_recv().is_err(), "coalesce notifications already in flight");
        repaint.acknowledge();
        assert_eq!(repaint.deadline(), Some(early));
        assert!(!repaint.take_due(now), "input arriving early must preserve the timer");
        assert!(repaint.request_at(late));
        assert_eq!(repaint.deadline(), Some(early));
        assert!(repaint.take_due(early));
        assert_eq!(repaint.deadline(), None);
        assert!(!repaint.take_due(late), "consume each request once");
        assert!(repaint.request_at(late));
        receive.try_recv().unwrap();
    }

    #[test]
    fn background_requests_wake_once_and_disconnect_on_close() {
        let repaint = RepaintHandle::new();
        let (send, receive) = mpsc::channel();
        let binding = repaint
            .bind(move || {
                send.send(()).unwrap();
            })
            .unwrap();
        assert!(repaint.bind(|| {}).is_err(), "a second host cannot steal the handle");
        let worker = repaint.clone();
        std::thread::spawn(move || {
            for _ in 0..100 {
                assert!(worker.request());
            }
        })
        .join()
        .unwrap();
        receive.try_recv().unwrap();
        assert!(receive.try_recv().is_err());
        repaint.acknowledge();
        assert!(repaint.take_due(Instant::now()));
        assert_eq!(repaint.deadline(), None);
        drop(binding);
        assert!(!repaint.request());
        assert!(!repaint.request_after(Duration::from_secs(1)));
        assert_eq!(repaint.deadline(), None);
    }
}

#[cfg(all(test, any(windows, target_os = "linux")))]
#[path = "repaint_event_loop.rs"]
mod event_loop_test;
