//! What HTML's attributes that style mean as CSS: a table's (`cellpadding`, `cellspacing`, `border`, `width`, `align`
//! and the rest), `body`'s `bgcolor` and `text`, `br`'s `clear`, and an `img`'s `width` and `height`. They're
//! author-origin presentational hints, below author rules, as the HTML standard's rendering section has them. CSS says
//! all of them better, but pages and what's pasted from them still say them so.

use super::computed::{BorderStyle, Clear, Float, TextAlign, VerticalAlign};
use super::props::{self, Decl};
use super::sheet::Declaration;
use super::token::tokenize;
use super::values::{Color, ColorValue, Length, LengthAuto, Size};
use crate::dom::{Atom, Atoms, Attr, Element, Namespace, NodeId, Span, Tree};

/// The attributes, in the order `Attribute` has them.
pub const ATTRIBUTES: [&str; 11] = [
    "align",
    "bgcolor",
    "border",
    "cellpadding",
    "cellspacing",
    "clear",
    "height",
    "nowrap",
    "text",
    "valign",
    "width",
];

/// What an attribute's size declares.
type Sizing = fn(Size) -> Decl;

/// The attributes that size a box, with what they say.
const SIZES: [(Attribute, Sizing); 2] = [(Attribute::Width, Decl::Width), (Attribute::Height, Decl::Height)];

#[derive(Clone, Copy)]
enum Attribute {
    Align,
    Background,
    Border,
    Padding,
    Spacing,
    Clear,
    Height,
    NoWrap,
    Text,
    AlignDown,
    Width,
}

const TAGS: [&str; 12] = [
    "table", "td", "th", "tr", "thead", "tbody", "tfoot", "colgroup", "col", "body", "br", "img",
];

/// The names of the tags and attributes, in a document that has any.
#[derive(Clone, Debug)]
pub(crate) struct Names {
    tags: [Option<Atom>; 12],
    attributes: [Option<Atom>; 11],
    /// [`bit`] of each of the tags: an element whose own isn't here is none of them, which most in a page are.
    bits: u64,
}

fn bit(tag: Atom) -> u64 {
    1 << (tag.index() % 64)
}

/// What kind of element attributes are read on.
#[derive(Clone, Copy, PartialEq)]
enum On {
    Table,
    Cell,
    Rows,
    Columns,
    Body,
    Break,
    Picture,
}

impl Names {
    /// Those in `atoms`: `None` when no element can have one.
    pub(crate) fn new(atoms: &Atoms) -> Option<Names> {
        let mut names = Names {
            tags: TAGS.map(|t| atoms.get(t)),
            attributes: ATTRIBUTES.map(|a| atoms.get(a)),
            bits: 0,
        };
        // Most pages have a `body`, a `br` or an `img`, and none of theirs.
        let has = |a: Attribute| names.attributes[a as usize].is_some();
        let (body, br, img) = (
            has(Attribute::Background) || has(Attribute::Text),
            has(Attribute::Clear),
            has(Attribute::Width) || has(Attribute::Height),
        );
        names.tags[9] = names.tags[9].filter(|_| body);
        names.tags[10] = names.tags[10].filter(|_| br);
        names.tags[11] = names.tags[11].filter(|_| img);
        names.bits = names.tags.iter().flatten().fold(0, |bits, &t| bits | bit(t));
        (names.tags.iter().any(Option::is_some) && names.attributes.iter().any(Option::is_some)).then_some(names)
    }

    fn on(&self, e: &Element) -> Option<On> {
        if self.bits & bit(e.tag) == 0 || e.namespace != Namespace::Html {
            return None;
        }
        Some(match self.tags.iter().position(|t| *t == Some(e.tag))? {
            0 => On::Table,
            1 | 2 => On::Cell,
            3..=6 => On::Rows,
            7 | 8 => On::Columns,
            9 => On::Body,
            10 => On::Break,
            _ => On::Picture,
        })
    }

