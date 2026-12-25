use super::{ColorScheme, Contrast, DisplayMode, Environment, PointerAccuracy, UpdateRate, trim};
use crate::style::token::{Tok, Token, lowercase};
use crate::style::values::{Input, Length, LengthCtx, Root};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Name {
    Width,
    Height,
    AspectRatio,
    Orientation,
    ColorScheme,
    ReducedMotion,
    Pointer,
    Hover,
    AnyPointer,
    AnyHover,
    Resolution,
    DeviceWidth,
    DeviceHeight,
    DeviceAspectRatio,
    /// Bits per color channel: 8, as Ruin draws 8-bit sRGB, or 0 on a screen without colors.
    Color,
    /// No color lookup table: 0.
    ColorIndex,
    /// Bits of gray per pixel on a screen without colors, or else 0.
    Monochrome,
    /// A bitmap screen, not a grid of characters: 0.
    Grid,
    /// The discrete features, each a keyword (see [`keywords`]).
    ColorGamut,
    DynamicRange,
    ForcedColors,
    Contrast,
    OverflowBlock,
    OverflowInline,
    Scripting,
    Update,
    DisplayMode,
    /// CSS Round Display's: whether the screen is round.
    Shape,
}

impl Name {
    /// Whether it takes `min-`/`max-` prefixes and range syntax.
    fn ranged(self) -> bool {
        matches!(
            self,
            Self::Width
                | Self::Height
                | Self::AspectRatio
                | Self::Resolution
                | Self::DeviceWidth
                | Self::DeviceHeight
                | Self::DeviceAspectRatio
                | Self::Color
                | Self::ColorIndex
                | Self::Monochrome
        )
    }
}

/// A discrete feature's keywords, in the order its [`Value::Keyword`] numbers them.
fn keywords(name: Name) -> &'static [&'static str] {
    match name {
        Name::ColorGamut => &["srgb", "p3", "rec2020"],
        Name::DynamicRange => &["standard", "high"],
        Name::ForcedColors => &["none", "active"],
        Name::Contrast => &["no-preference", "more", "less", "custom"],
        Name::OverflowBlock => &["none", "scroll", "optional-paged", "paged"],
        Name::OverflowInline => &["none", "scroll"],
        Name::Scripting => &["none", "initial-only", "enabled"],
        Name::Update => &["none", "slow", "fast"],
        Name::Shape => &["rect", "round"],
        Name::DisplayMode => &[
            "browser",
            "minimal-ui",
            "standalone",
            "fullscreen",
            "picture-in-picture",
            "window-controls-overlay",
        ],
        _ => &[],
    }
}

