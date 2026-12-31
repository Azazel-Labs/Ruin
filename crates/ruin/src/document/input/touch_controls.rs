//! Touch game controls: any element with a `touch-control` attribute is a stick, a button, a d-pad or an area of a
//! game's, for fingers. A finger that goes down on one is that control's until it lifts, wherever it goes: it makes no
//! gesture with the others, and hovers, presses and scrolls nothing of the page's. What the controls are doing is a
//! gamepad's state for each player ([`Document::touch_pad`]), how far fingers looked around
//! ([`Document::take_look`]), and events in order ([`Document::take_touch_event`]).
//!
//! Each press works out every player's gamepad and every control's look again from the fingers that are down
//! ([`Document::settle_touch_controls`]), rather than adding to and taking from it, so nothing sticks. A control shows
//! what it's doing by `:active`, custom states, and custom properties (`--touch-x`) that its style reads: those are
//! given to the cascade as an animation's are, so moving a thumb restyles its control and nothing else.
//!
//! docs/touch-controls.md has the attributes.

mod away;
mod places;
mod spec;
#[cfg(test)]
mod tests;

use std::collections::VecDeque;
use std::sync::Arc;

use super::{Button, Gesture, Input, PadAxis, PadButton, Pointer, PointerKind, Response};
use crate::document::focus::{Key, User};
use crate::document::{Document, ElementState, NodeId};
use crate::dom::USERS;
use crate::hash::SlimMap;
use crate::style::property::Sample;

pub use places::TouchPlace;
pub(crate) use spec::{ATTRIBUTE, BUTTONS as PAD_BUTTONS, CHECKED};
use spec::{Motion, Origin, Spec, bit};

/// The style sheet with the controls' look, by the name a page links to it with.
pub const TOUCH_STYLE: &str = "ruin:touch";
pub(crate) const TOUCH_SHEET: &str = include_str!("touch_controls/look.css");

/// How long a stick let go takes to glide back to its middle, in seconds.
const GLIDE: f64 = 0.1;
/// How long a finger lies still before it's a long press, and the longest a tap takes, in seconds.
const HOLD: f64 = 0.5;
/// How soon a tap follows the last to count with it.
const AGAIN: f64 = 0.35;
/// How fast and how far, in finger slops, a finger goes for its way to be a swipe.
const SWIPE_SPEED: f32 = 300.0;
const SWIPE_SLOPS: f32 = 3.0;
/// How far back a finger's speed is measured, in seconds.
const SPEED_WINDOW: f64 = 0.1;
/// How near a d-pad's middle is no direction, as a share of the way to its edge.
const DPAD_DEAD: f32 = 0.2;
/// A diagonal of a d-pad starts this far along the lesser way: the sine of 22.5 degrees, so that all eight are as wide.
const DIAGONAL: f32 = 0.382_683_43;
/// How far from its middle a finger takes a `touch-lock` stick for it to stay, in the stick's own ways to its edge.
const LOCK: f32 = 1.6;
/// How many events wait for a host that doesn't take them; past it, the oldest go.
const QUEUED: usize = 256;

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;
/// A d-pad's directions, the state each shows as and the button it is.
const DIRECTIONS: [(u8, &str, PadButton); 4] = [
    (UP, "up", PadButton::Up),
    (DOWN, "down", PadButton::Down),
    (LEFT, "left", PadButton::Left),
    (RIGHT, "right", PadButton::Right),
];

/// What a player's touch controls hold down now, as a gamepad has it: see [`Document::touch_pad`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchPad {
    buttons: u32,
    axes: [f32; 4],
}

impl TouchPad {
    /// Whether `button` is held down.
    pub fn is_down(&self, button: PadButton) -> bool {
        self.buttons & bit(button) != 0
    }

    /// Where a stick is along `axis`, from -1 to 1, right and down positive; 0 at rest.
    pub fn axis(&self, axis: PadAxis) -> f32 {
        self.axes[axis as usize]
    }

    /// The buttons held down, a bit for each: `1 << PadButton as u32`.
    pub fn buttons(&self) -> u32 {
        self.buttons
    }

    /// The left stick's axes and then the right's, x before y.
    pub fn axes(&self) -> [f32; 4] {
        self.axes
    }

    /// This and `other` as one: what either holds, and of each stick's axes the one further out. For the controls of
    /// several pages, or a gamepad's beside them.
    #[must_use]
    pub fn with(&self, other: &TouchPad) -> TouchPad {
        let further = |k: usize| {
            let (a, b) = (self.axes[k], other.axes[k]);
            if b.abs() > a.abs() { b } else { a }
        };
        TouchPad {
            buttons: self.buttons | other.buttons,
            axes: [0, 1, 2, 3].map(further),
        }
    }

    /// What changed from `before` to this, as a gamepad's events tell it: buttons let go, buttons pressed, sticks.
    pub fn since(&self, before: &TouchPad) -> impl Iterator<Item = TouchPadChange> {
        let (old, new) = (*before, *self);
        let buttons = |bits: u32, down: bool| {
            (0..17)
                .filter_map(PadButton::standard)
                .filter(move |&b| bits & bit(b) != 0)
                .map(move |button| TouchPadChange::Button { button, down })
        };
        let axes = (0..4).filter_map(PadAxis::standard).filter_map(move |axis| {
            let value = new.axis(axis);
            (value != old.axis(axis)).then_some(TouchPadChange::Axis { axis, value })
        });
        buttons(old.buttons & !new.buttons, false)
            .chain(buttons(new.buttons & !old.buttons, true))
            .chain(axes)
    }
}

