//! Ruin's document: a generational node arena, the strict HTML-shaped markup parser, and diagnostics with source
//! positions.

pub mod atom;
mod beside;
pub mod diag;
mod entities;
pub mod json;
mod letter;
pub mod markup;
pub mod site;
mod styled;
mod touched;
pub mod tree;

pub use crate::hash::{Few, Packed, SmallString};
pub use atom::{Atom, AtomMap, Atoms};
pub use beside::{Beside, Rendered, Side};
pub use diag::{Diagnostic, Severity, Source, SourceId, SourceText, Sources, Span};
pub use letter::{LETTER, LINE, Letter};
pub use markup::{Markup, Status, StyleBlock, StyleLink, parse};
pub use site::{CodeSite, SiteId};
#[doc(hidden)]
pub use touched::{Place, Touch};
pub use tree::{
    Attr, Classes, Dirty, Element, ElementState, GENERATED, Namespace, Node, NodeId, NodeKind, Tree, USERS, UserStates,
};
