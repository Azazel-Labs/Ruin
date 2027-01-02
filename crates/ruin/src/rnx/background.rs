//! Work of the app's own on another thread, for `.rnx` code to wait for.

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};
use std::thread::Result;

/// Starts `work` on a thread of its own, and gives a future of what it returns. A function of an app's module that returns
/// this is one that `.rnx` code can `.await`, and load with `use_resource`, while the page goes on:
///
/// ```
/// use ruin::rune::{ContextError, Module};
/// use ruin::rnx::background;
///
/// fn types() -> Result<Module, ContextError> {
///     let mut m = Module::with_crate("game")?;
///     m.function("load", |slot: i64| background(move || std::fs::read_to_string(format!("save-{slot}.txt")).ok()))
///         .build()?;
///     Ok(m)
/// }
/// ```
///
/// The work is finished even if nothing waits for it any more. A panic in it goes on in the code that waits. On the web, which
/// has no threads for this, the work is done before this returns.
///
/// An app that has an async runtime can do without it: a module's function may return any future.
pub fn background<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> impl Future<Output = T> {
    let shared = Shared(Arc::default());
    if cfg!(target_family = "wasm") {
        shared.lock().done = Some(Ok(work()));
    } else {
        let to = Shared(shared.0.clone());
        std::thread::spawn(move || {
            let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
            let waker = {
                let mut state = to.lock();
                state.done = Some(done);
                state.waker.take()
            };
            if let Some(waker) = waker {
                waker.wake();
            }
        });
    }
    shared
}

struct State<T> {
    done: Option<Result<T>>,
    waker: Option<Waker>,
}

impl<T> Default for State<T> {
    fn default() -> Self {
        State {
            done: None,
            waker: None,
        }
    }
}

struct Shared<T>(Arc<Mutex<State<T>>>);

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T> Future for Shared<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let mut state = self.lock();
        match state.done.take() {
            Some(Ok(done)) => Poll::Ready(done),
            Some(Err(panic)) => {
                drop(state);
                std::panic::resume_unwind(panic)
            }
            None => {
                state.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }
}
