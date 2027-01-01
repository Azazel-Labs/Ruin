//! Input that waits for one update. Usually no user has any, and one user needs no allocation.

use super::User;
use crate::hash::Few;

#[derive(Debug)]
pub(super) struct Pending<T>(Few<(User, T)>);

impl<T> Default for Pending<T> {
    fn default() -> Self {
        Self(Few::Empty)
    }
}

impl<T> Pending<T> {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn get(&self, user: User) -> Option<&T> {
        self.0.iter().find(|(u, _)| *u == user).map(|(_, v)| v)
    }

    pub(super) fn set(&mut self, user: User, value: T) {
        if let Some((_, old)) = self.0.iter_mut().find(|(u, _)| *u == user) {
            *old = value;
        } else {
            self.0.push((user, value));
        }
    }

    pub(super) fn take(&mut self, user: User) -> Option<T> {
        let i = self.0.iter().position(|(u, _)| *u == user)?;
        Some(self.0.remove(i).1)
    }

    pub(super) fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.0.retain(|(_, v)| keep(v));
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}
