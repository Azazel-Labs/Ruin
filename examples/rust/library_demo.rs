//! The game library's shelf and its pick, kept together. The shelf scrolls and settles on a cover by itself: that's
//! CSS (`scroll-snap-type`, and a view timeline that turns each cover by where it is). Which game is picked is a
//! radio per cover, checked by a click or the arrow keys. This app sends the shelf to a cover the page picked, and
//! picks the cover in the middle as the shelf is swiped.

use ruin::{Document, FocusFrom, NodeId, User};

/// How far apart the covers are on the shelf, in pixels: the page's `--step`.
const STEP: f32 = 180.0;

pub struct LibraryDemo {
    shelf: Option<NodeId>,
    /// The radios that pick each game, in the shelf's order.
    radios: Vec<NodeId>,
    /// The game picked when the app last looked, to tell a pick the page made.
    picked: usize,
    /// How far the shelf still was, a frame ago, from the cover it was sent to; `None` when a hand moves it.
    left: Option<f32>,
    time: f64,
}

impl LibraryDemo {
    pub fn new(doc: &mut Document) -> LibraryDemo {
        let games = ["emberfall", "tide", "starfold", "pines", "drift", "frost", "sandsea"];
        let radio = |doc: &Document, game| {
            let cover = doc.element_by_id(game)?;
            let input = doc.atoms().get("input")?;
            let tree = doc.tree();
            tree.children(cover)
                .find(|&n| tree.element(n).is_some_and(|e| e.tag == input))
        };
        let radios: Vec<NodeId> = games.iter().filter_map(|g| radio(doc, g)).collect();
        let demo = LibraryDemo {
            shelf: doc.element_by_id("shelf"),
            picked: checked(doc, &radios).unwrap_or(0),
            radios,
            left: None,
            time: f64::NEG_INFINITY,
        };
        // The first frame has the picked game in the middle: before it, there is nothing to glide from.
        if let Some(shelf) = demo.shelf {
            doc.scroll_to(shelf, (demo.picked as f32 * STEP, 0.0));
        }
        demo
    }
}

/// Which of `radios` is checked.
fn checked(doc: &Document, radios: &[NodeId]) -> Option<usize> {
    radios.iter().position(|&r| doc.checked(r) == Some(true))
}

impl crate::samples::App for LibraryDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let Some(shelf) = self.shelf else { return };
        // Not laid out yet.
        if doc.scroll_range(shelf).is_none() || time <= self.time {
            return;
        }
        self.time = time;
        // A game the page picked, by a click on its cover or an arrow key: the shelf goes to it.
        if let Some(k) = checked(doc, &self.radios)
            && k != self.picked
        {
            self.picked = k;
            self.left = Some(f32::INFINITY);
            doc.scroll_to(shelf, (k as f32 * STEP, 0.0));
            return;
        }
        let at = doc.scroll_offset(shelf).0;
        // On its way there it passes other covers without picking them, unless a hand stops it or turns it back.
        if let Some(before) = self.left {
            let left = (self.picked as f32 * STEP - at).abs();
            if left > 0.5 && left < before {
                self.left = Some(left);
                return;
            }
            self.left = None;
        }
        // Swiped: the cover in the middle is the one picked.
        let k = ((at / STEP).round() as usize).min(self.radios.len().saturating_sub(1));
        if k != self.picked {
            self.picked = k;
            doc.set_checked(self.radios[k], true);
            // The arrow keys and the d-pad go on from it.
            for user in (1..=8).filter_map(User::new) {
                if doc.focused(user).is_some_and(|n| self.radios.contains(&n)) {
                    doc.focus(user, Some(self.radios[k]), FocusFrom::Script);
                }
            }
        }
    }
}
