//! What Ruin's layout code uses of `std`, for a device with one thread and no operating system.
#![no_std]
extern crate alloc;
pub use alloc::{boxed, string, vec};
pub use core::*;

pub mod collections {
    pub use hashbrown::HashMap;
    pub mod hash_map {
        pub use hashbrown::DefaultHashBuilder as RandomState;
        pub use hashbrown::hash_map::*;
    }
}

pub mod thread {
    /// A `thread_local!` where there's one thread.
    pub struct LocalKey<T: 'static>(pub T);
    // SAFETY: the program has one thread and no interrupts that use it.
    unsafe impl<T> Sync for LocalKey<T> {}
    impl<T> LocalKey<T> {
        pub fn with<R>(&'static self, f: impl FnOnce(&T) -> R) -> R {
            f(&self.0)
        }
        pub fn try_with<R>(&'static self, f: impl FnOnce(&T) -> R) -> Result<R, ()> {
            Ok(f(&self.0))
        }
    }
}

#[macro_export]
macro_rules! thread_local {
    ($($(#[$a:meta])* static $n:ident: $t:ty = const $e:block;)*) => {
        $($(#[$a])* static $n: $crate::thread::LocalKey<$t> = $crate::thread::LocalKey($e);)*
    };
}
