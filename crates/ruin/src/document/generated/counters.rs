//! Counter instances follow tree scopes; values survive descendant edits to their instance.
//! A discovery pass resolves automatic reversed starts without rescanning counter subtrees.
use crate::hash::SlimMap;
use crate::style::counters::{Operations, Reference};
use std::sync::Arc;
#[derive(Clone)]
struct Instance {
    id: usize,
    depth: usize,
    value: i32,
    reversed: bool,
}
#[derive(Default)]
struct Initial {
    value: i32,
    auto: bool,
    total: i64,
    last: i64,
    finished: bool,
}
/// What a box adds to the `list-item` counter when it says nothing of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Counted {
    Nothing,
    /// One, as a list item.
    ListItem,
}

ruin_css::when!(Counted: ListItem else Nothing);

/// The counter that numbers lists.
const LIST_ITEM: &str = "list-item";

#[derive(Default)]
pub(super) struct Counters {
    names: SlimMap<Arc<str>, Vec<Instance>>,
    scopes: Vec<Vec<(Arc<str>, usize)>>,
    /// The `list-item` that a box at each depth reset inside of another list's, which ends with that box.
    lists: Vec<Option<(Arc<str>, usize)>>,
    initial: Vec<Initial>,
    seeds: Option<Vec<i32>>,
    next: usize,
}
impl Counters {
    pub fn with_seeds(seeds: Vec<i32>) -> Self {
        Self {
            seeds: Some(seeds),
            ..Self::default()
        }
    }
    pub fn seeds(&self) -> Vec<i32> {
        self.initial
            .iter()
            .map(|i| {
                if i.auto {
                    i.total
                        .saturating_add(i.last)
                        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
                } else {
                    i.value
                }
            })
            .collect()
    }
    pub fn trim(&mut self, depth: usize) {
        while self.scopes.len() > depth + 1 {
            for (name, id) in self.scopes.pop().unwrap() {
                self.discard(&name, id);
            }
        }
        self.scopes.resize_with(depth + 1, Vec::new);
        self.lists.resize(depth + 1, None);
    }
    fn discard(&mut self, name: &Arc<str>, id: usize) {
        if let Some(values) = self.names.get_mut(name) {
            if values.last().is_some_and(|v| v.id == id) {
                values.pop();
            }
            if values.is_empty() {
                self.names.remove(name);
            }
        }
    }
    /// Goes on to the next box at `depth`: it has its preceding sibling's counters, or its parent's when it's the first,
    /// at the values the boxes in that one left them at. But a list counts its own items, as HTML has it, so one directly in
    /// another ends with its box, and the other goes on where it was.
    pub fn enter(&mut self, depth: usize) {
        self.trim(depth);
        if let Some((name, id)) = self.lists[depth].take() {
            self.discard(&name, id);
        }
    }
    fn create(&mut self, name: &Arc<str>, depth: usize, value: Option<i32>, barrier: Option<usize>, reversed: bool) {
        let id = self.next;
        self.next += 1;
        let start = self.seeds.as_ref().map_or(value.unwrap_or(0), |seeds| seeds[id]);
        if self.seeds.is_none() {
            self.initial.push(Initial {
                value: start,
                auto: value.is_none(),
                ..Initial::default()
            });
        }
        let values = self.names.entry(name.clone()).or_default();
        if values.last().is_some_and(|v| v.depth == depth) {
            values.pop();
        }
        self.scopes[depth].push((name.clone(), id));
        if &**name == LIST_ITEM && values.last().is_some_and(|v| barrier.is_none_or(|b| v.depth > b)) {
            self.lists[depth] = Some((name.clone(), id));
        }
        values.push(Instance {
            id,
            depth,
            value: start,
            reversed,
        });
    }
    fn ensure(&mut self, name: &Arc<str>, depth: usize, barrier: Option<usize>) {
        if self
            .names
            .get(name)
            .and_then(|v| v.last())
            .is_none_or(|v| barrier.is_some_and(|b| v.depth <= b))
        {
            self.create(name, depth, Some(0), barrier, false);
        }
    }
    pub fn apply(&mut self, ops: Option<&Operations>, depth: usize, barrier: Option<usize>, of: Counted) {
        let empty = Operations::default();
        let ops = ops.unwrap_or(&empty);
        for op in ops.reset.iter() {
            self.create(
                &op.name,
                depth,
                op.start.value(),
                barrier,
                matches!(op.start, crate::style::counters::Start::Reversed(_)),
            );
        }
        let mut trace: SlimMap<usize, (i64, Option<i32>)> = SlimMap::default();
        let implicit = if of == Counted::ListItem && !ops.increment.iter().any(|op| &*op.name == LIST_ITEM) {
            let name: Arc<str> = LIST_ITEM.into();
            self.ensure(&name, depth, barrier);
            let reversed = self.names.get(&name).unwrap().last().unwrap().reversed;
            Some(crate::style::counters::Change {
                name,
                value: if reversed { -1 } else { 1 },
            })
        } else {
            None
        };
        for op in ops.increment.iter().chain(implicit.iter()) {
            self.ensure(&op.name, depth, barrier);
            let c = self.names.get_mut(&op.name).unwrap().last_mut().unwrap();
            let delta = op.value;
            c.value = c.value.saturating_add(delta);
            if self.seeds.is_none() && self.initial[c.id].auto {
                let event = trace.entry(c.id).or_default();
                event.0 = event.0.saturating_add(i64::from(delta));
            }
        }
        for op in ops.set.iter() {
            self.ensure(&op.name, depth, barrier);
            let c = self.names.get_mut(&op.name).unwrap().last_mut().unwrap();
            c.value = op.value;
            if self.seeds.is_none() && self.initial[c.id].auto {
                trace.entry(c.id).or_default().1 = Some(c.value);
            }
        }
        for (id, (delta, set)) in trace {
            let initial = &mut self.initial[id];
            if initial.finished {
                continue;
            }
            let negated = delta.saturating_neg();
            if negated != 0 {
                initial.last = negated;
            }
            initial.total = initial.total.saturating_add(set.map_or(negated, i64::from));
            initial.finished = set.is_some();
        }
    }
    /// What reading `reference` does to the counters, its text left out: reading an unknown counter instantiates
    /// zero; containment does not hide outer reads.
    pub fn touch(&mut self, reference: &Reference, depth: usize) {
        self.ensure(&reference.name, depth, None);
    }
    pub fn read(&mut self, reference: &Reference, depth: usize) -> String {
        self.touch(reference, depth);
        let values = self.names.get(&reference.name).unwrap();
        if let Some(separator) = &reference.separator {
            values
                .iter()
                .map(|v| reference.style.format(v.value))
                .collect::<Vec<_>>()
                .join(separator)
        } else {
            reference.style.format(values.last().unwrap().value)
        }
    }
}
