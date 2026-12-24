//! What MathML's elements start from: MathML Core's user agent style sheet and the attributes that stand for
//! declarations, worked out for the elements of a formula alone. (As rules, `mfrac > *` and the like would be tried
//! on every element of every page.)
//!
//! They're author-origin presentational hints, below author rules, so a page's CSS changes any of them.

use std::sync::LazyLock;

use crate::dom::{Atom, Atoms, Attr, Element, Namespace, NodeId, Span, Tree};
use crate::style::computed::{MathShift, MathStyle, TextDirection, TextTransform};
use crate::style::props::{self, Decl, MathDepth};
use crate::style::sheet::Declaration;
use crate::style::token::tokenize;

/// MathML's elements, those laid out alike as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Math,
    /// `mrow`, and what's laid out as one: `mstyle`, `mphantom`, `mprescripts`' content, any name MathML hasn't.
    Row,
    Error,
    Phantom,
    /// `maction` and `semantics`, which show their first child.
    First,
    Annotation,
    Identifier,
    Number,
    /// `mtext` and `ms`.
    Text,
    Operator,
    Space,
    Fraction,
    Sqrt,
    Root,
    Sub,
    Sup,
    SubSup,
    Under,
    Over,
    UnderOver,
    Multiscripts,
    Prescripts,
    Padded,
    Table,
    TableRow,
    TableCell,
}

impl Tag {
    /// Whether what's in it is text (and what HTML has in text), not parts of a formula.
    pub fn holds_text(self) -> bool {
        matches!(
            self,
            Tag::Annotation | Tag::Identifier | Tag::Number | Tag::Text | Tag::Operator
        )
    }
}

const TAGS: [(&str, Tag); 30] = [
    ("math", Tag::Math),
    ("mrow", Tag::Row),
    ("mstyle", Tag::Row),
    ("merror", Tag::Error),
    ("mphantom", Tag::Phantom),
    ("maction", Tag::First),
    ("semantics", Tag::First),
    ("annotation", Tag::Annotation),
    ("annotation-xml", Tag::Annotation),
    ("mi", Tag::Identifier),
    ("mn", Tag::Number),
    ("mtext", Tag::Text),
    ("ms", Tag::Text),
    ("mo", Tag::Operator),
    ("mspace", Tag::Space),
    ("mfrac", Tag::Fraction),
    ("msqrt", Tag::Sqrt),
    ("mroot", Tag::Root),
    ("msub", Tag::Sub),
    ("msup", Tag::Sup),
    ("msubsup", Tag::SubSup),
    ("munder", Tag::Under),
    ("mover", Tag::Over),
    ("munderover", Tag::UnderOver),
    ("mmultiscripts", Tag::Multiscripts),
    ("mprescripts", Tag::Prescripts),
    ("mpadded", Tag::Padded),
    ("mtable", Tag::Table),
    ("mtr", Tag::TableRow),
    ("mtd", Tag::TableCell),
];

/// The attributes a formula's elements are styled or laid out by, in the order of `ATTRS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Display,
    Dir,
    MathVariant,
    MathSize,
    MathColor,
    MathBackground,
    DisplayStyle,
    ScriptLevel,
    Accent,
    AccentUnder,
    Width,
    Height,
    Depth,
    LSpace,
    RSpace,
    VOffset,
    LineThickness,
    MinSize,
    MaxSize,
    Form,
    Stretchy,
    Symmetric,
    LargeOp,
    MovableLimits,
    ColumnSpan,
    RowSpan,
}

const ATTRS: [&str; 26] = [
    "display",
    "dir",
    "mathvariant",
    "mathsize",
    "mathcolor",
    "mathbackground",
    "displaystyle",
    "scriptlevel",
    "accent",
    "accentunder",
    "width",
    "height",
    "depth",
    "lspace",
    "rspace",
    "voffset",
    "linethickness",
    "minsize",
    "maxsize",
    "form",
    "stretchy",
    "symmetric",
    "largeop",
    "movablelimits",
    "columnspan",
    "rowspan",
];

/// MathML's names as a document has them interned.
#[derive(Clone, Debug)]
pub struct Names {
    tags: Vec<(Atom, Tag)>,
    attrs: [Option<Atom>; ATTRS.len()],
}

impl Names {
    /// Those `atoms` has, or `None` for a document with no `math`.
    pub fn new(atoms: &Atoms) -> Option<Names> {
        atoms.get("math")?;
        Some(Names {
            tags: TAGS.iter().filter_map(|&(n, t)| Some((atoms.get(n)?, t))).collect(),
            attrs: ATTRS.map(|n| atoms.get(n)),
        })
    }

    /// Which of MathML's elements `e` is, if it's one.
    pub fn tag(&self, e: &Element) -> Option<Tag> {
        if e.namespace != Namespace::MathMl {
            return None;
        }
        let known = self.tags.iter().find(|&&(a, _)| a == e.tag);
        Some(known.map_or(Tag::Row, |&(_, t)| t))
    }

