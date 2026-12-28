//! Document-scoped class handles and the single mutation path shared with string-based edits.

use crate::Change;
use crate::atomic::AtomicU64;
use crate::document::Document;
use crate::dom::{Atom, Attr, NodeId, Span};
use crate::style::Feature;
use std::sync::atomic::Ordering;

static NEXT_SCOPE: AtomicU64 = AtomicU64::new(1);

pub(crate) fn new_scope() -> u64 {
    let mut current = NEXT_SCOPE.load(Ordering::Relaxed);
    loop {
        let next = current.checked_add(1).expect("document handle identities exhausted");
        match NEXT_SCOPE.compare_exchange_weak(current, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return current,
            Err(actual) => current = actual,
        }
    }
}

/// A registered class name in one document. Copying this value is cheap and does not hash its name.
/// It stays valid for that document's lifetime, including when the document moves to another thread.
/// It cannot be used with a different document, including a replacement page after live reload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClassId {
    scope: u64,
    atom: Atom,
}

/// Why a class registration or typed class operation was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassError {
    /// A class token must be nonempty and contain no ASCII whitespace.
    InvalidName,
    /// The class belongs to another document or an earlier page replaced during reload.
    ForeignClass,
    /// The node is no longer in this document.
    StaleNode,
    /// A text node or document root cannot have classes.
    NotAnElement,
}

impl std::fmt::Display for ClassError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidName => "a class name must be one nonempty token without ASCII whitespace",
            Self::ForeignClass => "the class handle belongs to another document",
            Self::StaleNode => "the node is no longer in the document",
            Self::NotAnElement => "only elements can have classes",
        })
    }
}
impl std::error::Error for ClassError {}

impl Document {
    /// Registers a case-sensitive class token. Registering the same name again returns the same handle.
    /// This only interns the name; it does not change any element or invalidate a frame.
    pub fn class(&mut self, name: &str) -> Result<ClassId, ClassError> {
        if name.is_empty() || name.bytes().any(|b| b.is_ascii_whitespace()) {
            return Err(ClassError::InvalidName);
        }
        Ok(ClassId {
            scope: self.handle_scope,
            atom: self.atoms.intern(name),
        })
    }

    /// The name registered by [`Document::class`], rejecting handles from other documents.
    pub fn class_name(&self, class: ClassId) -> Result<&str, ClassError> {
        self.check_class(class)?;
        Ok(self.atoms.name(class.atom))
    }

    /// Whether an element has a registered class, rejecting foreign handles and removed/non-element nodes.
    pub fn has_class_id(&self, node: NodeId, class: ClassId) -> Result<bool, ClassError> {
        self.check_class_node(node, class)?;
        Ok(self.tree.element(node).expect("checked element").has_class(class.atom))
    }

    /// Adds or removes a registered class. Both class selectors and
    /// selectors that read the `class` attribute are invalidated, including those affecting descendants.
    /// The handle must come from this document; invalid input leaves the tree and pending damage unchanged.
    pub fn set_class_id(&mut self, node: NodeId, class: ClassId, on: bool) -> Change<ClassError> {
        match self.check_class_node(node, class) {
            Ok(()) => Change::when(self.set_class_atom(node, class.atom, on)),
            Err(why) => Change::Failed(why),
        }
    }

    fn check_class(&self, class: ClassId) -> Result<(), ClassError> {
        if class.scope != self.handle_scope {
            return Err(ClassError::ForeignClass);
        }
        Ok(())
    }

    fn check_class_node(&self, node: NodeId, class: ClassId) -> Result<(), ClassError> {
        self.check_class(class)?;
        let n = self.tree.get(node).ok_or(ClassError::StaleNode)?;
        if n.element().is_none() {
            return Err(ClassError::NotAnElement);
        }
        Ok(())
    }

    fn set_class_atom(&mut self, node: NodeId, class: Atom, on: bool) -> bool {
        let Some(e) = self.tree.element_mut(node) else {
            return false;
        };
        if e.has_class(class) == on {
            return false;
        }
        if on {
            e.classes.push(class);
        } else {
            e.classes.retain(|&c| c != class);
        }
        // The attribute spelled again from the classes, in place.
        let name = self.atoms.intern("class");
        let at = match e.attrs.iter().position(|a| a.name == name) {
            Some(i) => i,
            None => {
                e.attrs.push(Attr {
                    name,
                    value: "".into(),
                    value_span: Span::default(),
                });
                e.attrs.len() - 1
            }
        };
        let value = &mut e.attrs[at].value;
        value.clear();
        for (k, &c) in e.classes.iter().enumerate() {
            if k > 0 {
                value.push(' ');
            }
            value.push_str(self.atoms.name(c));
        }
        self.restyle_from(node, &[Feature::Class(class), Feature::Attr(name)]);
        true
    }
}
