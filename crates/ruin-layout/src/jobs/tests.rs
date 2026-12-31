
use super::*;

/// A split with one run to give doesn't ask how many threads there are, which would start rayon's pool.
#[test]
fn one_run_never_asks_for_threads() {
    struct Unasked;
    impl Jobs for Unasked {
        fn threads(&self) -> usize {
            panic!("asked for threads")
        }
        fn run(&self, _: usize, _: &(dyn Fn(usize) + Sync)) {
            panic!("ran on threads")
        }
    }
    let mut items = [1, 2, 3];
    assert_eq!(
        split(&Unasked, &mut items, &mut [(); 4], 2, |_, _, run| run
            .iter_mut()
            .for_each(|i| *i *= 2)),
        1
    );
    assert_eq!(
        split(&Unasked, &mut items, &mut [()], 1, |_, _, run| run
            .iter_mut()
            .for_each(|i| *i += 1)),
        1
    );
    assert_eq!(items, [3, 5, 7]);
}

fn doubled(jobs: &dyn Jobs, len: usize, least: usize, workers: usize) -> (Vec<usize>, Vec<usize>, usize) {
    let mut items: Vec<usize> = (0..len).collect();
    let mut seen = vec![0; workers];
    let runs = split(jobs, &mut items, &mut seen, least, |w, start, run| {
        for (k, item) in run.iter_mut().enumerate() {
            assert_eq!(*item, start + k);
            *item *= 2;
            *w += 1;
        }
    });
    (items, seen, runs)
}

#[test]
fn every_item_once_in_its_place() {
    let pool = Pool::default();
    for jobs in [&Serial as &dyn Jobs, &Scoped(4), &Scoped(3), &*pool] {
        for (len, least, workers) in [(0, 8, 4), (5, 8, 4), (100, 8, 4), (101, 1, 3), (64, 16, 8), (7, 1, 1)] {
            let (items, seen, runs) = doubled(jobs, len, least, workers);
            assert_eq!(items, (0..len).map(|i| i * 2).collect::<Vec<_>>());
            assert_eq!(seen.iter().sum::<usize>(), len);
            assert!(runs >= 1 && runs <= workers.min(jobs.threads()).max(1));
            assert!(runs == 1 || len / runs >= least);
        }
    }
}

#[test]
fn few_items_stay_on_the_calling_thread() {
    let caller = std::thread::current().id();
    let mut items = [0u8; 10];
    let runs = split(&Scoped(4), &mut items, &mut [(); 4], 8, |_, _, _| {
        assert_eq!(std::thread::current().id(), caller);
    });
    assert_eq!(runs, 1);
}

/// Every task runs once, however many there are against the threads, the calling thread taking part.
#[test]
fn every_task_once() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let pool = Pool::default();
    for jobs in [&Serial as &dyn Jobs, &Scoped(3), &*pool] {
        for count in [0, 1, 2, 3, 7, 40] {
            let runs: Vec<AtomicUsize> = (0..count).map(|_| AtomicUsize::new(0)).collect();
            jobs.run(count, &|i| {
                runs[i].fetch_add(1, Ordering::Relaxed);
            });
            assert!(runs.iter().all(|r| r.load(Ordering::Relaxed) == 1), "{count} tasks");
        }
    }
}

/// A task that panics on the pool, the first (on the calling thread) or another, panics the caller once the
/// rest are done.
#[cfg(feature = "threads")]
#[test]
fn a_task_that_panics_on_rayon_panics_the_caller() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    for bad in [0, 3] {
        let done = AtomicUsize::new(0);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            Rayon.run(6, &|i| {
                assert!(i != bad, "task {i}");
                done.fetch_add(1, Ordering::Relaxed);
            });
        }));
        assert!(caught.is_err(), "task {bad}'s panic");
        assert_eq!(done.load(Ordering::Relaxed), 5, "the other tasks ran");
    }
}

#[test]
#[should_panic]
fn a_task_that_panics_panics_the_caller() {
    let mut items = [0u8; 64];
    split(&Scoped(4), &mut items, &mut [(); 4], 1, |_, start, _| {
        assert!(start != 0, "a task");
    });
}
