//! Text decoration: the lines drawn through text (`text-decoration-*`), where an underline goes
//! (`text-underline-*`) and whether lines skip the glyphs' ink, emphasis marks (`text-emphasis-*`), and
//! `caret-color`. The inherited ones are kept in one group, [`TextDecor`], made only for styles that set one.

use std::sync::{Arc, LazyLock};

use super::ComputedStyle;
use crate::style::values::{Color, ColorValue, Length, Root};

/// The lines `text-decoration-line` draws through text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DecorationLines {
    pub underline: bool,
    pub overline: bool,
    pub line_through: bool,
}

/// `text-decoration-style`: how a decoration line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DecorationStyle {
    #[default]
    Solid,
    /// Two lines, each as thick as a solid one, a line's thickness apart.
    Double,
    /// Square dots as wide as the line is thick, a dot apart.
    Dotted,
    /// Dashes three times as long as the line is thick, as far apart.
    Dashed,
    Wavy,
}

/// The specified/computed thickness. Relative lengths compute before propagation; percentages remain relative
/// for explicit inheritance and resolve against the font size of the element originating a decoration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum DecorationThickness {
    #[default]
    Auto,
    FromFont,
    Length(Length),
}

/// Font selection for `from-font`, captured from the decorating element rather than a descendant glyph.
#[derive(Clone, Debug, PartialEq)]
pub struct DecorationFont {
    pub family: Arc<[Arc<str>]>,
    pub weight: u16,
    pub italic: bool,
    pub size: f32,
}

/// One decoration line, shared by the element that declared it and its decorated descendants.
#[derive(Clone, Debug, PartialEq)]
pub struct Decoration {
    pub color: Color,
    pub style: DecorationStyle,
    /// Explicit used thickness in CSS pixels; `None` uses font metrics.
    pub thickness: Option<f32>,
    /// Only `from-font` captures a particular decorating font. Auto keeps the run-based metric choice.
    pub font: Option<DecorationFont>,
    /// The decorating element's `text-underline-offset` in CSS pixels (percentages of its font size resolved);
    /// `None` is `auto`.
    pub offset: Option<f32>,
    /// The decorating element's `text-underline-position`.
    pub position: UnderlinePosition,
    /// The decorating element's `text-decoration-skip-ink`.
    pub skip_ink: SkipInk,
}

/// The decoration lines drawn through an element's text: its own and those its ancestors propagate to it, each
/// in the color and style of the element that declared it (the innermost, when two declare the same line).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Decorations {
    pub underline: Option<Arc<Decoration>>,
    pub overline: Option<Arc<Decoration>>,
    pub line_through: Option<Arc<Decoration>>,
}

impl Decorations {
    pub fn is_none(&self) -> bool {
        self.underline.is_none() && self.overline.is_none() && self.line_through.is_none()
    }
}

/// `text-underline-position`'s first part: which metric an underline's offset is measured from.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnderlineMetric {
    /// The font's underline position, or an explicit offset from the alphabetic baseline.
    #[default]
    Auto,
    /// The font's underline position, also with an explicit offset.
    FromFont,
    /// The text's under edge (its descent), clear of descenders.
    Under,
}

/// `text-underline-position`'s second part: which side of vertical text an underline goes on. Ignored in
/// horizontal typographic modes, as CSS has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnderlineSide {
    /// The line's under side.
    #[default]
    Auto,
    Left,
    Right,
}

/// `text-underline-position` (inherited): `auto | [from-font | under] || [left | right]`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnderlinePosition {
    pub metric: UnderlineMetric,
    pub side: UnderlineSide,
}

/// `text-decoration-skip-ink` (inherited): whether underlines and overlines break where they would cross the
/// glyphs' ink.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SkipInk {
    /// Skip ink, except through CJK characters (as CSS recommends).
    #[default]
    Auto,
    None,
    /// Skip ink through every character.
    All,
}

/// The shapes of `text-emphasis-style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmphasisShape {
    Dot,
    Circle,
    DoubleCircle,
    Triangle,
    Sesame,
}

/// `text-emphasis-style` (inherited): the mark drawn by each character.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum EmphasisStyle {
    #[default]
    None,
    /// A shape, filled or open; `None` for the default shape, a circle across and a sesame down.
    Shape { open: bool, shape: Option<EmphasisShape> },
    /// The first character of a string.
    String(Arc<str>),
}

