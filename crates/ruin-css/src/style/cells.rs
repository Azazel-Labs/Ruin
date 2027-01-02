//! Styles on a character grid (`@media (grid)`): a terminal, whose screen is cells of one character each.
//!
//! A cell is 8 by 16 CSS pixels, so a page written for a screen keeps its proportions, its `ch` is a column and its
//! `1lh` a row. What an element computes to is brought to whole cells here, once its declarations are applied, so
//! layout, paint and input need to know nothing of it: text is one size, in a font that's one cell a character
//! ([`FAMILY`]), its lines are whole rows, a border is a cell and spacing whole ones. Percentages and `fr` stay as
//! they are: what they come to is rounded when it's drawn.

use super::computed::{BorderStyle, ComputedStyle, LineHeight, TabSize, VerticalAlign};
use super::values::{Breadth, Color, ColorValue, Length, LengthAuto, LengthCtx, Root, Size, Track, TrackSize};
use std::sync::{Arc, LazyLock};

/// A cell's width and height in CSS pixels.
pub const CELL: (f32, f32) = (8.0, 16.0);

/// The size of all text but [`PICTURE`]'s.
const EM: f32 = CELL.1;

/// The smallest font size of text that's drawn as a picture of itself, out of block characters: four rows high.
/// Smaller, its letters couldn't be told apart.
pub const PICTURE: f32 = 4.0 * CELL.1;

/// The font family of text on the grid, before the ones the page asks for (which a [`PICTURE`]'s text is drawn in).
pub const FAMILY: &str = "ruin:cells";

/// How much wider than a cell a heavy border is (2.5 pixels or more), which is how what draws the grid
/// tells it from a light one.
pub const HEAVY: f32 = 1.0 / 16.0;

/// The width in pixels a border is heavy from.
const THICK: f32 = 2.5;

/// The most pixels a box with nothing in it is thick for it to be a line, rather than a bar.
const HAIRLINE: f32 = 3.0;

/// `v` to whole cells `cell` long, a half away from zero.
fn near(v: f32, cell: f32) -> f32 {
    (v.abs() / cell + 0.5).floor() * cell * v.signum()
}

/// `v` to whole cells `cell` long, a half towards zero: rows are twice a column, and dear.
fn less(v: f32, cell: f32) -> f32 {
    (v.abs() / cell - 0.5).ceil().max(0.0) * cell * v.signum()
}

/// A length along the grid's columns (`down` false) or rows, as spacing has it.
fn space(l: Length, down: bool, ctx: &LengthCtx) -> Length {
    match l.to_px(ctx) {
        Some(v) if down => Length::Px(less(v, CELL.1)),
        Some(v) => Length::Px(near(v, CELL.0)),
        None => l,
    }
}

/// A length as a size: at least a cell, unless it's nothing.
fn size(l: Length, down: bool, ctx: &LengthCtx) -> Length {
    let cell = if down { CELL.1 } else { CELL.0 };
    match l.to_px(ctx) {
        Some(v) if v > 0.0 => Length::Px(near(v, cell).max(cell)),
        Some(_) => Length::ZERO,
        None => l,
    }
}

/// Brings the font size to the grid's, before what's measured in it is computed.
pub(crate) fn snap_font(style: &mut ComputedStyle) {
    fn to(px: f32) -> f32 {
        if px > 0.0 && px < PICTURE { EM } else { px }
    }
    style.font_size = to(style.font_size);
    let now = style.font_size;
    let own = style.font_size_base().map(to).filter(|&own| own != now);
    style.set_own(|o| o.font_size = own);
}

/// Brings the rest of what an element computes to onto the grid.
pub(crate) fn snap(style: &mut ComputedStyle, root: Root, viewport: (f32, f32)) {
    snap_text(style);
    let ctx = style.length_ctx(root, viewport);
    hairline(style, &ctx);
    snap_borders(style, &ctx);
    snap_boxes(style, &ctx);
    snap_tracks(style, &ctx);
}

/// The families text on the grid asks for when the page names none.
fn families(of: &Arc<[Arc<str>]>, cells: bool) -> Option<Arc<[Arc<str>]>> {
    static CELLS: LazyLock<Arc<str>> = LazyLock::new(|| FAMILY.into());
    let has = of.first().is_some_and(|f| &**f == FAMILY);
    match (has, cells) {
        (false, true) => Some(std::iter::once(CELLS.clone()).chain(of.iter().cloned()).collect()),
        (true, false) => Some(of[1..].into()),
        _ => None,
    }
}

