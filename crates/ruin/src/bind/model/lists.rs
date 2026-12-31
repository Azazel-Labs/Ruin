//! A list's copies in the page: one for each record, made, moved and removed as the list changes.

use ruin_css::sort::Sort as _;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::calls::{Calls, Memos};
use super::expr::Expr;
use super::names::Source;
use super::{Data, Env, Item, List, Op, Origin, Scope, Shared, Value, apply, resolve};
use crate::bind::AnyGame;
use crate::document::{Document, NodeId, Template};

/// On an element with `{for …}`: what tells its records apart. A copy has the attribute too, with its record's key in it.
pub(super) const KEY: &str = "data-key";

/// A list's copies in the page.
pub(super) struct ListCopies {
    pub(super) parent: NodeId,
    /// Where copies go when there are none.
    pub(super) anchor: Anchor,
    pub(super) template: Template,
    /// Its bindings: where each node is in a copy, and what it does.
    pub(super) steps: Vec<(Vec<u32>, Op)>,
    pub(super) copies: Vec<Copied>,
    /// The [`stamp`](List::stamp) of the list that the copies show.
    pub(super) drawn: Option<(u32, u64)>,
    pub(super) scope: Scope,
    /// What tells its records apart: [`KEY`].
    pub(super) key: Option<Expr>,
    /// The element it was made from (now stale): for finding lists next to each other.
    pub(super) node: NodeId,
}

pub(super) struct Copied {
    root: NodeId,
    /// Its record's, when the list has one.
    key: Rc<str>,
    /// The node of each step, if the copy has it.
    nodes: Vec<Option<NodeId>>,
    memos: Memos,
}

pub(super) enum Anchor {
    Node(Option<NodeId>),
    /// Another list, which was next to this one: before its copies.
    List(Rc<RefCell<ListCopies>>),
}

impl Anchor {
    fn first(&self, doc: &Document, parent: NodeId) -> Option<NodeId> {
        match self {
            Anchor::Node(n) => n.filter(|&n| doc.tree().get(n).is_some_and(|n| n.parent() == Some(parent))),
            Anchor::List(l) => {
                let l = l.borrow();
                match l.copies.first() {
                    Some(c) => Some(c.root),
                    None => l.anchor.first(doc, parent),
                }
            }
        }
    }
}

impl ListCopies {
    pub(super) fn update(&mut self, doc: &mut Document, buf: &mut String, shared: &Rc<Shared>, game: AnyGame<'_>) {
        let list = match shared.source(self.scope.slot, &self.scope.list, self.parent) {
            Some(Source::List(l) | Source::Data(_, l)) => Some(l),
            _ => None,
        };
        self.drawn = list.as_ref().map(|l| l.stamp());
        let len = list.as_ref().map_or(0, |l| l.len());
        match (&list, self.key.is_some()) {
            (Some(list), true) => {
                let keys = self.keys(&**list, len, shared, game);
                self.follow(doc, keys);
            }
            _ => self.resize(doc, len),
        }
        let Some(list) = list else { return };
        for (index, c) in self.copies.iter().enumerate() {
            for ((_, op), node) in self.steps.iter().zip(&c.nodes) {
                if let Some(node) = *node {
                    let env = Env {
                        shared,
                        node,
                        item: Some(Item {
                            outer: None,
                            name: &self.scope.list,
                            list: &*list,
                            index,
                        }),
                        memos: &c.memos,
                        game,
                    };
                    apply(op, node, doc, buf, &env);
                }
            }
        }
    }

    /// Has as many copies as the list has records: those at the end come and go.
    fn resize(&mut self, doc: &mut Document, len: usize) {
        while self.copies.len() > len {
            let c = self.copies.pop().expect("more copies than records");
            _ = doc.remove(c.root);
        }
        while self.copies.len() < len {
            let before = self.end(doc);
            let Some(copy) = self.copy(doc, before, "".into()) else {
                break;
            };
            self.copies.push(copy);
        }
    }

    /// The node after the copies.
    fn end(&self, doc: &Document) -> Option<NodeId> {
        match self.copies.last() {
            Some(c) => doc.tree().get(c.root).and_then(|n| n.next_sibling()),
            None => self.anchor.first(doc, self.parent),
        }
    }

    /// A new copy, before `before`.
    fn copy(&self, doc: &mut Document, before: Option<NodeId>, key: Rc<str>) -> Option<Copied> {
        let root = doc.insert_template(self.parent, before, &self.template).ok()?;
        let nodes = self
            .steps
            .iter()
            .map(|(path, op)| {
                let mut n = root;
                for &i in path {
                    n = doc.tree().children(n).nth(i as usize)?;
                }
                resolve(doc, n, op)
            })
            .collect();
        if self.key.is_some() {
            doc.set_attr(root, KEY, Some(&key));
        }
        Some(Copied {
            root,
            key,
            nodes,
            memos: Memos::default(),
        })
    }

    /// The key of each record.
    fn keys(&self, list: &dyn List, len: usize, shared: &Rc<Shared>, game: AnyGame<'_>) -> Vec<Rc<str>> {
        let Some(key) = &self.key else { return Vec::new() };
        let memos = Memos::default();
        let mut seen = HashSet::with_capacity(len);
        (0..len)
            .map(|index| {
                let key = self.key_at(key, list, index, &memos, shared, game);
                if !seen.insert(key.clone()) {
                    let message = format!("two records of `{}` have the `{KEY}` `{key}`", self.scope.list);
                    shared.problem(self.parent, message);
                }
                key
            })
            .collect()
    }

