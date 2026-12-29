//! What a color picker does with its color, shared by every front end: hue, saturation and value from red, green
//! and blue and back, the hex code it shows and reads, and the CSS color it draws with.
//!
//! A color is `[red, green, blue, alpha]`, each 0 to 1, in sRGB as CSS colors are (not linear light).

use std::fmt::Write as _;

pub use crate::document::picker_color::{hsv_kept, hsv_of, parse_hex, rgb_of};

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// How [`write_hex`] writes a color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hex {
    /// `#RRGGBB`, leaving its alpha out.
    Rgb,
    /// `#RRGGBBAA`.
    Rgba,
}

ruin_css::when!(Hex: Rgba else Rgb);

/// Writes `rgba`'s hex code to `buf`, as `hex` says.
pub fn write_hex(rgba: [f32; 4], hex: Hex, buf: &mut String) {
    let n = if hex == Hex::Rgba { 4 } else { 3 };
    buf.push('#');
    for &c in &rgba[..n] {
        _ = write!(buf, "{:02X}", byte(c));
    }
}

/// Writes `rgba` to `buf` as a CSS color: `rgba(r, g, b, a)`.
pub fn write_css(rgba: [f32; 4], buf: &mut String) {
    let [r, g, b, _] = rgba.map(byte);
    // Alpha to a 255th too, so a color written twice reads the same.
    let a = f32::from(byte(rgba[3])) / 255.0;
    _ = write!(buf, "rgba({r}, {g}, {b}, {a:.3})");
}

/// `t` (0 to 1) as a percent, to a tenth.
fn percent(t: f32) -> f32 {
    (t.clamp(0.0, 1.0) * 1000.0).round() / 10.0
}

/// Writes the style of a color picker's square ([`COLOR_SQUARE`](crate::components::COLOR_SQUARE)) for hue `h`: its
/// background, the hue at full saturation and value, which its gradients shade.
pub fn write_square_style(h: f32, buf: &mut String) {
    buf.push_str("background-color: ");
    let [r, g, b] = rgb_of([h, 1.0, 1.0]);
    write_css([r, g, b, 1.0], buf);
}

/// Writes the style of a color picker square's thumb for saturation `s` (across) and value `v` (up).
pub fn write_square_thumb(s: f32, v: f32, buf: &mut String) {
    _ = write!(buf, "left: {}%; top: {}%", percent(s), percent(1.0 - v));
}

/// Writes the style of a color strip's ([`COLOR_STRIP`](crate::components::COLOR_STRIP)) thumb, `t` (0 to 1) of the way
/// along.
pub fn write_strip_thumb(t: f32, buf: &mut String) {
    _ = write!(buf, "left: {}%", percent(t));
}

/// Writes the style of an opacity strip's fill for `rgba`: the color from clear to opaque.
pub fn write_alpha_fill(rgba: [f32; 4], buf: &mut String) {
    let [r, g, b, _] = rgba;
    buf.push_str("background: linear-gradient(to right, ");
    write_css([r, g, b, 0.0], buf);
    buf.push_str(", ");
    write_css([r, g, b, 1.0], buf);
    buf.push(')');
}

/// Writes the style of a color's chip for `rgba`: its background.
pub fn write_chip(rgba: [f32; 4], buf: &mut String) {
    buf.push_str("background: ");
    write_css(rgba, buf);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_round_trips() {
        for rgb in [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.2, 0.4, 0.6],
            [0.5, 0.5, 0.5],
            [0.0, 0.0, 0.0],
        ] {
            let back = rgb_of(hsv_of(rgb));
            for (a, b) in back.iter().zip(rgb) {
                assert!((a - b).abs() < 1e-5, "{rgb:?} came back {back:?}");
            }
        }
        assert_eq!(hsv_of([0.0, 1.0, 0.0])[0], 1.0 / 3.0);
    }

    #[test]
    fn gray_and_black_keep_the_hue() {
        let kept = [0.6, 0.8, 0.9];
        assert_eq!(hsv_kept([0.0, 0.0, 0.0], kept), [0.6, 0.8, 0.0]);
        assert_eq!(hsv_kept([0.5, 0.5, 0.5], kept), [0.6, 0.0, 0.5]);
        assert_eq!(hsv_kept(rgb_of(kept), kept), kept);
        assert_eq!(hsv_kept([1.0, 0.0, 0.0], kept), [0.0, 1.0, 1.0]);
    }

    #[test]
    fn hex_codes() {
        let mut buf = String::new();
        write_hex([1.0, 0.5, 0.0, 0.25], Hex::Rgba, &mut buf);
        assert_eq!(buf, "#FF800040");
        buf.clear();
        write_hex([1.0, 0.5, 0.0, 0.25], Hex::Rgb, &mut buf);
        assert_eq!(buf, "#FF8000");
        assert_eq!(parse_hex("#ff8000"), Some([1.0, 128.0 / 255.0, 0.0, 1.0]));
        assert_eq!(parse_hex(" f80 "), Some([1.0, 136.0 / 255.0, 0.0, 1.0]));
        assert_eq!(parse_hex("#0000ff80").map(|c| c[3]), Some(128.0 / 255.0));
        assert_eq!(parse_hex("#12345"), None);
        assert_eq!(parse_hex("#ggg"), None);
        assert_eq!(parse_hex("#é12"), None);
        buf.clear();
        write_css([1.0, 0.0, 0.5, 1.0], &mut buf);
        assert_eq!(buf, "rgba(255, 0, 128, 1.000)");
    }
}
