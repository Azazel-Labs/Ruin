//! Pointers: a mouse, touches, pens. A mouse or pen hovers, presses (focusing what it lands on) and clicks
//! (activating what it comes up on); in a text field it places the caret, drags a selection, and selects a
//! word or everything with a double or triple click. A touch has no hover: it presses where it lands, and a tap
//! focuses and clicks; once it moves further than a slop it scrolls instead (the scroll container under where
//! it started that scrolls the way it moves most, or the page through [`super::Response::unscrolled`]). A drag
//! along one axis keeps to it, and one let go moving flings on, slowing, until a touch catches it. A second touch
//! makes the two a gesture: they pan what's under them and pinch or turn, for the host. `touch-action`
//! on what a touch lands on keeps the drags it doesn't allow for the page: the touch then hovers and presses
//! as it moves, as a mouse dragging does. A mouse or pen drags a scrollbar's thumb, and pressing its lane
//! pages toward where it's pressed. Over text whose `user-select` is `text`, a mouse or pen selects it as in
//! a field: see [`crate::document::select`]. A touch that lies still on text selects a word of it, and drags the
//! selection's handles: see [`crate::document::touch_select`].

use crate::dom::USERS;
use crate::style::computed::{BarBox, TouchAction};

use super::{Button, Gesture, Pointer, PointerKind, Response};
use crate::document::focus::{ButtonTurn, KeyOutcome, User};
use crate::document::snap::{SNAP_FLICK, SNAP_THROW, SnapIntent};
use crate::document::touch_select::ToolPress;
use crate::document::{Document, NodeId};

/// How soon and how near a click follows the last to count with it (a double or triple click).
/// (How near is [`crate::document::InputDistances::multi_click`].)
const MULTI_CLICK_TIME: f64 = 0.5;
/// A fling's time constant in seconds (its speed falls by e in it, as a phone's does), the speed in pixels a
/// second it needs to start, the speed it stops at, and the fastest it goes.
const FLING_TAU: f32 = 0.5;
const FLING_START: f32 = 50.0;
const FLING_STOP: f32 = 15.0;
const FLING_MAX: f32 = 8000.0;
/// How fast what a touch catches must be going for the touch to be only the catch, not a tap.
const CATCH: f32 = 100.0;
/// A flick on, let go this soon after catching a fling, adds to the fling's speed.
const BOOST_TIME: f64 = 0.25;
/// How much of a scroll container's view pressing its scrollbar's lane pages by.
const PAGE: f32 = 0.875;
/// How far the button at the end of a scrollbar scrolls, in CSS pixels, on a page of the web's that has any.
const BUTTON: f32 = 40.0;
/// How far back a drag's speed is measured, in seconds; and how far for one whose moves come further apart.
const SPEED_WINDOW: f64 = 0.05;
const SLOW_WINDOW: f64 = 0.1;
/// A touch that lay still this long before it was let go flings nothing.
const STILL_TIME: f64 = 0.05;
/// How long a fling of the page goes on, in seconds, while the host doesn't take what it scrolls: longer than a slow
/// frame, and over before a tap that follows it.
const PAGE_WAIT: f32 = 0.25;
/// How long a touch lies still on text before it selects a word, in seconds: about as long as phones wait.
const HOLD_TIME: f32 = 0.5;
/// The most of it one step of the clock counts for: a page that wasn't drawing may take a long first one.
const HOLD_STEP: f32 = 0.25;
/// A drag this many times further along one axis than the other keeps to it.
const RAIL: f32 = 1.5;

/// What a pressed pointer is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    /// Nothing yet: a touch within its slop, a mouse pressing.
    None,
    /// A touch scrolling this scroll container (or the page).
    Scroll(Option<NodeId>),
    /// A touch dragging for the page, where `touch-action` keeps it from scrolling.
    Free,
    /// A mouse or pen selecting in this text field.
    Select(NodeId),
    /// A mouse or pen selecting text on the page.
    SelectText,
    /// A touch that selected a word, taking in more.
    Words,
    /// A pointer dragging a handle of what a touch selected.
    Handle,
    /// A pointer pressing this item of a touch selection's menu.
    Tool(NodeId),
    /// A mouse or pen dragging this scroll container's thumb, vertical or not (its [`Track::grab`]).
    Thumb(NodeId, bool),
    /// A pointer moving this slider.
    Range(NodeId),
    /// A pointer pressing this element the app defined, whose [`crate::document::Behavior`] took the press.
    Behavior(NodeId),
    /// One of two touches making a gesture.
    Gesture,
    /// A touch left from a gesture: nothing more until it's lifted.
    Done,
    /// A mouse or pen pressing this `draggable` element: a drag once it moves far enough, a click if it doesn't.
    Lift(NodeId),
    /// A mouse or pen dragging this `draggable` element: see [`Document::drag`].
    Item(NodeId),
}

/// A pointer the document knows of: hovering, or pressed.
#[derive(Clone, Debug)]
struct Track {
    user: User,
    pointer: Pointer,
    down: bool,
    /// The buttons it holds down in a press that began on the page rather than beside it, by [`button_bit`].
    on_page: u8,
    /// Where it went down, what it went down on, and what `touch-action` allows there.
    start: (f32, f32),
    origin: Option<NodeId>,
    allowed: TouchAction,
    /// What it pressed: `origin`, or for a touch adjusted onto what it was beside, what's where it was moved to.
    target: Option<NodeId>,
    drag: Drag,
    list: Option<std::sync::Arc<crate::document::dropdown::ListDrag>>,
    list_started: bool,
    list_scroll: f32,
    /// How far along a thumb it took it, in pixels from the thumb's start, while it drags one.
    grab: f32,
    /// Whether its touch only stopped a fling: it's no tap.
    stopped_fling: bool,
    /// How fast the fling its touch stopped was going, and when it did.
    caught: ((f32, f32), f64),
    /// The scroll container its touch stopped on the way to a snap position, to go on there when it's let go.
    held: Option<NodeId>,
    /// The text it selects if it lies still long enough; `None` where it selects none.
    hold: Option<Hold>,
    /// The axis (0 for x, 1 for y) its scroll keeps to.
    rail: Option<usize>,
    /// Its last places while down, with their times, for its speed.
    samples: [(f64, f32, f32); SAMPLES],
    sampled: usize,
}

/// `button`'s bit among those a pointer holds.
fn button_bit(button: Button) -> u8 {
    1 << button as u8
}

/// A touch lying on text.
#[derive(Clone, Copy, Debug)]
struct Hold {
    /// The element it's on, and where.
    on: NodeId,
    at: (f32, f32),
    /// How long it has lain there, in seconds; `None` until the clock's first step since, which may be a long one that
    /// began well before.
    time: Option<f32>,
}

impl Track {
    /// Whether it's a touch that selects text if it lies still a little longer.
    fn waits_to_select(&self) -> bool {
        self.down && self.drag == Drag::None && self.hold.is_some()
    }
}

/// How many places a track keeps: [`SPEED_WINDOW`] of a fast touch screen's.
const SAMPLES: usize = 16;

/// A let-go drag still scrolling.
#[derive(Clone, Copy, Debug)]
struct Fling {
    user: User,
    scroller: Option<NodeId>,
    /// In pixels a second, in the direction it scrolls.
    v: (f32, f32),
}

/// A user's last click, to count the next with it.
#[derive(Clone, Copy, Debug, Default)]
struct Clicks {
    time: f64,
    at: (f32, f32),
    count: u8,
}

