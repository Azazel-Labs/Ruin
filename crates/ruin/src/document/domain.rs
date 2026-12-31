//! Focus domains: documents that share each user's focus, as an editor's panels do, apart from documents that
//! keep their own, as a game running inside that editor does. Without one, every document keeps its own focus.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use crate::atomic::AtomicU64;
use crate::dom::USERS;

use crate::document::{Document, FocusFrom, User};

/// A group of documents that share each user's focus: focusing an element in one takes that user's focus out of
/// the others, so at most one of them has it, as one window's panels do. Documents in other domains (or in
/// none) keep their own: a game's UI playing inside an editor focuses its elements without moving the editor's
/// focus, though both are Ruin documents.
///
/// A domain doesn't route input: which documents get a user's keys is the host's to say. Within a domain, the
/// one whose [`Document::focused`] is `Some` for that user is where they go.
///
/// It's a cheap handle: clones are the same domain, and it can go to other threads with the documents.
#[derive(Clone, Default)]
pub struct FocusDomain(Arc<Shared>);

#[derive(Default)]
struct Shared {
    /// For each user, the member holding their focus; 0 for none.
    holders: [AtomicU64; USERS as usize],
    /// The last member number handed out.
    members: AtomicU64,
}

impl FocusDomain {
    /// A new domain, with no documents in it yet.
    pub fn new() -> FocusDomain {
        FocusDomain::default()
    }

    /// Whether `self` and `other` are the same domain.
    pub fn same(&self, other: &FocusDomain) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Whether a document in the domain has `user`'s focus.
    pub fn is_focused(&self, user: User) -> bool {
        self.holder(user) != 0
    }

    fn holder(&self, user: User) -> u64 {
        self.0.holders[user.index()].load(Ordering::Acquire)
    }
}

impl fmt::Debug for FocusDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("FocusDomain").field(&Arc::as_ptr(&self.0)).finish()
    }
}

/// A document's place in a domain.
#[derive(Debug)]
pub(crate) struct Membership {
    domain: FocusDomain,
    /// This document's number in it, from 1.
    id: u64,
}

impl Document {
    /// Puts the document in `domain`, out of the one it was in: from now on it shares each user's focus with the
    /// other documents there (see [`FocusDomain`]). The document keeps a user's focus only if no other document
    /// there has it; otherwise it's taken away now.
    pub fn join_focus_domain(&mut self, domain: &FocusDomain) {
        if self.domain.as_ref().is_some_and(|m| m.domain.same(domain)) {
            return;
        }
        self.leave_focus_domain();
        let id = domain.0.members.fetch_add(1, Ordering::Relaxed) + 1;
        self.domain = Some(Membership {
            domain: domain.clone(),
            id,
        });
        for i in 1..=USERS {
            let user = User::new(i).expect("a user");
            if self.held_focus(user).is_some() {
                let free = domain.0.holders[user.index()].compare_exchange(0, id, Ordering::AcqRel, Ordering::Acquire);
                if free.is_err() {
                    self.move_focus(user, None, FocusFrom::Script);
                }
            }
        }
    }

    /// Takes the document out of its focus domain, if it's in one: it keeps its users' focus, its own again.
    pub fn leave_focus_domain(&mut self) {
        let Some(m) = self.domain.take() else {
            return;
        };
        for h in &m.domain.0.holders {
            let _ = h.compare_exchange(m.id, 0, Ordering::AcqRel, Ordering::Acquire);
        }
    }

    /// The focus domain the document is in, if any.
    pub fn focus_domain(&self) -> Option<&FocusDomain> {
        self.domain.as_ref().map(|m| &m.domain)
    }

    /// For live reload: puts the document in `old`'s domain, if it's in one and this isn't, to take over the
    /// focus it holds there; [`Document::let_go_of_domain`] lets go of what's left of `old`'s once it has.
    pub(crate) fn join_domain_of(&mut self, old: &Document) {
        if let (None, Some(m)) = (&self.domain, &old.domain) {
            let id = m.domain.0.members.fetch_add(1, Ordering::Relaxed) + 1;
            self.domain = Some(Membership {
                domain: m.domain.clone(),
                id,
            });
        }
    }

    /// For live reload: lets go of the focus `old`, the page this document replaces, still holds in their domain
    /// (one whose focused element is gone from this version).
    pub(crate) fn let_go_of_domain(&self, old: &Document) {
        if let (Some(mine), Some(m)) = (&self.domain, &old.domain)
            && mine.domain.same(&m.domain)
        {
            for h in &m.domain.0.holders {
                let _ = h.compare_exchange(m.id, 0, Ordering::AcqRel, Ordering::Acquire);
            }
        }
    }

    /// Whether another document in this one's domain took `user`'s focus since this one last had it: its
    /// element still holds the focus here until [`Document::sync_focus_domain`].
    pub(crate) fn focus_lost(&self, user: User) -> bool {
        self.domain.as_ref().is_some_and(|m| m.domain.holder(user) != m.id)
    }

    /// Tells the document's domain that `user`'s focus moved here to an element, or away with `None`.
    pub(crate) fn claim_focus(&mut self, user: User, focused: bool) {
        if let Some(m) = &self.domain {
            let h = &m.domain.0.holders[user.index()];
            if focused {
                h.store(m.id, Ordering::Release);
            } else {
                let _ = h.compare_exchange(m.id, 0, Ordering::AcqRel, Ordering::Acquire);
            }
        }
    }

    /// Takes away the focus another document in the domain took: the element stops matching `:focus`, editing
    /// in it ends, and the user's on-screen keyboard closes.
    pub(crate) fn sync_focus_domain(&mut self) {
        if self.domain.is_none() {
            return;
        }
        for i in 1..=USERS {
            let user = User::new(i).expect("a user");
            if self.held_focus(user).is_some() && self.focus_lost(user) {
                // Not this document's to give up in the domain: another has it.
                let m = self.domain.take();
                self.move_focus(user, None, FocusFrom::Script);
                self.domain = m;
            }
        }
    }
}

impl Drop for Document {
    fn drop(&mut self) {
        self.leave_focus_domain();
    }
}

#[cfg(test)]
mod tests;
