//! CSS View Transitions: `view-transition-name` and `view-transition-class`, and the elements its pseudo-elements
//! style. While a document's view transition runs, a tree of elements of Ruin's own draws it, over the page:
//!
//! ```text
//! ruin-view                    ::view-transition
//! └ ruin-view-group            ::view-transition-group(name)
//!   └ ruin-view-pair           ::view-transition-image-pair(name)
//!     ├ ruin-view-old          ::view-transition-old(name)
//!     │ └ ruin-view-picture
//!     └ ruin-view-new          ::view-transition-new(name)
//!       └ ruin-view-picture
//! ```
//!
//! A selector for one of the pseudo-elements is one for the element, and for nothing else: a selector with no tag
//! doesn't match these elements, as `*` matches no pseudo-element.

use std::sync::Arc;

use crate::dom::{Atom, Atoms};
use crate::style::computed::ComputedStyle;
use crate::style::props::DeclError;
use crate::style::selector::{AttrCase, AttrOp, AttrSel, Combinator, Compound, PseudoElement, Selector};
use crate::style::token::{Tok, Token, lowercase, name_eq, name_value};
use crate::style::values::Input;

/// Each pseudo-element and the element that is it, whether it takes a name.
pub const PARTS: [(&str, &str, bool); 5] = [
    ("view-transition", "ruin-view", false),
    ("view-transition-group", "ruin-view-group", true),
    ("view-transition-image-pair", "ruin-view-pair", true),
    ("view-transition-old", "ruin-view-old", true),
    ("view-transition-new", "ruin-view-new", true),
];

/// The element a picture is drawn in, in an old or a new one.
pub const PICTURE: &str = "ruin-view-picture";

/// The attribute of an element of [`PARTS`] with the name it's for.
pub const NAME: &str = "data-name";

/// The attribute of an image pair with an old picture and a new one, which add up. Ruin's own sheet asks for it rather
/// than for `:has()` or `:only-child`: those would have every page look at an element's neighbors when it's added.
pub const BOTH: &str = "data-both";

/// The attribute the page's root has while a view transition runs, with its types: what `:active-view-transition`
/// and `:active-view-transition-type()` match.
pub const ACTIVE: &str = "data-ruin-view-transition";

/// What `view-transition-name` has the element be in a view transition.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum ViewName {
    /// `none`: a part of what holds it.
    #[default]
    None,
    /// `match-element`: itself, as long as it's in the page.
    Element,
    /// By this name.
    Named(Arc<str>),
}

/// `view-transition-name` and `view-transition-class`. Not inherited.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ViewTransitionNames {
    pub name: ViewName,
    pub classes: Arc<[Arc<str>]>,
}

impl ComputedStyle {
    /// Its `view-transition-name`.
    pub fn view_transition_name(&self) -> &ViewName {
        self.view_transition.as_deref().map_or(&ViewName::None, |v| &v.name)
    }

    /// Its `view-transition-class`; empty for `none`.
    pub fn view_transition_class(&self) -> &[Arc<str>] {
        self.view_transition.as_deref().map_or(&[], |v| &v.classes)
    }

    pub(crate) fn set_view_transition(&mut self, change: impl FnOnce(&mut ViewTransitionNames)) {
        let mut v = self.view_transition.as_deref().cloned().unwrap_or_default();
        change(&mut v);
        self.view_transition = (v != ViewTransitionNames::default()).then(|| Arc::new(v));
    }
}

/// `view-transition-name`'s value.
pub(crate) fn name(i: &mut Input<'_, '_>) -> Result<ViewName, Option<DeclError>> {
    match i.ident() {
        Some(n) if name_eq(n, "none") => Ok(ViewName::None),
        Some(n) if name_eq(n, "match-element") => Ok(ViewName::Element),
        // The specification keeps `auto` from being a name.
        Some(n) if name_eq(n, "auto") => Err(None),
        Some(n) => Ok(ViewName::Named(name_value(n).into())),
        None => Err(None),
    }
}