#[derive(Debug, Default)]
pub(super) struct Pointers {
    tracks: Vec<Track>,
    flings: Vec<Fling>,
    clicks: [Clicks; USERS as usize],
    /// Each user's pointer's last state.
    latest: [Option<Pointer>; USERS as usize],
    /// Each user's mouse or pen as it was over the version of the page before this one: see
    /// [`Document::point_kept_pointers`].
    kept: [Option<Pointer>; USERS as usize],
    /// What flings and the right stick scrolled that no scroll container took: see
    /// [`Document::take_unscrolled`].
    pub(super) unscrolled: (f32, f32),
    /// Seconds a fling of the page has gone on since the host last took what it scrolled.
    pub(super) untaken: f32,
    /// The touch the last input adjusted, for the event log.
    pub(super) adjusted: Option<super::adjust::Adjusted>,
}

impl Pointers {
    /// Whether `user`'s last press with a mouse or pen was the second of a double click.
    pub(super) fn clicked_twice(&self, user: User) -> bool {
        self.clicks[user.index()].count == 2
    }
}

impl Pointers {
    pub(super) fn moving(&self) -> bool {
        let moves = |t: &Track| (t.down && t.list_scroll != 0.0) || t.waits_to_select();
        !self.flings.is_empty() || self.tracks.iter().any(moves)
    }
}

/// `delta` along what `allowed` lets a touch pan.
fn along(delta: (f32, f32), allowed: TouchAction) -> (f32, f32) {
    (
        if allowed.pan_x { delta.0 } else { 0.0 },
        if allowed.pan_y { delta.1 } else { 0.0 },
    )
}

/// `delta` along the axis a drag keeps to, if it does.
fn railed(delta: (f32, f32), rail: Option<usize>) -> (f32, f32) {
    match rail {
        Some(0) => (delta.0, 0.0),
        Some(_) => (0.0, delta.1),
        None => delta,
    }
}

/// How fast a finger let go at `now` was moving, from its `samples` (the last of `sampled`) within [`SPEED_WINDOW`] of its last move (or
/// the one before it, when they come further apart).
pub(super) fn speed(samples: &[(f64, f32, f32)], sampled: usize, now: f64) -> (f32, f32) {
    let n = sampled.min(samples.len());
    if n < 2 {
        return (0.0, 0.0);
    }
    let at = |k: usize| samples[(sampled - k) % samples.len()];
    let newest = at(1);
    if now - newest.0 > STILL_TIME {
        return (0.0, 0.0);
    }
    let mut oldest = newest;
    for k in 2..=n {
        let s = at(k);
        let age = newest.0 - s.0;
        if age > SPEED_WINDOW && (newest.0 - oldest.0 > 1e-4 || age > SLOW_WINDOW) {
            break;
        }
        oldest = s;
    }
    let dt = (newest.0 - oldest.0) as f32;
    if dt <= 1e-4 {
        return (0.0, 0.0);
    }
    ((newest.1 - oldest.1) / dt, (newest.2 - oldest.2) / dt)
}

impl Document {
    /// `p`'s time, or the document's clock when the host didn't say.
    pub(super) fn event_time(&self, p: &Pointer) -> f64 {
        if p.time.is_nan() { self.media.time } else { p.time }
    }

    /// The track of `user`'s pointer `p`, made if it's new, with `p` as its state.
    fn track(&mut self, user: User, p: Pointer) -> usize {
        self.input.pointers.kept[user.index()] = None;
        self.input.pointers.latest[user.index()] = Some(p);
        let tracks = &mut self.input.pointers.tracks;
        if let Some(i) = tracks.iter().position(|t| t.user == user && t.pointer.same(&p)) {
            tracks[i].pointer = p;
            return i;
        }
        tracks.push(Track {
            user,
            pointer: p,
            down: false,
            on_page: 0,
            start: (p.x, p.y),
            origin: None,
            allowed: TouchAction::AUTO,
            target: None,
            drag: Drag::None,
            list: None,
            list_started: false,
            list_scroll: 0.0,
            grab: 0.0,
            stopped_fling: false,
            caught: ((0.0, 0.0), 0.0),
            held: None,
            hold: None,
            rail: None,
            samples: [(0.0, 0.0, 0.0); SAMPLES],
            sampled: 0,
        });
        tracks.len() - 1
    }

    /// Keeps where `old`'s pointers are, for [`Document::point_kept_pointers`]. Those that `old` kept and was never shown
    /// with are still there.
    pub(crate) fn keep_pointers_from(&mut self, old: &Document) {
        let from = &old.input.pointers;
        for (kept, (latest, waiting)) in self
            .input
            .pointers
            .kept
            .iter_mut()
            .zip(from.latest.iter().zip(&from.kept))
        {
            *kept = waiting.or(*latest).filter(|p| p.kind != PointerKind::Touch);
        }
    }

    /// Points at this page, once it's laid out, with the pointers that were over the version before it and haven't moved
    /// since, as a browser does. Returns whether that changed what's hovered.
    pub(crate) fn point_kept_pointers(&mut self) -> bool {
        let mut changed = false;
        for user in (1..=USERS).filter_map(User::new) {
            if let Some(p) = self.input.pointers.kept[user.index()].take() {
                let before = self.hovered(user);
                self.pointer_move(user, p);
                changed |= self.hovered(user) != before;
            }
        }
        changed
    }

    /// Once the page was laid out or scrolled, hovers what's now under each mouse that rests, as browsers do: not one
    /// that holds a button down, nor a touch, which are on what they pressed. Returns whether that changed what's hovered.
    /// What the hover itself then moves is under the pointer at the next layout, so that it never goes back and forth.
    pub(crate) fn point_resting_pointers(&mut self, damage: &crate::document::Damage) -> bool {
        let moved = std::mem::take(&mut self.input.page_moved);
        if !moved && *damage != crate::document::Damage::Full {
            return false;
        }
        let mut changed = false;
        for user in User::ALL {
            let held = |t: &Track| t.user == user && t.down;
            if self.users[user.index()].pointer.is_none()
                || self.input.pointers.tracks.iter().any(held)
                || self.drag(user).is_some()
            {
                continue;
            }
            let before = self.hovered(user);
            self.hover_pointer(user);
            changed |= self.hovered(user) != before;
        }
        changed
    }

    fn find_track(&self, user: User, p: &Pointer) -> Option<usize> {
        let tracks = &self.input.pointers.tracks;
        tracks.iter().position(|t| t.user == user && t.pointer.same(p))
    }

    /// Whether `user`'s pointer `p` holds `button` down, or any with `None`, in a press that began on the page.
    pub(super) fn pressed_on_page(&self, user: User, p: &Pointer, button: Option<Button>) -> bool {
        let held = self
            .find_track(user, p)
            .map_or(0, |i| self.input.pointers.tracks[i].on_page);
        held & button.map_or(!0, button_bit) != 0
    }

    /// Records track `i`'s place now, if it moved, for its speed.
    fn sample(&mut self, i: usize) {
        let p = self.input.pointers.tracks[i].pointer;
        let time = self.event_time(&p);
        let t = &mut self.input.pointers.tracks[i];
        let len = t.samples.len();
        if t.sampled > 0 {
            let (_, x, y) = t.samples[(t.sampled - 1) % len];
            if (x, y) == (p.x, p.y) {
                return;
            }
        }
        t.samples[t.sampled % len] = (time, p.x, p.y);
        t.sampled += 1;
    }

