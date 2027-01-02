//! Where a pixel's count of shadings is on the scale of [`crate::paint::heat`].

/// Where a pixel shaded `n` times is on the scale, the same for every frame so that their maps compare: each doubling
/// is about as much hotter, and it ends at 32.
pub(crate) fn of_count(n: u32) -> f32 {
    ((n as f32 + 1.0).ln() / 33.0f32.ln()).min(1.0)
}

#[cfg(test)]
mod tests;