    /// `e`'s attribute `name`.
    pub fn attr<'e>(&self, e: &'e Element, name: Name) -> Option<&'e Attr> {
        if e.attrs.is_empty() {
            return None;
        }
        e.attr(self.attrs[name as usize]?)
    }

    /// `e`'s attribute `name` as MathML's booleans are written.
    pub fn boolean(&self, e: &Element, name: Name) -> Option<bool> {
        let v = &self.attr(e, name)?.value;
        match () {
            () if v.eq_ignore_ascii_case("true") => Some(true),
            () if v.eq_ignore_ascii_case("false") => Some(false),
            () => None,
        }
    }

    /// Pushes what `node`, element `e`, starts from to `out`: nothing for one that isn't MathML's.
    pub(crate) fn append(&self, tree: &Tree, node: NodeId, e: &Element, out: &mut Vec<Declaration>) {
        let Some(tag) = self.tag(e) else { return };
        let mut push = |decl: Decl, span: Span| {
            out.push(Declaration {
                decl,
                span,
                important: false,
            });
        };
        let none = Span::default();
        let defaults: &[Decl] = match tag {
            Tag::Math => &MATH,
            _ => &EVERY,
        };
        defaults.iter().for_each(|d| push(d.clone(), none));
        let more: &[Decl] = match tag {
            Tag::Math
                if self
                    .attr(e, Name::Display)
                    .is_some_and(|a| a.value.eq_ignore_ascii_case("block")) =>
            {
                &BLOCK
            }
            Tag::Error => &ERROR,
            Tag::Phantom => &PHANTOM,
            Tag::Annotation => &HIDDEN,
            Tag::Identifier => &IDENTIFIER,
            Tag::Table => &COMPACT,
            Tag::TableCell => &CELL,
            Tag::Fraction => &FRACTION,
            _ => &[],
        };
        more.iter().for_each(|d| push(d.clone(), none));
        if matches!(tag, Tag::Sqrt | Tag::Root) {
            push(Decl::MathShift(MathShift::Compact), none);
        }
        self.place(tree, node, &mut |d| push(d, none));
        if e.attrs.is_empty() {
            return;
        }
        let css = |name: Name, property: &str, push: &mut dyn FnMut(Decl, Span)| {
            if let Some(a) = self.attr(e, name)
                && let Ok(decls) = props::parse(property, &tokenize(&a.value))
            {
                decls.into_iter().for_each(|d| push(d, a.value_span));
            }
        };
        css(Name::MathColor, "color", &mut push);
        css(Name::MathBackground, "background-color", &mut push);
        css(Name::MathSize, "font-size", &mut push);
        if let Some(a) = self.attr(e, Name::Dir) {
            let dir = [("ltr", TextDirection::Ltr), ("rtl", TextDirection::Rtl)];
            if let Some(&(_, d)) = dir.iter().find(|(n, _)| a.value.eq_ignore_ascii_case(n)) {
                push(Decl::Direction(d), a.value_span);
            }
        }
        if let Some(display) = self.boolean(e, Name::DisplayStyle) {
            push(
                Decl::MathStyle(if display { MathStyle::Normal } else { MathStyle::Compact }),
                none,
            );
        }
        if let Some(a) = self.attr(e, Name::ScriptLevel)
            && let Some(depth) = script_level(&a.value)
        {
            push(Decl::MathDepth(depth), a.value_span);
        }
        if tag == Tag::Identifier
            && self
                .attr(e, Name::MathVariant)
                .is_some_and(|a| a.value.eq_ignore_ascii_case("normal"))
        {
            push(Decl::TextTransform(TextTransform::None), none);
        }
    }

    /// What `node` starts from for where it is in its parent: scripts are smaller, a fraction's parts compact.
    fn place(&self, tree: &Tree, node: NodeId, push: &mut dyn FnMut(Decl)) {
        let Some(p) = tree.node(node).parent().and_then(|p| tree.element(p)) else {
            return;
        };
        let Some(parent) = self.tag(p) else { return };
        if !matches!(
            parent,
            Tag::First
                | Tag::Fraction
                | Tag::Root
                | Tag::Sub
                | Tag::Sup
                | Tag::SubSup
                | Tag::Under
                | Tag::Over
                | Tag::UnderOver
                | Tag::Multiscripts
        ) {
            return;
        }
        // Its place among its parent's elements, from 0, and in tensor notation among the prescripts.
        let (mut at, mut pre) = (0, None);
        let mut prev = tree.node(node).prev_sibling();
        while let Some(n) = prev {
            if let Some(e) = tree.element(n) {
                if pre.is_none() && self.tag(e) == Some(Tag::Prescripts) {
                    pre = Some(at);
                }
                at += 1;
            }
            prev = tree.node(n).prev_sibling();
        }
        let is = |name: Name| self.boolean(p, name) == Some(true);
        let mut script = |depth: MathDepth| {
            push(Decl::MathDepth(depth));
            push(Decl::MathStyle(MathStyle::Compact));
        };
        match (parent, at) {
            (Tag::First, 1..) => HIDDEN.iter().for_each(|d| push(d.clone())),
            (Tag::Fraction, _) => {
                script(MathDepth::AutoAdd);
                if at == 1 {
                    push(Decl::MathShift(MathShift::Compact));
                }
            }
            (Tag::Root, 1..) => script(MathDepth::Add(2)),
            (Tag::Under | Tag::Over | Tag::UnderOver, 0) => {
                // What an accent goes over is as under a root.
                if parent != Tag::Under && is(Name::Accent) {
                    push(Decl::MathShift(MathShift::Compact));
                }
            }
            (Tag::Under | Tag::Over | Tag::UnderOver, _) => {
                script(MathDepth::Add(1));
                let over = parent == Tag::Over || at == 2;
                if is(if over { Name::Accent } else { Name::AccentUnder }) {
                    INHERITED.iter().for_each(|d| push(d.clone()));
                }
            }
            (Tag::Sub | Tag::Sup | Tag::SubSup | Tag::Multiscripts, 1..) => {
                script(MathDepth::Add(1));
                let sub = match (parent, pre) {
                    (Tag::Multiscripts, Some(before)) => before % 2 == 0,
                    (Tag::Multiscripts, None) => at % 2 == 1,
                    _ => parent != Tag::Sup && at == 1,
                };
                if sub {
                    push(Decl::MathShift(MathShift::Compact));
                }
            }
            _ => {}
        }
    }
}