    /// Whether `user` has one touch down that's a tap if it lifts now.
    pub(super) fn tapping(&self, user: User) -> bool {
        let tracks = self.input.pointers.tracks.iter();
        let mut touches = tracks.filter(|t| t.user == user && t.down && t.pointer.kind == PointerKind::Touch);
        let one = touches.next().is_some_and(|t| t.drag == Drag::None && !t.stopped_fling);
        one && touches.next().is_none()
    }

    /// Whether `user` has a touch down that selected a word, and may take in more.
    pub(super) fn selecting_words(&self, user: User) -> bool {
        let mut tracks = self.input.pointers.tracks.iter();
        tracks.any(|t| t.user == user && t.down && t.drag == Drag::Words)
    }

    /// Another touch of `user`'s that's down, than track `i`.
    fn other_touch(&self, user: User, i: usize) -> Option<usize> {
        let tracks = &self.input.pointers.tracks;
        (0..tracks.len()).find(|&j| {
            let t = &tracks[j];
            j != i && t.user == user && t.down && t.pointer.kind == PointerKind::Touch
        })
    }

    pub(super) fn pointer_move(&mut self, user: User, p: Pointer) -> Response {
        let last = self.find_track(user, &p).map(|i| self.input.pointers.tracks[i].pointer);
        let i = self.track(user, p);
        let t = self.input.pointers.tracks[i].clone();
        if t.down {
            self.sample(i);
        }
        if p.kind == PointerKind::Touch {
            if !t.down {
                // A touch has no hover.
                return Response::IGNORED;
            }
            return self.touch_move(user, i, last.unwrap_or(p));
        }
        self.users[user.index()].pointer = Some((p.x, p.y));
        let mut r = self.hover_pointer(user);
        self.point_at_edit(user, p.x, p.y);
        let dragged = match t.drag {
            Drag::Thumb(node, vertical) => Some((node, vertical)),
            _ => None,
        };
        self.mouse_near_bars(user, Some((p.x, p.y)), self.hovered(user), dragged);
        if t.list.is_some() && t.down {
            let far = (p.x - t.start.0).hypot(p.y - t.start.1) > self.density.drag_px;
            if t.list_started || far {
                return self.move_pointer_list(i);
            }
            return Response::over(true);
        }
        if let Drag::Select(field) = t.drag {
            if self.pointer_drag_in_field(user, field, p.x, p.y) {
                r.outcome = KeyOutcome::Caret(field);
            }
            r.taken = true;
        }
        if let Drag::Thumb(node, vertical) = t.drag {
            if self.is_page(node) {
                r.unscrolled.1 = self.drag_page_thumb(p.y, t.grab);
            } else {
                self.drag_thumb(node, vertical, (p.x, p.y), t.grab);
            }
            r.taken = true;
        }
        if let Drag::Range(node) = t.drag {
            if self.range_to(user, node, p.x, p.y) {
                r.outcome = KeyOutcome::Edited(node);
            }
            r.taken = true;
        }
        if let Drag::Behavior(node) = t.drag {
            if self.behavior_drag(user, node, p) {
                r.outcome = KeyOutcome::Edited(node);
            }
            r.taken = true;
        }
        if let Drag::Lift(node) = t.drag
            && (p.x - t.start.0).hypot(p.y - t.start.1) > self.density.drag_px
        {
            // A drag, not a click.
            self.cancel_press(user);
            self.input.pointers.tracks[i].drag = Drag::Item(node);
            self.start_element_drag(user, node, t.start, (p.x, p.y));
            r.taken = true;
        } else if let Drag::Item(_) = t.drag {
            self.move_drag(user, (p.x, p.y));
            r.taken = true;
        }
        if t.drag == Drag::Handle {
            r = Response::taken(self.drag_touch_handle(user, p.x, p.y));
        }
        if t.drag == Drag::SelectText {
            // A pointer that barely moves while it clicks selects nothing.
            let far = (p.x - t.start.0).hypot(p.y - t.start.1) > self.density.multi_click_px;
            if far || self.has_page_selection(user) {
                self.drag_page_selection(user, p.x, p.y);
            }
            r.taken = true;
        }
        r
    }

    /// Scroll container `node`'s scrollbars where they are on the page, as [`ruin::paint::scrollbars`] has them.
    pub(crate) fn scrollbars_of(&self, node: NodeId) -> [Option<crate::paint::Scrollbar>; 2] {
        let Some(&range) = self.media.scroll_range.get(&node) else {
            return [None, None];
        };
        let Some((frame, _)) = self.current.as_ref() else {
            return [None, None];
        };
        let (Some(style), Some(b), Some(rect)) = (
            frame.styles.get(node),
            frame.layout.box_of(node),
            self.element_rect(node),
        ) else {
            return [None, None];
        };
        if style.visibility != crate::style::computed::Visibility::Visible {
            return [None, None];
        }
        let mut padding = b.padding_box();
        padding.x += rect.x - b.rect.x;
        padding.y += rect.y - b.rect.y;
        crate::paint::scrollbars(padding, self.media.scroll_offset(node), range, style)
    }

    /// A mouse or pen pressing on a scrollbar at `at`: on its thumb, it drags it (track `i`); on its lane, it
    /// pages toward where it's pressed.
    fn press_scrollbar(&mut self, i: usize, node: NodeId, bar: crate::paint::Scrollbar, at: (f32, f32)) -> Response {
        let (p, start, len) = if bar.vertical {
            (at.1, bar.thumb.y, bar.thumb.h)
        } else {
            (at.0, bar.thumb.x, bar.thumb.w)
        };
        if let Some(part) = self.web_bar_part(node, &bar, at) {
            let user = self.input.pointers.tracks[i].user;
            let pressed = crate::paint::WebBarUse {
                node,
                vertical: bar.vertical,
                part,
                pressed: true,
            };
            self.use_web_bar(user, Some(pressed));
            let by = match part {
                BarBox::StartButton => -BUTTON,
                BarBox::EndButton => BUTTON,
                _ => 0.0,
            };
            if by != 0.0 {
                self.scroll_by(node, if bar.vertical { (0.0, by) } else { (by, 0.0) });
                self.input.pointers.tracks[i].drag = Drag::Done;
                return Response::over(true);
            }
        }
        if (start..start + len).contains(&p) {
            let t = &mut self.input.pointers.tracks[i];
            t.drag = Drag::Thumb(node, bar.vertical);
            t.grab = p - start;
            self.use_bar(node);
        } else if self.is_page(node) {
            self.input.pointers.tracks[i].drag = Drag::Done;
            let page = PAGE * bar.lane.h * if p < start { -1.0 } else { 1.0 };
            return Response {
                unscrolled: (0.0, page),
                ..Response::over(true)
            };
        } else if let Some((frame, _)) = self.current.as_ref()
            && let Some(b) = frame.layout.box_of(node)
        {
            let pad = b.padding_box();
            let page = PAGE * if bar.vertical { pad.h } else { pad.w } * if p < start { -1.0 } else { 1.0 };
            self.scroll_by(node, if bar.vertical { (0.0, page) } else { (page, 0.0) });
            self.input.pointers.tracks[i].drag = Drag::Done;
        }
        Response::over(true)
    }

