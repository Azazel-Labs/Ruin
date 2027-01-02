//! Which components' styles reach an element ([`Tree::styled_by`]), for front ends whose components have styles of their
//! own. What's written in a `<template>` is told by its place in the markup instead: see `style/component.rs`.

use std::sync::Arc;

use crate::dom::{Atom, NodeId, Tree};
use crate::hash::SlimMap;
use crate::{Change, SetError};

/// The lists of components, by slot. Empty, and free, until an element has one.
#[derive(Clone, Debug, Default)]
pub(crate) struct Styled {
    /// Each different list, once. The first is the empty one.
    lists: Vec<Arc<[Atom]>>,
    ids: SlimMap<Arc<[Atom]>, u32>,
    /// By slot index, 0 for none; shorter than the tree when its last slots have none.
    of: Vec<u32>,
}

impl Styled {
    #[inline]
    fn of(&self, slot: usize) -> &[Atom] {
        match self.of.get(slot) {
            None | Some(0) => &[],
            Some(&id) => &self.lists[id as usize],
        }
    }

    fn set(&mut self, slot: usize, by: &[Atom]) {
        let id = match (by.is_empty(), self.ids.get(by)) {
            (true, _) => 0,
            (_, Some(&id)) => id,
            _ => {
                if self.lists.is_empty() {
                    self.lists.push(Arc::new([]));
                }
                let list: Arc<[Atom]> = by.into();
                let id = self.lists.len() as u32;
                self.lists.push(list.clone());
                self.ids.insert(list, id);
                id
            }
        };
        if slot >= self.of.len() {
            if id == 0 {
                return;
            }
            self.of.resize(slot + 1, 0);
        }
        self.of[slot] = id;
    }

    /// Slot `to` has what `from` has: 0 for a slot there isn't.
    pub(crate) fn copy(&mut self, from: usize, to: usize) {
        if self.of.get(from).is_some_and(|&id| id != 0) {
            let by = self.lists[self.of[from] as usize].clone();
            self.set(to, &by);
        }
    }

    #[inline]
    pub(crate) fn clear(&mut self, slot: usize) {
        if let Some(id) = self.of.get_mut(slot) {
            *id = 0;
        }
    }
}

impl Tree {
    /// The components whose own styles reach element `id`, the one it's written in first: see [`Tree::set_styled_by`].
    #[inline]
    pub fn styled_by(&self, id: NodeId) -> &[Atom] {
        if self.styled.of.is_empty() || self.get(id).is_none() {
            return &[];
        }
        self.styled.of(id.index())
    }

    /// Says which components' own styles reach element `id`. Copies keep their original's. Restyling is the caller's.
    pub fn set_styled_by(&mut self, id: NodeId, components: &[Atom]) -> Change {
        if self.element(id).is_none() {
            return Change::Failed(match self.get(id) {
                Some(_) => SetError::NotTaken,
                None => SetError::Gone,
            });
        }
        if self.styled_by(id) == components {
            return Change::Unchanged;
        }
        self.styled.set(id.index(), components);
        self.touch(id, crate::dom::touched::Touch::Changed);
        Change::Changed
    }
}

#[cfg(test)]
mod tests;
