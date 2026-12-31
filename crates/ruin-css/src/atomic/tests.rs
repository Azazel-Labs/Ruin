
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