    /// Drags scroll container `node`'s thumb so the point it was taken at is under `at`.
    fn drag_thumb(&mut self, node: NodeId, vertical: bool, at: (f32, f32), grab: f32) {
        let Some(bar) = self
            .scrollbars_of(node)
            .into_iter()
            .flatten()
            .find(|b| b.vertical == vertical)
        else {
            return;
        };
        let Some(&(rx, ry)) = self.media.scroll_range.get(&node) else {
            return;
        };
        let (p, start, range) = if vertical {
            (at.1, bar.thumb.y, ry)
        } else {
            (at.0, bar.thumb.x, rx)
        };
        let style = self.current.as_ref().and_then(|(frame, _)| frame.styles.get(node));
        let travel = style.map_or(0.0, |s| crate::paint::scrollbar_travel(s, &bar));
        if travel <= 0.0 {
            return;
        }
        let by = (p - grab - start) * range / travel;
        let (x, y) = self.media.scroll_offset(node);
        self.stop_snapping(node);
        self.scroll_set(node, if vertical { (x, y + by) } else { (x + by, y) });
        self.note_scrolled(node, (x, y));
    }

    fn touch_move(&mut self, user: User, i: usize, last: Pointer) -> Response {
        let t = self.input.pointers.tracks[i].clone();
        let p = t.pointer;
        if let Some(j) = self.other_touch(user, i) {
            return self.touch_gesture(user, i, j, last);
        }
        match t.drag {
            Drag::None => {
                let (dx, dy) = (p.x - t.start.0, p.y - t.start.1);
                if dx.hypot(dy) < self.density.slop_px {
                    return Response::over(self.on_element(t.target));
                }
                // A touch moving along a slider moves it; one moving across it scrolls.
                if dx.abs() > dy.abs()
                    && let Some(range) = t.target.and_then(|o| self.range_at(o))
                {
                    self.cancel_press(user);
                    self.input.pointers.tracks[i].drag = Drag::Range(range);
                    let edited = self.range_to(user, range, p.x, p.y);
                    return Response {
                        taken: true,
                        outcome: if edited {
                            KeyOutcome::Edited(range)
                        } else {
                            KeyOutcome::Ignored
                        },
                        ..Response::IGNORED
                    };
                }
                let pans = if dx.abs() > dy.abs() {
                    t.allowed.pan_x
                } else {
                    t.allowed.pan_y
                };
                if pans {
                    // A scroll, not a tap.
                    self.cancel_press(user);
                    let t = &mut self.input.pointers.tracks[i];
                    t.drag = Drag::Scroll(None);
                    // A finger swiping along one axis drifts along the other.
                    t.rail = if dx.abs() > RAIL * dy.abs() {
                        Some(0)
                    } else if dy.abs() > RAIL * dx.abs() {
                        Some(1)
                    } else {
                        None
                    };
                    return self.drag_scroll(i, (-dx, -dy));
                }
                self.input.pointers.tracks[i].drag = Drag::Free;
                self.touch_free(user, p)
            }
            Drag::Scroll(_) => self.drag_scroll(i, (last.x - p.x, last.y - p.y)),
            Drag::Free => self.touch_free(user, p),
            Drag::Range(node) => {
                let edited = self.range_to(user, node, p.x, p.y);
                Response {
                    taken: true,
                    outcome: if edited {
                        KeyOutcome::Edited(node)
                    } else {
                        KeyOutcome::Ignored
                    },
                    ..Response::IGNORED
                }
            }
            Drag::Behavior(node) => {
                let edited = self.behavior_drag(user, node, p);
                Response {
                    taken: true,
                    outcome: if edited {
                        KeyOutcome::Edited(node)
                    } else {
                        KeyOutcome::Ignored
                    },
                    ..Response::IGNORED
                }
            }
            Drag::Words => Response::taken(self.drag_touch_words(user, p.x, p.y)),
            Drag::Handle => Response::taken(self.drag_touch_handle(user, p.x, p.y)),
            Drag::Select(_)
            | Drag::SelectText
            | Drag::Tool(_)
            | Drag::Thumb(..)
            | Drag::Gesture
            | Drag::Done
            | Drag::Lift(_)
            | Drag::Item(_) => Response::over(true),
        }
    }

    /// Two touches of `user`'s moving: track `i` moved from `last`, track `j` stayed.
    fn touch_gesture(&mut self, user: User, i: usize, j: usize, last: Pointer) -> Response {
        let (p, o) = (
            self.input.pointers.tracks[i].pointer,
            self.input.pointers.tracks[j].pointer,
        );
        let allowed = self.input.pointers.tracks[i]
            .allowed
            .and(self.input.pointers.tracks[j].allowed);
        let between = Gesture::between(&last, &p, &o);
        let moved = between.pan;
        let pan = along(moved, allowed);
        let g = Gesture { pan, ..between };
        let mut r = self.gesture(user, g, (moved.0 - pan.0, moved.1 - pan.1));
        r.taken = true;
        r
    }

    /// A touch dragging for the page: it hovers (and presses) what it's over, as a mouse dragging does.
    fn touch_free(&mut self, user: User, p: Pointer) -> Response {
        self.users[user.index()].pointer = Some((p.x, p.y));
        self.hover_pointer(user);
        Response::over(true)
    }

    /// The scroll container a touch that went down on `origin` starts to scroll by `delta`: the first that can
    /// move the way it moves most, so a swipe down a page that starts on a sideways list scrolls the page. One that
    /// scrolls only that way keeps the drag to it (the axis is the third value).
    fn drag_target(
        &mut self,
        origin: Option<NodeId>,
        delta: (f32, f32),
    ) -> (Option<NodeId>, (f32, f32), Option<usize>) {
        let axis = usize::from(delta.0.abs() <= delta.1.abs());
        if let (Some(n), _) = self.scroller_from(origin, railed(delta, Some(axis))) {
            let (w, h) = self.hand_scroll_range(n).unwrap_or_default();
            let both = if axis == 0 { h > 0.0 } else { w > 0.0 };
            let rail = (!both).then_some(axis);
            let reach = self.reaching(origin, n, railed(delta, rail));
            return (Some(n), reach, rail);
        }
        let (n, reach) = self.scroller_from(origin, delta);
        (n, reach, None)
    }

    /// Track `i`'s touch scrolling by `delta`: the scroll container it's moving, or the one it starts to
    /// ([`Document::drag_target`]).
    fn drag_scroll(&mut self, i: usize, delta: (f32, f32)) -> Response {
        let t = self.input.pointers.tracks[i].clone();
        let delta = railed(along(delta, t.allowed), t.rail);
        let (n, reach) = match t.drag {
            Drag::Scroll(Some(n)) => (Some(n), self.reaching(t.origin, n, delta)),
            _ => {
                let (n, reach, rail) = self.drag_target(t.origin, delta);
                if n.is_some() && rail.is_some() {
                    self.input.pointers.tracks[i].rail = rail;
                }
                (n, reach)
            }
        };
        let rest = match n {
            Some(n) => {
                self.input.pointers.tracks[i].drag = Drag::Scroll(Some(n));
                let rest = self.scroll_taking(n, reach, false);
                self.past_scrollers(n, rest)
            }
            None => reach,
        };
        Response {
            taken: true,
            unscrolled: rest,
            ..Response::IGNORED
        }
    }

    /// Lets go of `user`'s press without clicking it.
    /// The behavior of the element the app defined at `target` (or above it) taking a press at `at`: the element,
    /// and what the press did.
    fn behavior_press(&mut self, user: User, target: Option<NodeId>, at: (f32, f32)) -> Option<(NodeId, KeyOutcome)> {
        let (node, b) = self.behavior_at(target?)?;
        let pointed = self.pointed(user, node, at.0, at.1);
        match b.press(self, &pointed) {
            crate::document::Handled::No => None,
            crate::document::Handled::Taken => Some((node, KeyOutcome::Pressed)),
            crate::document::Handled::Edited => Some((node, KeyOutcome::Edited(node))),
        }
    }

