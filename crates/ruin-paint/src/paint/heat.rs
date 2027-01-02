//! The colors that stand for an amount, everywhere Ruin shows one: those of metal getting hotter, from black through
//! deep red, orange and yellow to white. Each step is as much brighter as the last, so more always looks like more, in
//! gray and to color-blind eyes too, which a rainbow's colors don't.

/// The colors at even steps of amount, evenly apart in lightness (CIE L*, to within 2 of 100 between them).
pub const HEAT: [[u8; 3]; 13] = [
    [0, 0, 0],
    [57, 2, 1],
    [89, 5, 3],
    [122, 11, 5],
    [157, 20, 7],
    [188, 41, 8],
    [212, 70, 8],
    [234, 99, 9],
    [244, 134, 15],
    [251, 167, 28],
    [251, 201, 56],
    [251, 232, 135],
    [255, 255, 255],
];

/// The color of an amount from 0 to 1.
pub fn heat(t: f32) -> [u8; 3] {
    let last = HEAT.len() - 1;
    let at = t.clamp(0.0, 1.0) * last as f32;
    let k = (at as usize).min(last - 1);
    let (a, b, t) = (HEAT[k], HEAT[k + 1], at - k as f32);
    std::array::from_fn(|c| (f32::from(a[c]) + (f32::from(b[c]) - f32::from(a[c])) * t).round() as u8)
}

#[cfg(test)]
mod tests;
