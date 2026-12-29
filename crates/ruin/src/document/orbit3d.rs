//! A 3D view's camera turned by a user's mouse, touch and keys ([`Document::orbit3d`]).

use crate::Change;
use crate::document::{Document, EventCursor, EventKind, Key, NodeId, User};
use crate::layout::Rect;
use crate::paint::view3d::Orbit;

/// How many pixels a press may move and still be a click.
const CLICK_SLOP: f32 = 4.0;
/// How many times nearer a wheel goes for each pixel it scrolls, as a power of e.
const WHEEL: f32 = 0.0015;
/// How many pixels of a drag an arrow key turns by.
const KEY_TURN: [f32; 2] = [20.0, 12.0];
/// How many times nearer Page Up goes.
const KEY_ZOOM: f32 = 1.25;

/// What [`Document::orbit3d`] did with a user's input since it was last asked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Orbited {
    /// Whether the camera moved.
    pub moved: bool,
    /// Where on the page the user clicked the view, if they did: pressed and let go without dragging. What
    /// [`Document::pick3d`] takes.
    pub click: Option<(f32, f32)>,
}

/// A user's hold on a view's camera.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Hold {
    cursor: EventCursor,
    press: Option<Press>,
}

#[derive(Clone, Copy, Debug)]
struct Press {
    /// Where it went down, on the page.
    from: [f32; 2],
    /// Where it last was, in the view's own pixels.
    at: [f32; 2],
    dragged: bool,
}

impl Document {
    /// Moves `orbit` as `user` drags, scrolls, pinches and types in 3D view `node`, and points the view's camera
    /// where it is, making `node` a 3D view if it isn't one. Call it each frame, between the input and the update.
    ///
    /// - A drag turns it, and with Shift moves it across.
    /// - The wheel goes nearer to what's under the pointer, and farther.
    /// - Two fingers move it across, go nearer as they spread, and turn it as they turn.
    /// - The arrow keys turn it and Page Up and Page Down go nearer and farther, while the view has the focus: give it
    ///   `tabindex="0"` and `navkeys="app"`.
    ///
    /// `touch-action: none` on the view keeps a finger on it from scrolling the page. It reads the event log,
    /// which it turns back on if [`Document::set_event_log`] had it off, and leaves the events there for the app to read
    /// too. Set `orbit`'s fields whenever you like, to go somewhere else.
    ///
    /// ```
    /// use ruin::document::view3d::Orbit;
    /// use ruin::{Document, User, Viewport};
    ///
    /// let mut doc = Document::from_html("level", "<div id='stage' style='width:300px;height:200px'></div>");
    /// let stage = doc.element_by_id("stage").unwrap();
    /// let mut look = Orbit::new([0.0; 3], 30.0, 25.0, 12.0).pitches(3.0, 88.0);
    /// // Each frame, after the input:
    /// let did = doc.orbit3d(stage, User::FIRST, &mut look);
    /// if let Some((x, y)) = did.click {
    ///     let picked = doc.pick3d(stage, x, y);
    /// }
    /// doc.update(Viewport { width: 300.0, height: 200.0, auto_height: false });
    /// ```
    ///
    /// Where gizmos are drawn in the view too, a press on one is theirs. Draw them first, then turn the camera with what
    /// they didn't take: `if gizmos.busy() { doc.leave_orbit3d(stage, user) } else { doc.orbit3d(stage, user, &mut look) }`.
    pub fn orbit3d(&mut self, node: NodeId, user: User, orbit: &mut Orbit) -> Orbited {
        self.set_event_log(true);
        let mut hold = self.orbits.get(&(node, user)).copied().unwrap_or_default();
        let mut did = Orbited::default();
        let events = hold.cursor.read(self);
        let within = |n: NodeId| n == node || self.tree.is_inside(n, node);
        for e in events.iter().filter(|e| e.user == user) {
            let change = match &e.kind {
                EventKind::Press { x, y } if e.node == node => {
                    hold.press = self.in_content(node, *x, *y).map(|(at, _)| Press {
                        from: [*x, *y],
                        at,
                        dragged: false,
                    });
                    Change::Unchanged
                }
                EventKind::Drag { x, y } if e.node == node => {
                    let (Some(p), Some((at, size))) = (&mut hold.press, self.in_content(node, *x, *y)) else {
                        continue;
                    };
                    if !p.dragged && (x - p.from[0]).hypot(y - p.from[1]) < CLICK_SLOP {
                        continue;
                    }
                    p.dragged = true;
                    let was = std::mem::replace(&mut p.at, at);
                    let by = [at[0] - was[0], at[1] - was[1]];
                    if e.mods.shift {
                        orbit.pan(by, size[1])
                    } else {
                        orbit.turn(by)
                    }
                }
                EventKind::Release if e.node == node => {
                    if let Some(p) = hold.press.take().filter(|p| !p.dragged) {
                        did.click = Some((p.from[0], p.from[1]));
                    }
                    Change::Unchanged
                }
                EventKind::Wheel { x, y, dy, .. } if within(e.node) => match self.in_content(node, *x, *y) {
                    Some((at, size)) => orbit.zoom((-dy * WHEEL).exp(), from_middle(at, size), size[1]),
                    None => Change::Unchanged,
                },
                EventKind::Gesture(g) if within(e.node) => {
                    hold.press = None;
                    let Some((at, size)) = self.in_content(node, g.x, g.y) else {
                        continue;
                    };
                    let panned = orbit.pan([g.pan.0, g.pan.1], size[1]);
                    let zoomed = orbit.zoom(g.scale, from_middle(at, size), size[1]);
                    let turned = g.rotation != 0.0;
                    orbit.yaw_deg += g.rotation;
                    Change::when(panned.changed() || zoomed.changed() || turned)
                }
                EventKind::Key { key, .. } if e.node == node => {
                    let [x, y] = KEY_TURN;
                    match key {
                        Key::Left => orbit.turn([x, 0.0]),
                        Key::Right => orbit.turn([-x, 0.0]),
                        Key::Up => orbit.turn([0.0, y]),
                        Key::Down => orbit.turn([0.0, -y]),
                        Key::PageUp => orbit.zoom(KEY_ZOOM, [0.0; 2], 1.0),
                        Key::PageDown => orbit.zoom(1.0 / KEY_ZOOM, [0.0; 2], 1.0),
                        _ => Change::Unchanged,
                    }
                }
                _ => Change::Unchanged,
            };
            did.moved |= change.changed();
        }
        if self.tree.element(node).is_some() {
            self.orbits.insert((node, user), hold);
            self.set_camera3d(node, orbit.camera());
        }
        did
    }

