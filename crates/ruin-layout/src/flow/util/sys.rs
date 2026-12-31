//! Allocator-flexible data types

// When std is enabled, prefer those types
pub(crate) use self::std::*;

// Otherwise, use the types from the alloc crate

/// For when `std` is enabled
mod std {
    /// A string
    pub(crate) type String = std::string::String;
    /// The default type for representing strings in styles
    pub(crate) type DefaultCheapStr = String;
    /// A map
    pub(crate) type Map<K, V> = std::collections::HashMap<K, V, std::collections::hash_map::RandomState>;
    /// An allocation-backend agnostic vector type
    pub(crate) type Vec<A> = std::vec::Vec<A>;
    /// An allocation-backend agnostic boxed pointer type
    pub(crate) type Box<A> = std::boxed::Box<A>;
    /// What's shared by several owners. A device with no operating system has one thread, and may have no atomics.
    #[cfg(not(target_os = "none"))]
    pub type Shared<A> = std::sync::Arc<A>;
    /// What's shared by several owners. A device with no operating system has one thread, and may have no atomics.
    #[cfg(target_os = "none")]
    pub type Shared<A> = std::rc::Rc<A>;
    /// A vector of grid tracks
    pub(crate) type GridTrackVec<A> = std::vec::Vec<A>;

    /// Creates a new vector with the capacity for the specified number of items before it must be resized
    #[must_use]
    pub(crate) fn new_vec_with_capacity<A>(capacity: usize) -> Vec<A> {
        Vec::with_capacity(capacity)
    }

    /// Rounds to the nearest whole number
    #[must_use]
    #[inline(always)]
    pub(crate) fn round(value: f32) -> f32 {
        floor(value + 0.5)
    }

    /// Rounds up to the nearest whole number
    #[must_use]
    #[inline(always)]
    pub(crate) fn ceil(value: f32) -> f32 {
        #[cfg(not(target_os = "none"))]
        return value.ceil();
        #[cfg(target_os = "none")]
        -floor(-value)
    }

    /// Rounds down to the nearest whole number
    #[must_use]
    #[inline(always)]
    pub(crate) fn floor(value: f32) -> f32 {
        #[cfg(not(target_os = "none"))]
        return value.floor();
        #[cfg(target_os = "none")]
        floor_by_hand(value)
    }

    /// `f32::floor`, which Rust has only with an operating system.
    #[cfg(any(test, target_os = "none"))]
    pub(super) fn floor_by_hand(value: f32) -> f32 {
        // From 2^23 on, every f32 is whole.
        if value.is_nan() || value.abs() >= 8_388_608.0 {
            return value;
        }
        let whole = value as i32 as f32;
        if whole > value { whole - 1.0 } else { whole }
    }

    /// Returns the largest of two f32 values
    #[inline(always)]
    pub(crate) fn f32_max(a: f32, b: f32) -> f32 {
        a.max(b)
    }

    /// Returns the smallest of two f32 values
    #[inline(always)]
    pub(crate) fn f32_min(a: f32, b: f32) -> f32 {
        a.min(b)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn floor_without_an_operating_system_is_floor() {
        // Every 997th f32 there is, infinities, NaNs and all, and what's around the whole numbers.
        let all = (0..=u32::MAX).step_by(997).map(f32::from_bits);
        let near = (-70_000..70_000)
            .map(|n| n as f32)
            .flat_map(|n| [n.next_down(), n, n.next_up(), n + 0.5]);
        for v in all.chain(near) {
            let (ours, rust) = (super::std::floor_by_hand(v), v.floor());
            assert!(
                ours == rust || ours.is_nan() && rust.is_nan(),
                "{v}: {ours}, not {rust}"
            );
        }
    }
}
