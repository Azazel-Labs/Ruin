//! Ruin's own shaders and style sheets, packed in the program until they're asked for: `ruin::__packed!("paint.wgsl")`, a path
//! as `include_str!` takes it, is a [`Packed`]. A build without `ruin-macros` has them as they are.

pub use ruin_css::packed::{Packed, joined};

#[cfg(any(feature = "components", feature = "derive"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __packed {
    ($path:literal) => {
        $crate::__pack! { $crate; $path }
    };
}

#[cfg(not(any(feature = "components", feature = "derive")))]
#[doc(hidden)]
#[macro_export]
macro_rules! __packed {
    ($path:literal) => {
        $crate::packed::Packed::plain(include_str!($path))
    };
}