fn snap_text(style: &mut ComputedStyle) {
    let cells = style.font_size < PICTURE;
    if let Some(f) = families(&style.font_family, cells) {
        style.font_family = f;
    }
    if !cells {
        // Its lines are whole rows, so what's under it stays on the grid.
        let height = (style.lh() / CELL.1).round().max(1.0) * CELL.1;
        style.line_height = LineHeight::Px(height);
        return;
    }
    // Lines a little apart, as text is on a screen, are as close as a terminal has them: only from 1.7 is it two rows.
    let rows = |px: f32| (px / EM + 0.3).floor().max(1.0);
    style.line_height = match style.line_height {
        LineHeight::Normal => LineHeight::Number(1.0),
        LineHeight::Number(n) => LineHeight::Number(rows(n * EM)),
        LineHeight::Px(px) => LineHeight::Px(rows(px) * EM),
    };
    style.letter_spacing = near(style.letter_spacing, CELL.0);
    // A character is in a row or in another.
    if matches!(
        style.vertical_align,
        VerticalAlign::Sub
            | VerticalAlign::Super
            | VerticalAlign::Middle
            | VerticalAlign::Px(_)
            | VerticalAlign::Percent(_)
    ) {
        style.vertical_align = VerticalAlign::Baseline;
    }
    style.text_stroke_width = 0.0;
    if !style.text_shadow.is_empty() {
        style.text_shadow = Arc::default();
    }
    if let Some(s) = &style.spacing {
        let word = near(s.word_spacing, CELL.0);
        let indent = near(s.indent, CELL.0);
        let tab = match s.tab_size {
            TabSize::Px(px) => TabSize::Px(near(px, CELL.0)),
            tab => tab,
        };
        if (word, indent, tab) != (s.word_spacing, s.indent, s.tab_size) {
            let s = Arc::make_mut(style.spacing.as_mut().expect("just read"));
            (s.word_spacing, s.indent, s.tab_size) = (word, indent, tab);
        }
    }
}

/// A box a pixel or so high (or wide) with a background is a rule: a line a terminal draws with a character, not a
/// bar a whole cell thick. It becomes the border it looks like.
fn hairline(style: &mut ComputedStyle, ctx: &LengthCtx) {
    let thin = |s: Size| match s {
        Size::Length(l) => l.to_px(ctx).filter(|v| *v > 0.0 && *v <= HAIRLINE),
        _ => None,
    };
    let (w, h) = (thin(style.width), thin(style.height));
    let (Some(thick), side) = (match (w, h) {
        (None, Some(h)) => (Some(h), 0),
        (Some(w), None) => (Some(w), 3),
        _ => (None, 0),
    }) else {
        return;
    };
    let color = style.background_color;
    if color.resolve(style.color).a <= 0.0 || style.border_style != [BorderStyle::None; 4] {
        return;
    }
    style.background_color = ColorValue::Color(Color::TRANSPARENT);
    style.border_width[side] = Length::Px(thick);
    style.border_style[side] = BorderStyle::Solid;
    style.border_color[side] = color;
    if side == 0 {
        style.height = Size::Length(Length::ZERO);
        style.min_height = Size::Auto;
    } else {
        style.width = Size::Length(Length::ZERO);
        style.min_width = Size::Auto;
    }
}

fn snap_borders(style: &mut ComputedStyle, ctx: &LengthCtx) {
    let mut bordered = false;
    for side in 0..4 {
        let px = style.border_px(side, ctx);
        let cell = if side % 2 == 0 { CELL.1 } else { CELL.0 };
        style.border_width[side] = Length::Px(match px {
            // One it took from its parent (`inherit`) is on the grid already.
            px if px >= THICK && px != cell => cell + HEAVY,
            px if px > 0.0 => cell,
            _ => 0.0,
        });
        bordered |= px > 0.0;
    }
    // A ring around the box, drawn by an outline or by a shadow that's all spread.
    let outline = (style.outline_style != BorderStyle::None)
        .then(|| (style.outline_width.to_px(ctx).unwrap_or(0.0), style.outline_color))
        .filter(|(w, _)| *w > 0.0);
    let ring = style.box_shadow.iter().find_map(|s| {
        let px = |l: Length| l.to_px(ctx).unwrap_or(0.0);
        (!s.inset && px(s.x) == 0.0 && px(s.y) == 0.0 && px(s.blur) == 0.0 && px(s.spread) > 0.0)
            .then(|| (px(s.spread), s.color))
    });
    if ring.is_some() {
        style.box_shadow = Arc::default();
    }
    let Some((width, color)) = outline.or(ring) else {
        return;
    };
    let color = color.resolve(style.color);
    if color.a <= 0.0 {
        return;
    }
    // There's no room around a box for a ring: it's drawn over the border, or, with none, it's the box's background.
    if bordered {
        style.outline_style = if style.outline_style == BorderStyle::None {
            BorderStyle::Solid
        } else {
            style.outline_style
        };
        let width = CELL.0 + if width >= THICK { HEAVY } else { 0.0 };
        style.outline_width = Length::Px(width);
        style.outline_offset = Length::Px(-width);
        style.outline_color = ColorValue::Color(color);
    } else {
        style.outline_style = BorderStyle::None;
        let solid = Color { a: 1.0, ..color };
        style.background_color = ColorValue::Color(solid);
        style.background_image = None;
        style.color = super::values::contrast_color(solid);
        style.color_set = true;
    }
}