    fn get<'e>(&self, e: &'e Element, a: Attribute) -> Option<&'e Attr> {
        e.attr(self.attributes[a as usize]?)
    }

    /// The table cell `node` is in, if it says anything of its cells.
    fn table_of<'t>(&self, tree: &'t Tree, node: NodeId) -> Option<&'t Element> {
        if self.attributes[Attribute::Padding as usize].is_none()
            && self.attributes[Attribute::Border as usize].is_none()
        {
            return None;
        }
        // A cell's row, its group and the table: a table further up has cells of its own between.
        tree.ancestors(node)
            .take(3)
            .filter_map(|a| tree.element(a))
            .find(|e| self.on(e) == Some(On::Table))
            .filter(|t| self.get(t, Attribute::Padding).is_some() || self.get(t, Attribute::Border).is_some())
    }

    /// Whether `node`, element `e`, has any.
    pub(crate) fn applies(&self, tree: &Tree, node: NodeId, e: &Element) -> bool {
        let Some(on) = self.on(e) else { return false };
        let has = |a: Attribute| self.get(e, a).is_some();
        match on {
            On::Body => return has(Attribute::Background) || has(Attribute::Text),
            On::Break => return has(Attribute::Clear),
            On::Picture => return has(Attribute::Width) || has(Attribute::Height),
            _ => {}
        }
        self.attributes.iter().flatten().any(|&a| e.attr(a).is_some())
            || (on == On::Cell && self.table_of(tree, node).is_some())
    }

    /// Pushes what the attributes of `node`, element `e`, mean to `out`, and its table's, if it's a cell.
    pub(crate) fn append(&self, tree: &Tree, node: NodeId, e: &Element, out: &mut Vec<Declaration>) {
        let Some(on) = self.on(e) else { return };
        let mut push = |decl: Decl, span: Span| {
            out.push(Declaration {
                decl,
                span,
                important: false,
            });
        };
        if on == On::Picture {
            for (attribute, size) in SIZES {
                if let Some(a) = self.get(e, attribute)
                    && let Some(length) = size_of(&a.value)
                {
                    push(size(Size::Length(length)), a.value_span);
                }
            }
            return;
        }
        let table = (on == On::Cell).then(|| self.table_of(tree, node)).flatten();
        if let Some(t) = table {
            if let Some(a) = self.get(t, Attribute::Padding)
                && let Some(px) = whole(&a.value)
            {
                (0..4).for_each(|k| push(Decl::Padding(k, Length::Px(px)), Span::default()));
            }
            if self.get(t, Attribute::Border).is_some_and(|a| border(a) > 0.0) {
                sides(1.0, BorderStyle::Inset, Span::default(), &mut push);
            }
        }
        if on == On::Table {
            if let Some(a) = self.get(e, Attribute::Spacing)
                && let Some(px) = whole(&a.value)
            {
                push(Decl::BorderSpacing(Length::Px(px), Length::Px(px)), a.value_span);
            }
            if let Some(a) = self.get(e, Attribute::Border) {
                let width = border(a);
                if width > 0.0 {
                    sides(width, BorderStyle::Outset, a.value_span, &mut push);
                }
            }
        }
        let mut color = |attribute: Attribute, property: &str| {
            if let Some(a) = self.get(e, attribute) {
                let color = props::parse(property, &tokenize(&a.value)).or_else(|_| {
                    let hash = format!("#{}", a.value.trim());
                    props::parse(property, &tokenize(&hash))
                });
                color.into_iter().flatten().for_each(|d| push(d, a.value_span));
            }
        };
        if !matches!(on, On::Columns | On::Break) {
            color(Attribute::Background, "background-color");
        }
        if on == On::Body {
            return color(Attribute::Text, "color");
        }
        if on == On::Break {
            if let Some(a) = self.get(e, Attribute::Clear)
                && let Some(clear) = [
                    ("all", Clear::Both),
                    ("both", Clear::Both),
                    ("left", Clear::Left),
                    ("right", Clear::Right),
                ]
                .into_iter()
                .find_map(|(name, clear)| a.value.trim().eq_ignore_ascii_case(name).then_some(clear))
            {
                push(Decl::Clear(clear), a.value_span);
            }
            return;
        }
        for (attribute, size) in SIZES {
            let used = match attribute {
                Attribute::Width => on != On::Rows,
                _ => on != On::Columns,
            };
            if let Some(a) = self.get(e, attribute).filter(|_| used)
                && let Some(length) = dimension(&a.value)
            {
                push(size(Size::Length(length)), a.value_span);
            }
        }
        if let Some(a) = self.get(e, Attribute::Align) {
            let is = |name: &str| a.value.trim().eq_ignore_ascii_case(name);
            if on == On::Table {
                if is("center") {
                    push(Decl::Margin(1, LengthAuto::Auto), a.value_span);
                    push(Decl::Margin(3, LengthAuto::Auto), a.value_span);
                } else if is("left") {
                    push(Decl::Float(Float::Left), a.value_span);
                } else if is("right") {
                    push(Decl::Float(Float::Right), a.value_span);
                }
            } else if let Some(align) = [
                ("center", TextAlign::LegacyCenter),
                ("middle", TextAlign::LegacyCenter),
                ("left", TextAlign::LegacyLeft),
                ("right", TextAlign::LegacyRight),
                ("justify", TextAlign::Justify),
            ]
            .into_iter()
            .find_map(|(name, align)| is(name).then_some(align))
            {
                push(Decl::TextAlign(align), a.value_span);
            }
        }
        if let Some(a) = self.get(e, Attribute::AlignDown)
            && on != On::Table
            && let Some(align) = [
                ("top", VerticalAlign::Top),
                ("middle", VerticalAlign::Middle),
                ("bottom", VerticalAlign::Bottom),
                ("baseline", VerticalAlign::Baseline),
            ]
            .into_iter()
            .find_map(|(name, align)| a.value.trim().eq_ignore_ascii_case(name).then_some(align))
        {
            push(Decl::VerticalAlign(align), a.value_span);
        }
        if let Some(a) = self.get(e, Attribute::NoWrap)
            && on == On::Cell
        {
            push(Decl::TextWrapMode(false), a.value_span);
        }
    }
}

