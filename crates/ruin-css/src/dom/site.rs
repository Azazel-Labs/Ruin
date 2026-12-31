//! Where code built a node: the file, line and column of the call that made it, as Rust's `#[track_caller]`
//! gives it, or C's `__FILE__` and `__LINE__`. Markup has [`crate::dom::SourceId`] and a span instead.

use std::borrow::Cow;
use std::fmt;
use std::num::NonZeroU32;
use std::panic::Location;

use crate::hash::SlimMap;

/// A place in code: a file, a line and a column, and the function when the language says (C's `__func__`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CodeSite {
    pub file: Cow<'static, str>,
    /// One-based.
    pub line: u32,
    /// One-based; 0 when the language doesn't say (C).
    pub column: u32,
    pub function: Option<Cow<'static, str>>,
}

impl CodeSite {
    /// The place that called the function this is in, through every `#[track_caller]` function between.
    #[track_caller]
    pub fn caller() -> CodeSite {
        Location::caller().into()
    }
}

impl From<&'static Location<'static>> for CodeSite {
    fn from(at: &'static Location<'static>) -> CodeSite {
        CodeSite {
            file: Cow::Borrowed(at.file()),
            line: at.line(),
            column: at.column(),
            function: None,
        }
    }
}

/// `file:line:column`, and ` in function` when there is one.
impl fmt::Display for CodeSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.file, self.line)?;
        if self.column > 0 {
            write!(f, ":{}", self.column)?;
        }
        if let Some(function) = &self.function {
            write!(f, " in {function}")?;
        }
        Ok(())
    }
}

/// A [`CodeSite`] kept by a tree: each different site is kept once, however many nodes it built.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SiteId(NonZeroU32);

impl SiteId {
    /// Its place among the tree's sites, in the order they were first set.
    #[doc(hidden)]
    pub fn index(self) -> usize {
        self.0.get() as usize - 1
    }
}

/// The code sites of a tree's nodes, by slot. Empty, and free, until code sets one.
#[derive(Clone, Debug, Default)]
pub(crate) struct Sites {
    list: Vec<CodeSite>,
    ids: SlimMap<CodeSite, SiteId>,
    /// By slot index; shorter than the tree when its last slots have none.
    of: Vec<Option<SiteId>>,
}

impl Sites {
    pub(crate) fn intern(&mut self, site: CodeSite) -> SiteId {
        if let Some(&id) = self.ids.get(&site) {
            return id;
        }
        self.list.push(site.clone());
        let id = SiteId(NonZeroU32::new(self.list.len() as u32).expect("a tree has fewer than 2^32 sites"));
        self.ids.insert(site, id);
        id
    }

    pub(crate) fn get(&self, id: SiteId) -> &CodeSite {
        &self.list[id.index()]
    }

    #[inline]
    pub(crate) fn of(&self, slot: usize) -> Option<SiteId> {
        self.of.get(slot).copied().flatten()
    }

    pub(crate) fn set(&mut self, slot: usize, id: Option<SiteId>) {
        if slot >= self.of.len() {
            if id.is_none() {
                return;
            }
            self.of.resize(slot + 1, None);
        }
        self.of[slot] = id;
    }
}

#[cfg(test)]
mod tests {
    use crate::dom::tree::{Element, NodeKind, Tree};
    use crate::dom::{Atoms, CodeSite, Span};

    #[test]
    fn sites_follow_copies_and_go_with_their_nodes() {
        let mut atoms = Atoms::default();
        let mut tree = Tree::new();
        let root = tree.root();
        let div = tree.create(NodeKind::Element(Element::new(atoms.intern("div"))), Span::default());
        tree.append(root, div);
        assert!(tree.site(div).is_none());
        let here = CodeSite::caller();
        tree.set_site(div, here.clone());
        assert_eq!(tree.site(div), Some(&here));
        assert!(here.file.ends_with("site.rs") && here.line > 0 && here.column > 0);
        // One place in code is kept once, however many nodes it built.
        let copy = tree.clone_subtree(div);
        assert_eq!(tree.site(copy), Some(&here));
        assert_eq!(tree.site_id(copy), tree.site_id(div));
        // A removed node's slot, used again, starts with none.
        tree.remove(div);
        assert!(tree.site(div).is_none());
        let next = tree.create(NodeKind::Text("x".into()), Span::default());
        assert!(tree.site(next).is_none());
        tree.clear_site(copy);
        assert!(tree.site(copy).is_none());
        let c = CodeSite {
            file: "menu.c".into(),
            line: 7,
            column: 0,
            function: Some("draw".into()),
        };
        assert_eq!(c.to_string(), "menu.c:7 in draw");
    }
}
