//! What a change of an element's state can restyle beyond it. Every page has selectors that test a state somewhere, and
//! the pointer and the focus change states all the time, on every element around where they are: only what a selector
//! that tests the state, on an element such as this one, can style from there is matched again.
use super::siblings::SiblingRestyle;
use super::*;
use crate::dom::ElementState;
use crate::style::selector::Compound;

/// What selectors style from elements with a state, by something those elements have: their `id`, a class, the tag or an
/// attribute, or nothing that's known.
#[derive(Clone, Debug, Default)]
pub(super) struct StateIndex {
    by: SlimMap<Option<SubjectKey>, Few<Reach>>,
    /// How many times something was recorded.
    #[cfg(test)]
    pub(super) recorded: usize,
}

/// What selectors that test one of `states` style beyond the element that has it.
#[derive(Clone, Copy, Debug)]
struct Reach {
    states: ElementState,
    siblings: SiblingRestyle,
    /// Whether that's among its descendants too.
    deep: bool,
}

impl StateIndex {
    /// Records that `c`, with the arguments of its `:is()` and the like that are for no more than it is, which is for an element with one of `keys` (or any, with none), tests its own states to style
    /// what `siblings` and `deep` say (see `siblings::scope`).
    pub(super) fn add(&mut self, c: &Compound, keys: Option<&[SubjectKey]>, siblings: SiblingRestyle, deep: bool) {
        if !deep && siblings == SiblingRestyle::default() {
            return;
        }
        let mut states = Vec::new();
        own_states(c, &mut states);
        for states in states {
            let mut record = |key| {
                #[cfg(test)]
                {
                    self.recorded += 1;
                }
                let reaches = self.by.entry(key).or_default();
                match reaches.iter_mut().find(|r| r.states == states) {
                    Some(r) => {
                        r.siblings.include(siblings);
                        r.deep |= deep;
                    }
                    None => reaches.push(Reach { states, siblings, deep }),
                }
            };
            match keys {
                Some(keys) => keys.iter().for_each(|&k| record(Some(k))),
                None => record(None),
            }
        }
    }
}

/// The states that `c` tests, each once, and so do its arguments that say nothing else of the element. A long list of those
/// beside a long list of classes isn't recorded for each pair.
fn own_states(c: &Compound, states: &mut Vec<ElementState>) {
    for s in c.pseudos.iter().filter_map(|p| p.states()) {
        if !states.contains(&s) {
            states.push(s);
        }
    }
    for argument in c.logical.iter().flat_map(|l| l.arguments()) {
        let c = argument.subject();
        if !c.candidate_keys(&mut Vec::new()) {
            own_states(c, states);
        }
    }
}

impl RuleIndex {
    /// What a change of `state` on element `node` can restyle through selectors, besides the element: some of its
    /// siblings, and whether all it holds.
    pub fn state_reach(&self, tree: &Tree, node: NodeId, state: ElementState) -> (SiblingRestyle, bool) {
        let (mut siblings, mut deep) = (SiblingRestyle::default(), false);
        let Some(e) = tree.element(node) else {
            return (siblings, deep);
        };
        let keys = [None, Some(SubjectKey::Tag(e.tag)), e.id.map(SubjectKey::Id)];
        let keys = (keys.into_iter().enumerate())
            .filter_map(|(i, k)| (i == 0 || k.is_some()).then_some(k))
            .chain(e.classes.iter().map(|&c| Some(SubjectKey::Class(c))))
            .chain(e.attrs.iter().map(|a| Some(SubjectKey::Attr(a.name))));
        for reach in keys.filter_map(|k| self.states.by.get(&k)).flatten() {
            if reach.states.intersects(state) {
                siblings.include(reach.siblings);
                deep |= reach.deep;
            }
        }
        (siblings, deep)
    }
}
