//! What a scene node looks like: its properties, set in layers ([`Style`]). They're named as CSS names them and
//! their values written as CSS writes them, read by the style sheets' own parsers, so a style sheet can set
//! them one day without anything changing here.

use std::fmt;
use std::sync::Arc;

use super::super::css::token::{Tok, tokenize};
use super::super::css::values::{ColorValue, Input};

use super::super::{Color, Length, LineCap, LineJoin, Px, View, World};

/// A color a fill or a stroke takes: none, a color, or a custom property of the page the scene is drawn in, as
/// `var(--accent)` or `var(--accent, gold)` reads it, resolved when the scene is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    None,
    Color(Color),
    Var { name: Arc<str>, fallback: Option<Color> },
}

/// One layer of a node's properties: each is set or left to the layers under it (the scene says in what
/// order they're stacked). A fill, a stroke and the stroke's look, how see-through it is, whether it's drawn
/// and whether a click picks it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    /// `fill`: what solids, discs, closed polylines and text are filled with.
    pub fill: Option<Paint>,
    /// `stroke`: what lines and outlines are drawn with.
    pub stroke: Option<Paint>,
    /// `stroke-width`.
    pub stroke_width: Option<Length>,
    /// `stroke-dasharray`: a dash and a gap, or `Some(None)` for a solid line.
    pub stroke_dasharray: Option<Option<[Length; 2]>>,
    /// `stroke-linecap` and `stroke-linejoin`.
    pub stroke_linecap: Option<LineCap>,
    pub stroke_linejoin: Option<LineJoin>,
    /// `hidden-line-opacity`: the share of its alpha a line keeps where it passes behind a solid.
    pub hidden_line_opacity: Option<f32>,
    /// `opacity`: a share of alpha, multiplied down the tree as a group's is.
    pub opacity: Option<f32>,
    /// `visibility`: whether it's drawn, inherited by what it holds.
    pub visible: Option<bool>,
    /// `pointer-events`: whether a click picks it, inherited by what it holds.
    pub pickable: Option<bool>,
}

/// Why [`Style::set`] refused a property.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StyleError {
    /// No property has that name.
    Unknown(String),
    /// The property doesn't take that value.
    Invalid { property: &'static str, value: String },
    /// The node was removed from its scene, or the material isn't there.
    Gone,
}

impl fmt::Display for StyleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StyleError::Unknown(name) => write!(f, "`{name}` isn't a property of 3D scene nodes"),
            StyleError::Invalid { property, value } => write!(f, "`{value}` isn't a valid value for `{property}`"),
            StyleError::Gone => write!(f, "the node isn't in the scene"),
        }
    }
}

impl std::error::Error for StyleError {}

/// The properties a scene node has, by their names.
pub const PROPERTIES: [&str; 11] = [
    "fill",
    "stroke",
    "stroke-width",
    "stroke-dasharray",
    "stroke-linecap",
    "stroke-linejoin",
    "hidden-line-opacity",
    "opacity",
    "visibility",
    "pointer-events",
    "all",
];

impl Style {
    pub fn new() -> Style {
        Style::default()
    }

    pub fn fill(mut self, color: Color) -> Style {
        self.fill = Some(Paint::Color(color));
        self
    }

    pub fn stroke(mut self, color: Color) -> Style {
        self.stroke = Some(Paint::Color(color));
        self
    }

    pub fn stroke_width(mut self, width: Length) -> Style {
        self.stroke_width = Some(width);
        self
    }

    pub fn dash(mut self, on: Length, off: Length) -> Style {
        self.stroke_dasharray = Some(Some([on, off]));
        self
    }

    /// `hidden-line-opacity`, held to 0 to 1; not a number leaves it as it was.
    pub fn hidden_lines(mut self, share: f32) -> Style {
        if !share.is_nan() {
            self.hidden_line_opacity = Some(share.clamp(0.0, 1.0));
        }
        self
    }

    /// `opacity`, held to 0 to 1; not a number leaves it as it was.
    pub fn opacity(mut self, share: f32) -> Style {
        if !share.is_nan() {
            self.opacity = Some(share.clamp(0.0, 1.0));
        }
        self
    }