impl EmphasisStyle {
    /// The mark's text, in vertical typographic mode or not: `None` when there's no mark.
    pub fn mark(&self, vertical: bool) -> Option<&str> {
        use EmphasisShape::*;
        let (open, shape) = match self {
            EmphasisStyle::None => return None,
            EmphasisStyle::String(s) => {
                let end = s.char_indices().nth(1).map_or(s.len(), |(i, _)| i);
                return (end > 0).then(|| &s[..end]);
            }
            EmphasisStyle::Shape { open, shape } => (*open, shape.unwrap_or(if vertical { Sesame } else { Circle })),
        };
        Some(match (shape, open) {
            (Dot, false) => "\u{2022}",
            (Dot, true) => "\u{25E6}",
            (Circle, false) => "\u{25CF}",
            (Circle, true) => "\u{25CB}",
            (DoubleCircle, false) => "\u{25C9}",
            (DoubleCircle, true) => "\u{25CE}",
            (Triangle, false) => "\u{25B2}",
            (Triangle, true) => "\u{25B3}",
            (Sesame, false) => "\u{FE45}",
            (Sesame, true) => "\u{FE46}",
        })
    }
}

/// `text-emphasis-position` (inherited): `[over | under] && [right | left]?`, over right initially.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EmphasisPosition {
    /// Under the text, rather than over it, in horizontal typographic mode.
    pub under: bool,
    /// Left of the text, rather than right of it, in vertical typographic mode.
    pub left: bool,
}

/// The inherited text decoration and emphasis properties, `caret-color`, `interest-delay` and the text's highlights,
/// together.
#[derive(Clone, Debug, PartialEq)]
pub struct TextDecor {
    /// `text-underline-offset`: `None` is `auto`; percentages are of the decorating element's font size.
    pub underline_offset: Option<Length>,
    pub underline_position: UnderlinePosition,
    pub skip_ink: SkipInk,
    pub emphasis_style: EmphasisStyle,
    pub emphasis_color: ColorValue,
    pub emphasis_position: EmphasisPosition,
    /// `caret-color`: `auto` is `currentColor`.
    pub caret_color: ColorValue,
    /// How the text is drawn where it's highlighted (`::selection` and the like): `None` while no rule says. Each
    /// kind is inherited from the parent's of the same.
    pub highlights: Option<Arc<super::Highlights>>,
    /// `interest-delay-start` and `interest-delay-end`, in seconds: `None` is `normal`.
    pub interest_delay: [Option<f32>; 2],
}

impl Default for TextDecor {
    fn default() -> TextDecor {
        TextDecor {
            underline_offset: None,
            underline_position: UnderlinePosition::default(),
            skip_ink: SkipInk::Auto,
            emphasis_style: EmphasisStyle::None,
            emphasis_color: ColorValue::CurrentColor,
            emphasis_position: EmphasisPosition::default(),
            caret_color: ColorValue::CurrentColor,
            highlights: None,
            interest_delay: [None; 2],
        }
    }
}

impl ComputedStyle {
    /// The inherited text decoration, emphasis and caret properties.
    pub fn decor(&self) -> &TextDecor {
        static INITIAL: LazyLock<TextDecor> = LazyLock::new(TextDecor::default);
        self.text_decor.as_deref().unwrap_or(&INITIAL)
    }

    /// Changes them, dropping the group when all are initial again.
    pub(crate) fn set_decor(&mut self, change: impl FnOnce(&mut TextDecor)) {
        let mut d = self.decor().clone();
        change(&mut d);
        if self.text_decor.as_deref() != Some(&d) {
            self.text_decor = (d != TextDecor::default()).then(|| Arc::new(d));
        }
    }

    /// Adds the element's own decoration lines, in its `text-decoration-color`, to those it inherited, once its
    /// declarations are applied. An absolutely positioned box's text isn't decorated by its ancestors' lines, as
    /// in CSS: they reach only in-flow descendants.
    pub fn finish_decorations(&mut self, root: Root, viewport: (f32, f32)) {
        if self.position.out_of_flow() {
            self.decorations = Decorations::default();
        }
        let lines = self.text_decoration_line;
        if lines == DecorationLines::default() {
            return;
        }
        let color = self.text_decoration_color.resolve(self.color);
        let style = self.text_decoration_style;
        let (thickness, font) = match self.text_decoration_thickness {
            DecorationThickness::Auto => (None, None),
            DecorationThickness::FromFont => (
                None,
                Some(DecorationFont {
                    family: self.font_family.clone(),
                    weight: self.font_weight,
                    italic: self.font_style.leans(),
                    size: self.font_size,
                }),
            ),
            DecorationThickness::Length(length) => (
                Some(length.resolve(self.font_size, &self.length_ctx(root, viewport))),
                None,
            ),
        };
        let decor = self.decor();
        let decoration = Arc::new(Decoration {
            color,
            style,
            thickness,
            font,
            offset: decor
                .underline_offset
                .map(|l| l.resolve(self.font_size, &self.length_ctx(root, viewport))),
            position: decor.underline_position,
            skip_ink: decor.skip_ink,
        });
        let d = &mut self.decorations;
        for (on, slot) in [
            (lines.underline, &mut d.underline),
            (lines.overline, &mut d.overline),
            (lines.line_through, &mut d.line_through),
        ] {
            if on {
                *slot = Some(decoration.clone());
            }
        }
    }
}
