//! `@scope`: rules for what's inside some elements, the scope's roots, and not inside others below them, its limits.
//! This reads the rule's prelude and finds the scopes an element is in; [`super::cascade`] matches the rules there,
//! and between two of the same specificity, the one whose root is nearer the element wins.
//!
//! The sheet's nesting ([`super::sheet`]) has written each selector in a scope as it's matched by then: `img` as
//! `:where(:scope) img`, with `:scope` the root being tried.

use std::sync::Arc;

use crate::dom::{Atoms, NodeId, Span, Tree};
use crate::hash::SlimMap;
use crate::style::StyleSheet;
use crate::style::selector::{
    Compound, MatchAtoms, PseudoElement, Selector, SelectorError, matches_scoped, parse_list,
};
use crate::style::sheet::components;
use crate::style::token::{Tok, Token, name_eq};

/// An `@scope` rule of a sheet.
#[derive(Clone, Debug)]
pub struct Scope {
    /// The `@scope` it's in: only what's in that can be a root of this.
    pub parent: Option<u32>,
    /// What its roots match; `None` for the element that holds the sheet.
    pub start: Option<Arc<[Selector]>>,
    /// What ends it below a root: what matches is out, with all that's in it.
    pub end: Arc<[Selector]>,
}

/// Reads an `@scope`'s prelude, from after the at-keyword to its `{`: `(<start>)? [to (<end>)]?`.
pub(crate) fn prelude(
    toks: &[Token<'_>],
    parent: Option<u32>,
    at: Span,
    atoms: &mut Atoms,
) -> Result<Scope, SelectorError> {
    let error = |span, message: &str| SelectorError {
        span,
        message: message.into(),
        help: Some("write `@scope (.card)`, or `@scope (.card) to (.slot)`".into()),
    };
    let ends = components::ends(toks).ok_or_else(|| error(at, "`@scope`'s parentheses don't match"))?;
    let mut i = 0;
    let space = |i: &mut usize| {
        while toks.get(*i).is_some_and(|t| t.tok == Tok::Whitespace) {
            *i += 1;
        }
    };
    let mut list = |i: &mut usize| -> Result<Arc<[Selector]>, SelectorError> {
        let open = *i;
        *i = ends[open] + 1;
        let selectors = parse_list(&toks[open + 1..ends[open]], atoms).map_err(|mut e| {
            if e.span == Span::default() {
                e.span = toks[open].span;
            }
            e
        })?;
        if selectors.iter().any(|s| s.element != PseudoElement::None) {
            return Err(error(
                toks[open].span,
                "a scope starts and ends at elements, not pseudo-elements",
            ));
        }
        Ok(selectors.into())
    };
    space(&mut i);
    let paren = |i: usize| toks.get(i).is_some_and(|t| t.tok == Tok::LParen);
    let start = paren(i).then(|| list(&mut i)).transpose()?;
    space(&mut i);
    let mut end = Arc::default();
    if toks
        .get(i)
        .is_some_and(|t| matches!(t.tok, Tok::Ident(w) if name_eq(w, "to")))
    {
        i += 1;
        space(&mut i);
        if !paren(i) {
            return Err(error(at, "`to` needs a selector in parentheses after it"));
        }
        end = list(&mut i)?;
        space(&mut i);
    }
    match toks.get(i) {
        Some(t) => Err(error(
            t.span,
            "`@scope` takes a selector in parentheses, then maybe `to` and another",
        )),
        None => Ok(Scope { parent, start, end }),
    }
}

/// A selector whose subject is anything inside what `selector` matches: what changes when `selector` starts or stops
/// matching an element, for the cascade's record of what a change can reach.
pub(crate) fn inside(selector: &Selector) -> Selector {
    let mut s = selector.clone();
    s.parts
        .insert(0, (Compound::default(), crate::style::selector::Combinator::Descendant));
    s
}

/// The roots of the scopes an element is in, nearest last, each with how many steps up it is.
type Roots = Arc<[(NodeId, u32)]>;

/// The scopes found so far, in a pass over a tree that doesn't change.
#[derive(Clone, Debug, Default)]
pub(crate) struct Memo {
    found: SlimMap<(u32, u32, NodeId), Roots>,
}

impl Memo {
    pub(crate) fn clear(&mut self) {
        self.found.clear();
    }

    /// The roots of sheet `s`'s scope `scope` that `node` is in the scope of.
    pub(crate) fn roots(
        &mut self,
        sheets: &[StyleSheet],
        s: u32,
        scope: u32,
        tree: &Tree,
        node: NodeId,
        ma: &MatchAtoms,
    ) -> Roots {
        // From the nearest ancestor it's known of, down: each element's are its parent's, but for those it ends.
        let mut line = Vec::new();
        let mut cur = Some(node);
        let mut known: Roots = Arc::from([]);
        while let Some(n) = cur.filter(|&n| tree.element(n).is_some()) {
            if let Some(found) = self.found.get(&(s, scope, n)) {
                known = found.clone();
                break;
            }
            line.push(n);
            cur = tree.node(n).parent();
        }
        let sheet = &sheets[s as usize];
        let rule = &sheet.scopes[scope as usize];
        for n in line.into_iter().rev() {
            let ends = |root| rule.end.iter().any(|sel| matches_scoped(sel, tree, n, ma, root));
            let mut roots: Vec<(NodeId, u32)> = known
                .iter()
                .filter(|&&(root, _)| !ends(root))
                .map(|&(root, up)| (root, up + 1))
                .collect();
            let starts = match &rule.start {
                None => {
                    owns(sheet, tree, n)
                        && rule
                            .parent
                            .is_none_or(|outer| !self.roots(sheets, s, outer, tree, n, ma).is_empty())
                }
                Some(start) => match rule.parent {
                    None => {
                        let page = root_element(tree);
                        start.iter().any(|sel| matches_scoped(sel, tree, n, ma, page))
                    }
                    Some(outer) => self
                        .roots(sheets, s, outer, tree, n, ma)
                        .iter()
                        .any(|&(root, _)| start.iter().any(|sel| matches_scoped(sel, tree, n, ma, root))),
                },
            };
            if starts && !ends(n) {
                roots.push((n, 0));
            }
            // Most elements are in their parent's scopes or none.
            known = roots.into();
            self.found.insert((s, scope, n), known.clone());
        }
        known
    }
}

/// Whether the sheet's scopes without a selector are of `n`.
fn owns(sheet: &StyleSheet, tree: &Tree, n: NodeId) -> bool {
    match &sheet.component {
        Some(component) => tree.element(n).is_some_and(|e| e.tag == component.tag),
        None => n == owner(sheet, tree),
    }
}

/// The element a page's sheet is in, and the page's root element for one that's in none.
fn owner(sheet: &StyleSheet, tree: &Tree) -> NodeId {
    sheet
        .owner
        .and_then(|n| tree.get(n)?.parent())
        .filter(|&n| tree.element(n).is_some())
        .unwrap_or_else(|| root_element(tree))
}

/// The page's root element, which `:scope` is outside any scope.
fn root_element(tree: &Tree) -> NodeId {
    let page = tree.root();
    tree.children(page).find(|&n| tree.element(n).is_some()).unwrap_or(page)
}
