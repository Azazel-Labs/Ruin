//! Computed values written as CSS, for the panel's style list: `padding: 6px 14px`, `color: #3b6cf6`,
//! `flex-direction: row-reverse`.

use std::fmt::Debug;

use crate::style::values::{Color, ColorValue, Length, LengthAuto, Size, TransformFn};

/// A number as CSS writes it: up to three decimals, without trailing zeros.
pub(crate) fn num(v: f32) -> String {
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".to_owned() } else { s.to_owned() }
}

/// A keyword from its enum variant: `FlexStart` is `flex-start`.
pub(crate) fn keyword(v: &impl Debug) -> String {
    let name = format!("{v:?}");
    let mut out = String::with_capacity(name.len() + 4);
    for (i, c) in name.chars().enumerate() {
        if c.is_ascii_uppercase() {
            if i > 0 {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

pub(crate) fn length(l: &Length) -> String {
    let (v, unit) = match *l {
        Length::Px(v) => (v, "px"),
        Length::Percent(v) => (v, "%"),
        Length::Em(v) => (v, "em"),
        Length::Rem(v) => (v, "rem"),
        Length::Vw(v) => (v, "vw"),
        Length::Vh(v) => (v, "vh"),
        Length::Vmin(v) => (v, "vmin"),
        Length::Vmax(v) => (v, "vmax"),
        Length::Lh(v) => (v, "lh"),
        Length::Rlh(v) => (v, "rlh"),
        Length::Ex(v) => (v, "ex"),
        Length::Ch(v) => (v, "ch"),
        Length::Cap(v) => (v, "cap"),
        Length::Ic(v) => (v, "ic"),
        Length::Rex(v) => (v, "rex"),
        Length::Rch(v) => (v, "rch"),
        Length::Rcap(v) => (v, "rcap"),
        Length::Ric(v) => (v, "ric"),
        Length::Cqw(v) => (v, "cqw"),
        Length::Cqh(v) => (v, "cqh"),
        Length::Cqmin(v) => (v, "cqmin"),
        Length::Cqmax(v) => (v, "cqmax"),
        Length::Calc(_) => return "calc(\u{2026})".to_owned(),
    };
    if v == 0.0 && unit == "px" {
        "0".to_owned()
    } else {
        format!("{}{unit}", num(v))
    }
}

pub(crate) fn length_auto(l: &LengthAuto) -> String {
    match l {
        LengthAuto::Auto => "auto".to_owned(),
        LengthAuto::Length(l) => length(l),
    }
}

pub(crate) fn size(s: &Size) -> String {
    match s {
        Size::Length(l) => length(l),
        Size::TwoRows => "auto".to_owned(),
        other => keyword(other),
    }
}

/// Top, right, bottom, left, shortened as CSS shortens them: `6px 14px` when top and bottom match and so do the
/// sides.
pub(crate) fn sides<T: PartialEq>(s: &[T; 4], each: impl Fn(&T) -> String) -> String {
    let [t, r, b, l] = s;
    if l != r {
        format!("{} {} {} {}", each(t), each(r), each(b), each(l))
    } else if t != b {
        format!("{} {} {}", each(t), each(r), each(b))
    } else if t != r {
        format!("{} {}", each(t), each(r))
    } else {
        each(t)
    }
}

/// The border widths as CSS computes them: zero on a side whose style is `none`.
pub(crate) fn border_widths(s: &crate::style::ComputedStyle) -> [Length; 4] {
    std::array::from_fn(|i| match s.border_style[i] {
        crate::style::computed::BorderStyle::None => Length::Px(0.0),
        _ => s.border_width[i],
    })
}

/// `#rrggbb`, or `rgb(r g b / a)` when it's see-through.
pub(crate) fn color(c: &Color) -> String {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (r, g, b) = (byte(c.r), byte(c.g), byte(c.b));
    if c.a >= 1.0 {
        format!("#{r:02x}{g:02x}{b:02x}")
    } else {
        format!("rgb({r} {g} {b} / {})", num(c.a))
    }
}

pub(crate) fn color_value(c: &ColorValue) -> String {
    match c {
        ColorValue::Color(c) => color(c),
        ColorValue::CurrentColor => "currentcolor".to_owned(),
    }
}

pub(crate) fn transform(list: &[TransformFn]) -> String {
    if list.is_empty() {
        return "none".to_owned();
    }
    let one = |f: &TransformFn| match f {
        TransformFn::Translate(x, y) => format!("translate({}, {})", length(x), length(y)),
        TransformFn::Scale(x, y) if x == y => format!("scale({})", num(*x)),
        TransformFn::Scale(x, y) => format!("scale({}, {})", num(*x), num(*y)),
        TransformFn::Rotate(d) => format!("rotate({}deg)", num(*d)),
        TransformFn::Skew(x, y) => format!("skew({}deg, {}deg)", num(*x), num(*y)),
        TransformFn::Matrix(m) => format!("matrix({})", m.map(num).join(", ")),
        TransformFn::TranslateZ(z) => format!("translateZ({})", length(z)),
        TransformFn::ScaleZ(z) => format!("scaleZ({})", num(*z)),
        TransformFn::Rotate3d(x, y, z, d) => format!("rotate3d({}, {}, {}, {}deg)", num(*x), num(*y), num(*z), num(*d)),
        TransformFn::Perspective(None) => "perspective(none)".to_owned(),
        TransformFn::Perspective(Some(d)) => format!("perspective({})", length(d)),
        TransformFn::Matrix3d(m) => format!("matrix3d({})", m.map(num).join(", ")),
    };
    list.iter().map(one).collect::<Vec<_>>().join(" ")
}

/// A font family list: names with spaces quoted.
pub(crate) fn families(list: &[std::sync::Arc<str>]) -> String {
    let one = |f: &std::sync::Arc<str>| {
        if f.contains(' ') {
            format!("\"{f}\"")
        } else {
            f.to_string()
        }
    };
    list.iter().map(one).collect::<Vec<_>>().join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_read_as_css() {
        assert_eq!(num(0.0627), "0.063");
        assert_eq!(num(12.0), "12");
        assert_eq!(num(-0.0001), "0");
        assert_eq!(keyword(&crate::style::computed::Display::InlineFlex), "inline-flex");
        assert_eq!(length(&Length::Px(0.0)), "0");
        assert_eq!(length(&Length::Em(1.5)), "1.5em");
        assert_eq!(size(&Size::FitContent), "fit-content");
        let px = |v| Length::Px(v);
        assert_eq!(sides(&[px(6.0), px(14.0), px(6.0), px(14.0)], length), "6px 14px");
        assert_eq!(sides(&[px(1.0), px(2.0), px(3.0), px(2.0)], length), "1px 2px 3px");
        assert_eq!(sides(&[px(1.0), px(2.0), px(3.0), px(4.0)], length), "1px 2px 3px 4px");
        assert_eq!(sides(&[px(2.0); 4], length), "2px");
        assert_eq!(
            color(&Color::rgba(59.0 / 255.0, 108.0 / 255.0, 246.0 / 255.0, 1.0)),
            "#3b6cf6"
        );
        assert_eq!(color(&Color::rgba(0.0, 0.0, 0.0, 0.5)), "rgb(0 0 0 / 0.5)");
        assert_eq!(
            transform(&[TransformFn::Rotate(15.0), TransformFn::Scale(0.7, 0.7)]),
            "rotate(15deg) scale(0.7)"
        );
        assert_eq!(families(&["Inter".into(), "Noto Sans".into()]), "Inter, \"Noto Sans\"");
    }
}
