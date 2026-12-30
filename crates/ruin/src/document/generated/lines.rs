//! `::first-line`: the styles text has in a block's first line. Which text that is is found as it's laid out; here,
//! each element with text in the block gets a node of its own for the style its text has there ([`LINE`]), which is
//! never rendered itself.

use super::letters::{is_block, own_text};
use super::*;
use crate::dom::LINE;
use crate::style::computed::{Display, Float};

/// Makes, restyles or removes the nodes with the styles text has in first lines. `owners` are the elements that may
/// style a `::first-line`; those that don't are taken out.
pub(super) fn sync(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    owners: &mut Vec<NodeId>,
    changed: &mut Option<Changed<'_>>,
) {
    owners.sort_unstable();
    owners.dedup();
    let had: Vec<NodeId> = tree
        .generated_owners()
        .filter(|&n| tree.generated(n)[LINE].is_some())
        .collect();
    owners.retain(|&n| tree.get(n).is_some() && style_of(styles, n).is_some());
    // The blocks whose text the lines start, and whose rules style them: of several, the innermost's.
    let mut blocks: ByNode<(NodeId, NodeId)> = ByNode::default();
    for &owner in owners.iter() {
        if tree.ancestors(owner).chain([owner]).any(|n| own_text(tree, atoms, n)) {
            continue;
        }
        let Some(block) = block(tree, atoms, styles, owner) else {
            continue;
        };
        match blocks.get_mut(block) {
            Some(b) if tree.is_inside(owner, b.1) => b.1 = owner,
            Some(_) => {}
            None => blocks.push(block, (block, owner)),
        }
    }
    let mut kept = Vec::new();
    for &(block, owner) in blocks.iter() {
        let (of, own) = (
            styles.get(owner).expect("a styled owner"),
            style_of(styles, owner).expect("a line's style"),
        );
        let line = match styles.get(block) {
            Some(b) if block != owner => own.rebased(of, b),
            _ => own.clone(),
        };
        let mut inline = Vec::new();
        for child in tree.rendered(block) {
            if !inlines(tree, atoms, styles, child, &mut inline) {
                break;
            }
        }
        put(tree, atoms, styles, block, line, changed);
        kept.push(block);
        // Each element's own styles stay; what it inherits it inherits from the line.
        for n in inline {
            let around = tree.node(n).parent().expect("an inline element is in one");
            let Some(from) = tree.generated(around)[LINE] else {
                continue;
            };
            let (Some(s), Some(was), Some(now)) = (styles.get(n), styles.get(around), styles.get(from)) else {
                continue;
            };
            let mut s = s.rebased(was, now);
            (s.generated, s.counters) = (None, None);
            (s.transitions, s.animations) = (None, None);
            put(tree, atoms, styles, n, s, changed);
            kept.push(n);
        }
    }
    kept.sort_unstable();
    for n in had {
        if kept.binary_search(&n).is_err()
            && let Some(node) = tree.generated(n)[LINE]
        {
            styles.forget(node);
            tree.remove(node);
            if let Some(c) = changed.as_mut() {
                c.splices.removed.push(node);
                c.splices.parent(n);
            }
        }
    }
}

pub(super) fn style_of(styles: &Styles, owner: NodeId) -> Option<&ComputedStyle> {
    styles.get(owner)?.generated.as_deref()?.first_line.as_deref()
}

/// Gives element `n`'s text `style` in the first line.
fn put(
    tree: &mut Tree,
    atoms: &mut Atoms,
    styles: &mut Styles,
    n: NodeId,
    style: ComputedStyle,
    changed: &mut Option<Changed<'_>>,
) {
    let have = tree.generated(n)[LINE];
    let node = have.unwrap_or_else(|| {
        let e = tree.create(
            NodeKind::Element(Element::new(atoms.intern(TAGS[LINE]))),
            Span::default(),
        );
        tree.set_generated(n, LINE, e);
        if let Some(c) = changed.as_mut() {
            c.splices.parent(n);
        }
        e
    });
    let (differs, layout, recolor) = styles.set_own(node, &style);
    if let Some(c) = changed.as_mut().filter(|_| differs) {
        c.changes.push(StyleChange { node, layout, recolor });
    }
}

/// The block whose own text starts the first line of `node`: itself, or a block that comes first in it.
fn block(tree: &Tree, atoms: &Atoms, styles: &Styles, node: NodeId) -> Option<NodeId> {
    if !is_block(styles, node) {
        return None;
    }
    for child in styles.laid_in(tree, node) {
        if let Some(t) = tree.node(child).text() {
            if t.trim_matches([' ', '\t', '\n', '\r']).is_empty() {
                continue;
            }
            return Some(node);
        }
        let Some(s) = styles.get(child).filter(|s| flows(s)) else {
            continue;
        };
        if s.display.is_inline() || s.display.is_inline_box() {
            return Some(node);
        }
        if own_text(tree, atoms, child) || !is_block(styles, child) {
            return None;
        }
        if let Some(b) = block(tree, atoms, styles, child) {
            return Some(b);
        }
    }
    None
}

/// Whether an element styled `s` is in the lines and blocks of what it's in.
fn flows(s: &ComputedStyle) -> bool {
    let lifted = s.float != Float::None || s.position.out_of_flow();
    s.display == Display::Contents || s.display != Display::None && s.marker.is_none() && !lifted
}

/// Adds inline element `node` and those in it to `out`, each after the one it's in. Returns whether the text goes on
/// after it: not at a block.
fn inlines(tree: &Tree, atoms: &Atoms, styles: &Styles, node: NodeId, out: &mut Vec<NodeId>) -> bool {
    let Some(s) = styles.get(node).filter(|s| flows(s)) else {
        return true;
    };
    if s.display.is_inline_box() || own_text(tree, atoms, node) {
        return true;
    }
    // One with no box has the line's style in it too, though it's no part of it.
    if !s.display.is_inline() && s.display != Display::Contents {
        return false;
    }
    out.push(node);
    tree.rendered(node).all(|n| inlines(tree, atoms, styles, n, out))
}