/// A change of a [`TouchPad`]: see [`TouchPad::since`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TouchPadChange {
    Button { button: PadButton, down: bool },
    Axis { axis: PadAxis, value: f32 },
}

/// Something a finger did on a touch control: see [`Document::take_touch_event`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TouchEvent {
    /// The player whose control it is.
    pub user: User,
    /// The control: the element with the `touch-control`.
    pub node: NodeId,
    pub kind: TouchEventKind,
}

/// What a [`TouchEvent`] was. Places are on the page, in its pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum TouchEventKind {
    /// The control is held now (`:active`): a finger on it, or a `touch-toggle` tapped on. A tick of the phone's motor
    /// goes well with it.
    Down,
    /// It's let go of.
    Up,
    /// A button of the gamepad went down or came up, whichever controls hold it.
    Pad { button: PadButton, down: bool },
    /// A tap on a `gestures` area: the first, or the `count`th in a row there.
    Tap { x: f32, y: f32, count: u8 },
    /// A finger lay still on a `gestures` area for half a second. It's no tap when it lifts.
    LongPress { x: f32, y: f32 },
    /// A finger flicked across a `gestures` area that isn't a `look` one too, `toward` an arrow's way, and how fast in
    /// pixels a second.
    Swipe { toward: Key, vx: f32, vy: f32 },
    /// Two fingers on a `gestures` area moved: how far they panned, spread and turned since the last of these.
    Gesture(Gesture),
}

/// A finger (or the mouse's button) down on a control.
#[derive(Clone, Debug)]
struct Finger {
    /// Whose input it came as, and which pointer it is.
    by: User,
    pointer: Pointer,
    /// The player whose control it is.
    user: User,
    /// The control it went down on, and what it does.
    node: NodeId,
    spec: Spec,
    /// The buttons it holds: `node`, or those it slid to in `slide`.
    pressed: Vec<NodeId>,
    slide: Option<NodeId>,
    /// Where it went down, on the page, and when.
    start: (f32, f32),
    began: f64,
    /// Whether it moved further than a tap does, or made something else than a tap already.
    moved: bool,
    still: bool,
    /// The stick's middle, in the control's own box.
    origin: (f32, f32),
    /// Where the stick is drawn and what the game hears of it, each axis from -1 to 1.
    drawn: (f32, f32),
    value: (f32, f32),
    full: bool,
    /// The stick's middle as the finger went down, and whether it's far enough over that to lock.
    began_at: (f32, f32),
    locks: bool,
    /// Whether it lifted, and what it held stays held: a `touch-lock` stick.
    locked: bool,
    /// A d-pad's directions.
    directions: u8,
    /// Its last places, with their times.
    trail: [(f64, f32, f32); 8],
    trailed: usize,
}

/// What a control's style reads: `--touch-x`, `--touch-y`, `--touch-origin-x` and `--touch-origin-y`.
type Shown = [f32; 4];
const PROPERTIES: [(&str, &str); 4] = [
    ("--touch-x", ""),
    ("--touch-y", ""),
    ("--touch-origin-x", "px"),
    ("--touch-origin-y", "px"),
];

/// A stick on its way back to its middle.
#[derive(Clone, Copy, Debug)]
struct Glide {
    node: NodeId,
    from: Shown,
    start: f64,
}

/// The last tap on an area, to count the next with it.
#[derive(Clone, Copy, Debug)]
struct Tapped {
    node: NodeId,
    time: f64,
    at: (f32, f32),
    count: u8,
}

/// The touch controls' state.
#[derive(Debug, Default)]
pub(crate) struct TouchControls {
    fingers: Vec<Finger>,
    /// The `touch-toggle` buttons tapped on, and whose they are.
    toggled: Vec<(NodeId, User)>,
    /// The controls held now, and whose they are.
    held: Vec<(NodeId, User)>,
    pads: [TouchPad; USERS as usize],
    look: [(f32, f32); USERS as usize],
    events: VecDeque<TouchEvent>,
    /// Whether something was pressed that a phone's motor would answer: see [`Document::take_touch_tick`].
    tick: bool,
    glides: Vec<Glide>,
    tapped: Option<Tapped>,
    /// What the controls that aren't at rest show, for the cascade.
    shown: crate::hash::FastMap<NodeId, Arc<[Sample]>>,
    /// Whether players are moving the controls about, and the fingers that are.
    editing: bool,
    movers: Vec<places::Mover>,
    /// The controls that aren't where their page puts them, for the game to save and for the cascade.
    placed: SlimMap<NodeId, (places::Place, Arc<[Sample]>)>,
}

impl TouchControls {
    /// Whether something moves, or a long press is waited for, with no input coming in.
    pub(super) fn moving(&self) -> bool {
        !self.glides.is_empty() || self.fingers.iter().any(Finger::waits)
    }