    /// The behavior that took a press following the pointer to `p`: whether it edited the element.
    fn behavior_drag(&mut self, user: User, node: NodeId, p: Pointer) -> bool {
        let Some(b) = self.behavior_of(node) else { return false };
        // Aimed at something else, it says nothing of this one.
        if self.aims(user) && self.fraction_of(user, node, p.x, p.y).is_none() {
            return false;
        }
        let pointed = self.pointed(user, node, p.x, p.y);
        b.drag(self, &pointed) == crate::document::Handled::Edited
    }

    fn behavior_release(&mut self, user: User, node: NodeId) {
        if let Some(b) = self.behavior_of(node) {
            b.release(self, user, node);
        }
    }

    fn cancel_press(&mut self, user: User) {
        self.cancel_scene_press(user);
        self.turn_button(user, false, None);
        self.users[user.index()].press_target = None;
        self.set_pressed(user, None);
    }

    /// Notes that `user`'s primary button, or finger, is `down` now, `on` what, where their pointer is.
    fn turn_button(&mut self, user: User, down: bool, on: Option<NodeId>) {
        let u = &mut self.users[user.index()];
        if u.button_down == down {
            return;
        }
        u.button_down = down;
        let Some(at) = u.pointer else { return };
        self.input.turns += 1;
        let count = self.input.turns;
        let turn = Some(ButtonTurn { count, at, on });
        if down {
            u.went_down = turn;
        } else {
            u.came_up = turn;
        }
    }

    pub(super) fn pointer_down(&mut self, user: User, p: Pointer, button: Button) -> Response {
        let u = user.index();
        let i = self.track(user, p);
        let at = (p.x, p.y);
        let touch = p.kind == PointerKind::Touch;
        if self.is_on_page(p.x, p.y) {
            self.input.pointers.tracks[i].on_page |= button_bit(button);
        }
        if button != Button::Primary {
            // Not the page's: no autoscroll. Taken over its elements.
            if !touch {
                self.users[u].pointer = Some(at);
                self.hover_pointer(user);
            }
            let over = self.under(user, p.x, p.y);
            // But a field's, with the native style: not one the app draws, whose place isn't the page's to put a menu.
            let opens = button == Button::Secondary && !self.aims(user);
            let menu = !touch && self.press_edit_menu(user, over, at, opens);
            return Response::over(menu || self.on_element(over));
        }
        let origin = self.under(user, p.x, p.y);
        // One aimed at an element is on nothing else drawn there: no scrollbar, handle or text.
        let aimed = self.aims(user);
        // A touch beside what takes taps, on nothing that does, presses it; one making a gesture or stopping a
        // fling presses nothing.
        let adjusted = (touch
            && self.other_touch(user, i).is_none()
            && !self.input.pointers.flings.iter().any(|f| f.user == user))
        .then(|| self.adjust_touch(user, &p))
        .flatten();
        let (pressed_at, target) = adjusted.map_or((at, origin), |a| (a.to, Some(a.hit)));
        if adjusted.is_some() && self.events.enabled() {
            self.input.pointers.adjusted = adjusted;
        }
        // An open select's list closes when a press lands outside it.
        self.close_selects_outside(target);
        self.close_overlays_outside(user, target, pressed_at.0, pressed_at.1);
        // Where the touch really is says what it may scroll.
        let allowed = self.touch_action_of(origin);
        let t = &mut self.input.pointers.tracks[i];
        t.down = true;
        t.start = at;
        t.origin = origin;
        t.allowed = allowed;
        t.target = target;
        t.drag = Drag::None;
        t.list = None;
        t.list_started = false;
        t.list_scroll = 0.0;
        t.stopped_fling = false;
        t.caught = ((0.0, 0.0), 0.0);
        t.held = None;
        t.hold = None;
        t.rail = None;
        t.sampled = 0;
        self.sample(i);
        if !aimed
            && self.other_touch(user, i).is_none()
            && let Some(press) = self.press_touch_tool(user, origin, p.x, p.y)
        {
            return self.press_tool(user, i, press);
        }
        if touch {
            if self.other_touch(user, i).is_some() {
                // A second finger: what the first was doing becomes a gesture.
                self.cancel_press(user);
                let mut left = Vec::new();
                for t in self.input.pointers.tracks.iter_mut() {
                    if t.user == user && t.down && t.pointer.kind == PointerKind::Touch {
                        left.extend(t.held.take());
                        if let Drag::Scroll(Some(n)) = t.drag {
                            left.push(n);
                        }
                        t.drag = Drag::Gesture;
                    }
                }
                for n in left {
                    self.settle_later(n, self.media.scroll_offset(n));
                }
                // It starts by moving nothing, for a page to know that the press it ends was no tap.
                self.log_gesture(user, Gesture::at(p.x, p.y));
                return Response::over(true);
            }
            // A touch catches what's still scrolling: the user's flings, and a box under it on its way to a snap
            // position, which goes on there when the touch lifts. One nearly at rest can still be tapped.
            let mut caught = (0.0, 0.0);
            self.input.pointers.flings.retain(|f| {
                if f.user == user {
                    caught = f.v;
                }
                f.user != user
            });
            let mut stopped = caught.0.hypot(caught.1) >= CATCH;
            if let Some((n, v)) = self.catch_glide(origin) {
                self.input.pointers.tracks[i].held = Some(n);
                stopped |= v.0.hypot(v.1) >= CATCH;
            }
            let time = self.event_time(&p);
            let t = &mut self.input.pointers.tracks[i];
            t.caught = (caught, time);
            t.stopped_fling = stopped;
            self.users[u].pointer = Some(pressed_at);
            let r = self.hover_pointer(user);
            if !stopped {
                let hovered = self.hovered(user);
                self.turn_button(user, true, hovered);
                self.users[u].press_target = hovered;
                self.set_pressed(user, hovered);
                // An element the app defined takes the touch, rather than the page scrolling by it.
                if let Some(pressed) = self.behavior_press(user, target, pressed_at) {
                    self.input.pointers.tracks[i].drag = Drag::Behavior(pressed.0);
                    let outcome = pressed.1;
                    return Response::taken(outcome);
                }
                // Text right under it, though a tap there would press what's beside; or the field one would focus.
                self.input.pointers.tracks[i].hold = [(origin, at), (target, pressed_at)]
                    .into_iter()
                    .find_map(|(n, at)| n.filter(|&n| self.touch_may_select(user, n, at)).map(|n| (n, at)))
                    .map(|(on, at)| Hold { on, at, time: None });
            }
            return Response::over(r.taken || stopped);
        }
        self.users[u].pointer = Some(at);
        self.hover_pointer(user);
        self.drop_touch_tools(user);
        if !aimed && let Some((node, bar)) = self.bar_at(origin, at) {
            return self.press_scrollbar(i, node, bar, at);
        }
        let time = self.event_time(&p);
        let c = &mut self.input.pointers.clicks[u];
        let near = (c.at.0 - at.0).hypot(c.at.1 - at.1) <= self.density.multi_click_px;
        let again = c.count > 0 && time - c.time <= MULTI_CLICK_TIME && near;
        c.count = if again { c.count % 3 + 1 } else { 1 };
        c.time = time;
        c.at = at;
        let count = c.count;
        let mut r = self.press(user, true);
        let field = self
            .focused(user)
            .filter(|&n| self.is_text_field(n) && origin.is_some_and(|o| self.tree.is_inside(o, n)));
        if let Some((node, outcome)) = self.behavior_press(user, origin, at) {
            // An element the app defined takes the press, and the drag that follows.
            self.clear_page_selection(user);
            self.input.pointers.tracks[i].drag = Drag::Behavior(node);
            if outcome != KeyOutcome::Pressed {
                r.outcome = outcome;
            }
            r.taken = true;
        } else if let Some(range) = origin.and_then(|o| self.range_at(o)) {
            // A slider jumps to the pointer, and follows it while it's held.
            self.clear_page_selection(user);
            self.input.pointers.tracks[i].drag = Drag::Range(range);
            if self.range_to(user, range, p.x, p.y) {
                r.outcome = KeyOutcome::Edited(range);
            }
            r.taken = true;
        } else if let Some(list) = origin.filter(|_| !aimed).and_then(|o| self.start_list_drag(user, o)) {
            self.clear_page_selection(user);
            self.input.pointers.tracks[i].list = Some(list);
            r.taken = true;
        } else if let Some(field) = field {
            self.clear_page_selection(user);
            self.input.pointers.tracks[i].drag = Drag::Select(field);
            if count > 1 && self.select_word(user, count == 3) && r.outcome == KeyOutcome::Ignored {
                r.outcome = KeyOutcome::Caret(field);
            }
            r.taken = true;
        } else if let Some(node) = origin.filter(|_| !aimed).and_then(|o| self.draggable_at(o)) {
            self.clear_page_selection(user);
            self.input.pointers.tracks[i].drag = Drag::Lift(node);
            r.taken = true;
        } else if !aimed && origin.is_some_and(|o| self.start_page_selection(user, o, p.x, p.y, count)) {
            self.input.pointers.tracks[i].drag = Drag::SelectText;
        } else {
            self.clear_page_selection(user);
        }
        r
    }