/// Letter `c` in math italics (`text-transform: math-auto`), if there is one.
pub fn italic(c: char) -> Option<char> {
    let c = u32::from(c);
    let to = match c {
        // Planck's constant has a character of its own, which was there first.
        0x68 => 0x210e,
        0x41..=0x5a => c + 0x1d3f3,
        0x61..=0x7a => c + 0x1d3ed,
        0x131 => 0x1d6a4,
        0x237 => 0x1d6a5,
        0x391..=0x3a1 | 0x3a3..=0x3a9 => c + 0x1d351,
        0x3f4 => 0x1d6f3,
        0x2207 => 0x1d6fb,
        0x3b1..=0x3c9 => c + 0x1d34b,
        0x2202 => 0x1d715,
        0x3f5 => 0x1d716,
        0x3d1 => 0x1d717,
        0x3f0 => 0x1d718,
        0x3d5 => 0x1d719,
        0x3f1 => 0x1d71a,
        0x3d6 => 0x1d71b,
        _ => return None,
    };
    char::from_u32(to)
}

/// `scriptlevel`: a depth, or with a sign how much deeper than the element it's in.
fn script_level(v: &str) -> Option<MathDepth> {
    let v = v.trim_matches([' ', '\t', '\n', '\r', '\x0c']);
    let signed = v.starts_with(['+', '-']);
    let digits = v.strip_prefix(['+', '-']).unwrap_or(v);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n = v.strip_prefix('+').unwrap_or(v).parse::<i32>().ok()?;
    Some(if signed { MathDepth::Add(n) } else { MathDepth::Is(n) })
}

/// Declarations written as CSS, parsed once.
fn parsed(css: &[(&str, &str)]) -> Vec<Decl> {
    css.iter()
        .flat_map(|(name, value)| props::parse(name, &tokenize(value)).expect("the defaults are valid"))
        .collect()
}

/// Every element of a formula but `math`.
static EVERY: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("display", "block math"), ("font-size", "math")]));

static MATH: LazyLock<Vec<Decl>> = LazyLock::new(|| {
    parsed(&[
        ("display", "inline math"),
        ("direction", "ltr"),
        ("text-indent", "0"),
        ("letter-spacing", "normal"),
        ("line-height", "normal"),
        ("word-spacing", "normal"),
        ("font-family", "math"),
        ("font-style", "normal"),
        ("font-weight", "normal"),
        ("math-shift", "normal"),
        ("math-style", "compact"),
        ("math-depth", "0"),
    ])
});

static BLOCK: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("display", "block math"), ("math-style", "normal")]));
static ERROR: LazyLock<Vec<Decl>> =
    LazyLock::new(|| parsed(&[("border", "1px solid red"), ("background-color", "lightyellow")]));
static PHANTOM: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("visibility", "hidden")]));
static HIDDEN: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("display", "none")]));
static IDENTIFIER: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("text-transform", "math-auto")]));
static COMPACT: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("math-style", "compact")]));
// MathML Core's is `0.5ex 0.4em`. Ruin's `ex` is half an em whatever the font, so this is what half of one is in STIX
// Two Math.
static CELL: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("text-align", "center"), ("padding", "0.2365em 0.4em")]));
static FRACTION: LazyLock<Vec<Decl>> = LazyLock::new(|| parsed(&[("padding-inline", "1px")]));
static INHERITED: LazyLock<Vec<Decl>> = LazyLock::new(|| vec![Decl::Wide("font-size", props::CssWide::Inherit)]);
