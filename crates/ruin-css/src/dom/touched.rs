//! Which nodes changed, for what keeps a copy of the page in step with it (`ruin::cast`): nothing until it asks.

use std::sync::atomic::Ordering;

use super::NodeId;
use crate::atomic::AtomicU64;

/// The least a tree remembers. Past this, and past a few times its nodes, looking at every node is as quick.
const LEAST: usize = 4096;

/// What happened to a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch {
    /// Something of it may have changed: its content, its attributes, its place, or its first or last child.
    Changed,
    /// Its animations start again.
    Restarted,
}

/// How far a reader has read of what happened to a tree: see [`super::Tree::watch`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    tree: u64,
    at: u64,
}

impl Place {
    /// Whether both are of one tree.
    pub fn same_tree(self, other: Place) -> bool {
        self.tree == other.tree
    }
}

/// The nodes touched since something started to watch, oldest first.
#[derive(Debug, Default)]
pub(super) struct Touched {
    /// Tells trees apart; 0 while nothing watches.
    tree: u64,
    /// How many were forgotten from the start of the list.
    forgotten: u64,
    /// How far the last reader is: what's after it hasn't been read.
    read: u64,
    list: Vec<(NodeId, Touch)>,
}

/// A copy of a tree is another tree: nobody watches it yet.
impl Clone for Touched {
    fn clone(&self) -> Touched {
        Touched::default()
    }
}

impl Touched {
    #[inline]
    pub fn on(&self) -> bool {
        self.tree != 0
    }

    pub fn push(&mut self, node: NodeId, what: Touch, nodes: usize) {
        if self.list.last() == Some(&(node, what)) && self.end() > self.read {
            return;
        }
        if self.list.len() >= LEAST.max(nodes * 4) {
            // The older half goes. A reader that keeps up has read it.
            let half = self.list.len() / 2;
            self.list.drain(..half);
            self.forgotten += half as u64;
        }
        self.list.push((node, what));
    }

    pub fn watch(&mut self) -> Place {
        static TREES: AtomicU64 = AtomicU64::new(1);
        if self.tree == 0 {
            self.tree = TREES.fetch_add(1, Ordering::Relaxed);
        }
        self.read = self.end();
        Place {
            tree: self.tree,
            at: self.read,
        }
    }

    fn end(&self) -> u64 {
        self.forgotten + self.list.len() as u64
    }

    pub fn since(&self, place: Place) -> Option<&[(NodeId, Touch)]> {
        if place.tree != self.tree {
            return None;
        }
        let from = place.at.checked_sub(self.forgotten)?;
        self.list.get(from as usize..)
    }
}