    /// The custom properties of the controls that aren't at rest, or were moved.
    pub(crate) fn samples(&self) -> impl Iterator<Item = (NodeId, &[Sample])> {
        let shown = self.shown.iter().map(|(&n, s)| (n, &**s));
        shown.chain(self.placed.iter().map(|(&n, (_, s))| (n, &**s)))
    }

    /// Whether no control has anything to show.
    pub(crate) fn at_rest(&self) -> bool {
        self.shown.is_empty() && self.placed.is_empty()
    }

    fn push(&mut self, user: User, node: NodeId, kind: TouchEventKind) {
        if self.events.len() == QUEUED {
            self.events.pop_front();
        }
        self.events.push_back(TouchEvent { user, node, kind });
    }

    /// Puts `node` where `to` says, for its style.
    fn show(&mut self, node: NodeId, to: Shown) {
        if to == [0.0; 4] {
            self.shown.remove(&node);
            return;
        }
        let sample = |(&(name, unit), v): (&(&str, &str), f32)| Sample {
            name: Arc::from(name),
            // A tenth of a pixel of the largest stick is finer than this.
            value: Arc::from(format!("{:.3}{unit}", v + 0.0)),
            transition: false,
        };
        self.shown.insert(node, PROPERTIES.iter().zip(to).map(sample).collect());
    }
}

impl Finger {
    fn is(&self, by: User, p: &Pointer) -> bool {
        self.by == by && !self.locked && self.pointer.same(p)
    }

    /// Whether it's a long press if it lies there longer.
    fn waits(&self) -> bool {
        self.spec.gestures && self.still && !self.moved
    }

    fn trail(&mut self, time: f64, (x, y): (f32, f32)) {
        self.trail[self.trailed % self.trail.len()] = (time, x, y);
        self.trailed += 1;
    }

    /// How fast it goes now, in pixels a second.
    fn speed(&self) -> (f32, f32) {
        let len = self.trail.len();
        let at = |k: usize| self.trail[(self.trailed - 1 - k) % len];
        let newest = at(0);
        let within = |k: &usize| newest.0 - at(*k).0 <= SPEED_WINDOW;
        let Some(oldest) = (1..self.trailed.min(len)).take_while(within).last().map(at) else {
            return (0.0, 0.0);
        };
        let dt = (newest.0 - oldest.0) as f32;
        if dt <= 1e-4 {
            return (0.0, 0.0);
        }
        ((newest.1 - oldest.1) / dt, (newest.2 - oldest.2) / dt)
    }
}

/// `raw` (the edge at 1) past a dead zone, from 0 at the zone's edge to 1 at the stick's, along `curve`.
fn past_dead_zone(raw: (f32, f32), zone: f32, curve: f32) -> (f32, f32) {
    let far = raw.0.hypot(raw.1);
    if far <= zone || far <= f32::EPSILON {
        return (0.0, 0.0);
    }
    let by = ((far - zone) / (1.0 - zone)).min(1.0).powf(curve) / far;
    ((raw.0 * by).clamp(-1.0, 1.0), (raw.1 * by).clamp(-1.0, 1.0))
}

/// The directions a finger at `to` from a d-pad's middle (its edge at 1) holds.
fn directions(to: (f32, f32), diagonals: bool) -> u8 {
    let far = to.0.hypot(to.1);
    if far < DPAD_DEAD {
        return 0;
    }
    let across = if to.0 < 0.0 { LEFT } else { RIGHT };
    let down = if to.1 < 0.0 { UP } else { DOWN };
    if !diagonals {
        return if to.0.abs() > to.1.abs() { across } else { down };
    }
    let mut on = 0;
    if to.0.abs() / far > DIAGONAL {
        on |= across;
    }
    if to.1.abs() / far > DIAGONAL {
        on |= down;
    }
    on
}

