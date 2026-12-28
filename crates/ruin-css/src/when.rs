//! The way from a bool to one of the two-value enums that Ruin's functions take in place of one.

/// Gives a two-value enum its `when`, for a caller with a bool in hand.
#[doc(hidden)]
#[macro_export]
macro_rules! when {
    ($name:ident: $yes:ident else $no:ident) => {
        impl $name {
            #[doc = concat!("`", stringify!($yes), "` when it's so, and `", stringify!($no), "` otherwise.")]
            pub const fn when(so: bool) -> $name {
                if so { $name::$yes } else { $name::$no }
            }
        }
    };
}