/// `view-transition-class`'s value.
pub(crate) fn classes(i: &mut Input<'_, '_>) -> Result<Arc<[Arc<str>]>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Arc::from([]));
    }
    let mut out: Vec<Arc<str>> = Vec::new();
    while let Some(Tok::Ident(n)) = i.peek() {
        if name_eq(n, "none") {
            return Err(None);
        }
        i.ident();
        out.push(name_value(n).into());
    }
    match out.is_empty() {
        true => Err(None),
        false => Ok(out.into()),
    }
}

fn attribute(name: Atom, op: AttrOp) -> AttrSel {
    AttrSel {
        name,
        op,
        case: AttrCase::Sensitive,
    }
}

/// The compound for the pseudo-element at `toks[at]` (after its two colons), whether it counts as a type, and
/// where the selector goes on. `None` when it isn't one of a view transition's; an error says what's wrong.
#[allow(clippy::type_complexity)]
pub(crate) fn pseudo_element(
    toks: &[Token<'_>],
    at: usize,
    atoms: &mut Atoms,
) -> Option<Result<(Compound, bool, usize), String>> {
    let (name, takes) = match toks.get(at)?.tok {
        Tok::Ident(n) => (lowercase(n), false),
        Tok::Function(n) => (lowercase(n), true),
        _ => return None,
    };
    let &(css, tag, named) = PARTS.iter().find(|(css, ..)| *css == name.as_str())?;
    let mut c = Compound {
        tag: Some(atoms.intern(tag)),
        ..Compound::default()
    };
    if named != takes {
        return Some(Err(match named {
            true => format!("`::{css}()` takes a `view-transition-name`, or `*` for every one"),
            false => format!("`::{css}` takes nothing"),
        }));
    }
    if !named {
        return Some(Ok((c, true, at + 1)));
    }
    let mut i = at + 1;
    let mut counts = true;
    let wrong = || {
        Some(Err(format!(
            "`::{css}()` takes a name or `*`, then classes: `::{css}(hero)`, `::{css}(*.card)`"
        )))
    };
    let space = |i: &mut usize| {
        while toks.get(*i).is_some_and(|t| t.tok == Tok::Whitespace) {
            *i += 1;
        }
    };
    space(&mut i);
    let from = i;
    match toks.get(i).map(|t| t.tok) {
        Some(Tok::Delim('*')) => {
            counts = false;
            i += 1;
        }
        Some(Tok::Ident(n)) => {
            let name = atoms.intern(NAME);
            c.attrs
                .push(attribute(name, AttrOp::Equals(name_value(n).into_owned())));
            i += 1;
        }
        _ => {}
    }
    while let (Some(Tok::Delim('.')), Some(Tok::Ident(n))) =
        (toks.get(i).map(|t| t.tok), toks.get(i + 1).map(|t| t.tok))
    {
        c.classes.push(atoms.intern(&name_value(n)));
        counts = true;
        i += 2;
    }
    if i == from {
        return wrong();
    }
    space(&mut i);
    match toks.get(i).map(|t| t.tok) {
        Some(Tok::RParen) => Some(Ok((c, counts, i + 1))),
        _ => wrong(),
    }
}

/// What `:active-view-transition` tests of the root.
pub(crate) fn active(atoms: &mut Atoms) -> AttrSel {
    attribute(atoms.intern(ACTIVE), AttrOp::Exists)
}

/// What `:active-view-transition-type()` tests of the root, given what's between its parentheses: any of these.
pub(crate) fn active_type(toks: &[Token<'_>], atoms: &mut Atoms) -> Option<Vec<Selector>> {
    let mut out = Vec::new();
    let mut toks = toks.iter().filter(|t| t.tok != Tok::Whitespace);
    loop {
        let Some(Tok::Ident(n)) = toks.next().map(|t| t.tok) else {
            return None;
        };
        let name = atoms.intern(ACTIVE);
        out.push(Selector {
            parts: vec![(
                Compound {
                    attrs: vec![attribute(name, AttrOp::Includes(name_value(n).into_owned()))].into(),
                    ..Compound::default()
                },
                Combinator::Descendant,
            )],
            specificity: 1 << 10,
            element: PseudoElement::None,
            part: Vec::new(),
        });
        match toks.next().map(|t| t.tok) {
            None => return Some(out),
            Some(Tok::Comma) => {}
            Some(_) => return None,
        }
    }
}
