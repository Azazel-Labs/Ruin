//! The rules that elements of a kind, those with the same tag and classes, may match: found, put in order and gone
//! through once for all of them.

use super::*;
use crate::dom::Element;
use crate::style::selector::Pseudo;

/// How many kinds are kept, in pairs by hash.
const KINDS: usize = 128;

/// The kinds of elements matched lately, with an index's rules.
#[derive(Clone, Debug, Default)]
pub(super) struct Kinds {
    /// The [`RuleIndex::generation`] of the rules.
    generation: u64,
    /// [`KINDS`] of them, once there's one.
    slots: Vec<Kind>,
    /// Which of each pair was used last.
    last: Vec<u8>,
}

/// Elements with one tag and list of classes, which no rule tests an id or an attribute of first.
#[derive(Clone, Debug, Default)]
pub(super) struct Kind {
    tag: Option<Atom>,
    classes: Vec<Atom>,
    /// Those that may match one, in cascade order.
    pub(super) rules: Vec<MayMatch>,
    /// Whether none of them has to be tried on an element in no state ([`When::Asked`]).
    pub(super) told: bool,
    /// Then, the set in `Scratch::matched_sets` of those that such an element matches.
    pub(super) set: Option<u32>,
}

/// A selector of a rule that may match a [`Kind`].
#[derive(Clone, Copy, Debug)]
pub(super) struct MayMatch {
    pub(super) entry: Entry,
    /// The rule, with the kind of the pseudo-element it styles in its top bits.
    pub(super) rule: u32,
    pub(super) when: When,
}

/// When a [`MayMatch`] does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum When {
    /// By the element's tag and classes alone.
    Always,
    /// Never when the element is in no state (`:hover`), and to be tried otherwise.
    InState,
    /// To be tried.
    Asked,
}

impl Kinds {
    /// Forgets which sets the kinds' rules are: they're no longer kept.
    pub(super) fn forget_sets(&mut self) {
        self.slots.iter_mut().for_each(|k| k.set = None);
    }

    /// The kind at `at`.
    #[inline]
    pub(super) fn kind(&self, at: usize) -> &Kind {
        &self.slots[at]
    }

    /// Notes that the elements of the kind at `at` match the rules in `set` when in no state, if its rules tell.
    pub(super) fn keep_set(&mut self, at: usize, set: Option<u32>) {
        let kind = &mut self.slots[at];
        if kind.told {
            kind.set = set;
        }
    }

    /// Where `element`'s kind is, and whether it's there already: if not, its rules are to be set.
    fn seek(&mut self, element: &Element, generation: u64) -> (usize, bool) {
        if self.generation != generation || self.slots.is_empty() {
            self.generation = generation;
            self.slots.resize_with(KINDS, Kind::default);
            self.slots.iter_mut().for_each(|k| k.tag = None);
            self.last.resize(KINDS / 2, 0);
        }
        let mix = |h: usize, a: Atom| (h ^ a.index()).wrapping_mul(0x9e37_79b1);
        let hash = element.classes.iter().fold(mix(0, element.tag), |h, &c| mix(h, c));
        let pair = (hash >> 12) % (KINDS / 2);
        for way in 0..2 {
            let k = &self.slots[2 * pair + way];
            if k.tag == Some(element.tag) && k.classes[..] == element.classes[..] {
                self.last[pair] = way as u8;
                return (2 * pair + way, true);
            }
        }
        let way = 1 - self.last[pair];
        self.last[pair] = way;
        let at = 2 * pair + usize::from(way);
        let k = &mut self.slots[at];
        k.tag = Some(element.tag);
        k.classes.clear();
        k.classes.extend_from_slice(&element.classes);
        (at, false)
    }
}

impl Cascader<'_> {
    /// The place in `Scratch::kinds` of `element`'s kind, with its rules; `None` when a rule tests its id or one of its
    /// attributes first, or how it's matched is being traced.
    pub(super) fn kind_of(&mut self, element: &Element) -> Option<usize> {
        #[cfg(feature = "inspect")]
        if self.trace.is_some() {
            return None;
        }
        // A view transition's boxes are pseudo-elements, which `*` doesn't match.
        if self.ma.forms.views.contains(&element.tag) {
            return None;
        }
        let index = self.index;
        if element.id.is_some_and(|id| index.by_id.contains_key(&id))
            || (!index.by_attr.is_empty() && element.attrs.iter().any(|a| index.by_attr.contains_key(&a.name)))
        {
            return None;
        }
        let (at, found) = self.scratch.kinds.seek(element, index.generation);
        if !found {
            self.candidates(element, Moment::Always);
            let s = &mut self.scratch;
            let kind = &mut s.kinds.slots[at];
            let sheets = self.sheets;
            kind.rules.clear();
            kind.rules.extend(s.candidates.iter().filter_map(|&entry| {
                let sheet = &sheets[entry.sheet as usize];
                let rule = &sheet.rules[entry.rule as usize];
                let sel = &rule.selectors[entry.selector as usize];
                let subject = sel.subject();
                subject.may_match(element).then(|| MayMatch {
                    entry,
                    rule: entry.rule | sel.element.kind() << KIND_SHIFT,
                    when: if subject.pseudos.iter().any(Pseudo::needs_state) {
                        When::InState
                    } else if sel.element.has_state() {
                        // Which of its scroll buttons and markers a rule is for is by their state, not the element's.
                        When::Asked
                    } else if rule.container.is_none()
                        && rule.scope.is_none()
                        && sheet.component.is_none()
                        && sel.parts.len() == 1
                        && subject.names_only()
                    {
                        When::Always
                    } else {
                        When::Asked
                    },
                })
            }));
            kind.told = kind.rules.iter().all(|r| r.when != When::Asked);
            kind.set = None;
        }
        Some(at)
    }
}
