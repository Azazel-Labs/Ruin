//! CSS's system colors (`Canvas`, `ButtonText`, `Highlight`...): what each is in a light and in a dark color scheme, and
//! in the theme of a player who has forced colors on, such as Windows' contrast themes.
//!
//! A value parser finds one wherever it reads a color, so what it stands for is kept beside the parser while it runs
//! ([`within`]) rather than passed through every value. A declaration that names one is kept as it's written, and read
//! again for each element ([`asked`] tells which do).

use super::{ColorScheme, Contrast, Environment, SystemAccent};
use crate::style::token::lowercase;
use crate::style::values::{Color, contrast_color};
use std::cell::Cell;

/// The colors a player reads everything in, with forced colors on (`forced-colors: active`): a contrast theme of
/// Windows, or the like of another system. The other system colors follow from these: `Field` is the canvas, a visited
/// link is a link, and a button's border has its text's color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContrastTheme {
    /// `Canvas`: what's behind the page.
    pub canvas: Color,
    /// `CanvasText`: text on it.
    pub canvas_text: Color,
    /// `LinkText`.
    pub link_text: Color,
    /// `GrayText`: what's disabled.
    pub gray_text: Color,
    /// `Highlight`: what's behind selected text, or the option picked.
    pub highlight: Color,
    /// `HighlightText`: text on it.
    pub highlight_text: Color,
    /// `ButtonFace`.
    pub button_face: Color,
    /// `ButtonText`: text on it, and the border around it.
    pub button_text: Color,
}

impl ContrastTheme {
    /// Black on white, for a host that knows forced colors are on, and not which.
    pub const LIGHT: ContrastTheme = ContrastTheme {
        canvas: Color::WHITE,
        canvas_text: Color::BLACK,
        link_text: hex(0x00009f),
        gray_text: hex(0x600000),
        highlight: hex(0x37006e),
        highlight_text: Color::WHITE,
        button_face: Color::WHITE,
        button_text: Color::BLACK,
    };

    /// White on black, for one whose player prefers dark.
    pub const DARK: ContrastTheme = ContrastTheme {
        canvas: Color::BLACK,
        canvas_text: Color::WHITE,
        link_text: hex(0xffff00),
        gray_text: hex(0x3ff23f),
        highlight: hex(0x1aebff),
        highlight_text: Color::BLACK,
        button_face: Color::BLACK,
        button_text: Color::WHITE,
    };

    /// What `prefers-contrast` says of it, as CSS tells one: more where text and what's behind it are 7 to 1 or further
    /// apart, less where they're under 4.5 to 1, and otherwise a palette of the user's own.
    pub fn contrast(&self) -> Contrast {
        let (a, b) = (luminance(self.canvas), luminance(self.canvas_text));
        match (a.max(b) + 0.05) / (a.min(b) + 0.05) {
            ratio if ratio >= 7.0 => Contrast::More,
            ratio if ratio < 4.5 => Contrast::Less,
            _ => Contrast::Custom,
        }
    }

    /// Whether it's a dark or a light one, by its canvas: `None` between the two.
    pub(crate) fn scheme(&self) -> Option<ColorScheme> {
        let lightness = lightness(self.canvas);
        match lightness {
            l if l < 33.0 => Some(ColorScheme::Dark),
            l if l > 67.0 => Some(ColorScheme::Light),
            _ => None,
        }
    }
}

const fn hex(rgb: u32) -> Color {
    Color::rgba(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
        1.0,
    )
}

/// Relative luminance, 0 to 1.
fn luminance(c: Color) -> f32 {
    let linear = |v: f32| match v {
        v if v <= 0.04045 => v / 12.92,
        v => ((v + 0.055) / 1.055).powf(2.4),
    };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

/// CIE lightness, 0 to 100.
fn lightness(c: Color) -> f32 {
    match luminance(c) {
        y if y <= 216.0 / 24389.0 => y * 24389.0 / 27.0,
        y => 116.0 * y.cbrt() - 16.0,
    }
}

/// A `<system-color>`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SystemColor {
    AccentColor,
    AccentColorText,
    ActiveText,
    ButtonBorder,
    ButtonFace,
    ButtonText,
    Canvas,
    CanvasText,
    Field,
    FieldText,
    GrayText,
    Highlight,
    HighlightText,
    LinkText,
    Mark,
    MarkText,
    SelectedItem,
    SelectedItemText,
    VisitedText,
}

use SystemColor as S;

