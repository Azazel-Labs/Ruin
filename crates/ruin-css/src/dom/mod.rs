//! Ruin's document: a generational node arena, the strict HTML-shaped markup parser, and diagnostics with source
//! positions.

pub mod atom;
mod beside;
pub mod diag;
mod entities;
pub mod json;
pub mod markup;
pub mod site;
pub mod tree;

pub use crate::hash::{Few, Packed, SmallString};
pub use atom::{Atom, AtomMap, Atoms};
pub use beside::{Beside, Rendered, Side};
pub use diag::{Diagnostic, Severity, Source, SourceId, Sources, Span};
pub use markup::{Markup, Status, StyleBlock, StyleLink, parse};
pub use site::{CodeSite, SiteId};
pub use tree::{
    Attr, BACKDROP, Classes, Dirty, Element, ElementState, GENERATED, LETTER, LINE, Letter, Namespace, Node, NodeId,
    NodeKind, Tree, USERS, UserStates,
};
