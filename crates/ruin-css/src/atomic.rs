//! `AtomicU64`, on every chip: some 32-bit ones, such as the Nintendo 3DS's target and the PSP's, have none in Rust.

#[cfg(target_has_atomic = "64")]
pub use std::sync::atomic::AtomicU64;

#[cfg(not(target_has_atomic = "64"))]
pub use locked::AtomicU64;

/// The same with a lock, for what Ruin does with one: it hands out numbers, now and then, and never in a loop.
#[cfg(any(test, not(target_has_atomic = "64")))]
mod locked {
    use std::sync::atomic::Ordering;
    use std::sync::{Mutex, MutexGuard, PoisonError};

    /// What of `std::sync::atomic::AtomicU64` Ruin uses. A lock orders at least as strictly as any [`Ordering`].
    #[derive(Debug, Default)]
    pub struct AtomicU64(Mutex<u64>);

    impl AtomicU64 {
        pub const fn new(value: u64) -> AtomicU64 {
            AtomicU64(Mutex::new(value))
        }

        fn value(&self) -> MutexGuard<'_, u64> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }

        pub fn load(&self, _: Ordering) -> u64 {
            *self.value()
        }

        pub fn store(&self, value: u64, _: Ordering) {
            *self.value() = value;
        }

        pub fn fetch_add(&self, more: u64, _: Ordering) -> u64 {
            let mut value = self.value();
            let was = *value;
            *value = was.wrapping_add(more);
            was
        }

        pub fn compare_exchange(&self, current: u64, new: u64, _: Ordering, _: Ordering) -> Result<u64, u64> {
            let mut value = self.value();
            let was = *value;
            if was != current {
                return Err(was);
            }
            *value = new;
            Ok(was)
        }

        pub fn compare_exchange_weak(&self, current: u64, new: u64, a: Ordering, b: Ordering) -> Result<u64, u64> {
            self.compare_exchange(current, new, a, b)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};

    use super::locked::AtomicU64;

    #[test]
    fn the_locked_one_counts_as_the_chips_own_does() {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..1000 {
                        NEXT.fetch_add(1, Relaxed);
                    }
                });
            }
        });
        assert_eq!(NEXT.load(Acquire), 4001);
        assert_eq!(NEXT.compare_exchange(7, 9, AcqRel, Acquire), Err(4001));
        assert_eq!(NEXT.compare_exchange(4001, u64::MAX, AcqRel, Acquire), Ok(4001));
        assert_eq!(NEXT.fetch_add(2, Relaxed), u64::MAX);
        assert_eq!(NEXT.load(Acquire), 1);
        NEXT.store(5, Release);
        assert_eq!(NEXT.compare_exchange_weak(5, 6, Relaxed, Relaxed), Ok(5));
    }
}
