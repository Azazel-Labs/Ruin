//! The threads the pages split big batches of work across: a pool of the extension's own. Godot unloads the
//! extension as it quits and reloads it in the editor, and a thread still in it then crashes, so [`stop`] ends them
//! first. Ruin's own default, rayon's global pool, has no end.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rayon::ThreadPool;
use ruin::{Jobs, Pool};

/// How long the calling thread waits for the other tasks to be done before it sleeps till they are.
const SPIN: Duration = Duration::from_micros(50);

struct Threads {
    pool: Arc<ThreadPool>,
    handles: Vec<JoinHandle<()>>,
}

enum State {
    /// Nothing big enough to split has come yet.
    Idle,
    Running(Threads),
    /// Godot is about to unload the extension, or no thread could be started: all work is the calling thread's.
    Off,
}

static STATE: Mutex<State> = Mutex::new(State::Idle);

/// The pool, for [`ruin::Document::set_jobs`]. Its threads start with the first batch.
pub fn pool() -> Pool {
    Pool::new(Extension)
}

/// Ends the threads and waits until they have: call it once no page is left, before the library is unloaded.
pub fn stop() {
    let state = std::mem::replace(&mut *STATE.lock().unwrap_or_else(PoisonError::into_inner), State::Off);
    if let State::Running(Threads { pool, handles }) = state {
        // The last reference: a batch has one only while it runs. The threads end once it's dropped.
        drop(pool);
        for handle in handles {
            // A thread that panicked has ended too.
            let _ = handle.join();
        }
    }
}

fn start(count: usize) -> Option<Threads> {
    let mut handles = Vec::with_capacity(count);
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(count)
        .spawn_handler(|thread| {
            let builder = std::thread::Builder::new().name(format!("ruin {}", thread.index()));
            handles.push(builder.spawn(|| thread.run())?);
            Ok(())
        })
        .build();
    match pool {
        Ok(pool) => Some(Threads {
            pool: Arc::new(pool),
            handles,
        }),
        Err(_) => {
            // Those that did start end by themselves.
            for handle in handles {
                let _ = handle.join();
            }
            None
        }
    }
}

struct Extension;

impl Extension {
    fn running(&self) -> Option<Arc<ThreadPool>> {
        let mut state = STATE.lock().unwrap_or_else(PoisonError::into_inner);
        if let State::Idle = *state {
            *state = start(self.threads()).map_or(State::Off, State::Running);
        }
        match &*state {
            State::Running(threads) => Some(threads.pool.clone()),
            State::Idle | State::Off => None,
        }
    }
}

impl Jobs for Extension {
    fn threads(&self) -> usize {
        std::thread::available_parallelism().map_or(1, usize::from)
    }

    fn run(&self, count: usize, task: &(dyn Fn(usize) + Sync)) {
        let pool = if count > 1 { self.running() } else { None };
        let Some(pool) = pool else {
            return (0..count).for_each(task);
        };
        // As Ruin's own pool does: the calling thread takes the first task, then waits a moment for the rest without
        // sleeping, since being put to sleep and woken again costs more than a short batch takes.
        let left = AtomicUsize::new(count - 1);
        pool.in_place_scope(|s| {
            for i in 1..count {
                let left = &left;
                s.spawn(move |_| {
                    task(i);
                    left.fetch_sub(1, Ordering::Release);
                });
            }
            task(0);
            let start = Instant::now();
            while left.load(Ordering::Acquire) > 0 && start.elapsed() < SPIN {
                for _ in 0..64 {
                    std::hint::spin_loop();
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_task_runs_before_and_after_the_threads_end() {
        let pool = pool();
        let ran = || {
            let done: Vec<AtomicUsize> = (0..100).map(|_| AtomicUsize::new(0)).collect();
            pool.run(done.len(), &|i| {
                done[i].fetch_add(1, Ordering::Relaxed);
            });
            done.iter().all(|n| n.load(Ordering::Relaxed) == 1)
        };
        assert!(ran());
        assert!(matches!(*STATE.lock().unwrap(), State::Running(_)));
        stop();
        assert!(matches!(*STATE.lock().unwrap(), State::Off));
        assert!(ran());
        stop();
    }
}