/// Eases out: fast first, slowing into place.
fn eased(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

impl Document {
    /// What the touch controls of `user` hold down now, as a gamepad: the buttons, and where the sticks are. A game
    /// that plays with a gamepad reads it beside theirs. In Ruin's window there's nothing to ask: the app's gamepad
    /// has it already.
    ///
    /// ```
    /// use ruin::{Button, Document, Input, PadButton, Pointer, User, Viewport};
    ///
    /// let page = r#"<body style="margin: 0"><div id="jump" touch-control="south" style="width: 60px; height: 60px"></div>"#;
    /// let mut doc = Document::from_html("game.html", page);
    /// doc.update(Viewport { width: 400.0, height: 300.0, auto_height: false });
    /// let thumb = Pointer::touch(1, 30.0, 30.0);
    /// doc.input(User::FIRST, Input::PointerDown { pointer: thumb, button: Button::Primary });
    /// assert!(doc.touch_pad(User::FIRST).is_down(PadButton::South));
    /// ```
    pub fn touch_pad(&self, user: User) -> TouchPad {
        self.input.touch.pads[user.index()]
    }

    /// How far the fingers of `user` moved on their `look` controls since this was last asked, right and down positive,
    /// in the page's pixels: what a camera turns by. Two fingers on one area pan it by where they both go.
    pub fn take_look(&mut self, user: User) -> (f32, f32) {
        std::mem::take(&mut self.input.touch.look[user.index()])
    }

    /// Takes the oldest thing fingers did on the touch controls that isn't taken yet: call it until there's none. They're
    /// kept across updates, for one reader. Past 256 untaken, the oldest go.
    pub fn take_touch_event(&mut self) -> Option<TouchEvent> {
        self.input.touch.events.pop_front()
    }

    /// Whether a finger pressed something since this was last asked: a button, a d-pad's direction, or a stick far
    /// enough up to lock. A host with a phone's motor ticks it then, once however many went down; Ruin's window does so
    /// by itself ([`Options::touch_haptics`](crate::window::Options::touch_haptics)).
    pub fn take_touch_tick(&mut self) -> bool {
        std::mem::take(&mut self.input.touch.tick)
    }

    /// Whether `node` is held: a finger is on it, or it's a `touch-toggle` tapped on. For a control of the game's own
    /// (`touch-control="button"`), which is no button of the gamepad's.
    pub fn touch_held(&self, node: NodeId) -> bool {
        self.input.touch.held.iter().any(|h| h.0 == node)
    }

    /// Gives the page the look of [`TOUCH_STYLE`] without a `link`.
    pub fn use_touch_style(&mut self) {
        self.set_built_in_stylesheet(TOUCH_STYLE, TOUCH_SHEET);
    }

    /// Takes `input` of `by`'s when it's a finger's (or the mouse button's) on a touch control. `None` for anything
    /// else, which is the page's.
    pub(super) fn touch_control_input(&mut self, by: User, input: &Input<'_>) -> Option<Response> {
        // A page that never names one has none.
        self.atoms.get(ATTRIBUTE)?;
        if self.input.touch.editing {
            return match *input {
                Input::PointerDown {
                    pointer,
                    button: Button::Primary,
                } => self.touch_mover_down(by, pointer),
                Input::PointerMove(p) => self.touch_mover_move(by, p),
                Input::PointerUp { pointer, .. } | Input::PointerCancel(pointer) => self.touch_mover_up(by, &pointer),
                _ => None,
            };
        }
        match *input {
            Input::PointerDown {
                pointer,
                button: Button::Primary,
            } => self.touch_control_down(by, pointer),
            Input::PointerMove(p) => {
                let i = self.finger(by, &p)?;
                self.touch_control_move(i, p);
                Some(Response::over(true))
            }
            Input::PointerUp {
                pointer,
                button: Button::Primary,
            } => {
                let i = self.finger(by, &pointer)?;
                self.touch_control_move(i, pointer);
                self.touch_control_up(i, true);
                Some(Response::over(true))
            }
            Input::PointerCancel(p) => {
                let i = self.finger(by, &p)?;
                self.touch_control_up(i, false);
                Some(Response::over(true))
            }
            // A mouse out of the window holds on, as it does to a button of the page's.
            Input::PointerLeave(p) => self.finger(by, &p).map(|_| Response::IGNORED),
            _ => None,
        }
    }

    fn finger(&self, by: User, p: &Pointer) -> Option<usize> {
        self.input.touch.fingers.iter().position(|f| f.is(by, p))
    }

    /// The control a pointer going down at `p` is on, or just beside: the nearest up from what's hit, unless something
    /// of the page's that takes taps (a pause button in a `look` area) comes first.
    fn touch_control_at(&self, by: User, p: &Pointer) -> Option<(NodeId, Spec)> {
        let acting = self.acting_as(by);
        let hit = self.hit_test(p.x, p.y);
        let tags = self.tags();
        let mut found = None;
        let mut at = hit;
        while let Some(n) = at {
            if self.attr(n, ATTRIBUTE).is_some() {
                found = self.touch_spec(n).map(|s| (n, s));
                // One that's disabled is on the page still, and takes no touch for what's around it.
                found?;
                break;
            }
            if self.takes_taps(acting, n, &tags) {
                return None;
            }
            at = self.tree.node(n).parent();
        }
        if found.is_some_and(|(_, s)| s.button) {
            return found;
        }
        // A thumb that lands beside a button means it, though what's there is an area or a stick's: it covers more than
        // its point.
        if p.kind == PointerKind::Touch
            && self.touch_adjustment()
            && let Some(near) = self.touch_button_near(p, None)
        {
            return Some(near);
        }
        found
    }

    /// How far `p` is from the edge of `node` as it's drawn, 0 inside: a round one's from its circle.
    fn gap_to(&self, node: NodeId, p: &Pointer) -> Option<f32> {
        let r = self.drawn_rect(node)?;
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let (dx, dy) = ((p.x - cx).abs(), (p.y - cy).abs());
        let round = {
            let (frame, _) = self.current.as_ref()?;
            let s = frame.styles.get(node)?;
            let viewport = (frame.viewport.width, frame.viewport.height);
            let radii = crate::paint::radii(s, r, &s.length_ctx(frame.styles.root, viewport));
            radii
                .into_iter()
                .fold(f32::INFINITY, |least, r| least.min(crate::style::corner::radii(r)[0]))
        };
        let round = if round.is_finite() {
            round.min(r.w / 2.0).min(r.h / 2.0)
        } else {
            0.0
        };
        let (x, y) = (dx - (r.w / 2.0 - round), dy - (r.h / 2.0 - round));
        let outside = x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0);
        Some((outside - round).max(0.0))
    }

    /// The button control nearest `p` within a finger's reach, among those in `group` if it's given.
    fn touch_button_near(&self, p: &Pointer, group: Option<NodeId>) -> Option<(NodeId, Spec)> {
        self.touch_buttons_in_reach(p, group)
            .into_iter()
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(n, s, _)| (n, s))
    }

    /// The button controls (in `group`, or on the page) within a finger's reach of `p`, and how far each is.
    fn touch_buttons_in_reach(&self, p: &Pointer, group: Option<NodeId>) -> Vec<(NodeId, Spec, f32)> {
        let (a, b) = self.reach(p);
        let reach = a.max(b);
        let root = group.unwrap_or(self.tree.root());
        self.tree
            .descendants(root)
            .filter(|&n| self.attr(n, ATTRIBUTE).is_some())
            .filter_map(|n| {
                let spec = self.touch_spec(n).filter(|s| s.button)?;
                let gap = self.gap_to(n, p).filter(|&g| g <= reach)?;
                (self.touch_reachable(n)).then_some((n, spec, gap))
            })
            .collect()
    }

    /// Whether `node` shows, and its middle isn't covered by something else (a menu over the game).
    fn touch_reachable(&self, node: NodeId) -> bool {
        let Some(r) = self.drawn_rect(node) else { return false };
        self.hit_test(r.x + r.w / 2.0, r.y + r.h / 2.0)
            .is_some_and(|h| self.tree.is_inside(h, node))
    }

    fn touch_control_down(&mut self, by: User, p: Pointer) -> Option<Response> {
        // One aimed at an element of the page is a host's own pointer, on a panel in its world.
        if self.input.aiming.is_some() {
            return None;
        }
        let (node, spec) = self.touch_control_at(by, &p)?;
        let acting = self.acting_as(by);
        if !self.player_may_reach(acting, node) {
            return None;
        }
        if p.kind != PointerKind::Mouse {
            let button = Button::Primary;
            self.track_playing(by, &Input::PointerDown { pointer: p, button });
        } else if self.touch_away() {
            // The mouse of who plays with the keyboard is the page's: they don't see a control there.
            return None;
        }
        // The up of the last one was lost.
        if let Some(i) = self.finger(by, &p) {
            self.touch_control_up(i, false);
        }
        let stick = |f: &Finger| f.node == node && matches!(f.spec.motion, Motion::Stick(..) | Motion::Dpad);
        if let Some(i) = self.input.touch.fingers.iter().position(|f| stick(f) && f.locked) {
            // A thumb back on a stick that stayed takes it over.
            self.touch_control_up(i, false);
        }
        if self.input.touch.fingers.iter().any(stick) {
            // The stick has its finger: another on it does nothing, and is nobody else's either.
            return Some(Response::over(true));
        }
        let time = self.event_time(&p);
        let slide = spec
            .button
            .then(|| self.tree.ancestors(node).find(|&a| self.attr(a, spec::SLIDE).is_some()))
            .flatten();
        let toggles = spec.toggle;
        self.input.touch.tick |= spec.button;
        let mut finger = Finger {
            by,
            pointer: p,
            user: self.player_of(node).unwrap_or(acting),
            node,
            spec,
            pressed: if spec.button && !toggles {
                vec![node]
            } else {
                Vec::new()
            },
            slide,
            start: (p.x, p.y),
            began: time,
            moved: false,
            still: true,
            origin: (0.0, 0.0),
            drawn: (0.0, 0.0),
            value: (0.0, 0.0),
            full: false,
            began_at: (0.0, 0.0),
            locks: false,
            locked: false,
            directions: 0,
            trail: [(0.0, 0.0, 0.0); 8],
            trailed: 0,
        };
        finger.trail(time, (p.x, p.y));
        if toggles {
            let on = &mut self.input.touch.toggled;
            match on.iter().position(|t| t.0 == node) {
                Some(i) => _ = on.remove(i),
                None => on.push((node, finger.user)),
            }
        }
        if let Some((w, h)) = self.touch_box(node) {
            let at = self.point_in(node, p.x, p.y).unwrap_or((w / 2.0, h / 2.0));
            finger.origin = if spec.origin == Origin::Fixed {
                (w / 2.0, h / 2.0)
            } else {
                at
            };
            finger.began_at = finger.origin;
        }
        // A second finger on an area makes a gesture of the two.
        for f in &mut self.input.touch.fingers {
            if f.node == node {
                f.moved = true;
                finger.moved = true;
            }
        }
        self.input.touch.glides.retain(|g| g.node != node);
        self.input.touch.fingers.push(finger);
        let i = self.input.touch.fingers.len() - 1;
        self.steer(i);
        self.settle_touch_controls();
        Some(Response::over(true))
    }

    /// A control's own box's size.
    fn touch_box(&self, node: NodeId) -> Option<(f32, f32)> {
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        Some((b.rect.w, b.rect.h))
    }

    /// Where finger `i`'s stick or d-pad is, by where the finger is now.
    fn steer(&mut self, i: usize) {
        let f = &self.input.touch.fingers[i];
        if !matches!(f.spec.motion, Motion::Stick(..) | Motion::Dpad) {
            return;
        }
        let (node, spec, mut origin) = (f.node, f.spec, f.origin);
        let Some((w, h)) = self.touch_box(node) else { return };
        let Some(at) = self.point_in(node, f.pointer.x, f.pointer.y) else {
            return;
        };
        let radius = self
            .custom_number(node, "--touch-size")
            .filter(|s| *s > 0.0)
            .unwrap_or(w.min(h))
            .max(1.0)
            / 2.0;
        let along = |v: (f32, f32)| {
            let keep = |on: bool, v: f32| if on { v } else { 0.0 };
            (keep(spec.along[0], v.0), keep(spec.along[1], v.1))
        };
        let from = |o: (f32, f32)| ((at.0 - o.0) / radius, (at.1 - o.1) / radius);
        let mut raw = from(origin);
        if spec.motion == Motion::Dpad {
            let on = directions(raw, spec.diagonals);
            let f = &mut self.input.touch.fingers[i];
            f.directions = on;
            let way = |less: u8, more: u8| f32::from(on & more != 0) - f32::from(on & less != 0);
            f.drawn = (way(LEFT, RIGHT), way(UP, DOWN));
        } else {
            raw = along(raw);
            let far = raw.0.hypot(raw.1);
            if spec.origin == Origin::Follow && far > 1.0 {
                // Pulled along, until the finger is at its edge again; it stays in the box.
                let by = radius * (1.0 - 1.0 / far);
                origin.0 = (origin.0 + raw.0 * by).clamp(0.0, w);
                origin.1 = (origin.1 + raw.1 * by).clamp(0.0, h);
                raw = along(from(origin));
            }
            let far = raw.0.hypot(raw.1);
            // Rounding leaves a finger at the edge just short of it.
            let full = far >= 0.999;
            if far > 1.0 {
                raw = (raw.0 / far, raw.1 / far);
            }
            let f = &mut self.input.touch.fingers[i];
            (f.origin, f.full) = (origin, full);
            f.drawn = raw;
            f.value = past_dead_zone(raw, spec.dead_zone, spec.curve);
            // From where the thumb landed: one that pulls the stick along is never far from its middle.
            let up = from(f.began_at);
            f.locks = spec.lock && spec.along[1] && -up.1 >= LOCK && -up.1 > up.0.abs();
        }
        let f = &self.input.touch.fingers[i];
        let shown = [f.drawn.0, f.drawn.1, f.origin.0 - w / 2.0, f.origin.1 - h / 2.0];
        self.input.touch.show(node, shown);
    }

    fn touch_control_move(&mut self, i: usize, p: Pointer) {
        let time = self.event_time(&p);
        let slop = self.density.slop_px;
        let f = &mut self.input.touch.fingers[i];
        let last = f.pointer;
        f.pointer = p;
        if (last.x, last.y) == (p.x, p.y) {
            return;
        }
        f.trail(time, (p.x, p.y));
        let (node, user, spec) = (f.node, f.user, f.spec);
        let was_tap = !f.moved;
        f.moved |= (p.x - f.start.0).hypot(p.y - f.start.1) >= slop;
        let moved = f.moved;
        let start = f.start;
        let fingers = &self.input.touch.fingers;
        let other = (0..fingers.len()).find(|&j| j != i && fingers[j].node == node);
        // Two fingers on an area each move it half as far, so it goes where both do.
        let share = if other.is_some() { 0.5 } else { 1.0 };
        if spec.motion == Motion::Look && (moved || !spec.gestures) {
            // What's in the slop isn't lost, but a tap doesn't turn the camera.
            let from = if spec.gestures && was_tap {
                start
            } else {
                (last.x, last.y)
            };
            let look = &mut self.input.touch.look[user.index()];
            look.0 += (p.x - from.0) * share;
            look.1 += (p.y - from.1) * share;
        }
        if spec.gestures
            && let Some(j) = other
        {
            let o = self.input.touch.fingers[j].pointer;
            let g = Gesture::between(&last, &p, &o);
            self.input.touch.push(user, node, TouchEventKind::Gesture(g));
        }
        if let Some(group) = self.input.touch.fingers[i].slide {
            let on = self.touch_buttons_in_reach(&p, Some(group));
            let nearest = on.iter().map(|b| b.2).fold(f32::INFINITY, f32::min);
            // On one, or between two: a neighbor counts only where the finger is as near to it.
            let pressed = on.iter().filter(|b| nearest > 0.0 || b.2 == 0.0).map(|b| b.0).collect();
            self.input.touch.fingers[i].pressed = pressed;
        }
        self.steer(i);
        self.settle_touch_controls();
    }

    /// Finger `i` lifts, or (not `lifted`) is taken away: then it was no tap.
    fn touch_control_up(&mut self, i: usize, lifted: bool) {
        let f = &mut self.input.touch.fingers[i];
        if lifted && f.locks {
            (f.locked, f.still) = (true, false);
            (f.drawn, f.value, f.full) = ((0.0, -1.0), (0.0, -1.0), true);
            let (node, origin) = (f.node, f.origin);
            if let Some((w, h)) = self.touch_box(node) {
                let shown = [0.0, -1.0, origin.0 - w / 2.0, origin.1 - h / 2.0];
                self.input.touch.show(node, shown);
            }
            self.settle_touch_controls();
            return;
        }
        let f = self.input.touch.fingers.remove(i);
        let at = (f.pointer.x, f.pointer.y);
        let time = self.event_time(&f.pointer);
        if lifted && f.spec.gestures {
            if !f.moved && f.still && time - f.began < HOLD {
                let near = self.density.slop_px * 2.0;
                let count = self
                    .input
                    .touch
                    .tapped
                    .filter(|t| t.node == f.node && time - t.time <= AGAIN)
                    .filter(|t| (t.at.0 - at.0).hypot(t.at.1 - at.1) <= near)
                    .map_or(1, |t| t.count.saturating_add(1));
                let node = f.node;
                self.input.touch.tapped = Some(Tapped { node, time, at, count });
                let (x, y) = at;
                self.input.touch.push(f.user, node, TouchEventKind::Tap { x, y, count });
            } else if f.spec.motion != Motion::Look && !self.input.touch.fingers.iter().any(|o| o.node == f.node) {
                let (vx, vy) = f.speed();
                let far = (at.0 - f.start.0).hypot(at.1 - f.start.1);
                if vx.hypot(vy) >= SWIPE_SPEED && far >= SWIPE_SLOPS * self.density.slop_px {
                    let toward = match (vx.abs() > vy.abs(), vx < 0.0, vy < 0.0) {
                        (true, true, _) => Key::Left,
                        (true, false, _) => Key::Right,
                        (false, _, true) => Key::Up,
                        (false, _, false) => Key::Down,
                    };
                    let kind = TouchEventKind::Swipe { toward, vx, vy };
                    self.input.touch.push(f.user, f.node, kind);
                }
            }
        }
        if let Some((w, h)) = self.touch_box(f.node)
            && matches!(f.spec.motion, Motion::Stick(..) | Motion::Dpad)
        {
            let from = [f.drawn.0, f.drawn.1, f.origin.0 - w / 2.0, f.origin.1 - h / 2.0];
            self.input.touch.glides.push(Glide {
                node: f.node,
                from,
                start: self.media.time,
            });
        } else {
            self.input.touch.show(f.node, [0.0; 4]);
        }
        self.settle_touch_controls();
    }

    /// Works out from the fingers that are down what every player's gamepad is and what every control shows, and tells
    /// what changed.
    fn settle_touch_controls(&mut self) {
        let touch = &self.input.touch;
        let mut pads = [TouchPad::default(); USERS as usize];
        let mut held: Vec<(NodeId, User)> = Vec::new();
        let mut hold = |node: NodeId, user: User| {
            if !held.iter().any(|h| h.0 == node) {
                held.push((node, user));
            }
        };
        for f in &touch.fingers {
            let pad = &mut pads[f.user.index()];
            // A button slid off, or toggled off, isn't held though the finger that did it is still down.
            if !f.spec.button {
                hold(f.node, f.user);
            }
            for &n in &f.pressed {
                pad.buttons |= self.touch_spec(n).map_or(0, |s| s.buttons);
                hold(n, f.user);
            }
            match f.spec.motion {
                Motion::Stick(x, y) => {
                    pad.axes[x as usize] = f.value.0;
                    pad.axes[y as usize] = f.value.1;
                }
                Motion::Dpad => {
                    for (d, _, button) in DIRECTIONS {
                        if f.directions & d != 0 {
                            pad.buttons |= bit(button);
                        }
                    }
                }
                Motion::None | Motion::Look => {}
            }
        }
        for &(n, user) in &touch.toggled {
            pads[user.index()].buttons |= self.touch_spec(n).map_or(0, |s| s.buttons);
            hold(n, user);
        }
        // Each control's own look.
        let states: Vec<(NodeId, u8, [bool; 3])> = touch
            .fingers
            .iter()
            .filter(|f| matches!(f.spec.motion, Motion::Stick(..) | Motion::Dpad))
            .map(|f| (f.node, f.directions, [f.full, f.locks && !f.locked, f.locked]))
            .collect();
        for (node, directions, stick) in states {
            self.touch_states(node, directions, stick);
        }
        let before = std::mem::replace(&mut self.input.touch.held, held.clone());
        for &(n, user) in &before {
            if !held.iter().any(|h| h.0 == n) {
                self.touch_states(n, 0, [false; 3]);
                self.set_state(n, ElementState::ACTIVE, false);
                self.input.touch.push(user, n, TouchEventKind::Up);
            }
        }
        for &(n, user) in &held {
            if !before.iter().any(|h| h.0 == n) {
                self.set_state(n, ElementState::ACTIVE, true);
                self.input.touch.push(user, n, TouchEventKind::Down);
            }
        }
        for user in User::ALL {
            let old = std::mem::replace(&mut self.input.touch.pads[user.index()], pads[user.index()]);
            self.input.touch.tick |= pads[user.index()].buttons & !old.buttons != 0;
            for change in pads[user.index()].since(&old) {
                let TouchPadChange::Button { button, down } = change else {
                    continue;
                };
                // The control that holds it, or held it.
                let holds = |h: &&(NodeId, User)| {
                    let spec = self.touch_spec(h.0);
                    h.1 == user && spec.is_some_and(|s| s.buttons & bit(button) != 0 || s.motion == Motion::Dpad)
                };
                let node = held.iter().chain(&before).find(holds).map(|h| h.0);
                if let Some(node) = node {
                    self.input.touch.push(user, node, TouchEventKind::Pad { button, down });
                }
            }
        }
    }

    /// Shows the ways a d-pad is held, and whether a stick is at its edge, where it would lock, and locked.
    fn touch_states(&mut self, node: NodeId, directions: u8, stick: [bool; 3]) {
        for (d, state, _) in DIRECTIONS {
            self.set_custom_state(node, state, directions & d != 0);
        }
        for (state, on) in ["full", "lock", "locked"].into_iter().zip(stick) {
            let news = self.set_custom_state(node, state, on).changed();
            self.input.touch.tick |= news && on && state == "lock";
        }
    }

    /// Glides sticks let go back to their middles, and tells of fingers that lay still long enough, at `now`.
    pub(super) fn advance_touch_controls(&mut self, now: f64) {
        for g in std::mem::take(&mut self.input.touch.glides) {
            let left = 1.0 - eased(((now - g.start) / GLIDE) as f32);
            if left <= 0.0 || self.tree.get(g.node).is_none() {
                self.input.touch.show(g.node, [0.0; 4]);
            } else {
                self.input.touch.show(g.node, g.from.map(|v| v * left));
                self.input.touch.glides.push(g);
            }
        }
        for i in 0..self.input.touch.fingers.len() {
            let f = &mut self.input.touch.fingers[i];
            if f.waits() && now - f.began >= HOLD {
                f.still = false;
                let (x, y) = (f.pointer.x, f.pointer.y);
                let (user, node) = (f.user, f.node);
                self.input.touch.push(user, node, TouchEventKind::LongPress { x, y });
            }
        }
    }

    /// Lets go of the fingers on controls that aren't there to be held any more: taken off the page, hidden (a pause
    /// menu came up) or disabled. Called once a frame is laid out.
    pub(crate) fn drop_gone_touch_controls(&mut self) {
        let gone: Vec<NodeId> = self.input.touch.placed.keys().copied().collect();
        for n in gone.into_iter().filter(|&n| self.tree.get(n).is_none()) {
            self.input.touch.placed.remove(&n);
        }
        let touch = &self.input.touch;
        if touch.fingers.is_empty() && touch.toggled.is_empty() {
            return;
        }
        let gone = |n: NodeId| !self.touch_shows(n);
        let fingers: Vec<usize> = (0..touch.fingers.len())
            .rev()
            .filter(|&i| gone(touch.fingers[i].node))
            .collect();
        // A crouch tapped on stays on while its button is hidden, as it's no finger's; not once it's off the page.
        let off = |n: NodeId| self.tree.get(n).is_none() || self.touch_spec(n).is_none();
        let kept: Vec<(NodeId, User)> = touch.toggled.iter().copied().filter(|t| !off(t.0)).collect();
        let slid = (0..touch.fingers.len()).any(|i| touch.fingers[i].pressed.iter().any(|&n| gone(n)));
        let toggled_off = kept.len() != touch.toggled.len();
        if fingers.is_empty() && !toggled_off && !slid {
            return;
        }
        if slid {
            let pressed: Vec<Vec<NodeId>> = touch
                .fingers
                .iter()
                .map(|f| f.pressed.iter().copied().filter(|&n| !gone(n)).collect())
                .collect();
            for (f, p) in self.input.touch.fingers.iter_mut().zip(pressed) {
                f.pressed = p;
            }
        }
        self.input.touch.toggled = kept;
        for i in fingers {
            self.touch_control_up(i, false);
        }
        self.settle_touch_controls();
    }

    /// Whether control `node` is on the page, shown and not disabled.
    fn touch_shows(&self, node: NodeId) -> bool {
        self.tree.get(node).is_some()
            && self.touch_spec(node).is_some()
            && self.touch_box(node).is_some()
            && self.current.as_ref().is_some_and(|(frame, _)| {
                frame
                    .styles
                    .get(node)
                    .is_some_and(|s| s.visibility == crate::style::computed::Visibility::Visible)
            })
    }

    /// Whether `node` is, or is in, something of the page's that takes `by`'s taps.
    fn takes_a_tap(&self, by: User, node: Option<NodeId>) -> bool {
        let (user, tags) = (self.acting_as(by), self.tags());
        node.is_some_and(|n| {
            let mut up = std::iter::once(n).chain(self.tree.ancestors(n));
            up.any(|n| self.attr(n, ATTRIBUTE).is_none() && self.takes_taps(user, n, &tags))
        })
    }

    /// Lets go of every control `by`'s fingers hold: the window lost their input.
    pub(super) fn release_touch_controls(&mut self, by: User) {
        while let Some(i) = self.input.touch.fingers.iter().position(|f| f.by == by) {
            self.touch_control_up(i, false);
        }
    }
}
