//! What of the pointer's input a page keeps from what's behind it: a game, or another page.

use super::{Input, Response, User};
use crate::Change;
use crate::document::{Document, NodeId};
use crate::style::computed::{PointerEvents, Visibility};

/// What a page keeps of the input that comes to it, when there's a game or another page behind it: what
/// [`Response`]'s `taken` says. Set it with [`Document::set_takes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Takes {
    /// The pointer where the page shows something, and what it used of the rest. That's on its elements, and all over
    /// the page, but not beside it, when its `html` or `body` has a background or a modal dialog is open. An element with
    /// `pointer-events: none` lets the pointer by, and so does the see-through rest of a page: a HUD's.
    #[default]
    Shown,
    /// The pointer all over the page, see-through or not, as a window does: a menu's, or a dialog's. Keys and gamepad
    /// buttons that the page had no use for are still the host's, for one to close it say.
    Everywhere,
    /// Nothing. The page gets its input and does what it does with it, and the game gets the same: a panel over the whole
    /// screen that only watches.
    Nothing,
}

impl Takes {
    /// Every one of them, in order.
    pub const ALL: [Takes; 3] = [Takes::Shown, Takes::Everywhere, Takes::Nothing];
}

impl Document {
    /// Sets what the page keeps of its input from what's behind it: see [`Takes`].
    pub fn set_takes(&mut self, takes: Takes) -> Change {
        let change = Change::when(self.input.takes != takes);
        self.input.takes = takes;
        change
    }

    /// What the page keeps of its input: see [`Document::set_takes`].
    pub fn takes(&self) -> Takes {
        self.input.takes
    }

    /// Whether the page has the pointer at (`x`, `y`), or lets it by to what's behind, as [`Document::set_takes`] says.
    /// It's what `taken` is of a pointer that moves there with nothing held, for a host that asks before it sends one: an
    /// engine that looks for the topmost control under the mouse. Beside the page it's false, unless an element sticks out
    /// there. Before the page's first frame it's there as a whole, as nobody can tell.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        if self.current.is_none() {
            return self.input.takes != Takes::Nothing;
        }
        match self.input.takes {
            Takes::Nothing => false,
            Takes::Everywhere => self.is_on_page(x, y),
            Takes::Shown => self.on_element(self.hit_test(x, y)) || (self.is_on_page(x, y) && self.is_backed()),
        }
    }

    /// Whether a point is on the page rather than beside it.
    pub(super) fn is_on_page(&self, x: f32, y: f32) -> bool {
        self.current.as_ref().is_some_and(|(frame, _)| {
            let (width, height) = frame.layout.size;
            (0.0..width).contains(&x) && (0.0..height).contains(&y)
        })
    }

    /// Whether the page is there all over: it has a background of its own, its root's or its body's, or a modal dialog, which
    /// nothing behind it is to be used beside.
    fn is_backed(&self) -> bool {
        if self.modal().is_some() {
            return true;
        }
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let roots = |under: NodeId| self.tree.children(under).filter(|&n| self.fills_page(n));
        let backed = |n: NodeId| {
            frame.styles.get(n).is_some_and(|s| {
                s.pointer_events != PointerEvents::None
                    && s.visibility == Visibility::Visible
                    && (s.background_image.is_some() || s.background_color.resolve(s.color).a > 0.0)
            })
        };
        // A page may leave out either tag.
        roots(self.tree.root()).any(|n| backed(n) || roots(n).any(backed))
    }

    /// Whether the page keeps `input` for where it is, whatever it does with it: asked before it does. A press on the page
    /// holds the pointer until it's let go, beside the page too.
    pub(super) fn keeps(&self, user: User, input: &Input<'_>) -> bool {
        let user = self.acting_as(user);
        let everywhere = match self.input.takes {
            Takes::Nothing => return false,
            Takes::Everywhere => true,
            Takes::Shown => false,
        };
        let on_page = |(x, y): (f32, f32)| self.is_on_page(x, y);
        let there = match input {
            Input::PointerDown { pointer: p, .. } => on_page((p.x, p.y)),
            Input::PointerMove(p) => on_page((p.x, p.y)) || self.pressed_on_page(user, p, None),
            Input::PointerUp { pointer: p, button } => {
                on_page((p.x, p.y)) || self.pressed_on_page(user, p, Some(*button))
            }
            Input::Wheel { .. } => everywhere && self.users[user.index()].pointer.is_none_or(on_page),
            Input::Gesture(g) => everywhere && on_page((g.x, g.y)),
            _ => false,
        };
        there && (everywhere || self.is_backed())
    }

    /// `r`, of input that the page [keeps](Document::keeps) or not, as [`Document::set_takes`] has it.
    pub(super) fn as_taken(&self, kept: bool, mut r: Response) -> Response {
        r.taken = (r.taken || kept) && self.input.takes != Takes::Nothing;
        r
    }
}

#[cfg(test)]
mod tests;