    pub(super) fn pointer_up(&mut self, user: User, p: Pointer, button: Button) -> Response {
        let u = user.index();
        self.input.pointers.latest[u] = Some(p);
        let Some(i) = self.find_track(user, &p) else {
            return Response::IGNORED;
        };
        self.input.pointers.tracks[i].pointer = p;
        self.input.pointers.tracks[i].on_page &= !button_bit(button);
        if button != Button::Primary {
            let over = self.under(user, p.x, p.y);
            return Response::over(self.on_element(over));
        }
        if !self.input.pointers.tracks[i].down {
            return Response::IGNORED;
        }
        self.input.pointers.tracks[i].down = false;
        self.sample(i);
        let t = self.input.pointers.tracks[i].clone();
        if let Drag::Behavior(node) = t.drag {
            self.behavior_release(user, node);
        }
        if let Drag::Thumb(node, _) = t.drag
            && !self.is_page(node)
        {
            // A dropped thumb snaps where it's let go.
            let at = self.media.scroll_offset(node);
            self.scroll_snapped(node, at, SnapIntent::Nearest);
        }
        if p.kind != PointerKind::Touch {
            self.release_web_bar(user);
            self.input.pointers.tracks[i].drag = Drag::None;
            self.users[u].pointer = Some((p.x, p.y));
            self.hover_pointer(user);
            let far = (p.x - t.start.0).hypot(p.y - t.start.1) > self.density.drag_px;
            if t.list_started || (t.list.is_some() && far) {
                let response = self.move_pointer_list(i);
                self.input.pointers.tracks[i].list = None;
                self.input.pointers.tracks[i].list_scroll = 0.0;
                self.cancel_press(user);
                return response;
            }
            self.input.pointers.tracks[i].list = None;
            if t.drag == Drag::Done {
                self.cancel_press(user);
                return Response::over(true);
            }
            if let Some(r) = self.let_go_of_tool(user, t.drag, p) {
                self.cancel_press(user);
                return r;
            }
            if let Drag::Item(_) = t.drag {
                // Dropped, not clicked.
                self.move_drag(user, (p.x, p.y));
                let outcome = self.drop_drag(user).outcome;
                return Response::taken(outcome);
            }
            // Text selected isn't a click: a link it was dragged over isn't followed.
            if t.drag == Drag::SelectText && self.settle_page_selection(user) {
                self.cancel_press(user);
                return Response::over(true);
            }
            return self.press(user, false);
        }
        if let Some(n) = t.held
            && t.drag != Drag::Scroll(Some(n))
        {
            self.come_to_rest(n);
        }
        let r = match t.drag {
            Drag::Words => {
                self.touch_selected(user);
                Response::over(true)
            }
            Drag::Handle | Drag::Tool(_) => self.let_go_of_tool(user, t.drag, p).unwrap_or(Response::over(true)),
            Drag::None if !t.stopped_fling && self.tap_touch_selection(user, p.x, p.y) => Response::over(true),
            Drag::None if !t.stopped_fling => {
                // A tap: focus where it landed, then click.
                let down = self.press(user, true);
                let up = self.press(user, false);
                Response {
                    taken: down.taken || up.taken,
                    outcome: if up.outcome != KeyOutcome::Ignored {
                        up.outcome
                    } else {
                        down.outcome
                    },
                    ..Response::IGNORED
                }
            }
            Drag::Free | Drag::Behavior(_) => self.press(user, false),
            Drag::Scroll(scroller) => {
                self.let_go_scrolling(user, &t, scroller);
                Response::over(true)
            }
            _ => Response::over(true),
        };
        self.input.pointers.tracks.remove(i);
        if self.other_touch(user, usize::MAX).is_none() {
            // A touch has no hover once it's lifted.
            self.users[u].pointer = None;
            self.set_hovered(user, None);
            self.cancel_press(user);
        } else {
            for t in self.input.pointers.tracks.iter_mut() {
                if t.user == user && t.drag == Drag::Gesture {
                    t.drag = Drag::Done;
                }
            }
        }
        r
    }

    /// Track `i`'s press on what a touch selection has: a handle to drag, an item of its menu, or neither.
    fn press_tool(&mut self, user: User, i: usize, press: ToolPress) -> Response {
        // It stops the flings any touch does, and what `user` had pressed isn't clicked.
        self.input.pointers.flings.retain(|f| f.user != user);
        self.cancel_press(user);
        self.input.pointers.tracks[i].drag = match press {
            ToolPress::Handle => Drag::Handle,
            ToolPress::Item(n) => {
                self.set_pressed(user, Some(n));
                Drag::Tool(n)
            }
            ToolPress::Nothing => Drag::Done,
        };
        Response::over(true)
    }

    /// `user`'s pointer `p` let go of a touch selection's handle, or of an item of its menu, which acts if it's let go
    /// on it; `None` when it was on neither.
    fn let_go_of_tool(&mut self, user: User, drag: Drag, p: Pointer) -> Option<Response> {
        match drag {
            Drag::Handle => self.touch_selected(user),
            Drag::Tool(n) => {
                let on = self.hit_test(p.x, p.y).is_some_and(|h| self.tree.is_inside(h, n));
                if let Some(out) = on.then(|| self.activate_touch_tool(user, n)).flatten() {
                    return Some(Response::taken(out));
                }
            }
            _ => return None,
        }
        Some(Response::over(true))
    }

