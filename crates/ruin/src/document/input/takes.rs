//! What of the pointer's input a page keeps from what's behind it: a game, or another page.

use super::{Input, Response};
use crate::Change;
use crate::document::{Document, NodeId};
use crate::style::computed::{PointerEvents, Visibility};

/// What a page keeps of the input that comes to it, when there's a game or another page behind it: what
/// [`Response`]'s `taken` says. Set it with [`Document::set_takes`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Takes {
    /// The pointer where the page shows something, and what it used of the rest. That's on its elements, and all over
    /// it when its `html` or `body` has a background, or a modal dialog is open. An element with `pointer-events: none` lets the pointer by, and so
    /// does the see-through rest of a page: a HUD's.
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
    /// It's what `taken` is of a pointer that moves there, for a host that asks before it sends one: an engine that looks
    /// for the topmost control under the mouse. Before the page's first frame it's there as a whole, as nobody can tell.
    pub fn covers(&self, x: f32, y: f32) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return self.input.takes != Takes::Nothing;
        };
        match self.input.takes {
            Takes::Nothing => false,
            Takes::Everywhere => x >= 0.0 && y >= 0.0 && x < frame.viewport.width && y < frame.viewport.height,
            Takes::Shown => self.shows_at(self.hit_test(x, y)),
        }
    }

    /// Whether the page shows something where `hit` is what the pointer's on.
    pub(super) fn shows_at(&self, hit: Option<NodeId>) -> bool {
        hit.is_some_and(|n| !self.fills_page(n)) || self.is_backed()
    }

    /// Whether the page is there all over: it has a background of its own, its root's or its body's, or a modal dialog, which
    /// nothing behind it is to be used beside.
    pub(super) fn is_backed(&self) -> bool {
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

    /// `r`, which `input` came to, as [`Document::set_takes`] has it.
    pub(super) fn as_taken(&self, input: &Input<'_>, mut r: Response) -> Response {
        match self.input.takes {
            Takes::Shown => {}
            Takes::Everywhere => {
                r.taken |= matches!(
                    input,
                    Input::PointerMove(_)
                        | Input::PointerDown { .. }
                        | Input::PointerUp { .. }
                        | Input::Wheel { .. }
                        | Input::Gesture(_)
                );
            }
            Takes::Nothing => r.taken = false,
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Viewport;
    use crate::document::{Button, Pointer, User};

    const U: User = User::FIRST;

    fn page(html: &str) -> Document {
        let mut doc = Document::from_html("hud", html);
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        doc
    }

    const HUD: &str = r#"<style>
        body { margin: 0 } div { position: absolute; width: 100px; height: 100px }
        #frame { left: 0; width: 400px; height: 300px; pointer-events: none }
        #button { left: 50px; top: 50px; pointer-events: auto } #off { left: 200px; visibility: hidden }
        </style><div id="frame"><div id="button">Go</div><div id="off"></div></div>"#;

    fn moved(doc: &mut Document, x: f32, y: f32) -> bool {
        let taken = doc.input(U, Input::PointerMove(Pointer::mouse(x, y))).taken;
        assert_eq!(doc.covers(x, y), taken, "asked before and told after, at {x}, {y}");
        taken
    }

    fn pressed(doc: &mut Document, x: f32, y: f32) -> [bool; 2] {
        let pointer = Pointer::mouse(x, y);
        let button = Button::Primary;
        [
            doc.input(U, Input::PointerDown { pointer, button }).taken,
            doc.input(U, Input::PointerUp { pointer, button }).taken,
        ]
    }

    #[test]
    fn what_a_page_does_not_show_lets_the_pointer_by() {
        let mut doc = page(HUD);
        assert!(moved(&mut doc, 100.0, 100.0));
        assert_eq!(pressed(&mut doc, 100.0, 100.0), [true; 2]);
        assert!(!moved(&mut doc, 20.0, 20.0), "its frame says pointer-events: none");
        assert!(!moved(&mut doc, 210.0, 20.0), "it isn't visible");
        assert!(!moved(&mut doc, 390.0, 290.0));
        assert_eq!(pressed(&mut doc, 390.0, 290.0), [false; 2]);
    }

    #[test]
    fn a_page_with_a_background_is_there_all_over() {
        let with = |style: &str| format!("<html><head><style>{style}</style></head><body>{HUD}</body></html>");
        for style in [
            "body { background: #123 }",
            "html { background: linear-gradient(red, blue) }",
            "body { background: currentColor }",
        ] {
            let mut doc = page(&with(style));
            assert!(moved(&mut doc, 390.0, 290.0), "{style}");
            assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2], "{style}");
        }
        for style in [
            "body { background: transparent }",
            "body { background: #123; pointer-events: none }",
        ] {
            assert!(!moved(&mut page(&with(style)), 390.0, 290.0), "{style}");
        }
    }

    #[test]
    fn beside_a_modal_dialog_nothing_gets_by() {
        let mut doc = page("<dialog id=d>Quit?</dialog>");
        assert!(!moved(&mut doc, 390.0, 290.0));
        let dialog = doc.element_by_id("d").expect("it's there");
        doc.show_modal(U, dialog);
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        assert!(moved(&mut doc, 390.0, 290.0));
        assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2]);
    }

    #[test]
    fn a_page_can_take_the_pointer_everywhere_or_nowhere() {
        let mut doc = page(HUD);
        assert!(doc.set_takes(Takes::Everywhere).changed());
        assert!(!doc.set_takes(Takes::Everywhere).changed());
        assert!(moved(&mut doc, 390.0, 290.0));
        assert_eq!(pressed(&mut doc, 390.0, 290.0), [true; 2]);
        assert!(doc.input(U, Input::Wheel { dx: 0.0, dy: 40.0 }).taken);
        assert!(!doc.covers(401.0, 20.0), "that's not on it");

        doc.set_takes(Takes::Nothing);
        assert!(!moved(&mut doc, 100.0, 100.0));
        assert_eq!(pressed(&mut doc, 100.0, 100.0), [false; 2]);
        let button = doc.element_by_id("button");
        assert!(
            button.is_some() && doc.hovered(U) == button,
            "it hears of it all the same"
        );
    }
}
