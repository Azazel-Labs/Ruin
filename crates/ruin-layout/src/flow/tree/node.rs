//! UI node types and related data structures.
//!
//! Layouts are composed of multiple nodes, which live in a tree-like data structure.

use core::num::NonZeroU32;

/// A type representing the id of a single node in a tree of nodes
///
/// Internally it is a u32 (no tree has more nodes, and per-node tables of ids stay small), and a `NodeId` can be
/// converted to and from a u64 or usize if needed. It's kept with its bits turned over, which is zero for no node: an
/// `Option<NodeId>` is no bigger.
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct NodeId(NonZeroU32);

const _: () = assert!(size_of::<Option<NodeId>>() == 4);

impl core::fmt::Debug for NodeId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("NodeId").field(&!self.0.get()).finish()
    }
}

impl NodeId {
    /// Create a new NodeId from a u64 value
    #[inline]
    pub const fn new(val: u64) -> Self {
        match NonZeroU32::new(!(val as u32)) {
            Some(id) => Self(id),
            None => Self(NonZeroU32::MIN),
        }
    }
}

impl From<u64> for NodeId {
    #[inline]
    fn from(raw: u64) -> Self {
        Self::new(raw)
    }
}
impl From<NodeId> for u64 {
    #[inline]
    fn from(id: NodeId) -> Self {
        u64::from(!id.0.get())
    }
}
impl From<usize> for NodeId {
    #[inline]
    fn from(raw: usize) -> Self {
        Self::new(raw as u64)
    }
}
impl From<NodeId> for usize {
    #[inline]
    fn from(id: NodeId) -> Self {
        !id.0.get() as usize
    }
}
