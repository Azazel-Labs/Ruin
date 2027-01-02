//! Players moving and resizing a game's touch controls: while [`Document::set_touch_editing`] is on, a finger drags a
//! control and two resize it, and [`Document::touch_places`] is what the game saves.

use super::{ATTRIBUTE, Motion, TouchControls};
use crate::Change;
use crate::document::input::{Gesture, Pointer, Response};
use crate::document::{Document, NodeId, User};
use crate::style::property::Sample;
use ruin_css::sort::Sort as _;
use std::sync::Arc;

/// The smallest and largest a player can make a control, over the size its page gives it.
const SCALES: (f32, f32) = (0.5, 2.5);
/// The state of a control that isn't where its page puts it, and of those that can be moved now.
const MOVED: &str = "moved";
const EDITING: &str = "editing";

/// Where a player put a control, from where its page has it: see [`Document::touch_places`].
#[derive(Clone, Debug, PartialEq)]
pub struct TouchPlace {
    /// The control's `id`.
    pub id: String,
    /// How far it's moved right and down, in CSS pixels.
    pub x: f32,
    pub y: f32,
    /// How large it is, over the page's size.
    pub scale: f32,
}

/// A control's place, as `translate` and `scale` have it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    x: f32,
    y: f32,
    scale: f32,
}

const HOME: Place = Place {
    x: 0.0,
    y: 0.0,
    scale: 1.0,
};

/// A finger moving a control.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mover {
    by: User,
    pointer: Pointer,
    node: NodeId,
}

fn samples(p: Place) -> Arc<[Sample]> {
    let sample = |name: &str, value: String| Sample {
        name: name.into(),
        value: value.into(),
        transition: false,
    };
    Arc::from([
        sample("--touch-move-x", format!("{:.2}px", p.x)),
        sample("--touch-move-y", format!("{:.2}px", p.y)),
        sample("--touch-scale", format!("{:.3}", p.scale)),
    ])
}

impl TouchControls {
    fn place(&self, node: NodeId) -> Place {
        self.placed.get(&node).map_or(HOME, |p| p.0)
    }
}

impl Document {
    /// Lets the players move and resize the touch controls, for a game's settings: until it's turned off again, a finger
    /// on a stick, a button or a d-pad with an `id` drags it, a second finger anywhere resizes it, and none of them
    /// plays. The controls match `:state(editing)` meanwhile. The page's own buttons still work, a Done one say.
    pub fn set_touch_editing(&mut self, on: bool) -> Change {
        if self.input.touch.editing == on {
            return Change::Unchanged;
        }
        for user in User::ALL {
            self.release_touch_controls(user);
        }
        self.input.touch.movers.clear();
        self.input.touch.editing = on;
        for n in self.movable_touch_controls() {
            self.set_custom_state(n, EDITING, on);
        }
        Change::Changed
    }

    /// Whether the touch controls are being moved: see [`Document::set_touch_editing`].
    pub fn touch_editing(&self) -> bool {
        self.input.touch.editing
    }

    /// Where the players put the controls they moved or resized, for the game to save (one set for each shape of
    /// screen it plays on, as a place is in its pixels).
    pub fn touch_places(&self) -> Vec<TouchPlace> {
        let id = |n: NodeId| self.attr(n, "id").map(str::to_owned);
        let mut places: Vec<TouchPlace> = self
            .input
            .touch
            .placed
            .iter()
            .filter_map(|(&n, (p, _))| {
                let (id, Place { x, y, scale }) = (id(n)?, *p);
                Some(TouchPlace { id, x, y, scale })
            })
            .collect();
        places.order_by(|a, b| a.id.cmp(&b.id));
        places
    }