    /// The item of a touch selection's menu that `user`'s pointer is down on, and acts if it's let go now.
    pub(crate) fn pressed_tool(&self, user: User) -> Option<NodeId> {
        self.input.pointers.tracks.iter().find_map(|t| match t.drag {
            Drag::Tool(n) if t.user == user && t.down => {
                let on = self.hit_test(t.pointer.x, t.pointer.y)?;
                self.tree.is_inside(on, n).then_some(n)
            }
            _ => None,
        })
    }

    /// Whether `user` is scrolling, or dragging the ends of what they selected: its menu waits.
    pub(crate) fn touch_moving(&self, user: User) -> bool {
        let p = &self.input.pointers;
        let drags = |d: Drag| matches!(d, Drag::Scroll(_) | Drag::Words | Drag::Handle | Drag::Gesture);
        p.flings.iter().any(|f| f.user == user) || p.tracks.iter().any(|t| t.user == user && t.down && drags(t.drag))
    }

    /// Counts `dt` seconds more for the touches lying still on text, and selects the word under one that has long
    /// enough: it's no tap then.
    pub(super) fn advance_holds(&mut self, dt: f32) {
        for i in 0..self.input.pointers.tracks.len() {
            let t = &mut self.input.pointers.tracks[i];
            let Some(hold) = t.hold.as_mut().filter(|_| t.down && t.drag == Drag::None) else {
                continue;
            };
            let time = hold.time.map_or(0.0, |t| t + dt.min(HOLD_STEP));
            hold.time = Some(time);
            if time < HOLD_TIME {
                continue;
            }
            let (user, hold) = (t.user, *hold);
            t.hold = None;
            self.cancel_press(user);
            if self.touch_select(user, hold.on, hold.at.0, hold.at.1) {
                self.input.pointers.tracks[i].drag = Drag::Words;
            }
        }
    }

    /// `user`'s touch `t` let go while it scrolled `scroller` (or the page): it flings on if it was moving, and one
    /// that snaps glides to a snap position.
    fn let_go_scrolling(&mut self, user: User, t: &Track, scroller: Option<NodeId>) {
        let now = self.event_time(&t.pointer);
        let (vx, vy) = speed(&t.samples, t.sampled, now);
        let mut v = railed(along((-vx, -vy), t.allowed), t.rail);
        let mut scroller = scroller;
        match (scroller, t.origin) {
            // One that took the box to its end went on to what's around it: so does its fling.
            (Some(n), _) if !self.snaps(n) => {
                if v != (0.0, 0.0) {
                    (scroller, v) = self.scroller_from(Some(n), v);
                }
            }
            // A fling of the page's goes only the ways a scroll from where it started reaches the page.
            (None, Some(o)) => v = self.past_scrollers(o, v),
            _ => {}
        }
        let fast = v.0.hypot(v.1) >= FLING_START;
        // A scroll container that snaps glides to where the fling would have taken it snaps.
        if let Some(n) = scroller.filter(|&n| self.snaps(n)) {
            let at = self.media.scroll_offset(n);
            if fast {
                let end = (at.0 + v.0 * SNAP_THROW, at.1 + v.1 * SNAP_THROW);
                let flicked = v.0.hypot(v.1) >= SNAP_FLICK;
                let intent = if flicked {
                    SnapIntent::Onward
                } else {
                    SnapIntent::Nearest
                };
                self.glide_to_snap(n, at, end, intent, v);
            } else {
                self.come_to_rest(n);
            }
            return;
        }
        if !fast {
            return;
        }
        // Flicked on while it was still going, it goes faster.
        let (caught, at) = t.caught;
        if now - at <= BOOST_TIME && caught.0 * v.0 + caught.1 * v.1 > 0.0 {
            v = (v.0 + caught.0, v.1 + caught.1);
        }
        let over = v.0.hypot(v.1) / FLING_MAX;
        if over > 1.0 {
            v = (v.0 / over, v.1 / over);
        }
        if scroller.is_none() {
            self.input.pointers.untaken = 0.0;
        }
        self.input.pointers.flings.push(Fling { user, scroller, v });
    }

    /// Flings what's around `from` that can go that way, or the page, at `v` pixels a second.
    pub(super) fn fling(&mut self, user: User, from: Option<NodeId>, v: (f32, f32)) {
        let (scroller, v) = self.scroller_from(from, v);
        let fast = v.0.hypot(v.1);
        if fast < FLING_START {
            return;
        }
        let over = (fast / FLING_MAX).max(1.0);
        let v = (v.0 / over, v.1 / over);
        self.input.pointers.untaken = 0.0;
        self.input.pointers.flings.push(Fling { user, scroller, v });
    }

    /// Stops what `user` flung.
    pub(super) fn stop_flings(&mut self, user: User) {
        self.input.pointers.flings.retain(|f| f.user != user);
    }

    /// `user`'s pointer `p` left the page (or, `cancel`led, was taken away mid-press).
    pub(super) fn pointer_gone(&mut self, user: User, p: Pointer, cancel: bool) -> Response {
        let u = user.index();
        self.input.pointers.kept[u] = None;
        let Some(i) = self.find_track(user, &p) else {
            return Response::IGNORED;
        };
        let t = self.input.pointers.tracks[i].clone();
        if t.down && !cancel {
            // Dragged out of the window: still pressed, until it comes up.
            return Response::IGNORED;
        }
        self.input.pointers.tracks.remove(i);
        if t.down {
            self.cancel_press(user);
            self.leave_scrolling(&t);
        }
        if let Drag::Behavior(node) = t.drag {
            self.behavior_release(user, node);
        }
        if let Drag::Item(_) = t.drag {
            self.cancel_drag(user);
        }
        let others = self.input.pointers.tracks.iter().any(|o| o.user == user);
        if !others {
            self.input.pointers.latest[u] = None;
            self.users[u].pointer = None;
            self.set_hovered(user, None);
            self.mouse_near_bars(user, None, None, None);
        }
        Response::IGNORED
    }

    /// What touch `t`, taken away rather than lifted, was scrolling or held comes to rest on a snap position.
    fn leave_scrolling(&mut self, t: &Track) {
        let scrolling = match t.drag {
            Drag::Scroll(n) => n,
            _ => None,
        };
        for n in [t.held, scrolling].into_iter().flatten() {
            self.come_to_rest(n);
        }
    }

    /// Lets go of every press and drag of `user`'s pointers, unclicked, and stops their flings.
    pub(super) fn release_pointers(&mut self, user: User) {
        self.cancel_press(user);
        let held: Vec<NodeId> = self
            .input
            .pointers
            .tracks
            .iter()
            .filter_map(|t| match t.drag {
                Drag::Behavior(n) if t.user == user && t.down => Some(n),
                _ => None,
            })
            .collect();
        for n in held {
            self.behavior_release(user, n);
        }
        let touches = self.input.pointers.tracks.iter();
        let touches: Vec<Track> = touches.filter(|t| t.user == user && t.down).cloned().collect();
        for t in &touches {
            self.leave_scrolling(t);
        }
        let p = &mut self.input.pointers;
        p.tracks
            .retain(|t| t.user != user || t.pointer.kind != PointerKind::Touch);
        for t in p.tracks.iter_mut().filter(|t| t.user == user) {
            t.down = false;
            t.on_page = 0;
            t.drag = Drag::None;
            t.list = None;
            t.list_started = false;
            t.list_scroll = 0.0;
        }
        p.flings.retain(|f| f.user != user);
    }

