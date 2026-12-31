//! What Ruin's layout code uses of `std`, for a device with one thread and no operating system.
#![no_std]
extern crate alloc as heap;
pub use core::*;
pub use heap::{boxed, rc, string, vec};

pub mod collections {
    pub use hashbrown::HashMap;
    pub mod hash_map {
        pub use hashbrown::hash_map::*;

        /// A small hasher, FNV-1a, that needs no atomics, which some chips don't have.
        #[derive(Clone, Copy, Default)]
        pub struct RandomState;
        impl core::hash::BuildHasher for RandomState {
            type Hasher = Fnv;
            fn build_hasher(&self) -> Fnv {
                Fnv(0xcbf2_9ce4_8422_2325)
            }
        }
        pub struct Fnv(u64);
        impl core::hash::Hasher for Fnv {
            fn write(&mut self, bytes: &[u8]) {
                for b in bytes {
                    self.0 = (self.0 ^ *b as u64).wrapping_mul(0x0100_0000_01b3);
                }
            }
            fn finish(&self) -> u64 {
                self.0
            }
        }
    }
}

pub mod sync {
    #[cfg(not(target_os = "none"))]
    pub use heap::sync::Arc;
    pub use portable_atomic as atomic;
}

pub mod thread {
    /// A `thread_local!` shared by all threads, of which the device has one. Using one inside its own `with` would
    /// wait forever, which the layout code never does.
    pub struct LocalKey<T: 'static>(spin::Mutex<T>);

    impl<T> LocalKey<T> {
        pub const fn new(value: T) -> LocalKey<T> {
            LocalKey(spin::Mutex::new(value))
        }
        pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
            f(&self.0.lock())
        }
        /// Always `Ok`: it's never gone, as a thread's own would be.
        #[allow(clippy::result_unit_err)]
        pub fn try_with<R>(&'static self, f: impl FnOnce(&T) -> R) -> Result<R, ()> {
            Ok(self.with(f))
        }
    }
}

#[macro_export]
macro_rules! thread_local {
    ($($(#[$a:meta])* $v:vis static $n:ident: $t:ty = const $e:block;)*) => {
        $($(#[$a])* $v static $n: $crate::thread::LocalKey<$t> = $crate::thread::LocalKey::new($e);)*
    };
}