    /// Leaves `user`'s input so far to something else drawn in 3D view `node`, such as a gizmo that's being dragged
    /// ([`Gizmos::busy`]): [`Document::orbit3d`] doesn't act on it, and until they press again a drag doesn't turn the
    /// camera and letting go isn't a click. Whether it had a press to let go of.
    ///
    /// [`Gizmos::busy`]: crate::paint::view3d::gizmo::Gizmos::busy
    pub fn leave_orbit3d(&mut self, node: NodeId, user: User) -> Change {
        let Some(mut hold) = self.orbits.get(&(node, user)).copied() else {
            return Change::Unchanged;
        };
        hold.cursor.read(self);
        let had = hold.press.take().is_some();
        self.orbits.insert((node, user), hold);
        Change::when(had)
    }

    /// Where page point (`x`, `y`) is in `node`'s content box, and the box's size.
    fn in_content(&self, node: NodeId, x: f32, y: f32) -> Option<([f32; 2], [f32; 2])> {
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let c = Rect::new(0.0, 0.0, b.rect.w, b.rect.h).inset(b.border).inset(b.padding);
        let (px, py) = self.point_in(node, x, y)?;
        Some(([px - c.x, py - c.y], [c.w, c.h]))
    }
}

/// `at` as pixels from the middle of a box of `size`.
fn from_middle(at: [f32; 2], size: [f32; 2]) -> [f32; 2] {
    [at[0] - size[0] / 2.0, at[1] - size[1] / 2.0]
}