/// Every one with its name, in alphabetical order.
pub(crate) const SYSTEM_COLORS: [(&str, SystemColor); 19] = [
    ("AccentColor", S::AccentColor),
    ("AccentColorText", S::AccentColorText),
    ("ActiveText", S::ActiveText),
    ("ButtonBorder", S::ButtonBorder),
    ("ButtonFace", S::ButtonFace),
    ("ButtonText", S::ButtonText),
    ("Canvas", S::Canvas),
    ("CanvasText", S::CanvasText),
    ("Field", S::Field),
    ("FieldText", S::FieldText),
    ("GrayText", S::GrayText),
    ("Highlight", S::Highlight),
    ("HighlightText", S::HighlightText),
    ("LinkText", S::LinkText),
    ("Mark", S::Mark),
    ("MarkText", S::MarkText),
    ("SelectedItem", S::SelectedItem),
    ("SelectedItemText", S::SelectedItemText),
    ("VisitedText", S::VisitedText),
];

impl SystemColor {
    /// The one called `name`, in any case, or by a name CSS Color deprecates.
    pub(crate) fn named(name: &str) -> Option<SystemColor> {
        if let Some((_, color)) = SYSTEM_COLORS.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
            return Some(*color);
        }
        Some(match lowercase(name).as_str() {
            "activeborder" | "inactiveborder" | "threeddarkshadow" | "threedhighlight" | "threedlightshadow"
            | "threedshadow" | "windowframe" => S::ButtonBorder,
            "activecaption" | "appworkspace" | "background" | "inactivecaption" | "infobackground" | "menu"
            | "scrollbar" | "window" => S::Canvas,
            "buttonhighlight" | "buttonshadow" | "threedface" => S::ButtonFace,
            "captiontext" | "infotext" | "menutext" | "windowtext" => S::CanvasText,
            "inactivecaptiontext" => S::GrayText,
            _ => return None,
        })
    }
}

/// What the system colors are for one element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    /// The player's theme, with forced colors on. An element's color scheme is nothing to it.
    pub(crate) forced: Option<ContrastTheme>,
    /// Whether the element's used color scheme is dark.
    pub(crate) dark: bool,
    pub(crate) accent: SystemAccent,
}

impl Palette {
    /// What a color is where nothing says otherwise, to find out whether a value is right.
    pub(crate) const PLAIN: Palette = Palette {
        forced: None,
        dark: false,
        accent: SystemAccent::OWN,
    };

    pub(crate) fn get(&self, color: SystemColor) -> Color {
        match (color, &self.forced) {
            (S::Mark, _) => hex(0xffff00),
            (S::MarkText, _) => Color::BLACK,
            (S::Canvas | S::Field, Some(t)) => t.canvas,
            (S::CanvasText | S::FieldText, Some(t)) => t.canvas_text,
            (S::LinkText | S::VisitedText | S::ActiveText, Some(t)) => t.link_text,
            (S::GrayText, Some(t)) => t.gray_text,
            (S::Highlight | S::SelectedItem, Some(t)) => t.highlight,
            (S::HighlightText | S::SelectedItemText, Some(t)) => t.highlight_text,
            (S::ButtonFace | S::AccentColor, Some(t)) => t.button_face,
            (S::ButtonText | S::ButtonBorder | S::AccentColorText, Some(t)) => t.button_text,
            (S::AccentColor | S::SelectedItem, None) => match self.dark {
                true => self.accent.dark,
                false => self.accent.light,
            },
            (S::AccentColorText | S::SelectedItemText, None) => contrast_color(self.get(S::AccentColor)),
            (color, None) => hex(match (color, self.dark) {
                (S::Canvas, false) => 0xffffff,
                (S::Canvas, true) => 0x121212,
                (S::Field, false) => 0xffffff,
                (S::Field, true) => 0x3b3b3b,
                (S::LinkText, false) => 0x0000ee,
                (S::LinkText, true) => 0x9e9eff,
                (S::VisitedText, false) => 0x551a8b,
                (S::VisitedText, true) => 0xd0adf0,
                (S::ActiveText, false) => 0xff0000,
                (S::ActiveText, true) => 0xff9e9e,
                (S::ButtonFace, false) => 0xefefef,
                (S::ButtonFace, true) => 0x6b6b6b,
                (S::ButtonBorder, _) => 0x767676,
                (S::GrayText, _) => 0x808080,
                (S::Highlight, false) => 0xb5d5ff,
                (S::Highlight, true) => 0x3f638b,
                // The text on each.
                (_, false) => 0x000000,
                (_, true) => 0xffffff,
            }),
        }
    }

    /// Whether `color` is one of them: with forced colors on, those are the colors a page may choose.
    pub(crate) fn has(&self, color: Color) -> bool {
        SYSTEM_COLORS.iter().any(|&(_, c)| self.get(c) == color)
    }

    /// What goes behind text in `color`, where the theme has that text on something of its own.
    pub(crate) fn behind(&self, color: Color) -> Color {
        let pairs = [
            (S::CanvasText, S::Canvas),
            (S::ButtonText, S::ButtonFace),
            (S::HighlightText, S::Highlight),
        ];
        let pair = pairs.iter().find(|(text, _)| self.get(*text) == color);
        self.get(pair.map_or(S::Canvas, |(_, behind)| *behind))
    }
}