    /// Puts the controls where `places` says, and any it doesn't name where the page has them: what was saved, or none
    /// to start over. One for an `id` that's no control's now is left out.
    pub fn set_touch_places(&mut self, places: &[TouchPlace]) -> Change {
        let before = self.input.touch.placed.clone();
        for n in before.keys().copied() {
            self.put_touch_control(n, HOME);
        }
        for p in places {
            let ok = [p.x, p.y, p.scale].iter().all(|v| v.is_finite());
            if let Some(n) = self.element_by_id(&p.id).filter(|&n| ok && self.touch_movable(n)) {
                let scale = p.scale.clamp(SCALES.0, SCALES.1);
                self.put_touch_control(n, Place { x: p.x, y: p.y, scale });
            }
        }
        Change::when(self.input.touch.placed != before)
    }

    fn put_touch_control(&mut self, node: NodeId, place: Place) {
        if place == HOME {
            self.input.touch.placed.remove(&node);
        } else {
            self.input.touch.placed.insert(node, (place, samples(place)));
        }
        self.set_custom_state(node, MOVED, place != HOME);
    }

    /// Whether players can move `node`: it's drawn (no area for looking around or gestures), and has an `id` to be
    /// saved by.
    fn touch_movable(&self, node: NodeId) -> bool {
        self.attr(node, "id").is_some()
            && self
                .touch_spec(node)
                .is_some_and(|s| s.button || matches!(s.motion, Motion::Stick(..) | Motion::Dpad))
    }

    fn movable_touch_controls(&self) -> Vec<NodeId> {
        let all = self.tree.descendants(self.tree.root());
        all.filter(|&n| self.attr(n, ATTRIBUTE).is_some() && self.touch_movable(n))
            .collect()
    }

    /// A pointer going down while the controls are moved.
    pub(super) fn touch_mover_down(&mut self, by: User, p: Pointer) -> Option<Response> {
        let moved = self.input.touch.movers.iter().find(|m| m.by == by).map(|m| m.node);
        let hit = self
            .touch_control_at(by, &p)
            .map(|c| c.0)
            .filter(|&n| self.touch_movable(n));
        let over = self.hit_test(p.x, p.y);
        let node = match (hit, moved) {
            // A second finger resizes what the first has, as few controls have room for two; but a button of the
            // page's is still one.
            (_, Some(node)) if self.input.touch.movers.len() < 2 && !self.takes_a_tap(by, over) => node,
            (Some(node), None) => node,
            _ => return None,
        };
        self.input.touch.movers.push(Mover { by, pointer: p, node });
        Some(Response::over(true))
    }

    pub(super) fn touch_mover_move(&mut self, by: User, p: Pointer) -> Option<Response> {
        let movers = &mut self.input.touch.movers;
        let i = movers.iter().position(|m| m.by == by && m.pointer.same(&p))?;
        let (last, node) = (movers[i].pointer, movers[i].node);
        movers[i].pointer = p;
        let other = movers.iter().enumerate().find(|&(j, m)| j != i && m.node == node);
        let (pan, grown) = match other {
            Some((_, o)) => {
                let g = Gesture::between(&last, &p, &o.pointer);
                (g.pan, g.scale)
            }
            None => ((p.x - last.x, p.y - last.y), 1.0),
        };
        let was = self.input.touch.place(node);
        let mut place = Place {
            x: was.x + pan.0,
            y: was.y + pan.1,
            scale: (was.scale * grown).clamp(SCALES.0, SCALES.1),
        };
        // Its middle stays on the screen, so it can always be taken back.
        if let (Some(r), Some((frame, _))) = (self.element_rect(node), self.current.as_ref()) {
            let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            place.x = place.x.clamp(-cx, (frame.viewport.width - cx).max(-cx));
            place.y = place.y.clamp(-cy, (frame.viewport.height - cy).max(-cy));
        }
        self.put_touch_control(node, place);
        Some(Response::over(true))
    }

    pub(super) fn touch_mover_up(&mut self, by: User, p: &Pointer) -> Option<Response> {
        let movers = &mut self.input.touch.movers;
        let i = movers.iter().position(|m| m.by == by && m.pointer.same(p))?;
        movers.remove(i);
        Some(Response::over(true))
    }
}
