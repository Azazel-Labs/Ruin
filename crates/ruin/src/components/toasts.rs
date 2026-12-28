//! Toasts: short messages over the page's corner that go away by themselves.

use std::sync::atomic::Ordering;

use crate::atomic::AtomicU64;
use crate::components::Level;
#[cfg(any(feature = "im", feature = "widgets"))]
use crate::document::{Document, NodeId};
#[cfg(any(feature = "im", feature = "widgets"))]
use crate::dom::ElementState;

/// How long a toast shows unless it says otherwise, in seconds.
pub const TOAST_SECONDS: f64 = 5.0;

/// A message to show for a while: see [`Toasts`].
#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    text: String,
    level: Level,
    /// Infinite for one that stays until it's dismissed.
    seconds: f64,
}

impl Toast {
    /// A toast of `text`, at [`Level::Info`], for [`TOAST_SECONDS`].
    pub fn new(text: impl Into<String>) -> Toast {
        Toast {
            text: text.into(),
            level: Level::Info,
            seconds: TOAST_SECONDS,
        }
    }

    /// How much it says: its color. A screen reader says one that warns, or is an error, at once.
    pub fn level(mut self, level: Level) -> Toast {
        self.level = level;
        self
    }

    /// Shows it this long.
    pub fn seconds(mut self, seconds: f64) -> Toast {
        self.seconds = if seconds.is_nan() { TOAST_SECONDS } else { seconds };
        self
    }

    /// Shows it until the user closes it, or [`Toasts::dismiss`] does.
    pub fn stays(self) -> Toast {
        self.seconds(f64::INFINITY)
    }
}

impl<T: Into<String>> From<T> for Toast {
    fn from(text: T) -> Toast {
        Toast::new(text)
    }
}

/// Which toast one is, to dismiss it by: no two have the same number, which is never 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(pub u64);

/// The toasts an app shows: it keeps the list and adds to it from anywhere, and the front end that draws it takes
/// away those whose time is up or that the user closed.
///
/// ```
/// use ruin::components::{Level, Toast, Toasts};
///
/// let mut toasts = Toasts::new();
/// toasts.show("Saved");
/// let lost = toasts.show(Toast::new("Connection lost").level(Level::Error).stays());
/// toasts.dismiss(lost);
/// assert_eq!(toasts.len(), 1);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Toasts {
    pub(crate) list: Vec<(ToastId, Toast)>,
}

impl Toasts {
    pub fn new() -> Toasts {
        Toasts::default()
    }

    /// Shows `toast` (a [`Toast`], or its text) under the others.
    pub fn show(&mut self, toast: impl Into<Toast>) -> ToastId {
        // Not counted by list: an app may start a new one where another was drawn.
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = ToastId(NEXT.fetch_add(1, Ordering::Relaxed));
        self.list.push((id, toast.into()));
        id
    }

    /// Takes a toast away before its time. Returns whether it was still there.
    pub fn dismiss(&mut self, id: ToastId) -> bool {
        let before = self.list.len();
        self.list.retain(|(i, _)| *i != id);
        self.list.len() != before
    }

    /// Takes them all away.
    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The toasts there are, the oldest first.
    pub fn iter(&self) -> impl Iterator<Item = (ToastId, &Toast)> {
        self.list.iter().map(|(id, t)| (*id, t))
    }
}

/// How long each toast drawn in one place has left. It stops while a pointer is over them or the focus is in them.
#[cfg(any(feature = "im", feature = "widgets"))]
#[derive(Debug, Default)]
pub(crate) struct ToastClock {
    at: f64,
    held: bool,
    left: Vec<(ToastId, f64)>,
}

#[cfg(any(feature = "im", feature = "widgets"))]
impl ToastClock {
    /// Brings the clock to the page's time and returns the toasts of `toasts`, drawn in `node`, whose time is up. The
    /// page is asked for a frame when the next one's is ([`Document::wake_at`]).
    pub(crate) fn step(&mut self, doc: &mut Document, node: NodeId, toasts: &Toasts) -> Vec<ToastId> {
        let now = doc.time();
        let past = if self.held { 0.0 } else { (now - self.at).max(0.0) };
        self.at = now;
        let state = doc.tree().get(node).map(|n| n.state);
        self.held = state.is_some_and(|s| s.contains(ElementState::HOVER) || s.contains(ElementState::FOCUS_WITHIN));
        for (_, left) in &mut self.left {
            *left -= past;
        }
        self.left.retain(|(id, _)| toasts.list.iter().any(|(i, _)| i == id));
        for (id, toast) in &toasts.list {
            if !self.left.iter().any(|(i, _)| i == id) {
                self.left.push((*id, toast.seconds));
            }
        }
        if self.held {
            return Vec::new();
        }
        let next = self.left.iter().map(|&(_, l)| l).filter(|&l| l > 0.0);
        doc.wake_at(now + next.fold(f64::INFINITY, f64::min));
        self.left
            .iter()
            .filter(|&&(_, l)| l <= 0.0)
            .map(|&(id, _)| id)
            .collect()
    }
}

/// Puts what `toast` says and how much on `node`, its element, whose text is `label`.
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) fn write_toast(doc: &mut Document, node: NodeId, label: NodeId, toast: &Toast) {
    doc.set_text(label, &toast.text);
    for other in Level::ALL {
        doc.set_class(node, other.class(), other == toast.level);
    }
    // The others are said politely, by the element they're in.
    let urgent = matches!(toast.level, Level::Warn | Level::Error);
    doc.set_attr(node, "role", urgent.then_some("alert"));
}
