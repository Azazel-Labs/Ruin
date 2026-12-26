//! Filtered structural positions, cached for one immutable cascade pass.
use super::*;
use crate::hash::FastMap;

#[cfg(test)]
mod tests;

/// `:nth-child(an+b of S)` or `:nth-last-child(an+b of S)`. Only elements matching
/// a selector in `of` count, including the subject itself. The list is strict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilteredNth {
    pub a: i32,
    pub b: i32,
    pub last: bool,
    pub of: Vec<Selector>,
}

#[derive(Debug, Default)]
pub(super) struct Cache {
    lists: FastMap<([u32; 3], usize, NodeId), Positions>,
    #[cfg(test)]
    pub evaluations: usize,
}

#[derive(Debug, Default)]
struct Positions {
    ranks: FastMap<NodeId, u32>,
    count: u32,
}
impl Positions {
    fn matches(&self, nth: &FilteredNth, node: NodeId) -> bool {
        self.ranks.get(&node).is_some_and(|&rank| {
            let rank = if nth.last { self.count - rank + 1 } else { rank };
            nth_matches(nth.a, nth.b, i64::from(rank))
        })
    }
}
impl FilteredNth {
    fn includes(&self, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: Option<[u32; 3]>) -> bool {
        self.of.iter().any(|s| match_from(s, 0, tree, node, ma, key))
    }

    pub(super) fn matches(&self, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: Option<[u32; 3]>) -> bool {
        let Some(parent) = tree.node(node).parent() else {
            return self.includes(tree, node, ma, key) && nth_matches(self.a, self.b, 1);
        };
        // Public `matches` allows selectors to be replaced between calls. Only the cascader
        // supplies a key and guarantees immutable selector identities for this cache's lifetime.
        let cache_key = key.map(|key| (key, self as *const Self as usize, parent));
        if let Some(cache_key) = cache_key {
            let cached = ma
                .filtered
                .borrow()
                .lists
                .get(&cache_key)
                .map(|p| p.matches(self, node));
            if let Some(result) = cached {
                return result;
            }
        }
        let mut positions = Positions::default();
        for child in tree.children(parent).filter(|&n| tree.element(n).is_some()) {
            #[cfg(test)]
            {
                ma.filtered.borrow_mut().evaluations += 1;
            }
            // No cache borrow is held while matching: nested filters may build their own lists.
            if self.includes(tree, child, ma, key) {
                positions.count += 1;
                positions.ranks.insert(child, positions.count);
            }
        }
        let result = positions.matches(self, node);
        if let Some(cache_key) = cache_key {
            ma.filtered.borrow_mut().lists.insert(cache_key, positions);
        }
        result
    }
}

pub(super) struct Parsed {
    pub a: i32,
    pub b: i32,
    pub of: Option<Vec<Selector>>,
    pub specificity: u32,
}

pub(super) fn parse(
    name: &str,
    toks: &[Token<'_>],
    span: Span,
    atoms: &mut Atoms,
    depth: u32,
    warnings: &mut Vec<SelectorError>,
) -> Result<Parsed, SelectorError> {
    let mut nesting = 0u32;
    let of = toks.iter().position(|t| {
        match t.tok {
            Tok::Ident(n) if nesting == 0 && crate::style::token::name_eq(n, "of") => return true,
            Tok::Function(_) | Tok::LParen | Tok::LBracket => nesting += 1,
            Tok::RParen | Tok::RBracket => nesting = nesting.saturating_sub(1),
            _ => {}
        }
        false
    });
    let position = of.map_or(toks, |i| &toks[..i]);
    let (a, b) = an_plus_b(position).ok_or_else(|| {
        err(
            span,
            format!("`:{name}()` takes a position: `odd`, `even`, `3`, `2n+1` or `-n+3`"),
            None,
        )
    })?;
    let Some(of) = of else {
        return Ok(Parsed {
            a,
            b,
            of: None,
            specificity: 0,
        });
    };
    if name != "nth-child" && name != "nth-last-child" {
        return Err(err(
            span,
            format!("`:{name}()` does not accept an of selector list"),
            Some("use :nth-child() or :nth-last-child()"),
        ));
    }
    if depth >= 32 {
        return Err(err(
            span,
            "selector function nesting exceeds 32 levels",
            Some("flatten the selector's nested functions"),
        ));
    }
    let mut selectors = Vec::new();
    let mut specificity = 0;
    for part in logical::items(&toks[of + 1..]) {
        let selector = parse_one(part, atoms, depth + 1, warnings)?;
        if selector.element != PseudoElement::None {
            return Err(err(
                span,
                "an of selector list cannot contain pseudo-elements",
                Some("put the pseudo-element after the position test"),
            ));
        }
        specificity = specificity.max(selector.specificity);
        selectors.push(selector);
    }
    Ok(Parsed {
        a,
        b,
        of: Some(selectors),
        specificity,
    })
}
