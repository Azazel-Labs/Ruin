//! `display: contents`: which elements it leaves with no box, and what's laid out in the one around them in their place.

use super::*;
use crate::dom::{Rendered, Span};
use crate::style::computed::{BorderStyle, Float, Overflow, Position};
use crate::style::values::{ColorValue, GridLine, Length, LengthAuto, Size};

/// Elements that are more than a box around what's in them, which `contents` hides (CSS Display 3, "Effects of display:
/// contents on Unusual Elements"), and Ruin's own of that kind.
const HIDDEN: &[&str] = &[
    "audio", "br", "canvas", "embed", "iframe", "img", "input", "lottie", "meter", "object", "progress", "scene",
    "select", "textarea", "video", "wbr",
];

/// The elements of an svg that `contents` takes away around what they draw. It hides the others.
const DRAWN_THROUGH: &[&str] = &["a", "g", "svg", "switch", "textpath", "tspan", "use"];

/// Makes what `display: contents` computes to in `style`, element `node`'s, if it has that, and returns whether it's not
/// what it computes to for most elements. `in_svg` is whether it's in an svg's drawing.
pub(super) fn unbox(tree: &Tree, names: &Atoms, node: NodeId, in_svg: bool, style: &mut ComputedStyle) -> bool {
    if style.display != Display::Contents {
        return false;
    }
    style.display = computed(tree, names, node, in_svg);
    // With no box, there's nothing for an image to be in place of.
    if style.display == Display::Contents && style.content.replacement().is_some() {
        style.content = Content::Normal;
    }
    style.display != Display::Contents
}

/// What `display: contents` computes to for `node`: `none` for an element that isn't a box around what's in it, and `block`
/// for a root element and one over the page.
pub(super) fn computed(tree: &Tree, names: &Atoms, node: NodeId, in_svg: bool) -> Display {
    let parent = tree.node(node).parent();
    let Some(e) = tree.element(node) else {
        return Display::Contents;
    };
    let drawing = |e: &crate::dom::Element| e.namespace == Namespace::Svg && names.name(e.tag) != "foreignobject";
    let in_svg = in_svg || e.namespace == Namespace::Svg && parent.and_then(|p| tree.element(p)).is_some_and(drawing);
    let tag = names.name(e.tag);
    if e.namespace == Namespace::MathMl {
        Display::None
    } else if in_svg {
        match DRAWN_THROUGH.contains(&tag) {
            true => Display::Contents,
            false => Display::None,
        }
    } else if tag == "svg" || HIDDEN.contains(&tag) {
        Display::None
    } else if parent == Some(tree.root()) || tree.top_layer_place(node).is_some() {
        Display::Block
    } else {
        Display::Contents
    }
}

/// Whether `decl` gives an element's box something, which one with no box doesn't use.
pub(super) fn is_of_box(decl: &Decl) -> bool {
    let some = |l: &Length| !matches!(l, Length::Px(0.0) | Length::Percent(0.0));
    let placed = |l: &GridLine| *l != GridLine::Auto;
    match decl {
        Decl::Logical(_, d) => is_of_box(d),
        Decl::BackgroundColor(c) => !matches!(c, ColorValue::Color(c) if c.a == 0.0),
        Decl::BackgroundImage(i) => i.is_some(),
        Decl::BorderStyle(_, s) | Decl::OutlineStyle(s) => *s != BorderStyle::None,
        Decl::BoxShadow(s) => !s.is_empty(),
        Decl::Padding(_, l) => some(l),
        Decl::Margin(_, m) => !matches!(m, LengthAuto::Length(l) if !some(l)),
        Decl::Width(s) | Decl::Height(s) | Decl::MinWidth(s) | Decl::MinHeight(s) => *s != Size::Auto,
        Decl::MaxWidth(s) | Decl::MaxHeight(s) => *s != Size::None,
        Decl::Transform(t) | Decl::Translate(t) | Decl::Rotate(t) | Decl::Scale(t) => !t.is_empty(),
        Decl::Filter(f) => !f.is_empty(),
        Decl::Opacity(o) => *o != 1.0,
        Decl::OverflowX(o) | Decl::OverflowY(o) => *o != Overflow::Visible,
        Decl::Position(p) => *p != Position::Static,
        Decl::Float(f) => *f != Float::None,
        Decl::FlexGrow(g) => *g != 0.0,
        Decl::GridColumnStart(l) | Decl::GridColumnEnd(l) | Decl::GridRowStart(l) | Decl::GridRowEnd(l) => placed(l),
        _ => false,
    }
}

