//! Ruin's work on several threads.
//!
//! [`Jobs`] runs a batch of tasks and returns once every one has, so the tasks borrow what's on the caller's
//! stack and nothing on Ruin's side needs `unsafe`. Ruin splits only work big enough to be worth the threads'
//! time (a frame where a thousand numbers change, a page's first layout); smaller work runs on the calling thread.
//! A host with a job system of its own (an engine's) implements [`Jobs`] over it and gives it to the document as a
//! [`Pool`]; one that wants Ruin on its one thread gives it [`Pool::serial`].

use std::fmt;
use std::ops::Deref;
use std::sync::{Arc, Mutex, PoisonError};

use smallvec::SmallVec;

/// Runs batches of tasks on several threads.
pub trait Jobs: Send + Sync {
    /// How many tasks it runs at once: how many ways work is worth splitting.
    fn threads(&self) -> usize;

    /// Runs `task(i)` for every `i` in `0..count`, each once, on whatever threads it has (the calling one
    /// among them, if it likes), and returns once all have. A task that panics makes this panic, once every
    /// task has finished or panicked.
    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync));
}

/// Every task on the calling thread, one after another.
#[derive(Clone, Copy, Debug, Default)]
pub struct Serial;

impl Jobs for Serial {
    fn threads(&self) -> usize {
        1
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        for i in 0..count {
            task(i);
        }
    }
}

/// Each task on a thread of its own, started for the batch and joined before [`Jobs::run`] returns: for a host
/// with no pool to give, and for tests, where it runs tasks truly side by side.
#[derive(Clone, Copy, Debug)]
pub struct Scoped(pub usize);

impl Jobs for Scoped {
    fn threads(&self) -> usize {
        self.0
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        std::thread::scope(|s| {
            for i in 0..count {
                s.spawn(move || task(i));
            }
        });
    }
}

/// How long [`Rayon`]'s calling thread waits for the other tasks to be done before it sleeps till they are.
#[cfg(feature = "threads")]
const SPIN: std::time::Duration = std::time::Duration::from_micros(50);

/// Tasks on rayon's global thread pool.
#[cfg(feature = "threads")]
#[derive(Clone, Copy, Debug, Default)]
pub struct Rayon;

#[cfg(feature = "threads")]
impl Jobs for Rayon {
    fn threads(&self) -> usize {
        rayon_core::current_num_threads()
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        use std::sync::atomic::{AtomicUsize, Ordering};
        if count <= 1 {
            return (0..count).for_each(task);
        }
        // The calling thread runs the first task itself rather than handing them all over and sleeping till they're
        // done, then waits a moment for the rest without sleeping: being put to sleep and woken again costs more
        // than a short batch takes.
        let left = AtomicUsize::new(count - 1);
        rayon_core::in_place_scope(|s| {
            for i in 1..count {
                let left = &left;
                s.spawn(move |_| {
                    task(i);
                    left.fetch_sub(1, Ordering::Release);
                });
            }
            task(0);
            let start = std::time::Instant::now();
            while left.load(Ordering::Acquire) > 0 && start.elapsed() < SPIN {
                for _ in 0..64 {
                    std::hint::spin_loop();
                }
            }
        });
    }
}

/// The [`Jobs`] a document splits its work with, shared: rayon's global pool by default when the `threads`
/// feature is on, the calling thread alone otherwise.
#[derive(Clone)]
pub struct Pool(Arc<dyn Jobs>);

impl Pool {
    /// A pool over `jobs`: a host's own job system, say.
    pub fn new(jobs: impl Jobs + 'static) -> Pool {
        Pool(Arc::new(jobs))
    }

    /// Everything on the calling thread.
    pub fn serial() -> Pool {
        Pool::new(Serial)
    }
}

impl Default for Pool {
    fn default() -> Pool {
        #[cfg(feature = "threads")]
        {
            Pool::new(Rayon)
        }
        #[cfg(not(feature = "threads"))]
        {
            Pool::serial()
        }
    }
}

impl Deref for Pool {
    type Target = dyn Jobs;

