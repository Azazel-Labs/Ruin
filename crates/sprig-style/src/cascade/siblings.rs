//! Compile selector relationships into mutation dependencies, without traversing the document.
use super::*;
use crate::selector::Combinator;

/// Following element siblings that may need restyling after a feature mutation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiblingRestyle {
    /// Maximum number to visit; zero means none, usize::MAX means every following element sibling.
    pub following: usize,
    /// Whether their descendants can be selector subjects too.
    pub deep: bool,
}
impl SiblingRestyle {
    /// Conservative union of two dependency ranges.
    pub fn include(&mut self, other: Self) {
        self.following = self.following.max(other.following);
        self.deep |= other.deep;
    }
}

impl RuleIndex {
    /// Changes to this feature can affect following siblings. Inheritance is handled by the cascader.
    pub fn affects_siblings(&self, feature: Feature) -> SiblingRestyle {
        self.sibling_features.get(&feature).copied().unwrap_or_default()
    }

    pub(super) fn selector_dependencies(&mut self, sel: &Selector) {
        let horizontal = |c| matches!(c, Combinator::AdjacentSibling | Combinator::GeneralSibling);
        for (i, (compound, _)) in sel.parts.iter().enumerate() {
            // A splice changes adjacency even when neither side uses a positional pseudo-class.
            if i > 0 && horizontal(sel.parts[i - 1].1) {
                self.positional = true;
                self.positional_ancestors |= sel.parts[..i - 1].iter().any(|p| !horizontal(p.1));
            }
            let mut siblings = SiblingRestyle::default();
            if i > 0 && horizontal(sel.parts[i - 1].1) {
                for (_, comb) in sel.parts[..i].iter().rev() {
                    if !horizontal(*comb) {
                        siblings.deep = true;
                        break;
                    }
                    if *comb == Combinator::GeneralSibling {
                        siblings.following = usize::MAX;
                    } else {
                        siblings.following = siblings.following.saturating_add(1);
                    }
                }
            }
            compound.visit(&mut |c| {
                let structural = c.pseudos.iter().any(|p| p.is_structural());
                self.positional |= structural;
                self.positional_ancestors |= i > 0 && structural;
                if siblings.following > 0 {
                    for feature in c
                        .classes
                        .iter()
                        .copied()
                        .map(Feature::Class)
                        .chain(c.id.map(Feature::Id))
                        .chain(c.attrs.iter().map(|a| Feature::Attr(a.name)))
                        .chain(c.pseudos.iter().any(|p| p.is_state()).then_some(Feature::State))
                    {
                        self.sibling_features.entry(feature).or_default().include(siblings);
                    }
                } else if i > 0 {
                    self.ancestor_classes.extend(c.classes.iter().copied());
                    self.ancestor_ids.extend(c.id);
                    self.ancestor_attrs.extend(c.attrs.iter().map(|a| a.name));
                    self.ancestor_states |= c.pseudos.iter().any(|p| p.is_state());
                }
            });
        }
    }
}