fn snap_boxes(style: &mut ComputedStyle, ctx: &LengthCtx) {
    let auto = |l: LengthAuto, down: bool| match l {
        LengthAuto::Length(l) => LengthAuto::Length(space(l, down, ctx)),
        LengthAuto::Auto => l,
    };
    for side in 0..4 {
        let down = side % 2 == 0;
        style.padding[side] = space(style.padding[side], down, ctx);
        style.margin[side] = auto(style.margin[side], down);
        style.inset[side] = match style.inset[side] {
            LengthAuto::Length(l) => LengthAuto::Length(match l.to_px(ctx) {
                Some(v) => Length::Px(near(v, if down { CELL.1 } else { CELL.0 })),
                None => l,
            }),
            LengthAuto::Auto => LengthAuto::Auto,
        };
    }
    style.row_gap = style.row_gap.map(|g| space(g, true, ctx));
    style.column_gap = style.column_gap.map(|g| space(g, false, ctx));
    // What a box of a set height has to keep for a row of text in it: its borders are cells now, where they were
    // pixels.
    let within = |sides: [usize; 2], cell: f32| {
        let taken: f32 = sides
            .iter()
            .map(|&s| style.border_px(s, ctx) + style.padding[s].to_px(ctx).unwrap_or(0.0))
            .sum();
        (style.box_sizing == super::computed::BoxSizing::BorderBox && taken > 0.0).then_some(taken + cell)
    };
    let least = [within([1, 3], CELL.0), within([0, 2], CELL.1)];
    let sized = |s: Size, down: bool| match s {
        Size::FitContentLimit(l) => Size::FitContentLimit(size(l.length(), down, ctx).into()),
        Size::Length(l) => Size::Length(match (size(l, down, ctx), least[usize::from(down)]) {
            (Length::Px(v), Some(least)) if v > 0.0 => Length::Px(v.max(least)),
            (l, _) => l,
        }),
        s => s,
    };
    style.width = sized(style.width, false);
    style.min_width = sized(style.min_width, false);
    style.max_width = sized(style.max_width, false);
    style.height = sized(style.height, true);
    style.min_height = sized(style.min_height, true);
    style.max_height = sized(style.max_height, true);
    // Along a row or a column, by the parent's direction: whole rows are whole columns too.
    style.flex_basis = match style.flex_basis {
        Size::Length(l) => Size::Length(size(l, true, ctx)),
        Size::FitContentLimit(l) => Size::FitContentLimit(size(l.length(), true, ctx).into()),
        s => s,
    };
}

fn snap_tracks(style: &mut ComputedStyle, ctx: &LengthCtx) {
    let breadth = |b: Breadth, down: bool| match b {
        Breadth::Length(l) => Breadth::Length(size(l, down, ctx)),
        b => b,
    };
    let sized = |t: TrackSize, down: bool| match t {
        TrackSize::MinMax(a, b) => TrackSize::MinMax(breadth(a, down), breadth(b, down)),
        TrackSize::FitContent(l) => TrackSize::FitContent(size(l, down, ctx)),
    };
    let one = |t: &Track, down: bool| match t {
        Track::Single(t) => Track::Single(sized(*t, down)),
        t => t.clone(),
    };
    for (tracks, down) in [
        (&mut style.grid_template_columns, false),
        (&mut style.grid_template_rows, true),
    ] {
        if !tracks.is_empty() {
            *tracks = tracks
                .iter()
                .map(|t| match t {
                    Track::Repeat(n, inner) => Track::Repeat(*n, inner.iter().map(|t| one(t, down)).collect()),
                    t => one(t, down),
                })
                .collect();
        }
    }
    for (tracks, down) in [(&mut style.grid_auto_columns, false), (&mut style.grid_auto_rows, true)] {
        if !tracks.is_empty() {
            *tracks = tracks.iter().map(|&t| sized(t, down)).collect();
        }
    }
}
