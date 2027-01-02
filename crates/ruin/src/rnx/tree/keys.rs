//! Tells of a list whose items moved and have no `key`, when something in them stays behind: a state, what's typed in a
//! field. Most lists without keys lose nothing by it, and nothing is said of those.

use std::rc::Rc;
use std::sync::Arc;

use super::{Build, Sort};
use crate::rnx::hooks::is_alike;
use crate::rnx::markup::Site;
use crate::rnx::node::{Child, Made};
use crate::rnx::report::Problems;

/// The most items that are compared with each other.
const MOST: usize = 200;
/// The elements that have something of the user's.
const KEEPERS: [&str; 5] = ["input", "textarea", "select", "details", "dialog"];

impl Build<'_> {
    /// `now` is list `id` of this build.
    pub(super) fn look_at_keys(&mut self, id: u32, now: &Rc<[Child]>) {
        if now.iter().any(has_key) {
            return;
        }
        let was = self.tree.lists.get(&id).cloned();
        self.lists.push((id, now.clone()));
        let Some(was) = was.filter(|was| !Rc::ptr_eq(was, now) && was.len().max(now.len()) <= MOST) else {
            return;
        };
        let Some(at) = first_moved(&was, now) else { return };
        let Some(site) = now[at..].iter().chain(&was[at..]).find_map(site_of) else {
            return;
        };
        let is_known = self.tree.keyless.iter().any(|s| Arc::ptr_eq(s, site));
        if !is_known && self.keeps_something(id) {
            self.tree.keyless.push(site.clone());
        }
    }

    /// Whether anything in list `id` of the page as it is has something that stays where it is.
    fn keeps_something(&self, id: u32) -> bool {
        let inside = self.tree.places.iter().filter(|(place, _)| place.parent == id);
        inside.into_iter().any(|(place, (id, _))| {
            let keeps = match &place.kind {
                Sort::Element(tag) => KEEPERS.contains(&&**tag),
                Sort::Component(_) => self.tree.instances.get(id).is_some_and(|i| i.hooks.remembers()),
                Sort::List | Sort::BuiltIn(_) => false,
            };
            keeps || self.keeps_something(*id)
        })
    }

    /// What's wrong with the keys of what's in the page.
    pub(super) fn keyless(&self) -> Problems {
        let mut all = Problems::default();
        for site in &self.tree.keyless {
            let message = format!(
                "the items of this list moved, and what they remember stayed where it was: give `<{}>` a `key` that's the \
                 item's own, as `key={{it.id}}`",
                site.tag
            );
            all.append(&self.program.at("missing-key", site, message).into_warnings());
        }
        all
    }
}

fn has_key(child: &Child) -> bool {
    match child {
        Child::Element(node) => node.key.is_some(),
        Child::Component(call) => call.key.is_some(),
        _ => false,
    }
}

/// The first thing in `child`, where a key would go.
fn site_of(child: &Child) -> Option<&Arc<Site>> {
    match child {
        Child::Nothing | Child::Text(_) => None,
        Child::Element(node) => Some(&node.site),
        Child::Component(call) => Some(&call.site),
        Child::List(list) | Child::Each(list) => list.iter().find_map(site_of),
    }
}

/// Where items begin to be at another place than they were. None when the list only got longer or shorter at its end, or when
/// it can't be told from items that changed.
fn first_moved(was: &[Child], now: &[Child]) -> Option<usize> {
    let at = was.iter().zip(now).position(|(a, b)| !is_same(a, b))?;
    let (was, now) = (&was[at..], &now[at..]);
    let all_same = |a: &[Child], b: &[Child]| a.iter().zip(b).all(|(a, b)| is_same(a, b));
    let is_moved = if was.len() > now.len() {
        // Some were taken out, here or further on.
        in_order(now, was)
    } else if was.len() < now.len() {
        in_order(was, now)
    } else {
        let mut left: Vec<&Child> = was.iter().collect();
        now.iter().all(|item| {
            let found = left.iter().position(|other| is_same(item, other));
            found.map(|i| left.swap_remove(i)).is_some()
        }) && !all_same(was, now)
    };
    is_moved.then_some(at)
}

/// Whether all of `some` are in `all`, in that order.
fn in_order(some: &[Child], all: &[Child]) -> bool {
    let mut all = all.iter();
    some.iter().all(|item| all.any(|other| is_same(item, other)))
}

/// Whether both look the same, as far as can be told.
fn is_same(a: &Child, b: &Child) -> bool {
    let all = |a: &[Child], b: &[Child]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| is_same(a, b));
    match (a, b) {
        (Child::Nothing, Child::Nothing) => true,
        (Child::Text(a), Child::Text(b)) => a == b,
        (Child::Element(a), Child::Element(b)) => {
            Arc::ptr_eq(&a.site, &b.site) && a.attrs == b.attrs && all(&a.children, &b.children)
        }
        (Child::Component(a), Child::Component(b)) => {
            Arc::ptr_eq(&a.site, &b.site) && is_given_the_same(&a.props, &b.props)
        }
        (Child::List(a), Child::List(b)) | (Child::Each(a), Child::Each(b)) => all(a, b),
        _ => false,
    }
}

fn is_given_the_same(a: &rune::Value, b: &rune::Value) -> bool {
    use rune::runtime::Object;
    let (Ok(a), Ok(b)) = (a.borrow_ref::<Object>(), b.borrow_ref::<Object>()) else {
        return true;
    };
    a.len() == b.len()
        && a.iter().all(|(name, a)| {
            let Some(b) = b.get(name.as_str()) else { return false };
            match (a.borrow_ref::<Made>(), b.borrow_ref::<Made>()) {
                (Ok(a), Ok(b)) => is_same(&a.0, &b.0),
                _ => is_alike(a, b),
            }
        })
}