/// Whether a discrete feature has keyword `k` (see [`keywords`]) in `environment`. Ruin draws an sRGB screen that
/// scrolls and is driven by its application's code.
fn has_keyword(name: Name, k: u8, environment: &Environment) -> bool {
    let p = &environment.preferences;
    match name {
        Name::ColorGamut => k == 0 && environment.screen.monochrome == 0,
        // A screen that shows more shows the standard range too.
        Name::DynamicRange => k == 0 || environment.screen.high_dynamic_range,
        Name::ForcedColors => (k == 1) == p.forced_colors,
        Name::Contrast => {
            k == match p.contrast {
                Contrast::NoPreference => 0,
                Contrast::More => 1,
                Contrast::Less => 2,
                Contrast::Custom => 3,
            }
        }
        Name::OverflowBlock | Name::OverflowInline => k == 1,
        Name::Scripting => k == 2,
        Name::Update => {
            k == match environment.screen.update {
                UpdateRate::None => 0,
                UpdateRate::Slow => 1,
                UpdateRate::Fast => 2,
            }
        }
        Name::Shape => (k == 1) == environment.screen.round,
        Name::DisplayMode => {
            k == match environment.screen.display_mode {
                DisplayMode::Browser => 0,
                DisplayMode::MinimalUi => 1,
                DisplayMode::Standalone => 2,
                DisplayMode::Fullscreen => 3,
                DisplayMode::PictureInPicture => 4,
                DisplayMode::WindowControlsOverlay => 5,
            }
        }
        _ => false,
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Compare {
    Less,
    LessEqual,
    Equal,
    GreaterEqual,
    Greater,
}
impl Compare {
    fn reverse(self) -> Self {
        match self {
            Self::Less => Self::Greater,
            Self::LessEqual => Self::GreaterEqual,
            Self::Equal => Self::Equal,
            Self::GreaterEqual => Self::LessEqual,
            Self::Greater => Self::Less,
        }
    }
    fn test(self, a: f64, b: f64) -> bool {
        match self {
            Self::Less => a < b,
            Self::LessEqual => a <= b,
            Self::Equal => a == b,
            Self::GreaterEqual => a >= b,
            Self::Greater => a > b,
        }
    }
    fn direction(self) -> i8 {
        match self {
            Self::Less | Self::LessEqual => -1,
            Self::Equal => 0,
            Self::Greater | Self::GreaterEqual => 1,
        }
    }
}
#[derive(Clone, Copy, Debug)]
enum Value {
    Length(Length),
    Ratio(f32, f32),
    Landscape(bool),
    ColorScheme(ColorScheme),
    ReducedMotion(bool),
    Pointer(PointerAccuracy),
    Hover(bool),
    Resolution(f32),
    Integer(i32),
    Keyword(u8),
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Feature {
    name: Name,
    comparisons: [Option<(Compare, Value)>; 2],
}

impl Feature {
    /// A feature in parentheses: a media feature, or for a `container` query a size feature, where `inline-size`
    /// and `block-size` are `width` and `height` (every box is horizontal).
    pub fn parse(toks: &[Token<'_>], container: bool) -> Option<Self> {
        let feature_name = |raw: &str| feature_name(raw, container);
        let toks = trim(toks);
        if let [t] = toks
            && let Tok::Ident(name) = t.tok
        {
            let (name, prefix) = feature_name(name)?;
            return prefix.is_none().then_some(Self {
                name,
                comparisons: [None, None],
            });
        }
        if let Some(colon) = toks.iter().position(|t| t.tok == Tok::Colon) {
            let [t] = trim(&toks[..colon]) else { return None };
            let Tok::Ident(raw) = t.tok else { return None };
            let (name, prefix) = feature_name(raw)?;
            return Some(Self {
                name,
                comparisons: [
                    Some((prefix.unwrap_or(Compare::Equal), value(name, &toks[colon + 1..])?)),
                    None,
                ],
            });
        }
        // Comparisons only at the feature's top level; calc() operators belong to its value.
        let ends = crate::style::sheet::components::ends(toks)?;
        let mut operators = Vec::new();
        let mut i = 0;
        while i < toks.len() {
            if let Tok::Delim(op @ ('<' | '>' | '=')) = toks[i].tok {
                let eq = op != '=' && toks.get(i + 1).is_some_and(|t| t.tok == Tok::Delim('='));
                let comparison = match (op, eq) {
                    ('<', false) => Compare::Less,
                    ('<', true) => Compare::LessEqual,
                    ('>', false) => Compare::Greater,
                    ('>', true) => Compare::GreaterEqual,
                    _ => Compare::Equal,
                };
                operators.push((i, i + 1 + usize::from(eq), comparison));
                i += 1 + usize::from(eq);
            } else {
                i = ends[i] + 1;
            }
        }
        let name = |part: &[Token<'_>]| {
            let [t] = trim(part) else { return None };
            let Tok::Ident(raw) = t.tok else { return None };
            let (name, prefix) = feature_name(raw)?;
            (prefix.is_none() && name.ranged()).then_some(name)
        };
        match *operators.as_slice() {
            [(a, b, op)] => {
                if let Some(name) = name(&toks[..a]) {
                    Some(Self {
                        name,
                        comparisons: [Some((op, value(name, &toks[b..])?)), None],
                    })
                } else {
                    let name = name(&toks[b..])?;
                    Some(Self {
                        name,
                        comparisons: [Some((op.reverse(), value(name, &toks[..a])?)), None],
                    })
                }
            }
            [(a, b, op), (c, d, op2)] if op.direction() != 0 && op.direction() == op2.direction() => {
                let name = name(&toks[b..c])?;
                Some(Self {
                    name,
                    comparisons: [
                        Some((op.reverse(), value(name, &toks[..a])?)),
                        Some((op2, value(name, &toks[d..])?)),
                    ],
                })
            }
            _ => None,
        }
    }

    /// Whether it reads the block axis.
    pub fn reads_block(self) -> bool {
        matches!(self.name, Name::Height | Name::AspectRatio | Name::Orientation)
    }

    pub fn matches(self, environment: Environment) -> bool {
        let viewport = environment.viewport;
        let (w, h) = viewport;
        let (sw, sh) = environment.screen.size.unwrap_or(viewport);
        if self.comparisons.iter().all(Option::is_none) {
            return match self.name {
                Name::Width | Name::AspectRatio => w > 0.0,
                Name::Height => h > 0.0,
                Name::DeviceWidth | Name::DeviceAspectRatio => sw > 0.0,
                Name::DeviceHeight => sh > 0.0,
                Name::Color | Name::ColorGamut => environment.screen.monochrome == 0,
                Name::Monochrome => environment.screen.monochrome > 0,
                Name::ColorIndex => false,
                Name::Grid => environment.screen.grid,
                Name::ForcedColors => environment.preferences.forced_colors,
                Name::Contrast => environment.preferences.contrast != Contrast::NoPreference,
                Name::DynamicRange
                | Name::OverflowBlock
                | Name::OverflowInline
                | Name::Scripting
                | Name::Shape
                | Name::DisplayMode => true,
                Name::Update => environment.screen.update != UpdateRate::None,
                Name::Orientation | Name::ColorScheme => true,
                Name::ReducedMotion => environment.preferences.reduced_motion,
                Name::Pointer => environment.input.pointer != PointerAccuracy::None,
                Name::Hover => environment.input.hover,
                Name::AnyPointer => environment.input.any_coarse || environment.input.any_fine,
                Name::AnyHover => environment.input.any_hover,
                Name::Resolution => environment.resolution.value() > 0.0,
            };
        }
        let root = Root::default();
        let ctx = LengthCtx {
            font_size: root.font_size,
            root_font_size: root.font_size,
            line_height: root.line_height,
            root_line_height: root.line_height,
            viewport,
            container: viewport,
            units: root.units,
            root_units: root.units,
        };
        let (side, ratio) = match self.name {
            Name::Width => (w, (w, h)),
            Name::Height => (h, (w, h)),
            Name::DeviceWidth => (sw, (sw, sh)),
            Name::DeviceHeight => (sh, (sw, sh)),
            Name::DeviceAspectRatio => (0.0, (sw, sh)),
            _ => (0.0, (w, h)),
        };
        self.comparisons.into_iter().flatten().all(|(op, value)| match value {
            Value::Length(length) => length
                .to_px(&ctx)
                .is_some_and(|v| op.test(f64::from(side), f64::from(v))),
            Value::Ratio(a, b) => op.test(f64::from(ratio.0) / f64::from(ratio.1), f64::from(a) / f64::from(b)),
            Value::Integer(n) => {
                let own = match self.name {
                    Name::Color if environment.screen.monochrome == 0 => 8,
                    Name::Monochrome => environment.screen.monochrome,
                    Name::Grid => u8::from(environment.screen.grid),
                    _ => 0,
                };
                op.test(f64::from(own), f64::from(n))
            }
            Value::Keyword(k) => has_keyword(self.name, k, &environment),
            Value::Landscape(landscape) => (w > h) == landscape,
            Value::ColorScheme(scheme) => environment.preferences.color_scheme == scheme,
            Value::ReducedMotion(reduce) => environment.preferences.reduced_motion == reduce,
            Value::Pointer(pointer) => {
                if self.name == Name::Pointer {
                    environment.input.pointer == pointer
                } else {
                    match pointer {
                        PointerAccuracy::None => !environment.input.any_coarse && !environment.input.any_fine,
                        PointerAccuracy::Coarse => environment.input.any_coarse,
                        PointerAccuracy::Fine => environment.input.any_fine,
                    }
                }
            }
            Value::Hover(hover) => {
                (if self.name == Name::Hover {
                    environment.input.hover
                } else {
                    environment.input.any_hover
                }) == hover
            }
            Value::Resolution(dppx) => op.test(f64::from(environment.resolution.value()), f64::from(dppx)),
        })
    }
}

fn feature_name(raw: &str, container: bool) -> Option<(Name, Option<Compare>)> {
    let lower = lowercase(raw);
    let (name, prefix) = if let Some(n) = lower.strip_prefix("min-") {
        (n, Some(Compare::GreaterEqual))
    } else if let Some(n) = lower.strip_prefix("max-") {
        (n, Some(Compare::LessEqual))
    } else {
        (lower.as_str(), None)
    };
    let name = match name {
        "inline-size" if container => Name::Width,
        "block-size" if container => Name::Height,
        "width" => Name::Width,
        "height" => Name::Height,
        "aspect-ratio" => Name::AspectRatio,
        "orientation" if prefix.is_none() => Name::Orientation,
        _ if container => return None,
        "resolution" => Name::Resolution,
        "pointer" if prefix.is_none() => Name::Pointer,
        "hover" if prefix.is_none() => Name::Hover,
        "any-pointer" if prefix.is_none() => Name::AnyPointer,
        "any-hover" if prefix.is_none() => Name::AnyHover,
        "prefers-color-scheme" if prefix.is_none() => Name::ColorScheme,
        "prefers-reduced-motion" if prefix.is_none() => Name::ReducedMotion,
        "device-width" => Name::DeviceWidth,
        "device-height" => Name::DeviceHeight,
        "device-aspect-ratio" => Name::DeviceAspectRatio,
        "color" => Name::Color,
        "color-index" => Name::ColorIndex,
        "monochrome" => Name::Monochrome,
        "grid" if prefix.is_none() => Name::Grid,
        "color-gamut" if prefix.is_none() => Name::ColorGamut,
        "dynamic-range" if prefix.is_none() => Name::DynamicRange,
        "forced-colors" if prefix.is_none() => Name::ForcedColors,
        "prefers-contrast" if prefix.is_none() => Name::Contrast,
        "overflow-block" if prefix.is_none() => Name::OverflowBlock,
        "overflow-inline" if prefix.is_none() => Name::OverflowInline,
        "scripting" if prefix.is_none() => Name::Scripting,
        "update" if prefix.is_none() => Name::Update,
        "display-mode" if prefix.is_none() => Name::DisplayMode,
        "shape" if prefix.is_none() => Name::Shape,
        _ => return None,
    };
    Some((name, prefix))
}

fn value(name: Name, toks: &[Token<'_>]) -> Option<Value> {
    let mut input = Input::new(toks);
    let value = match name {
        Name::Width | Name::Height | Name::DeviceWidth | Name::DeviceHeight => {
            Value::Length(input.length_no_percent()?)
        }
        Name::Color | Name::ColorIndex | Name::Monochrome => Value::Integer(input.integer()?),
        Name::Grid => Value::Integer(input.integer().filter(|n| matches!(n, 0 | 1))?),
        Name::ColorGamut
        | Name::DynamicRange
        | Name::ForcedColors
        | Name::Contrast
        | Name::OverflowBlock
        | Name::OverflowInline
        | Name::Scripting
        | Name::Update
        | Name::Shape
        | Name::DisplayMode => {
            let word = lowercase(input.ident()?);
            Value::Keyword(keywords(name).iter().position(|k| word == *k)? as u8)
        }
        Name::Resolution => Value::Resolution(super::resolution::parse(&mut input)?),
        Name::Pointer | Name::AnyPointer => Value::Pointer(match lowercase(input.ident()?).as_str() {
            "none" => PointerAccuracy::None,
            "coarse" => PointerAccuracy::Coarse,
            "fine" => PointerAccuracy::Fine,
            _ => return None,
        }),
        Name::Hover | Name::AnyHover => Value::Hover(match lowercase(input.ident()?).as_str() {
            "none" => false,
            "hover" => true,
            _ => return None,
        }),
        Name::AspectRatio | Name::DeviceAspectRatio => {
            let a = input.number()?;
            let b = if input.eat(Tok::Delim('/')) {
                input.number()?
            } else {
                1.0
            };
            if a < 0.0 || b < 0.0 {
                return None;
            }
            Value::Ratio(a, b)
        }
        Name::ColorScheme => Value::ColorScheme(match lowercase(input.ident()?).as_str() {
            "light" => ColorScheme::Light,
            "dark" => ColorScheme::Dark,
            _ => return None,
        }),
        Name::ReducedMotion => Value::ReducedMotion(match lowercase(input.ident()?).as_str() {
            "no-preference" => false,
            "reduce" => true,
            _ => return None,
        }),
        Name::Orientation => Value::Landscape(match lowercase(input.ident()?).as_str() {
            "portrait" => false,
            "landscape" => true,
            _ => return None,
        }),
    };
    input.at_end().then_some(value)
}

crate::style::compiled::wire::wire! {
    struct Feature { name, comparisons }
    enum Name {
        Width, Height, AspectRatio, Orientation, ColorScheme, ReducedMotion, Pointer, Hover, AnyPointer, AnyHover,
        Resolution, DeviceWidth, DeviceHeight, DeviceAspectRatio, Color, ColorIndex, Monochrome, Grid, ColorGamut,
        DynamicRange, ForcedColors, Contrast, OverflowBlock, OverflowInline, Scripting, Update, DisplayMode, Shape
    }
    enum Compare { Less, LessEqual, Equal, GreaterEqual, Greater }
    enum Value {
        Length(a), Ratio(a, b), Landscape(a), ColorScheme(a), ReducedMotion(a), Pointer(a), Hover(a), Resolution(a),
        Integer(a), Keyword(a)
    }
}