impl Environment {
    /// The colors forced on the page: the theme the host gave, or black and white in the order the player prefers.
    pub(crate) fn forced(&self) -> Option<ContrastTheme> {
        self.preferences.forced_colors.then(|| match self.theme {
            Some(theme) => theme,
            None if self.preferences.color_scheme == ColorScheme::Dark => ContrastTheme::DARK,
            None => ContrastTheme::LIGHT,
        })
    }

    /// The color scheme the page is to follow: a forced theme's own, or the preferred one.
    pub fn color_scheme(&self) -> ColorScheme {
        let theme = self.theme.filter(|_| self.preferences.forced_colors);
        theme.and_then(|t| t.scheme()).unwrap_or(self.preferences.color_scheme)
    }

    /// The system colors in this environment, of an element whose used color scheme is dark or not.
    pub(crate) fn palette(&self, dark: bool) -> Palette {
        Palette {
            forced: self.forced(),
            dark,
            accent: self.accent,
        }
    }
}

thread_local! {
    static PALETTE: Cell<Palette> = const { Cell::new(Palette::PLAIN) };
    /// Whether a value being read has named one.
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Runs `f`, which reads values, and tells whether one of them named a system color.
pub(crate) fn asked<R>(f: impl FnOnce() -> R) -> (R, bool) {
    let was = ASKED.replace(false);
    let r = f();
    (r, ASKED.replace(was))
}

/// [`asked`], with the system colors being `palette`'s.
pub(crate) fn within<R>(palette: Palette, f: impl FnOnce() -> R) -> (R, bool) {
    let was = PALETTE.replace(palette);
    let r = asked(f);
    PALETTE.set(was);
    r
}

/// The system color called `name`, for the value parser that came to it.
pub(crate) fn read(name: &str) -> Option<Color> {
    let color = SystemColor::named(name)?;
    ASKED.set(true);
    Some(PALETTE.get().get(color))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_in_any_case_and_by_what_it_used_to_be_called() {
        assert_eq!(SystemColor::named("cAnVaS"), Some(S::Canvas));
        assert_eq!(SystemColor::named("WindowText"), Some(S::CanvasText));
        assert_eq!(SystemColor::named("ThreeDFace"), Some(S::ButtonFace));
        assert_eq!(SystemColor::named("canvass"), None);
        assert!(SYSTEM_COLORS.is_sorted_by_key(|(name, _)| *name));
    }

    /// Text reads on what the palette has behind it, in every theme Ruin has of its own.
    #[test]
    fn text_stands_out_on_what_is_behind_it() {
        let contrast = |a: Color, b: Color| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for theme in [None, Some(ContrastTheme::LIGHT), Some(ContrastTheme::DARK)] {
            for dark in [false, true] {
                let p = Palette {
                    forced: theme,
                    dark,
                    ..Palette::PLAIN
                };
                let least = if theme.is_some() { 7.0 } else { 3.9 };
                for (text, behind) in [
                    (S::CanvasText, S::Canvas),
                    (S::LinkText, S::Canvas),
                    (S::VisitedText, S::Canvas),
                    (S::ButtonText, S::ButtonFace),
                    (S::FieldText, S::Field),
                    (S::HighlightText, S::Highlight),
                    (S::SelectedItemText, S::SelectedItem),
                    (S::AccentColorText, S::AccentColor),
                    (S::MarkText, S::Mark),
                ] {
                    let c = contrast(p.get(text), p.get(behind));
                    assert!(c >= least, "{text:?} on {behind:?}: {c} ({theme:?}, dark: {dark})");
                }
            }
        }
    }

    #[test]
    fn a_theme_is_dark_or_light_by_its_canvas() {
        let mut e = Environment::default();
        e.preferences.color_scheme = ColorScheme::Dark;
        e.theme = Some(ContrastTheme::LIGHT);
        assert_eq!(
            e.color_scheme(),
            ColorScheme::Dark,
            "a theme that isn't on changes nothing"
        );
        assert_eq!(e.forced(), None);
        e.preferences.forced_colors = true;
        assert_eq!(e.color_scheme(), ColorScheme::Light);
        e.theme = None;
        assert_eq!(
            (e.color_scheme(), e.forced()),
            (ColorScheme::Dark, Some(ContrastTheme::DARK))
        );
        e.theme = Some(ContrastTheme {
            canvas: hex(0x777777),
            ..ContrastTheme::LIGHT
        });
        assert_eq!(
            e.color_scheme(),
            ColorScheme::Dark,
            "one between goes by what's preferred"
        );
    }
}
