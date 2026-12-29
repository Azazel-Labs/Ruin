//! Forced colors ([`Preferences::forced_colors`](crate::style::media::Preferences)): the player reads everything in a few
//! colors of their own, so a page's colors give way to those, but for the system colors it chose itself. What the player
//! sees is as CSS Color Adjustment says, with one way of doing it: a declaration of another color is left out of the
//! cascade with the page's others of that property. What's under them holds: the sheet Ruin adds for this
//! ([`FORCED_CSS`](crate::style::FORCED_CSS)), or the property's initial value.

use super::cascader::Drawing;
use super::functions::Against;
use super::rollback::ScopedDecl;
use crate::style::computed::{ColorSchemes, ComputedStyle, ForcedColorAdjust, RuleList, SvgFill};
use crate::style::media::Environment;
use crate::style::media::system_colors::{Palette, SystemColor, within};
use crate::style::props::{ColorAdjustDecl, CssWide, Decl, RuleDecl};
use crate::style::sheet::Origin;
use crate::style::values::{BgImage, Color, ColorValue};
use std::sync::Arc;

/// The style that the outermost elements inherit from: all initial, with the player's text color.
pub(super) fn initial(environment: &Environment) -> ComputedStyle {
    let mut style = ComputedStyle::initial();
    if let Some(theme) = environment.forced() {
        style.color = theme.canvas_text;
    }
    style
}

/// The colors forced on `style`'s element, or `None` where its own hold.
pub(crate) fn palette(style: &ComputedStyle, environment: &Environment) -> Option<Palette> {
    environment.forced()?;
    let forced = style.color_adjust().forced_color_adjust == ForcedColorAdjust::Auto;
    forced.then(|| Against::of(style, environment).palette())
}

/// Runs `f`, which computes values that `style`'s element has, such as a registered property's in a keyframe. A system color
/// that one names is what it is on that element.
pub fn with_colors_of<R>(style: &ComputedStyle, environment: &Environment, f: impl FnOnce() -> R) -> R {
    within(Against::of(style, environment).palette(), f).0
}

/// Has an element whose colors are forced follow the player's theme, light or dark, whatever it supports.
pub(super) fn follow_theme(style: &mut ComputedStyle, environment: &Environment) {
    const BOTH: ColorSchemes = ColorSchemes(ColorSchemes::LIGHT | ColorSchemes::DARK);
    let adjust = style.color_adjust();
    if environment.forced().is_some()
        && adjust.forced_color_adjust == ForcedColorAdjust::Auto
        && adjust.color_scheme != BOTH
    {
        style.set_color_adjust(|c| c.color_scheme = BOTH);
    }
}

/// Whether a keyframe may set `d`, which named a system color or not, on an element whose colors are forced.
pub(crate) fn allows(d: &Decl, system: bool, palette: &Palette) -> bool {
    matches!(fate(d, system, palette), Fate::Keep)
}

/// What becomes of a declaration where colors are forced.
enum Fate {
    Keep,
    Drop,
    Set(Decl),
}

/// Whether `color` is one that the page may choose: a color of the theme, by its name.
fn chosen(color: &ColorValue, system: bool, palette: &Palette) -> bool {
    match color {
        ColorValue::CurrentColor => true,
        ColorValue::Color(c) => system && palette.has(*c),
    }
}

fn fate(d: &Decl, system: bool, palette: &Palette) -> Fate {
    let chosen = |c: &ColorValue| chosen(c, system, palette);
    let keep = |keep: bool| if keep { Fate::Keep } else { Fate::Drop };
    // What draws nothing without a color of its own takes the text's.
    let or_text = |c: &ColorValue, d: fn(ColorValue) -> Decl| match chosen(c) {
        true => Fate::Keep,
        false => Fate::Set(d(ColorValue::CurrentColor)),
    };
    match d {
        Decl::Logical(name, inner) => match fate(inner, system, palette) {
            Fate::Set(d) => Fate::Set(Decl::Logical(name, Box::new(d))),
            other => other,
        },
        // See-through stays so: a menu over a game doesn't cover it.
        Decl::BackgroundColor(ColorValue::Color(c)) if c.a == 0.0 => Fate::Keep,
        Decl::BackgroundColor(c) => keep(chosen(c) && *c != ColorValue::CurrentColor),
        Decl::BackgroundImage(Some(images)) if !images.iter().any(has_file) => Fate::Set(Decl::BackgroundImage(None)),
        Decl::Color(c)
        | Decl::BorderColor(_, c)
        | Decl::OutlineColor(c)
        | Decl::TextFillColor(c)
        | Decl::TextStrokeColor(c)
        | Decl::TextDecorationColor(c)
        | Decl::TextEmphasisColor(c)
        | Decl::CaretColor(c) => keep(chosen(c)),
        Decl::Wide("color", CssWide::Initial) => {
            Fate::Set(Decl::Color(ColorValue::Color(palette.get(SystemColor::CanvasText))))
        }
        Decl::Rule(RuleDecl::Color(_, colors)) => keep(all(colors, chosen)),
        Decl::ScrollbarColor(colors) => keep(colors.is_some_and(|(thumb, track)| chosen(&thumb) && chosen(&track))),
        Decl::ImageTint(Some(c)) => or_text(c, |c| Decl::ImageTint(Some(c))),
        Decl::Fill(SvgFill::Color(c)) => or_text(c, |c| Decl::Fill(SvgFill::Color(c))),
        Decl::Stroke(SvgFill::Color(c)) => or_text(c, |c| Decl::Stroke(SvgFill::Color(c))),
        Decl::StopColor(c) => or_text(c, Decl::StopColor),
        Decl::BoxShadow(shadows) | Decl::TextShadow(shadows) => keep(shadows.is_empty()),
        Decl::Accent(..) | Decl::ColorAdjust(ColorAdjustDecl::AccentColor(_)) => Fate::Drop,
        _ => Fate::Keep,
    }
}