    fn deref(&self) -> &(dyn Jobs + 'static) {
        &*self.0
    }
}

impl fmt::Debug for Pool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Pool").field("threads", &self.threads()).finish()
    }
}

/// How many elements deep a page is before [`with_room_for`] uses another thread, and the stack it has there for each.
/// Laying out a grid in a grid takes the most: 11 KB in a release build, and 85 KB in a debug build. Some threads have
/// 512 KB, and the main one has 1 MB on Windows.
const SHALLOW: (u16, usize) = match cfg!(debug_assertions) {
    true => (8, 128 << 10),
    false => (32, 16 << 10),
};

thread_local! {
    /// How many levels this thread has the stack for, when [`with_room_for`] started it.
    static ROOM: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
}

/// Runs `work`, which calls itself for each of the `deepest` levels elements are inside each other: here for most pages,
/// and on a thread with the stack that takes for a deep one, waiting until it's done. Where there are no threads, it's
/// here for them all.
#[doc(hidden)]
pub fn with_room_for<R: Send>(deepest: u16, work: impl FnOnce() -> R + Send) -> R {
    let (shallow, level) = SHALLOW;
    if deepest <= shallow || deepest <= ROOM.get() || cfg!(target_family = "wasm") {
        return work();
    }
    on_a_thread((usize::from(deepest) + 32) * level, move || {
        ROOM.set(deepest);
        work()
    })
}

fn on_a_thread<R: Send>(stack: usize, work: impl FnOnce() -> R + Send) -> R {
    let mut work = Some(work);
    let done = std::thread::scope(|s| {
        let work = &mut work;
        let thread = std::thread::Builder::new()
            .name("ruin deep page".into())
            .stack_size(stack)
            .spawn_scoped(s, move || work.take().map(|work| work()));
        thread.ok().map(std::thread::ScopedJoinHandle::join)
    });
    match done {
        Some(Ok(done)) => done.expect("run once"),
        Some(Err(panic)) => std::panic::resume_unwind(panic),
        // It couldn't start one.
        None => work.take().expect("not run yet")(),
    }
}

/// How many runs [`split`] keeps on the stack.
const RUNS_ON_STACK: usize = 16;

/// A run of [`split`]'s, for the task that takes it: its worker, where it starts, and its items.
type Run<'a, W, T> = Mutex<(&'a mut W, usize, &'a mut [T])>;

/// Splits `items` into runs of at least `least` items, no more runs than `jobs` has threads or there are
/// `workers`, and calls `task(worker, start, run)` for each run with a worker of its own, `start` being the index
/// of the run's first item in `items`. With one run (too few items, or one thread) it's called on the calling
/// thread. Returns how many runs there were.
///
/// # Panics
///
/// If there are no workers, or a task panics.
pub fn split<T: Send, W: Send>(
    jobs: &dyn Jobs,
    items: &mut [T],
    workers: &mut [W],
    least: usize,
    task: impl Fn(&mut W, usize, &mut [T]) + Sync,
) -> usize {
    assert!(!workers.is_empty(), "split needs a worker");
    // The pool is asked only when there's more than one run to give it, as asking starts rayon's.
    let most = workers.len().min(items.len() / least.max(1));
    let runs = if most > 1 { jobs.threads().min(most).max(1) } else { 1 };
    if runs == 1 {
        task(&mut workers[0], 0, items);
        return 1;
    }
    let size = items.len().div_ceil(runs);
    let slots: SmallVec<[Run<'_, W, T>; RUNS_ON_STACK]> = items
        .chunks_mut(size)
        .zip(workers.iter_mut())
        .enumerate()
        .map(|(i, (run, w))| Mutex::new((w, i * size, run)))
        .collect();
    jobs.run(slots.len(), &|i| {
        profiling::scope!("ruin job");
        let mut slot = slots[i].lock().unwrap_or_else(PoisonError::into_inner);
        let (w, start, run) = &mut *slot;
        task(w, *start, run);
    });
    slots.len()
}

#[cfg(test)]
mod tests;