/// What's said of such a declaration, at `span`.
pub(super) fn unused(source: SourceId, span: Span) -> Diagnostic {
    let message = "this needs a box, and `display: contents` in the same rule takes the element's away";
    Diagnostic::warning("inapplicable-property", source, span, message)
        .with_help("set it on what's in the element or around it, or leave `display: contents` out")
}

impl Styles {
    /// Whether `node` is an element with no box, whose children are laid out in the one around it: `display: contents`.
    #[inline]
    pub fn unboxed(&self, node: NodeId) -> bool {
        self.contents && self.get(node).is_some_and(|s| s.display == Display::Contents)
    }

    /// The element that `node` is laid out in: its parent, or the nearest around it that isn't [`Styles::unboxed`].
    #[inline]
    pub fn box_parent(&self, tree: &Tree, node: NodeId) -> Option<NodeId> {
        let mut parent = tree.node(node).parent();
        while let Some(p) = parent.filter(|&p| self.unboxed(p)) {
            parent = tree.node(p).parent();
        }
        parent
    }

    /// What's laid out in element `node`, in order: what's [`Tree::rendered`] in it, with what's in each of those that's
    /// [`Styles::unboxed`] in its place.
    #[inline]
    pub fn laid_in<'a>(&'a self, tree: &'a Tree, node: NodeId) -> LaidIn<'a> {
        LaidIn {
            styles: self,
            tree,
            children: tree.rendered(node),
            within: Vec::new(),
        }
    }

    /// What's laid out after `node` in the element it's laid out in (see [`Styles::laid_in`]).
    #[inline]
    pub fn next_laid(&self, tree: &Tree, node: NodeId) -> Option<NodeId> {
        match self.contents {
            false => tree.next_rendered(node),
            true => self.next_among(tree, node),
        }
    }

    fn next_among(&self, tree: &Tree, node: NodeId) -> Option<NodeId> {
        let (mut at, mut next) = (node, tree.next_rendered(node));
        loop {
            next = match next {
                Some(n) if !self.unboxed(n) => return Some(n),
                // Into it, or past it when there's nothing in it.
                Some(n) => {
                    at = n;
                    tree.rendered(n).next().or_else(|| tree.next_rendered(n))
                }
                // At the end of an element with no box, on to what's after it.
                None => {
                    at = tree.node(at).parent().filter(|&p| self.unboxed(p))?;
                    tree.next_rendered(at)
                }
            };
        }
    }
}

/// See [`Styles::laid_in`].
pub struct LaidIn<'a> {
    styles: &'a Styles,
    tree: &'a Tree,
    children: Rendered<'a>,
    /// What's still to come of the elements with no box that the last was in, innermost last.
    within: Vec<Rendered<'a>>,
}

impl Iterator for LaidIn<'_> {
    type Item = NodeId;

    #[inline(always)]
    fn next(&mut self) -> Option<NodeId> {
        // Few pages have an element with no box, and this runs for every child of every element.
        match self.styles.contents {
            false => self.children.next(),
            true => self.next_with_box(),
        }
    }
}

impl LaidIn<'_> {
    #[inline(never)]
    fn next_with_box(&mut self) -> Option<NodeId> {
        loop {
            let n = match self.within.last_mut() {
                None => self.children.next()?,
                Some(inner) => match inner.next() {
                    Some(n) => n,
                    None => {
                        self.within.pop();
                        continue;
                    }
                },
            };
            if !self.styles.unboxed(n) {
                return Some(n);
            }
            self.within.push(self.tree.rendered(n));
        }
    }
}