/// Whether an image is of a file: a picture, which is kept, where a gradient is only color.
fn has_file(image: &BgImage) -> bool {
    match image {
        BgImage::Gradient(_) => false,
        BgImage::Url(_) => true,
        BgImage::Set(options) => options.iter().any(|o| has_file(&o.image)),
    }
}

fn all(colors: &RuleList<ColorValue>, chosen: impl Fn(&ColorValue) -> bool) -> bool {
    match colors {
        RuleList::One(c) => chosen(c),
        RuleList::Many(m) => {
            let repeats = m.before.iter().chain(&m.after).flat_map(|r| &r.values);
            repeats.chain(&m.auto).all(chosen)
        }
    }
}

/// The color `style`'s element would have with no colors forced on it.
fn own_color(style: &ComputedStyle) -> Color {
    style.color_adjust().forced_from.unwrap_or(style.color)
}

/// What's left to do for an element's forced colors once its declarations are applied.
pub(super) struct Forced {
    palette: Palette,
    adjust: ForcedColorAdjust,
    /// The color it would have with none forced on it.
    from: Color,
    /// How opaque the background was that its text needs another in place of.
    background: Option<f32>,
    drawing: Drawing,
    /// Whether its `fill` and its `stroke` are declared here, and so are seen to already.
    painted: [bool; 2],
}

impl Forced {
    /// Takes what gives way to the theme out of `resolved`, which are `style`'s element's declarations in order, and out
    /// of those an animation's `revert` may expose. `None` where no colors are forced.
    pub(super) fn of(
        style: &mut ComputedStyle,
        parent: &ComputedStyle,
        against: Against<'_>,
        drawing: Drawing,
        resolved: &mut Vec<ScopedDecl>,
        animation_origin: &mut Vec<ScopedDecl>,
    ) -> Option<Forced> {
        against.environment.forced()?;
        let mut forced = Forced {
            palette: against.palette(),
            adjust: style.color_adjust().forced_color_adjust,
            from: own_color(parent),
            background: None,
            drawing,
            painted: [false; 2],
        };
        match forced.adjust {
            ForcedColorAdjust::Auto => {
                forced.from = match resolved.iter().rev().find(|d| d.decl.longhand_name() == "color") {
                    Some(d) => match &d.decl {
                        Decl::Color(c) => c.resolve(forced.from),
                        Decl::Wide(_, CssWide::Initial) => Color::BLACK,
                        _ => forced.from,
                    },
                    None => forced.from,
                };
                let palette = &forced.palette;
                let background = |d: &&ScopedDecl| d.decl.longhand_name() == "background-color";
                forced.background =
                    resolved
                        .iter()
                        .rfind(background)
                        .and_then(|d| match (fate(&d.decl, d.system, palette), &d.decl) {
                            (Fate::Drop, Decl::BackgroundColor(ColorValue::Color(c))) => Some(c.a),
                            (Fate::Drop, _) => Some(1.0),
                            _ => None,
                        });
                replace(resolved, drawing, palette);
                replace(animation_origin, drawing, palette);
                forced.painted = ["fill", "stroke"].map(|name| {
                    let declared = resolved.iter().rfind(|d| d.decl.longhand_name() == name);
                    declared.is_some_and(|d| matches!(d.decl, Decl::Fill(_) | Decl::Stroke(_)))
                });
                if resolved
                    .iter()
                    .rfind(background)
                    .is_some_and(|d| d.system && matches!(d.decl, Decl::BackgroundColor(_)))
                {
                    forced.background = None;
                }
            }
            // Its text is as it would be with no colors forced on what it's in.
            ForcedColorAdjust::None => {
                style.color = forced.from;
                for d in resolved.iter_mut().chain(animation_origin) {
                    if let Decl::Wide("color", CssWide::Inherit | CssWide::Unset)
                    | Decl::Color(ColorValue::CurrentColor) = d.decl
                    {
                        d.decl = Decl::Color(ColorValue::Color(forced.from));
                    }
                }
            }
            ForcedColorAdjust::PreserveParentColor => {}
        }
        Some(forced)
    }

