//! Which rules an element matches, and in what order: by specificity, then by how near their `@scope` starts.

use super::kinds::When;
use super::*;

/// How near `e`'s selector matches `node`, in the container its rule is for: how many steps up the root is of the nearest
/// scope it does in, what its component says for a rule in none ([`Component::near`]), and `u32::MAX` for one in neither.
/// `None` when it doesn't.
#[allow(clippy::too_many_arguments)]
pub(super) fn selected(
    tree: &Tree,
    sheets: &[StyleSheet],
    index: &RuleIndex,
    ma: &MatchAtoms,
    truths: &mut Vec<crate::style::media::Truth>,
    scopes: &mut crate::style::scope::Memo,
    node: NodeId,
    e: &Entry,
) -> Option<u32> {
    let sheet = &sheets[e.sheet as usize];
    let rule = &sheet.rules[e.rule as usize];
    let sel: &Selector = &rule.selectors[e.selector as usize];
    let by_itself = match &sheet.component {
        None => u32::MAX,
        Some(component) => component.near(tree, node)?,
    };
    let near = match rule.scope {
        None => matches_indexed(sel, tree, node, ma, [e.sheet, e.rule, e.selector]).then_some(by_itself),
        Some(scope) => scopes
            .roots(sheets, e.sheet, scope, tree, node, ma)
            .iter()
            .rev()
            .find(|&&(root, _)| matches_scoped(sel, tree, node, ma, root))
            .map(|&(_, up)| up),
    };
    near.filter(|_| {
        rule.container.is_none_or(|group| {
            let own = sel.element.kind() != 0;
            crate::style::container::holds(&sheet.containers, group, tree, node, own, &index.containers, truths)
        })
    })
}

/// Where a rule that matches as near as `near` goes among those matched, but for its layer and source order.
pub(super) fn place(e: &Entry, near: u32) -> Place {
    ((e.key.0, e.key.1), std::cmp::Reverse(near))
}

/// Notes the place of the rule matched last: when it matched before too, by another of its selectors, the later counts.
fn note_nearness(nearness: &mut Vec<Place>, place: Place, again: bool) {
    match nearness.last_mut() {
        Some(last) if again => *last = (*last).max(place),
        _ => nearness.push(place),
    }
}

impl Scratch {
    /// Puts `matched` in order of nearness too: of two rules of the same specificity, that of the nearer scope wins, then
    /// the later one.
    fn nearest_last(&mut self) {
        if !self.nearness.is_sorted() {
            let mut order: Vec<usize> = (0..self.matched.len()).collect();
            order.order_by_key(|&i| self.nearness[i]);
            self.matched = order.iter().map(|&i| self.matched[i]).collect();
        }
    }

    /// The set in `matched_sets` that `matched` is, kept there now if it wasn't; `None` when there's no more room.
    pub(super) fn set_of_matched(&mut self) -> Option<u32> {
        match self.matched_ids.get(&self.matched[..]) {
            Some(&set) => Some(set),
            None if self.matched_sets.len() < MATCHED_SETS => {
                let set = self.matched_sets.len() as u32;
                let rules: Box<[(u32, u32)]> = self.matched.as_slice().into();
                self.matched_ids.insert(rules.clone(), set);
                self.matched_sets.push(rules);
                Some(set)
            }
            None => None,
        }
    }
}