    /// The key of record `index`.
    fn key_at(
        &self,
        key: &Expr,
        list: &dyn List,
        index: usize,
        memos: &Memos,
        shared: &Rc<Shared>,
        game: AnyGame<'_>,
    ) -> Rc<str> {
        let value = Env {
            shared,
            node: self.parent,
            item: Some(Item {
                outer: None,
                name: &self.scope.list,
                list,
                index,
            }),
            memos,
            game,
        }
        .eval(key);
        match value {
            Value::Str(s) => s,
            v => v.to_string().into(),
        }
    }

    /// Where the record that was drawn as row `drawn` is in the list now, which may have changed since: the nearest with
    /// its key, or `None` when it's gone. Without a key nothing says which it was, so it's the one in that row.
    ///
    /// The keys of a list that hasn't changed aren't worked out again. A function may make them of the program's own list,
    /// which may have changed though this one has not: the bindings give it to the page only after they take its events.
    fn row_now(&self, drawn: usize, list: &dyn List, shared: &Rc<Shared>, game: AnyGame<'_>) -> Option<usize> {
        let Some(key) = &self.key else { return Some(drawn) };
        if self.drawn == Some(list.stamp()) {
            return Some(drawn);
        }
        let (len, memos) = (list.len(), Memos::default());
        let is_it =
            |row: &usize| *row < len && self.key_at(key, list, *row, &memos, shared, game) == self.copies[drawn].key;
        if is_it(&drawn) {
            return Some(drawn);
        }
        (1..=drawn.max(len))
            .flat_map(|far| [drawn.checked_sub(far), Some(drawn + far)])
            .flatten()
            .find(is_it)
    }

    /// Has a copy for each of `keys`, in their order: the one that had the key before, or a new one.
    fn follow(&mut self, doc: &mut Document, keys: Vec<Rc<str>>) {
        if self.copies.iter().map(|c| &c.key).eq(&keys) {
            return;
        }
        let end = self.end(doc);
        // Those with one key are taken in their order, so a key that two records have by mistake still shows both.
        let mut had: HashMap<Rc<str>, Vec<(usize, Copied)>> = HashMap::with_capacity(self.copies.len());
        for (i, c) in std::mem::take(&mut self.copies).into_iter().enumerate().rev() {
            had.entry(c.key.clone()).or_default().push((i, c));
        }
        let next: Vec<_> = keys
            .into_iter()
            .map(|k| {
                let c = had.get_mut(&k).and_then(Vec::pop);
                (k, c)
            })
            .collect();
        let mut gone: Vec<(usize, Copied)> = had.into_values().flatten().collect();
        gone.order_by_key(|(i, _)| *i);
        for (_, c) in gone {
            _ = doc.remove(c.root);
        }

        // The most that can stay where they are do, and the others move around them.
        let stay = longest_rising(next.iter().map(|(_, c)| c.as_ref().map(|(i, _)| *i)));
        let mut before = end;
        for ((key, copy), stays) in next.into_iter().zip(stay).rev() {
            let copy = match copy {
                Some((_, c)) => {
                    if !stays {
                        _ = doc.move_node(c.root, self.parent, before);
                    }
                    c
                }
                None => match self.copy(doc, before, key) {
                    Some(c) => c,
                    None => continue,
                },
            };
            before = Some(copy.root);
            self.copies.push(copy);
        }
        self.copies.reverse();
    }

    /// The arguments of the call step `step` makes for the copy whose element for it is `node`, and where they were from when
    /// it was drawn; `None` for a node that's none's, or when the list has a key and the record is gone.
    pub(super) fn arguments(
        &self,
        step: usize,
        calls: &Calls,
        node: NodeId,
        shared: &Rc<Shared>,
        game: AnyGame<'_>,
    ) -> Option<(Vec<Data>, Vec<Option<Origin>>)> {
        let drawn = self.copies.iter().position(|c| c.nodes[step] == Some(node))?;
        let (Source::List(list) | Source::Data(_, list)) = shared.source(self.scope.slot, &self.scope.list, node)?
        else {
            return None;
        };
        let index = self.row_now(drawn, &*list, shared, game)?;
        let args = calls.arguments(&Env {
            shared,
            node,
            item: Some(Item {
                outer: None,
                name: &self.scope.list,
                list: &*list,
                index,
            }),
            memos: &Memos::default(),
            game,
        });
        Some((args, calls.origins(&[(&self.scope.list, drawn, self.key.as_ref())])))
    }
}

/// Which of `at` are in a longest run of them that rises, not all next to each other: `None` never is.
fn longest_rising(at: impl Iterator<Item = Option<usize>>) -> Vec<bool> {
    let at: Vec<Option<usize>> = at.collect();
    // For each length, the place of the lowest number that a run of that length ends in.
    let mut ends: Vec<usize> = Vec::new();
    let mut before: Vec<Option<usize>> = vec![None; at.len()];
    for (i, v) in at.iter().enumerate() {
        if v.is_none() {
            continue;
        }
        let len = ends.partition_point(|&e| at[e] < *v);
        before[i] = len.checked_sub(1).map(|l| ends[l]);
        match ends.get_mut(len) {
            Some(e) => *e = i,
            None => ends.push(i),
        }
    }
    let mut stays = vec![false; at.len()];
    let mut i = ends.last().copied();
    while let Some(at) = i {
        stays[at] = true;
        i = before[at];
    }
    stays
}
