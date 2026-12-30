//! Prefix results for general sibling matching, scoped to one cascade over immutable selectors and tree.
use super::*;
use crate::hash::FastMap;

#[derive(Debug, Default)]
pub(super) struct Cache {
    prefixes: FastMap<([u32; 3], usize, usize, NodeId), bool>,
    #[cfg(test)]
    pub visits: usize,
}

/// Only the cascader uses this entry: keys identify a selector in its immutable sheet set. Public
/// `matches` does not cache selector identities, so callers may freely replace their selectors.
pub(crate) fn matches_indexed(sel: &Selector, tree: &Tree, node: NodeId, ma: &MatchAtoms, key: [u32; 3]) -> bool {
    match_from(sel, 0, tree, node, ma, Some(key))
}

#[inline(never)]
pub(super) fn previous(tree: &Tree, node: NodeId) -> Option<NodeId> {
    let mut cur = tree.node(node).prev_sibling();
    while let Some(n) = cur {
        if tree.element(n).is_some() {
            return Some(n);
        }
        cur = tree.node(n).prev_sibling();
    }
    None
}

#[inline(never)]
pub(super) fn preceding(
    sel: &Selector,
    idx: usize,
    tree: &Tree,
    node: NodeId,
    ma: &MatchAtoms,
    key: Option<[u32; 3]>,
) -> bool {
    // Nested arguments share the outer sheet/rule key. Their immutable selector address
    // separates prefix results within this cascade; public matching never caches identities.
    let identity = sel as *const Selector as usize;
    let mut cur = previous(tree, node);
    let mut visited = Vec::new();
    let mut found = false;
    while let Some(n) = cur {
        if let Some(key) = key {
            let cached = ma.siblings.borrow().prefixes.get(&(key, identity, idx, n)).copied();
            if let Some(result) = cached {
                found = result;
                break;
            }
            visited.push(n);
        }
        #[cfg(test)]
        {
            ma.siblings.borrow_mut().visits += 1;
        }
        if match_from(sel, idx, tree, n, ma, key) {
            found = true;
            break;
        }
        cur = previous(tree, n);
    }
    if let Some(key) = key {
        let mut cache = ma.siblings.borrow_mut();
        for n in visited {
            cache.prefixes.insert((key, identity, idx, n), found);
        }
    }
    found
}