impl Cascader<'_> {
    /// Whether `node` matches one of `entries`: asked of the few rules for a moment (`@starting-style`,
    /// `@-ruin-exit-style`) before all of an element's rules are matched again with them.
    pub(super) fn matches_any(&mut self, node: NodeId, entries: &[Entry]) -> bool {
        let (tree, sheets, index) = (self.tree, self.sheets, self.index);
        let s = &mut self.scratch;
        entries
            .iter()
            .any(|e| selected(tree, sheets, index, &self.ma, &mut s.truths, &mut s.scopes, node, e).is_some())
    }

    /// Those of `candidates`' rules that `node` matches, into `matched`.
    pub(crate) fn match_candidates(&mut self, node: NodeId) {
        let (tree, sheets, index) = (self.tree, self.sheets, self.index);
        let s = &mut self.scratch;
        s.matched.clear();
        s.nearness.clear();
        let mut last_rule = None;
        for e in &s.candidates {
            let sheet = &sheets[e.sheet as usize];
            let rule = &sheet.rules[e.rule as usize];
            let sel: &Selector = &rule.selectors[e.selector as usize];
            // A rule whose selectors match twice applies once, at its most specific selector; keys sort so the
            // later duplicate wins, which is the same declarations either way.
            // A rule for a pseudo-element joins the set with its kind in the rule's top bits.
            if sel.element.has_state() {
                let near = selected(tree, sheets, index, &self.ma, &mut s.truths, &mut s.scopes, node, e);
                if let Some(near) = near {
                    #[cfg(feature = "inspect")]
                    let trace = self.trace.as_mut();
                    parts_matched(
                        sel,
                        tree,
                        node,
                        (e.sheet, e.rule),
                        &mut s.matched,
                        #[cfg(feature = "inspect")]
                        trace,
                    );
                    if index.scoped {
                        s.nearness.resize(s.matched.len(), place(e, near));
                    }
                }
                continue;
            }
            let kind = sel.element.kind();
            let rule = e.rule | kind << KIND_SHIFT;
            let duplicate = last_rule == Some((e.sheet, rule));
            // With scopes, the later one may be nearer, or more specific than what a nearer rule goes after.
            if duplicate && !index.scoped {
                #[cfg(feature = "inspect")]
                if self.trace.is_none() {
                    continue;
                }
                #[cfg(not(feature = "inspect"))]
                continue;
            }
            let near = selected(tree, sheets, index, &self.ma, &mut s.truths, &mut s.scopes, node, e);
            if let Some(near) = near {
                #[cfg(feature = "inspect")]
                if let Some(trace) = self.trace.as_mut() {
                    trace.matched(e.sheet, e.rule, kind, sel.specificity);
                }
                last_rule = Some((e.sheet, rule));
                if !duplicate {
                    s.matched.push((e.sheet, rule));
                }
                if index.scoped {
                    note_nearness(&mut s.nearness, place(e, near), duplicate);
                }
            }
        }
        if index.scoped {
            s.nearest_last();
        }
        self.give_own_parts(node);
    }

    /// Puts the user agent's rules for scroll buttons and markers before those in `matched`, when one of these gives
    /// `node` such a box.
    fn give_own_parts(&mut self, node: NodeId) {
        let (tree, sheets, index) = (self.tree, self.sheets, self.index);
        let s = &mut self.scratch;
        if !s.matched.iter().any(|&(_, r)| PARTS.contains(&(r >> KIND_SHIFT))) {
            return;
        }
        let own = s.matched.len();
        for e in &index.parts {
            let sel = &sheets[e.sheet as usize].rules[e.rule as usize].selectors[e.selector as usize];
            #[cfg(feature = "inspect")]
            let trace = self.trace.as_mut();
            parts_matched(
                sel,
                tree,
                node,
                (e.sheet, e.rule),
                &mut s.matched,
                #[cfg(feature = "inspect")]
                trace,
            );
        }
        s.matched.rotate_left(own);
    }

    /// Those of the rules that kind `at` of `Scratch::kinds` may match that `node`, one of them, does, into `matched`.
    /// `idle` says that it's in no state.
    pub(super) fn match_kind(&mut self, node: NodeId, at: usize, idle: bool) {
        let (tree, sheets, index) = (self.tree, self.sheets, self.index);
        let s = &mut self.scratch;
        s.matched.clear();
        s.nearness.clear();
        for r in &s.kinds.kind(at).rules {
            // As in `match_candidates`: once for a rule, by the first of its selectors that matches, or with scopes by the
            // most specific and nearest.
            let rule = (r.entry.sheet, r.rule);
            let own = &sheets[r.entry.sheet as usize].rules[r.entry.rule as usize];
            let duplicate = s.matched.last() == Some(&rule);
            if duplicate && !index.scoped {
                continue;
            }
            let near = match r.when {
                When::Always => Some(u32::MAX),
                When::InState if idle => None,
                _ => selected(
                    tree,
                    sheets,
                    index,
                    &self.ma,
                    &mut s.truths,
                    &mut s.scopes,
                    node,
                    &r.entry,
                ),
            };
            let Some(near) = near else { continue };
            let sel = &own.selectors[r.entry.selector as usize];
            if sel.element.has_state() {
                parts_matched(
                    sel,
                    tree,
                    node,
                    (r.entry.sheet, r.entry.rule),
                    &mut s.matched,
                    #[cfg(feature = "inspect")]
                    None,
                );
                if index.scoped {
                    s.nearness.resize(s.matched.len(), place(&r.entry, near));
                }
                continue;
            }
            if !duplicate {
                s.matched.push(rule);
            }
            if index.scoped {
                note_nearness(&mut s.nearness, place(&r.entry, near), duplicate);
            }
        }
        if index.scoped {
            s.nearest_last();
        }
        self.give_own_parts(node);
    }
}

/// Adds rule `(sheet, rule)` to `matched` for each scroll button or marker of `node` whose state meets selector
/// `sel`, which matched the element.
fn parts_matched(
    sel: &Selector,
    tree: &Tree,
    node: NodeId,
    (sheet, rule): (u32, u32),
    matched: &mut Vec<(u32, u32)>,
    #[cfg(feature = "inspect")] mut trace: Option<&mut inspect::Trace>,
) {
    for &kind in sel.element.kinds() {
        let entry = (sheet, rule | kind << KIND_SHIFT);
        if matched.contains(&entry) {
            continue;
        }
        if !sel.part.is_empty() {
            let part = part_box(tree, node, kind);
            if !sel.part.iter().all(|t| t.holds(tree, part)) {
                continue;
            }
        }
        #[cfg(feature = "inspect")]
        if let Some(trace) = trace.as_mut() {
            trace.matched(sheet, rule, kind, sel.specificity);
        }
        matched.push(entry);
    }
}
