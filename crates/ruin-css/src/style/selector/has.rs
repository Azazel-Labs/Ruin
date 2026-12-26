//! `:has()`: relative selectors tested from the element they're written on, the anchor.
//!
//! Each argument is stored as a whole selector whose last (leftmost) compound is the anchor's stand-in, a compound
//! of [`Pseudo::Scope`] alone, so `:has(> img)` is `:scope > img` matched with the anchor as the scope.
use super::*;

#[cfg(test)]
mod tests;

/// A `:has()` list: it matches when any of its relative selectors finds an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Has(pub Vec<Selector>);

impl Has {
    /// The relative selectors, each ending in the anchor's stand-in.
    pub fn arguments(&self) -> &[Selector] {
        &self.0
    }

    pub(super) fn matches(&self, tree: &Tree, anchor: NodeId, ma: &MatchAtoms) -> bool {
        let outer = ma.scope.replace(Some(anchor));
        let found = self.0.iter().any(|r| relative_matches(r, tree, anchor, ma));
        ma.scope.set(outer);
        found
    }
}

/// How a relative selector's first compound relates to the anchor: `>`, `+`, `~` or (unwritten) a descendant.
pub fn leading(relative: &Selector) -> Combinator {
    relative.parts[relative.parts.len() - 2].1
}

/// Whether a relative selector reaches into descendants past its first compound's (`> .a .b`, `~ .a > .b`).
fn reaches_down(relative: &Selector) -> bool {
    let n = relative.parts.len();
    relative.parts[..n - 2]
        .iter()
        .any(|(_, c)| matches!(c, Combinator::Child | Combinator::Descendant))
}

/// Looks for a subject of `relative` where it can be: among the anchor's children, its descendants, its next
/// sibling or its following siblings, and their descendants when the selector goes down from there.
fn relative_matches(relative: &Selector, tree: &Tree, anchor: NodeId, ma: &MatchAtoms) -> bool {
    // Matched without the cascade's per-selector caches: what a prefix matches depends on the anchor here.
    let test = |n: NodeId| tree.element(n).is_some() && match_from(relative, 0, tree, n, ma, None);
    let single = relative.parts.len() == 2;
    let down = reaches_down(relative);
    match leading(relative) {
        Combinator::Child if !down => tree.children(anchor).any(&test),
        Combinator::Child | Combinator::Descendant => tree.descendants(anchor).skip(1).any(&test),
        Combinator::AdjacentSibling | Combinator::GeneralSibling => {
            let next_only = single && leading(relative) == Combinator::AdjacentSibling;
            let mut cur = tree.node(anchor).next_sibling();
            while let Some(s) = cur {
                cur = tree.node(s).next_sibling();
                if tree.element(s).is_none() {
                    continue;
                }
                if if down { tree.descendants(s).any(&test) } else { test(s) } {
                    return true;
                }
                if next_only {
                    break;
                }
            }
            false
        }
    }
}

/// Parses what's between `:has(` and `)`: a list of relative selectors, none of them empty, with a pseudo-element
/// or another `:has()`. Unlike `:is()`, one that can't be read makes the whole selector invalid. Returns the list
/// and its specificity, its most specific argument's.
pub(super) fn parse(
    toks: &[Token<'_>],
    span: Span,
    atoms: &mut Atoms,
    depth: u32,
    warnings: &mut Vec<SelectorError>,
) -> Result<(Has, u32), SelectorError> {
    if depth >= 32 {
        return Err(err(
            span,
            "logical selector nesting exceeds 32 levels",
            Some("flatten the selector's nested functions"),
        ));
    }
    let mut args = Vec::new();
    let mut specificity = 0;
    for part in logical::items(toks) {
        let part = trim_ws(part);
        let at = part.first().map_or(span, |t| t.span);
        let (lead, rest) = match part.first().map(|t| t.tok) {
            Some(Tok::Delim('>')) => (Combinator::Child, &part[1..]),
            Some(Tok::Delim('+')) => (Combinator::AdjacentSibling, &part[1..]),
            Some(Tok::Delim('~')) => (Combinator::GeneralSibling, &part[1..]),
            _ => (Combinator::Descendant, part),
        };
        if trim_ws(rest).is_empty() {
            return Err(err(
                at,
                "`:has()` needs a selector after each comma and combinator",
                Some("`:has(> img)` matches an element with an img child"),
            ));
        }
        let mut selector = parse_one(rest, atoms, depth + 1, warnings).map_err(|mut e| {
            if e.span == Span::default() {
                e.span = at;
            }
            e
        })?;
        if selector.element != PseudoElement::None {
            return Err(err(
                at,
                "`:has()` takes selectors without pseudo-elements",
                Some("`:has()` tests elements; put the pseudo-element after it"),
            ));
        }
        let mut nested = false;
        for (c, _) in &selector.parts {
            c.visit(&mut |c| nested |= !c.has.is_empty());
        }
        if nested {
            return Err(err(
                at,
                "`:has()` can't hold another `:has()`",
                Some("CSS doesn't nest `:has()`; test the inner element directly"),
            ));
        }
        specificity = specificity.max(selector.specificity);
        let last = selector.parts.len() - 1;
        selector.parts[last].1 = lead;
        selector.parts.push((
            Compound {
                pseudos: vec![Pseudo::Scope],
                ..Compound::default()
            },
            Combinator::Descendant,
        ));
        args.push(selector);
    }
    Ok((Has(args), specificity))
}