    /// Presses `user`'s primary button where their pointer is (`down`), or lets it go: down presses
    /// (`:active`) what's hovered and focuses what it lands on; up activates what it went down on, if it's let
    /// go over it.
    fn press(&mut self, user: User, down: bool) -> Response {
        let hovered = self.hovered(user);
        self.turn_button(user, down, hovered);
        let u = &mut self.users[user.index()];
        let at = u.pointer;
        if down {
            u.press_target = hovered;
            self.set_pressed(user, hovered);
            let was = self.focused(user);
            let focused = at.and_then(|(x, y)| {
                let hit = self.under(user, x, y);
                self.focus_from(user, hit, x, y)
            });
            let outcome = match focused {
                Some(n) if focused != was => KeyOutcome::Focused(n),
                _ => KeyOutcome::Ignored,
            };
            return Response {
                taken: focused.is_some() || self.on_element(hovered),
                outcome,
                ..Response::IGNORED
            };
        }
        let target = u.press_target.take();
        self.set_pressed(user, None);
        // A click: let go over what it went down on.
        match target.filter(|&n| Some(n) == hovered) {
            Some(n) => {
                let outcome = self.activate(user, n);
                Response {
                    taken: outcome != KeyOutcome::Ignored || self.on_element(Some(n)),
                    outcome,
                    ..Response::IGNORED
                }
            }
            None => Response::IGNORED,
        }
    }

    /// What a touch landing on `node` may do: its `touch-action`, narrowed by its ancestors' up to the nearest
    /// scroll container.
    fn touch_action_of(&self, node: Option<NodeId>) -> TouchAction {
        let Some((frame, _)) = self.current.as_ref() else {
            return TouchAction::AUTO;
        };
        let mut allowed = TouchAction::AUTO;
        let mut at = node;
        while let Some(n) = at {
            if let Some(s) = frame.styles.get(n) {
                allowed = allowed.and(s.touch_action);
            }
            if self.scroll_range(n).is_some() {
                break;
            }
            at = self.tree.node(n).parent();
        }
        allowed
    }

    /// What a touch at a point may do: see [`Document::touch_action_of`].
    pub(super) fn touch_action_at(&self, x: f32, y: f32) -> TouchAction {
        self.touch_action_of(self.hit_test(x, y))
    }

    pub(super) fn cancel_pointer_lists(&mut self, user: User) -> bool {
        let mut cancelled = false;
        for t in self
            .input
            .pointers
            .tracks
            .iter_mut()
            .filter(|t| t.user == user && t.list.is_some())
        {
            t.list = None;
            t.list_started = false;
            t.list_scroll = 0.0;
            t.drag = Drag::Done;
            cancelled = true;
        }
        if cancelled {
            self.cancel_press(user);
        }
        cancelled
    }

    fn move_pointer_list(&mut self, i: usize) -> Response {
        let t = self.input.pointers.tracks[i].clone();
        let Some(drag) = t.list else {
            return Response::over(true);
        };
        self.input.pointers.tracks[i].list_started = true;
        match self.move_list_drag(t.user, &drag, t.pointer.x, t.pointer.y) {
            Some((outcome, speed)) => {
                self.input.pointers.tracks[i].list_scroll = speed;
                Response::taken(outcome)
            }
            None => {
                let track = &mut self.input.pointers.tracks[i];
                track.list = None;
                track.list_scroll = 0.0;
                track.drag = Drag::Done;
                self.cancel_press(t.user);
                Response::over(true)
            }
        }
    }

    /// Edge autoscroll sleeps whenever the pointer is inside or the list reaches its limit.
    /// Clock-driven selection edits use the same event stream as pointer-driven edits.
    pub(super) fn advance_list_drags(&mut self, dt: f32) {
        for i in 0..self.input.pointers.tracks.len() {
            let t = self.input.pointers.tracks[i].clone();
            if !t.down || t.list_scroll == 0.0 {
                continue;
            }
            let Some(drag) = t.list else { continue };
            // Revalidate before scrolling; content may have changed since the last pointer event.
            let valid = self.move_pointer_list(i);
            if self.input.pointers.tracks[i].list.is_none() {
                continue;
            }
            self.scroll_list_drag(&drag, t.list_scroll * dt.min(0.1));
            let response = self.move_pointer_list(i);
            if matches!(valid.outcome, KeyOutcome::Edited(_)) || matches!(response.outcome, KeyOutcome::Edited(_)) {
                self.emit_event(crate::document::Event::new(
                    t.user,
                    drag.node,
                    crate::document::EventKind::Edited,
                ));
            }
        }
    }

    /// The host's view of the page couldn't scroll by `rest`, `(x, y)` of what [`Document::take_unscrolled`] gave: the
    /// page is at its end that way, or there's no more of it than shows. Flings of the page stop along each axis with
    /// some left. Without this one runs until it's slow, scrolling nothing, and a touch meanwhile only catches it: a
    /// button tapped then isn't clicked.
    pub fn page_stopped(&mut self, rest: (f32, f32)) {
        let stopped = |v: f32, rest: f32| if v * rest > 0.0 { 0.0 } else { v };
        self.input.pointers.flings.retain_mut(|f| {
            if f.scroller.is_none() {
                f.v = (stopped(f.v.0, rest.0), stopped(f.v.1, rest.1));
            }
            f.v.0.hypot(f.v.1) >= FLING_STOP
        });
    }

    /// Glides the flings on by `dt` seconds, slowing; each stops when it's slow or its scroll container can go
    /// no further. The page's is the host's to scroll by, and stops when the host says it can't
    /// ([`Document::page_stopped`]) or doesn't take it at all ([`PAGE_WAIT`]).
    pub(super) fn advance_flings(&mut self, dt: f32) {
        let pointers = &mut self.input.pointers;
        if pointers.untaken >= PAGE_WAIT {
            pointers.flings.retain(|f| f.scroller.is_some());
        }
        if pointers.flings.iter().any(|f| f.scroller.is_none()) {
            pointers.untaken += dt;
        }
        let decay = (-dt / FLING_TAU).exp();
        let mut k = 0;
        while k < self.input.pointers.flings.len() {
            let f = self.input.pointers.flings[k];
            let gone = FLING_TAU * (1.0 - decay);
            let delta = (f.v.0 * gone, f.v.1 * gone);
            let rest = match f.scroller {
                Some(n) => self.scroll_taking(n, delta, true),
                None => {
                    let page = &mut self.input.pointers.unscrolled;
                    page.0 += delta.0;
                    page.1 += delta.1;
                    (0.0, 0.0)
                }
            };
            // An axis it can go no further along stops; the other goes on (a finger never swipes quite straight).
            let slowed = |v: f32, rest: f32| if rest == 0.0 { v * decay } else { 0.0 };
            let v = (slowed(f.v.0, rest.0), slowed(f.v.1, rest.1));
            if v.0.hypot(v.1) < FLING_STOP {
                self.input.pointers.flings.remove(k);
            } else {
                self.input.pointers.flings[k].v = v;
                k += 1;
            }
        }
    }

    /// `user`'s pointer's last state, as the host sent it: where it is, how hard it presses, how it's tilted.
    /// For a drawing surface, or anything else that wants more than hover and clicks.
    pub fn pointer(&self, user: User) -> Option<Pointer> {
        self.input.pointers.latest[user.index()]
    }

    /// Every pointer of `user`'s the document knows of (hovering, or pressed: each touch that's down), with
    /// whether it's pressed.
    pub fn pointers(&self, user: User) -> impl Iterator<Item = (Pointer, bool)> + '_ {
        self.input
            .pointers
            .tracks
            .iter()
            .filter(move |t| t.user == user)
            .map(|t| (t.pointer, t.down))
    }
}
