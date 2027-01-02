//! `color-scheme`, `accent-color`, `print-color-adjust` and `forced-color-adjust`, and the user agent sheet's
//! accent colors: its controls' `background-color` and `border-color` written `-ruin-accent-color` (the
//! element's accent) or `-ruin-accent-contrast` (black or white, whichever stands out on it). Only the user
//! agent sheet can write those.

use super::*;
use std::cell::Cell;

thread_local! {
    static USER_AGENT: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f` (parsing the user agent sheet) with its own values allowed.
pub(crate) fn user_agent<R>(f: impl FnOnce() -> R) -> R {
    let was = USER_AGENT.with(|u| u.replace(true));
    let r = f();
    USER_AGENT.with(|u| u.set(was));
    r
}

/// Whether it's the user agent sheet that's being parsed.
pub(super) fn in_user_agent() -> bool {
    USER_AGENT.with(Cell::get)
}

/// One of the four properties' values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ColorAdjustDecl {
    ColorScheme(ColorSchemes),
    /// `None` for `auto`.
    AccentColor(Option<ColorValue>),
    /// `exact` (else `economy`).
    PrintColorAdjust(bool),
    ForcedColorAdjust(ForcedColorAdjust),
}

impl ColorAdjustDecl {
    pub fn name(&self) -> &'static str {
        match self {
            Self::ColorScheme(_) => "color-scheme",
            Self::AccentColor(_) => "accent-color",
            Self::PrintColorAdjust(_) => "print-color-adjust",
            Self::ForcedColorAdjust(_) => "forced-color-adjust",
        }
    }

    pub(super) fn apply(&self, s: &mut ComputedStyle) {
        match *self {
            Self::ColorScheme(v) => s.set_color_adjust(|c| c.color_scheme = v),
            Self::AccentColor(v) => s.set_color_adjust(|c| c.accent_color = v),
            Self::PrintColorAdjust(v) => s.set_color_adjust(|c| c.print_exact = v),
            Self::ForcedColorAdjust(v) => s.set_color_adjust(|c| c.forced_color_adjust = v),
        }
    }
}

/// Where the user agent sheet puts an accent color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccentTarget {
    BackgroundColor,
    /// A side's border color, in top, right, bottom, left order.
    BorderColor(usize),
}

impl AccentTarget {
    pub fn name(self) -> &'static str {
        match self {
            Self::BackgroundColor => "background-color",
            Self::BorderColor(0) => "border-top-color",
            Self::BorderColor(1) => "border-right-color",
            Self::BorderColor(2) => "border-bottom-color",
            Self::BorderColor(_) => "border-left-color",
        }
    }
}

/// Applies the user agent's accent color `contrast` or not to `target` (see the module's notes).
pub(super) fn apply_accent(s: &mut ComputedStyle, target: AccentTarget, contrast: bool) {
    let accent = s.accent();
    let value = if contrast {
        ColorValue::Color(contrast_color(accent.resolve(s.color)))
    } else {
        accent
    };
    match target {
        AccentTarget::BackgroundColor => s.background_color = value,
        AccentTarget::BorderColor(i) => s.border_color[i] = value,
    }
}

/// Parses one of the four properties, or a user agent accent color, into `out`. `Ok(false)` when `name` is none
/// of them.
pub(super) fn parse(name: &str, i: &mut Input<'_, '_>, out: &mut Vec<Decl>) -> Result<bool, Option<DeclError>> {
    let decl = match name {
        "color-scheme" => ColorAdjustDecl::ColorScheme(color_scheme(i).ok_or(None)?),
        "accent-color" => ColorAdjustDecl::AccentColor(match i.eat_ident("auto") {
            true => None,
            false => Some(i.color().ok_or(None)?),
        }),
        "print-color-adjust" => ColorAdjustDecl::PrintColorAdjust(match i.ident().map(lowercase).as_deref() {
            Some("economy") => false,
            Some("exact") => true,
            _ => return Err(None),
        }),
        "forced-color-adjust" => ColorAdjustDecl::ForcedColorAdjust(match i.ident().map(lowercase).as_deref() {
            Some("auto") => ForcedColorAdjust::Auto,
            Some("none") => ForcedColorAdjust::None,
            Some("preserve-parent-color") => ForcedColorAdjust::PreserveParentColor,
            _ => return Err(None),
        }),
        "background-color" | "border-color" if in_user_agent() => {
            let contrast = if i.eat_ident("-ruin-accent-color") {
                false
            } else if i.eat_ident("-ruin-accent-contrast") {
                true
            } else {
                return Ok(false);
            };
            if name == "background-color" {
                out.push(Decl::Accent(AccentTarget::BackgroundColor, contrast));
            } else {
                out.extend((0..4).map(|side| Decl::Accent(AccentTarget::BorderColor(side), contrast)));
            }
            return Ok(true);
        }
        _ => return Ok(false),
    };
    out.push(Decl::ColorAdjust(decl));
    Ok(true)
}

/// `normal | [light | dark | <custom-ident>]+ && only?`.
fn color_scheme(i: &mut Input<'_, '_>) -> Option<ColorSchemes> {
    if i.eat_ident("normal") {
        return Some(ColorSchemes::default());
    }
    let mut words = Vec::new();
    while let Some(word) = i.ident() {
        words.push(lowercase(word));
    }
    let only = words.iter().position(|w| w == "only");
    if only.is_some_and(|k| k != 0 && k != words.len() - 1) {
        return None;
    }
    let mut bits = if only.is_some() { ColorSchemes::ONLY } else { 0 };
    let mut names = 0;
    for w in words.iter().filter(|w| *w != "only") {
        match w.as_str() {
            "light" => bits |= ColorSchemes::LIGHT,
            "dark" => bits |= ColorSchemes::DARK,
            "normal" | "none" | "default" | "inherit" | "initial" | "unset" | "revert" | "revert-layer"
            | "revert-rule" => return None,
            _ => {}
        }
        names += 1;
    }
    (names > 0 && words.len() - names <= 1).then_some(ColorSchemes(bits))
}
