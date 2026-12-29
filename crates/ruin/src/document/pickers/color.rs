//! Colors as a picker has them: hue, saturation and value from red, green and blue and back, and hex codes.

/// Hue, saturation and value (each 0 to 1) of `rgb`.
pub fn hsv_of([r, g, b]: [f32; 3]) -> [f32; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d <= 0.0 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max <= 0.0 { 0.0 } else { d / max };
    [h, s, max]
}

/// Red, green and blue (each 0 to 1) of hue, saturation and value `hsv`.
pub fn rgb_of([h, s, v]: [f32; 3]) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let c = v * s;
    let x = c * (1.0 - (h.rem_euclid(2.0) - 1.0).abs());
    let (r, g, b) = match h as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    [r + m, g + m, b + m]
}

/// Hue, saturation and value of `rgb`, keeping `kept`'s where `rgb` has none of its own: a gray has no hue and
/// black no saturation, so dragging a picker's color to black and back keeps the hue it had. `kept` itself when
/// it's still `rgb` (to a 255th).
pub fn hsv_kept(rgb: [f32; 3], kept: [f32; 3]) -> [f32; 3] {
    let back = rgb_of(kept);
    if back.iter().zip(rgb).all(|(a, b)| (a - b).abs() < 0.5 / 255.0) {
        return kept;
    }
    let [mut h, mut s, v] = hsv_of(rgb);
    if v <= 0.0 {
        s = kept[1];
    }
    if s <= 0.0 || v <= 0.0 {
        h = kept[0];
    }
    [h, s, v]
}

/// The color a hex code is, `#` or not: `RGB`, `RGBA`, `RRGGBB` or `RRGGBBAA`, alpha 1 where it's left out.
pub fn parse_hex(text: &str) -> Option<[f32; 4]> {
    let t = text.trim();
    let t = t.strip_prefix('#').unwrap_or(t);
    if !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let digit = |i: usize| {
        u8::from_str_radix(&t[i..=i], 16)
            .ok()
            .map(|d| f32::from(d * 17) / 255.0)
    };
    let pair = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok().map(|d| f32::from(d) / 255.0);
    match t.len() {
        3 | 4 => Some([
            digit(0)?,
            digit(1)?,
            digit(2)?,
            if t.len() == 4 { digit(3)? } else { 1.0 },
        ]),
        6 | 8 => Some([pair(0)?, pair(2)?, pair(4)?, if t.len() == 8 { pair(6)? } else { 1.0 }]),
        _ => None,
    }
}
