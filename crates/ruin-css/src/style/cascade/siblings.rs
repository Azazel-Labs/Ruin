//! Compile selector relationships into mutation dependencies, without traversing the document.
use super::*;
use crate::style::selector::{Combinator, Pseudo};

/// Element siblings that may need restyling after a feature mutation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiblingRestyle {
    /// Maximum number to visit; zero means none, usize::MAX means every following element sibling.
    pub following: usize,
    /// Maximum preceding element siblings; usize::MAX means all.
    pub preceding: usize,
    /// Whether their descendants can be selector subjects too.
    pub deep: bool,
}
impl SiblingRestyle {
    /// Conservative union of two dependency ranges.
    pub fn include(&mut self, other: Self) {
        self.following = self.following.max(other.following);
        self.preceding = self.preceding.max(other.preceding);
        self.deep |= other.deep;
    }
}

impl RuleIndex {
    /// Changes to this feature can affect preceding or following siblings. Inheritance is handled by the cascader.
    pub fn affects_siblings(&self, feature: Feature) -> SiblingRestyle {
        self.sibling_features.get(&feature).copied().unwrap_or_default()
    }

    pub(super) fn selector_dependencies(&mut self, sel: &Selector) {
        self.dependencies(sel, &mut Vec::new(), false);
    }

    /// `path` runs from the outer selector's subject to this argument's subject. Nested
    /// functions keep that anchor, then extend it with their own combinators. Do not flatten
    /// alternatives into a Cartesian product or treat all their features as same-element tests.
    /// `argument` is whether `sel` is tested on an element beside what it's an argument of.
    fn dependencies(&mut self, sel: &Selector, path: &mut Vec<Relation>, argument: bool) {
        let horizontal = |c| matches!(c, Combinator::AdjacentSibling | Combinator::GeneralSibling);
        let start = path.len();
        for (i, (c, _)) in sel.parts.iter().enumerate() {
            if i > 0 {
                let comb = sel.parts[i - 1].1;
                if horizontal(comb) {
                    self.positional = true;
                    self.positional_ancestors |= path.iter().any(|p| p.vertical());
                }
                path.push(Relation::Combinator(comb));
            }
            let (siblings, descendants) = scope(path);
            self.has.add(c, siblings, descendants);
            let mut keys = Vec::new();
            let known = c.candidate_keys(&mut keys);
            // An argument that says nothing of the element but its states is recorded with what it's an argument of.
            if known || !argument || i > 0 {
                self.states.add(c, known.then_some(&keys), siblings, descendants);
            }
            let structural = !c.filtered_nth.is_empty() || c.pseudos.iter().any(|p| p.is_structural());
            c.visit(&mut |c| {
                self.reads_children |= c.pseudos.contains(&Pseudo::Empty);
                self.reads_forms |= c.pseudos.iter().any(|p| p.reads_form());
            });
            self.positional |= structural;
            self.positional_ancestors |= !path.is_empty() && structural;
            if siblings.following > 0 || siblings.preceding > 0 {
                for feature in c
                    .classes
                    .iter()
                    .copied()
                    .map(Feature::Class)
                    .chain(c.id.map(Feature::Id))
                    .chain(c.attrs.iter().map(|a| Feature::Attr(a.name)))
                    .chain(c.languages.iter().map(|l| Feature::Attr(l.attribute)))
                    .chain(c.pseudos.iter().any(|p| p.is_state()).then_some(Feature::State))
                {
                    self.sibling_features.entry(feature).or_default().include(siblings);
                }
            }
            // A language test also depends on every ancestor carrying that attribute,
            // even when the test is on the selector subject or inside a position filter.
            self.ancestor_attrs.extend(c.languages.iter().map(|l| l.attribute));
            if descendants {
                self.ancestor_classes.extend(c.classes.iter().copied());
                self.ancestor_ids.extend(c.id);
                self.ancestor_attrs.extend(c.attrs.iter().map(|a| a.name));
                self.ancestor_states |= c.pseudos.iter().any(|p| p.is_state());
            }
            for logic in &c.logical {
                for argument in logic.arguments() {
                    self.dependencies(argument, path, true);
                }
            }
            for nth in &c.filtered_nth {
                path.push(Relation::Filter { last: nth.last });
                for argument in &nth.of {
                    self.dependencies(argument, path, false);
                }
                path.pop();
            }
        }
        path.truncate(start);
    }
}

/// Relationship from a subject toward a tested feature. Filters include the subject itself.
#[derive(Clone, Copy)]
enum Relation {
    Combinator(Combinator),
    Filter { last: bool },
}
impl Relation {
    fn vertical(self) -> bool {
        matches!(self, Self::Combinator(Combinator::Child | Combinator::Descendant))
    }
}

/// Compose sibling displacement intervals from a changed feature toward selector subjects.
/// Once the path enters descendants, the reached subtrees contain all remaining relationships.
fn scope(path: &[Relation]) -> (SiblingRestyle, bool) {
    const INF: i64 = i64::MAX;
    let (mut lo, mut hi, mut deep) = (0i64, 0i64, false);
    let next = |v: i64| if v == -INF || v == INF { v } else { v.saturating_add(1) };
    for &relation in path.iter().rev() {
        match relation {
            Relation::Combinator(Combinator::Child | Combinator::Descendant) => {
                deep = true;
                break;
            }
            Relation::Combinator(Combinator::AdjacentSibling) => {
                lo = next(lo);
                hi = next(hi);
            }
            Relation::Combinator(Combinator::GeneralSibling) => {
                lo = next(lo);
                hi = INF;
            }
            Relation::Filter { last: false } => hi = INF,
            Relation::Filter { last: true } => lo = -INF,
        }
    }
    let bound = |v: i64| if v == INF { usize::MAX } else { v.max(0) as usize };
    let siblings = SiblingRestyle {
        following: bound(hi),
        preceding: bound(-lo),
        deep: deep && (hi > 0 || lo < 0),
    };
    (siblings, deep && lo <= 0 && hi >= 0)
}