/// A gray border `width` wide in `style` all round.
fn sides(width: f32, style: BorderStyle, span: Span, push: &mut impl FnMut(Decl, Span)) {
    let gray = 128.0 / 255.0;
    for k in 0..4 {
        push(Decl::BorderWidth(k, Length::Px(width)), span);
        push(Decl::BorderStyle(k, style), span);
        push(
            Decl::BorderColor(k, ColorValue::Color(Color::rgba(gray, gray, gray, 1.0))),
            span,
        );
    }
}

/// How wide `border` makes a table's border: 1 for one that isn't a number.
fn border(a: &Attr) -> f32 {
    whole(&a.value).unwrap_or(1.0)
}

/// HTML's non-negative integers: what follows the digits is left out.
fn whole(s: &str) -> Option<f32> {
    let s = s.trim_start();
    let s = s.strip_prefix('+').unwrap_or(s);
    let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    s[..digits].parse().ok()
}

/// A table's or a cell's size, more than 0 (HTML's "rules for parsing nonzero dimension values").
fn dimension(s: &str) -> Option<Length> {
    size_of(s).filter(|l| !matches!(l, Length::Px(v) | Length::Percent(v) if *v <= 0.0))
}

/// HTML's dimensions: a number, a percentage if `%` follows it.
fn size_of(s: &str) -> Option<Length> {
    let s = s.trim_start();
    let digits = |s: &str| s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let mut end = digits(s);
    if end > 0 && s[end..].starts_with('.') {
        end += 1 + digits(&s[end + 1..]);
    }
    let value: f32 = s[..end].parse().ok()?;
    Some(if s[end..].starts_with('%') {
        Length::Percent(value)
    } else {
        Length::Px(value)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_as_html_reads_them() {
        assert_eq!(whole(" 12px"), Some(12.0));
        assert_eq!(whole("+3"), Some(3.0));
        assert_eq!(whole("-3"), None);
        assert_eq!(whole(""), None);
        assert_eq!(dimension("50%"), Some(Length::Percent(50.0)));
        assert_eq!(dimension(" 7.5em"), Some(Length::Px(7.5)));
        assert_eq!(dimension("12."), Some(Length::Px(12.0)));
        assert_eq!(dimension("0"), None);
        assert_eq!(size_of("0"), Some(Length::Px(0.0)));
        assert_eq!(dimension("auto"), None);
    }
}
