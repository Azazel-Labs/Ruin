//! What a change can do through `:has()`: a feature an argument tests, changed on an element, can change what the
//! `:has()` finds from its anchors above it (or before it, for `:has(+ x)` and `:has(~ x)`), and so the styles of
//! the anchors and of whatever their selectors style from them.
use super::*;
use crate::dom::ElementState;
use crate::hash::Packed;
use crate::style::selector::{Combinator, Compound, Has, has_leading};
use siblings::SiblingRestyle;

#[derive(Clone, Debug, Default)]
pub(super) struct HasIndex {
    /// The features any `:has()` argument tests, and the states.
    features: FastSet<Feature>,
    states: ElementState,
    /// The compounds `:has()` is written on, as far as telling an element could be one goes.
    anchors: Vec<Anchor>,
    /// Whether an argument starts with `+` or `~`, so that anchors can be siblings of what changed or of its
    /// ancestors.
    siblings: bool,
    /// Whether an argument tests something outside the anchor's reach (`:has(:is(.outer .x))`, `:has(:lang(en))`):
    /// a change there restyles the subtree it's in as well.
    outward: bool,
}

/// What an element needs, at least, to be a `:has()` anchor, and what restyles when one is.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Anchor {
    tag: Option<Atom>,
    id: Option<Atom>,
    classes: Packed<Atom, 2>,
    /// The anchor's siblings its selector styles, with their subtrees when `deep`.
    siblings: SiblingRestyle,
    /// Whether its selector styles the anchor's descendants (`.card:has(img) h2`) as well as the anchor.
    deep: bool,
}

impl Anchor {
    fn could_be(&self, tree: &Tree, node: NodeId) -> bool {
        let Some(e) = tree.element(node) else { return false };
        self.tag.is_none_or(|t| t == e.tag)
            && self.id.is_none_or(|id| e.id == Some(id))
            && self.classes.iter().all(|&c| e.has_class(c))
    }
}

impl HasIndex {
    /// Records `:has()` lists written on compound `c`, whose selector styles what `siblings` and `deep` say
    /// relative to it (see `siblings::scope`).
    pub(super) fn add(&mut self, c: &Compound, siblings: SiblingRestyle, deep: bool) {
        if c.has.is_empty() {
            return;
        }
        let anchor = Anchor {
            tag: c.tag,
            id: c.id,
            classes: c.classes.clone(),
            siblings,
            deep,
        };
        if !self.anchors.contains(&anchor) {
            self.anchors.push(anchor);
        }
        for relative in c.has.iter().flat_map(Has::arguments) {
            self.siblings |= matches!(
                has_leading(relative),
                Combinator::AdjacentSibling | Combinator::GeneralSibling
            );
            for (part, _) in &relative.parts {
                for logic in &part.logical {
                    self.outward |= logic.arguments().iter().any(|s| s.parts.len() > 1);
                }
                part.visit(&mut |c| self.record(c));
            }
        }
    }

    fn record(&mut self, c: &Compound) {
        self.outward |= !c.languages.is_empty();
        self.features.extend(c.classes.iter().copied().map(Feature::Class));
        self.features.extend(c.id.map(Feature::Id));
        self.features.extend(c.attrs.iter().map(|a| Feature::Attr(a.name)));
        for states in c.pseudos.iter().filter_map(|p| p.states()) {
            self.states.set(states, true);
        }
    }

    fn affected_by(&self, feature: Feature) -> bool {
        match feature {
            Feature::State => self.states != ElementState::default(),
            f => self.features.contains(&f),
        }
    }

    /// Calls `queue` with each element to restyle (and whether its subtree too) for a change at `node`: the
    /// anchors that could see it, from `node` itself when `itself` (its children changed), and what their
    /// selectors style.
    fn restyle(&self, tree: &Tree, node: NodeId, itself: bool, queue: &mut impl FnMut(NodeId, bool)) {
        let mut consider = |c: NodeId| {
            for anchor in &self.anchors {
                if anchor.could_be(tree, c) {
                    queue(c, anchor.deep);
                    restyle_siblings(tree, c, anchor.siblings, queue);
                }
            }
        };
        let line = std::iter::once(node).chain(tree.ancestors(node));
        for (i, n) in line.enumerate() {
            if tree.element(n).is_none() {
                continue;
            }
            if i > 0 || itself {
                consider(n);
            }
            if self.siblings {
                for forward in [false, true] {
                    let mut cur = step(tree, n, forward);
                    while let Some(s) = cur {
                        cur = step(tree, s, forward);
                        consider(s);
                    }
                }
            }
        }
    }
}

fn step(tree: &Tree, node: NodeId, forward: bool) -> Option<NodeId> {
    let n = tree.node(node);
    if forward { n.next_sibling() } else { n.prev_sibling() }
}

/// Queues the element siblings of `node` that `siblings` reaches.
fn restyle_siblings(tree: &Tree, node: NodeId, siblings: SiblingRestyle, queue: &mut impl FnMut(NodeId, bool)) {
    for (forward, mut left) in [(true, siblings.following), (false, siblings.preceding)] {
        let mut cur = step(tree, node, forward);
        while left > 0 {
            let Some(n) = cur else { break };
            cur = step(tree, n, forward);
            if tree.element(n).is_some() {
                queue(n, siblings.deep);
                left -= 1;
            }
        }
    }
}

impl RuleIndex {
    /// Whether any selector uses `:has()`, so that adding or removing an element can change styles above it.
    pub fn has_any(&self) -> bool {
        !self.has.anchors.is_empty()
    }

    /// Calls `queue` with what to restyle, and whether its subtree too, after `features` changed on `node`:
    /// the `:has()` anchors that could see the change, and what their selectors style from them.
    pub fn restyle_has(&self, tree: &Tree, node: NodeId, features: &[Feature], mut queue: impl FnMut(NodeId, bool)) {
        if !features.iter().any(|&f| self.has.affected_by(f)) {
            return;
        }
        if self.has.outward {
            queue(node, true);
        }
        self.has.restyle(tree, node, false, &mut queue);
    }

    /// [`RuleIndex::restyle_has`] after `state` changed on `node`.
    pub fn restyle_has_state(&self, tree: &Tree, node: NodeId, state: ElementState, queue: impl FnMut(NodeId, bool)) {
        if self.has.states.intersects(state) {
            self.restyle_has(tree, node, &[Feature::State], queue);
        }
    }

    /// Calls `queue` with what to restyle, and whether its subtree too, after children were added to `parent`,
    /// moved or removed from it: the `:has()` anchors that could see it, from `parent` up (and the parent's
    /// children, which `:has(+ x)` and `:has(~ x)` see from), and what their selectors style from them.
    pub fn restyle_has_children(&self, tree: &Tree, parent: NodeId, mut queue: impl FnMut(NodeId, bool)) {
        if !self.has_any() || tree.get(parent).is_none() {
            return;
        }
        self.has.restyle(tree, parent, true, &mut queue);
        if self.has.siblings
            && let Some(first) = tree.children(parent).find(|&c| tree.element(c).is_some())
        {
            self.has.restyle(tree, first, true, &mut queue);
        }
    }
}