    /// Sets property `name` (as CSS writes it: `stroke-width`) to `value` (as CSS writes it: `2px`). `unset`
    /// clears it from this layer, so the layers under it decide; `all: unset` clears them all. Lengths are
    /// pixels (`px`), the scene's own units (`w`, or a bare number) or shares of the view's height (`vh`, 100 the
    /// whole of it). Colors are any CSS color, or `var(--name)` with an optional fallback.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), StyleError> {
        let name = name.trim().to_ascii_lowercase();
        let Some(&property) = PROPERTIES.iter().find(|p| **p == name) else {
            return Err(StyleError::Unknown(name));
        };
        let toks = tokenize(value);
        let mut i = Input::new(&toks);
        let invalid = || StyleError::Invalid {
            property,
            value: value.trim().to_string(),
        };
        if i.eat_ident("unset") {
            if !i.at_end() {
                return Err(invalid());
            }
            match property {
                "all" => *self = Style::default(),
                _ => self.clear(property),
            }
            return Ok(());
        }
        let ok = match property {
            "fill" => paint(&mut i).map(|p| self.fill = Some(p)),
            "stroke" => paint(&mut i).map(|p| self.stroke = Some(p)),
            "stroke-width" => length(&mut i)
                .filter(|l| l.value() >= 0.0)
                .map(|l| self.stroke_width = Some(l)),
            "stroke-dasharray" => dashes(&mut i).map(|d| self.stroke_dasharray = Some(d)),
            "stroke-linecap" => keyword(
                &mut i,
                &[
                    ("butt", LineCap::Butt),
                    ("round", LineCap::Round),
                    ("square", LineCap::Square),
                ],
            )
            .map(|c| self.stroke_linecap = Some(c)),
            "stroke-linejoin" => keyword(
                &mut i,
                &[
                    ("miter", LineJoin::Miter),
                    ("round", LineJoin::Round),
                    ("bevel", LineJoin::Bevel),
                ],
            )
            .map(|j| self.stroke_linejoin = Some(j)),
            "hidden-line-opacity" => share(&mut i).map(|s| self.hidden_line_opacity = Some(s)),
            "opacity" => share(&mut i).map(|s| self.opacity = Some(s)),
            "visibility" => keyword(&mut i, &[("visible", true), ("hidden", false)]).map(|v| self.visible = Some(v)),
            "pointer-events" => keyword(&mut i, &[("auto", true), ("none", false)]).map(|v| self.pickable = Some(v)),
            _ => None,
        };
        match ok {
            Some(()) if i.at_end() => Ok(()),
            _ => Err(invalid()),
        }
    }

    fn clear(&mut self, property: &str) {
        match property {
            "fill" => self.fill = None,
            "stroke" => self.stroke = None,
            "stroke-width" => self.stroke_width = None,
            "stroke-dasharray" => self.stroke_dasharray = None,
            "stroke-linecap" => self.stroke_linecap = None,
            "stroke-linejoin" => self.stroke_linejoin = None,
            "hidden-line-opacity" => self.hidden_line_opacity = None,
            "opacity" => self.opacity = None,
            "visibility" => self.visible = None,
            "pointer-events" => self.pickable = None,
            _ => {}
        }
    }

    /// The custom properties its fill and stroke read, for [`super::Scene::vars`].
    pub(super) fn vars(&self, out: &mut Vec<Arc<str>>) {
        for p in [&self.fill, &self.stroke].into_iter().flatten() {
            if let Paint::Var { name, .. } = p
                && !out.contains(name)
            {
                out.push(name.clone());
            }
        }
    }
}

impl Length {
    fn value(self) -> f32 {
        let (Px(v) | World(v) | View(v)) = self;
        v
    }
}

fn keyword<T: Copy>(i: &mut Input<'_, '_>, words: &[(&str, T)]) -> Option<T> {
    let word = i.ident()?;
    words
        .iter()
        .find(|(w, _)| w.eq_ignore_ascii_case(word))
        .map(|(_, v)| *v)
}

fn share(i: &mut Input<'_, '_>) -> Option<f32> {
    let v = match i.peek()? {
        Tok::Percentage(p) => {
            i.eat(Tok::Percentage(p));
            p / 100.0
        }
        _ => i.number()?,
    };
    v.is_finite().then(|| v.clamp(0.0, 1.0))
}

pub(super) fn length(i: &mut Input<'_, '_>) -> Option<Length> {
    let l = match i.peek()? {
        Tok::Number(v) => World(v),
        Tok::Dimension(v, unit) => match unit.to_ascii_lowercase().as_str() {
            "px" => Px(v),
            "w" => World(v),
            "vh" => View(v / 100.0),
            _ => return None,
        },
        _ => return None,
    };
    let t = i.peek()?;
    i.eat(t);
    l.value().is_finite().then_some(l)
}

fn dashes(i: &mut Input<'_, '_>) -> Option<Option<[Length; 2]>> {
    if i.eat_ident("none") {
        return Some(None);
    }
    let on = length(i)?;
    i.eat(Tok::Comma);
    let off = if i.at_end() { on } else { length(i)? };
    (on.value() >= 0.0 && off.value() >= 0.0 && on.value() + off.value() > 0.0).then_some(Some([on, off]))
}

fn paint(i: &mut Input<'_, '_>) -> Option<Paint> {
    if i.eat_ident("none") {
        return Some(Paint::None);
    }
    if let Some(Tok::Function(f)) = i.peek()
        && f.eq_ignore_ascii_case("var")
    {
        i.eat(Tok::Function(f));
        let mut args = i.args()?;
        let name = args.ident().filter(|n| n.starts_with("--"))?;
        let fallback = if args.eat(Tok::Comma) {
            match args.color()? {
                ColorValue::Color(c) => Some(c),
                ColorValue::CurrentColor => return None,
            }
        } else {
            None
        };
        return args.at_end().then(|| Paint::Var {
            name: name.into(),
            fallback,
        });
    }
    match i.color()? {
        ColorValue::Color(c) => Some(Paint::Color(c)),
        ColorValue::CurrentColor => None,
    }
}

/// A color as a custom property's text gives it, for resolving `var()`: `None` when it isn't one.
pub fn parse_color(text: &str) -> Option<Color> {
    let toks = tokenize(text);
    let mut i = Input::new(&toks);
    match i.color()? {
        ColorValue::Color(c) if i.at_end() => Some(c),
        _ => None,
    }
}