    pub(super) fn finish(self, style: &mut ComputedStyle, parent: &ComputedStyle) {
        let mut from = None;
        match self.adjust {
            ForcedColorAdjust::Auto => {
                if parent.color_adjust().forced_color_adjust != ForcedColorAdjust::Auto
                    && !self.palette.has(style.color)
                {
                    style.color = self.palette.get(SystemColor::CanvasText);
                    style.color_set = true;
                }
                if let Some(alpha) = self.background {
                    let mut color = self.palette.behind(style.color);
                    color.a = alpha;
                    style.background_color = ColorValue::Color(color);
                }
                if !style.box_shadow.is_empty() {
                    style.box_shadow = Arc::from([]);
                }
                if !style.text_shadow.is_empty() {
                    style.text_shadow = Arc::from([]);
                }
                self.paint(style, parent);
                from = Some(self.from).filter(|&from| from != style.color);
                // Applied again since, as any other.
                let both = ColorSchemes(ColorSchemes::LIGHT | ColorSchemes::DARK);
                if style.color_adjust().color_scheme != both {
                    style.set_color_adjust(|c| c.color_scheme = both);
                }
            }
            ForcedColorAdjust::None => style.color_set |= style.color != parent.color,
            ForcedColorAdjust::PreserveParentColor => {}
        }
        if style.color_adjust().forced_from != from {
            style.set_color_adjust(|c| c.forced_from = from);
        }
    }

    /// Has a drawing's shapes take the text's color in place of a `fill` or `stroke` that they inherit from outside it,
    /// where a page's own holds for the drawings that keep their colors.
    fn paint(&self, style: &mut ComputedStyle, parent: &ComputedStyle) {
        if self.drawing == Drawing::No {
            return;
        }
        // What an outer part of the drawing has is seen to there.
        let settled =
            self.drawing == Drawing::Inside && parent.color_adjust().forced_color_adjust == ForcedColorAdjust::Auto;
        let gives_way = |declared: bool, now: &SvgFill, outer: &SvgFill| match now {
            SvgFill::Color(ColorValue::Color(c)) if !declared && !(settled && now == outer) => {
                // A shape in the color of the page behind it wouldn't show, and black is what a shape is where no one says.
                !self.palette.has(*c) || *c == self.palette.get(SystemColor::Canvas) || *c == Color::BLACK
            }
            _ => false,
        };
        let fill = gives_way(self.painted[0], &style.svg.fill, &parent.svg.fill);
        let stroke = gives_way(self.painted[1], &style.svg.stroke, &parent.svg.stroke);
        if fill || stroke {
            let svg = Arc::make_mut(&mut style.svg);
            let text = || SvgFill::Color(ColorValue::CurrentColor);
            if fill {
                svg.fill = text();
            }
            if stroke {
                svg.stroke = text();
            }
        }
    }
}

/// Leaves out of `resolved`, declarations in order, what gives way to the colors of `palette`. Where the one that won does,
/// the page's others of that property do too: a color that lost to another isn't one the page chose.
fn replace(resolved: &mut Vec<ScopedDecl>, drawing: Drawing, palette: &Palette) {
    let mut dropped: Vec<usize> = Vec::new();
    for at in (0..resolved.len()).rev() {
        let d = &resolved[at];
        let own = |o: &ScopedDecl| o.scope.origin != Origin::UserAgent;
        let lost = |&o: &usize| own(&resolved[o]) && resolved[o].decl.longhand_name() == d.decl.longhand_name();
        if own(d) && dropped.iter().any(lost) {
            dropped.push(at);
            continue;
        }
        // Only a drawing paints with these: elsewhere they're there for the drawings inside, which may keep their colors.
        if drawing == Drawing::No && matches!(d.decl, Decl::Fill(_) | Decl::Stroke(_)) {
            continue;
        }
        match fate(&d.decl, d.system, palette) {
            Fate::Keep => {}
            Fate::Drop => dropped.push(at),
            Fate::Set(decl) => resolved[at].decl = decl,
        }
    }
    let mut at = 0;
    resolved.retain(|_| {
        at += 1;
        !dropped.contains(&(at - 1))
    });
}
