//! The event log: what input did to the page's elements, kept as a list for callers that read it once a frame
//! (an immediate-mode layer, a widget toolkit, a host's own code) instead of acting on each [`crate::document::Response`]
//! as it comes.
//!
//! It's kept from the start, and [`Document::set_event_log`] turns it off for a page nobody reads it on. Each
//! [`Document::input`] adds what it did, and [`Document::events`] lists what was added since the last [`Document::update`]; each
//! update adds where keyframes and transitions got to, in [`Document::animation_events`] and
//! [`Document::transition_events`], until the
//! next. Nothing takes them: every front end on the page reads the same frame's events, and each update starts
//! the next frame's.

use crate::Change;
use std::sync::Arc;

use crate::dom::NodeId;

use crate::paint::view3d::scene::SceneNode;

use crate::document::{Document, KeyOutcome, Modifiers, Response, SceneEvent, User};

/// Something one user's input did to an element: see [`Document::events`]. [`Event::new`] makes one, for an
/// app that tells its handlers (`Ui::dispatch`) of something that wasn't input. A later release may give it more
/// fields.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Event {
    /// Whose input it was.
    pub user: User,
    /// The element it happened to. For a press, a drag and a release, it's the deepest element under the
    /// pointer when it went down, and the caller looks up from it for what it cares about.
    pub node: NodeId,
    pub kind: EventKind,
    /// The modifier keys the user held when it happened, as [`Document::modifiers`] says: for a click that a held
    /// Ctrl or Shift changes, read after the keys may have come up. [`Modifiers::NONE`] in one made with
    /// [`Event::new`], until you set it.
    pub mods: Modifiers,
}

impl Event {
    /// What `user` did to `node`, as an app that takes input of its own tells it.
    ///
    /// ```
    /// use ruin::{Document, Event, EventKind, User};
    /// let doc = Document::from_html("shop.html", "<body><button id=buy>Buy</button></body>");
    /// let buy = doc.element_by_id("buy").unwrap();
    /// let event = Event::new(User::FIRST, buy, EventKind::Activated);
    /// assert_eq!((event.node, event.kind), (buy, EventKind::Activated));
    /// ```
    pub fn new(user: User, node: NodeId, kind: EventKind) -> Event {
        Event {
            user,
            node,
            kind,
            mods: Modifiers::NONE,
        }
    }
}

/// What an [`Event`] was.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum EventKind {
    /// A button or link was activated, by a click, a key or a gamepad: [`KeyOutcome::Activated`].
    Activated,
    /// A text field's or slider's value changed, or a checkbox or radio button was checked or unchecked:
    /// [`KeyOutcome::Edited`].
    Edited,
    /// Enter in a text field: [`KeyOutcome::Submitted`].
    Submitted,
    /// The user's focus moved to the element: [`KeyOutcome::Focused`]. A press or a tap that does more than that is
    /// told of by what it did, [`EventKind::Edited`] for a slider or [`EventKind::Activated`] for a button.
    Focused,
    /// The user's primary button (or a touch) went down on the element, at this point on the page, in the page
    /// pixels input comes in. [`Document::point_in`] and [`Document::fraction_in`] say where it is in an
    /// element's own box, wherever that's drawn.
    Press { x: f32, y: f32 },
    /// A touch went down beside the element, at this point on the page, on nothing that takes taps, and its
    /// contact covered the element, so it presses it: see [`Document::set_touch_adjustment`]. The
    /// [`EventKind::Press`] that follows has the point in the element it was moved to.
    TouchAdjusted { x: f32, y: f32 },
    /// The pointer moved, with the button still down on what it pressed, to this point on the page, as
    /// [`EventKind::Press`] has it.
    Drag { x: f32, y: f32 },
    /// The press ended: let go, cancelled, or taken over by a scroll or a gesture. Whether it was a click is
    /// [`EventKind::Clicked`]'s to say.
    Release,
    /// The user's primary button (or a tap) went down and was let go on the element, at this point on the page, as
    /// [`EventKind::Press`] has it: on anything, not only what does something by itself. `count` is 2 for the second of a
    /// double click, 3 for a third, and starts again after that. What's in a disabled button or field isn't clicked. A
    /// button's [`EventKind::Activated`] follows, which a key or a gamepad gives it as well, so a button listens for that
    /// one.
    Clicked { x: f32, y: f32, count: u8 },
    /// The element, `draggable`, started being dragged: [`Document::drag`] has what it carries, which
    /// [`Document::set_drag_data`] can still change.
    DragStart,
    /// A drag came over this drop target, which takes it: dropped now, it would land here.
    DragEnter,
    /// A drag left this drop target, or ended without landing on it.
    DragLeave,
    /// A drag was dropped on this drop target, at this point on the page: [`Document::dropped`] has what it
    /// carried.
    Drop { x: f32, y: f32 },
    /// The element's drag ended, dropped on a target or not (let go over nothing that takes it, or Escape).
    DragEnd { dropped: bool },
    /// A navigation key went down while the element had the user's focus, or a gamepad's button or stick that does
    /// what one does (a direction, East for Escape), whatever the key then did: a widget
    /// that moves through its own items (a tree, a menu, a list) acts on it. Inside an element with
    /// `navkeys="app"`, the arrow, Home/End and PageUp/PageDown keys do nothing else. [`Event::mods`] has the modifier
    /// keys held.
    Key { key: crate::document::Key, shift: bool },
    /// A key of the keyboard went down or came up, whichever it is, as [`crate::document::KeyEvent`] has it: on the element
    /// with the user's focus, or the body when nothing has. For shortcuts, and for a game that's played with letters. It
    /// comes before whatever the key does, and says nothing of what's typed in a field, which
    /// [`EventKind::Edited`] does. `nav` is what it does if it's one of Ruin's navigation keys: with something
    /// focused, [`EventKind::Key`] follows as it goes down. A host that sends [`crate::document::Input::Nav`], and a
    /// gamepad, give that one alone.
    Keyboard {
        key: Arc<str>,
        code: Arc<str>,
        down: bool,
        repeat: bool,
        nav: Option<crate::document::Key>,
    },
    /// Committed text for a focused custom control inside `navkeys="app"`. Native fields and
    /// selects take text first; composition preedit is not logged here. The owned text can outlive
    /// the frame. `time` is the document clock at input, for buffered type-ahead timeouts.
    Text { text: Arc<str>, time: f64 },
    /// A context menu was requested for the element. Pointer requests use the hit point;
    /// keyboard requests use the focused element's drawn bottom-left corner, clamped to the viewport.
    /// `keyboard` lets a front end retain keyboard focus instead of enabling pointer hover.
    ContextMenu { x: f32, y: f32, keyboard: bool },
    /// The mouse wheel turned (or a touchpad scrolled) over the element, at this point on the page, and nothing
    /// under the pointer scrolled by what's left of it, `dx` and `dy` in page pixels as [`crate::document::Input::Wheel`] has
    /// them (down and right positive): what a map zooms by, or a 3D view's camera moves by. What a scroll container
    /// took isn't here; a page that wants all of it has no scroller under the pointer.
    Wheel { x: f32, y: f32, dx: f32, dy: f32 },
    /// Two fingers moved on the page, or on a touchpad, over the element: how far they panned, spread and turned
    /// since the last of these, about where they are ([`crate::document::Gesture`]). A map zooms and turns by it.
    /// The pan is what nothing under them scrolled, all of it where `touch-action` keeps the page from scrolling.
    /// The first moves nothing: it's logged as the second finger goes down, before the [`EventKind::Release`] that
    /// ends the first finger's press, which a page that waits for a release would take for a tap.
    Gesture(crate::document::Gesture),
    /// A pointer event on 3D view's scene node `node`: the event's element is the view ([`SceneEvent`]).
    Scene { node: SceneNode, event: SceneEvent },
    /// An arrow key, the d-pad or the stick found nowhere to go `toward` from the focused element, which now
    /// matches `:nav-blocked` ([`KeyOutcome::Blocked`]). Logged once for each hit: a held key's or d-pad's
    /// repeats against the same wall log none.
    NavBlocked { toward: crate::document::Key },
    /// A dialog or popover opened or closed: by [`Document::show_modal`] and its kin, a button that names it, Escape
    /// or a press outside. Of a button that did it, this comes before its [`EventKind::Activated`].
    Toggle { open: bool },
    /// A dialog is closing because the user pressed Escape, or outside it, or activated a button with
    /// `command="request-close"`: not by its own choice of buttons. [`EventKind::Close`] follows.
    Cancel,
    /// A dialog closed: [`Document::dialog_return_value`] has what with.
    Close,
    /// An event the app's own code raised on the element with [`Document::emit`]: what a custom control did
    /// (`knob-change`), named with a hyphen as custom elements are, so it never takes the name of one of the
    /// events above. `detail` is whatever it carries, as text (a number, some JSON), or empty.
    Custom { name: Arc<str>, detail: Arc<str> },
}

/// Where a keyframe animation got to: see [`Document::animation_events`]. As CSS's `animationstart`,
/// `animationiteration`, `animationend` and `animationcancel`.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationEvent {
    /// The element it animates, or the originating element of an animated pseudo-element.
    pub node: NodeId,
    /// `::before` or `::after`, or `None` when the element itself animates.
    pub pseudo: crate::style::selector::PseudoElement,
    /// Its `@keyframes` rule's name.
    pub name: Arc<str>,
    pub kind: AnimationEventKind,
    /// Seconds of it played then, not counting its delay (CSS's `elapsedTime`): 0 as it starts (or how far in a
    /// negative delay starts it), where the iteration starting starts, its whole length as it ends, and where it
    /// was as it's cancelled.
    pub elapsed: f32,
}

/// What an [`AnimationEvent`] was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AnimationEventKind {
    /// Its delay is over and it's playing (or it was applied partway, with a negative delay).
    Start,
    /// Another of its iterations began. One is reported for an update however many began since the last.
    Iteration,
    /// It played to its end (held there or not, by `animation-fill-mode`).
    End,
    /// It stopped before its end: the element's style no longer names it, or names another for each property.
    Cancel,
}

/// A retained property's transition lifecycle, reported after a live update.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitionEvent {
    /// The element, or the authored owner of a generated pseudo-element; may be stale after removal.
    pub node: NodeId,
    pub pseudo: crate::style::selector::PseudoElement,
    /// Retained property name, or a registered effect parameter's custom property name.
    /// Border colors and corner radii report their independently animated physical longhand names.
    pub property: Arc<str>,
    pub kind: TransitionEventKind,
    /// Active seconds excluding delay; includes the initial offset of a negative delay.
    pub elapsed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TransitionEventKind {
    Run,
    Start,
    End,
    Cancel,
}

/// Where a reader of [`Document::events`] got to, so that one that runs more than once a frame (an
/// immediate-mode frame drawn twice, a toolkit updated after each handler) reads each event once. Plain data:
/// any front end keeps one, on any thread its document goes to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventCursor {
    frame: u64,
    read: usize,
    started: bool,
}

impl EventCursor {
    /// The events logged since this cursor last read: this frame's, or those of it added since.
    pub fn read<'d>(&mut self, doc: &'d Document) -> &'d [Event] {
        let all = &doc.events.events;
        let from = if self.started && self.frame == doc.events.frame {
            self.read.min(all.len())
        } else {
            0
        };
        *self = EventCursor {
            frame: doc.events.frame,
            read: all.len(),
            started: true,
        };
        &all[from..]
    }

    /// Whether `doc` has updated since this cursor last read: a new frame, with its own
    /// [`Document::animation_events`].
    pub fn new_frame(&self, doc: &Document) -> bool {
        !self.started || self.frame != doc.events.frame
    }
}

/// The log, and whether it's kept.
#[derive(Debug, Default)]
pub(crate) struct EventLog {
    pub on: bool,
    pub events: Vec<Event>,
    /// Which frame's events these are: one more at each update.
    pub frame: u64,
    /// While a held direction repeats (in [`Document::set_time`], not an input): what it logs is the next
    /// frame's, kept in `carried` until the update starts it.
    pub carry: bool,
    pub carried: Vec<Event>,
    pub transitions: crate::document::transition_events::Reporter,
    pub transition_events: Vec<TransitionEvent>,
    #[cfg(feature = "event-trace")]
    pub traces: Vec<crate::document::event_trace::Observer>,
}

impl EventLog {
    #[inline]
    pub(crate) fn enabled(&self) -> bool {
        #[cfg(feature = "event-trace")]
        if self.tracing() {
            return true;
        }
        self.on
    }
}

impl Document {
    /// Turns the event log off, or on again. It's on from the start: each [`Document::input`] records what it did to the
    /// page's elements, for [`Document::events`]. Turning it off drops what's logged, for every front end on the page,
    /// so turn it off only on one that none reads. (While it's on, an animation that shows nothing, as when an
    /// `!important` style hides all it changes, still counts for [`Document::is_animating`], as it has events to come.)
    /// Optional development event observers are
    /// independent: this setting neither starts nor stops their histories.
    pub fn set_event_log(&mut self, on: bool) -> Change {
        if on != self.events.on {
            self.animating.events.clear();
            self.early.told = 0;
            self.events.transition_events.clear();
            if on {
                self.events.transitions.reset(&self.media, &self.tree);
            } else {
                self.events.transitions.clear();
            }
        }
        let change = Change::set(&mut self.events.on, on);
        if !on {
            self.events.events.clear();
            self.events.carried.clear();
        }
        if on {
            self.animating.start_reports(&self.media, &self.tree);
        } else {
            self.animating.stop_reports();
        }
        change
    }

    /// What input did to the page's elements since the last [`Document::update`], oldest first: this frame's
    /// events, the same for every reader. Read them between the input and the update (as the app's frame runs);
    /// the update starts the next frame's list. A reader that runs more than once a frame reads with an
    /// [`EventCursor`]. Empty while [`Document::set_event_log`] has the log off.
    ///
    /// An event's node may have been removed since: its id is then stale, and the tree doesn't find it.
    pub fn events(&self) -> &[Event] {
        &self.events.events
    }

    /// Where the page's keyframe animations got to in the last [`Document::update`], oldest first, until the
    /// next. Each update works out what passed since the one before, so events are as timely as the updates.
    /// Empty while [`Document::set_event_log`] has the log off; animations already playing when it's turned on again are
    /// reported from where they are, with no [`AnimationEventKind::Start`].
    ///
    /// Elements removed from the page since report nothing, and neither do the user agent's own animations (the
    /// caret's blink).
    pub fn animation_events(&self) -> &[AnimationEvent] {
        if self.events.on { &self.animating.events } else { &[] }
    }

    /// Transition notifications from the last live update, available to every reader until the next.
    /// Empty while `set_event_log` has the log off; turning it on again starts at the current state without replaying
    /// earlier events.
    /// Removed targets retain their stale node IDs; removed pseudo-elements identify their authored owner.
    /// These are frame notifications, not DOM dispatch/bubbling or a Web Animations API.
    pub fn transition_events(&self) -> &[TransitionEvent] {
        &self.events.transition_events
    }

    /// Starts a frame's lists: what the last frame's readers had is let go of.
    pub(crate) fn next_frame_events(&mut self) {
        self.note_places();
        #[cfg(feature = "event-trace")]
        {
            self.events.traces.retain(|trace| trace.strong_count() != 0);
            self.animating.observers.retain(|trace| trace.strong_count() != 0);
        }
        self.events.frame += 1;
        self.events.events.clear();
        self.events.events.append(&mut self.events.carried);
        self.next_motion_events();
        self.events.transition_events.clear();
    }

    /// Lets go of animation events on elements no longer in the tree. (Input's events stay, for cursors' counts.)
    pub(crate) fn forget_events(&mut self) {
        let (tree, told) = (&self.tree, &mut self.early.told);
        let before = (self.animating.events.iter().take(*told)).filter(|e| tree.get(e.node).is_some());
        *told = before.count();
        self.animating.events.retain(|e| tree.get(e.node).is_some());
    }

    /// Raises event `name` on element `node` for `user`, carrying `detail`: a custom control's own event
    /// (`knob-change`), logged with input's as an [`EventKind::Custom`], so every reader sees it, and the
    /// widgets' handlers take it as it bubbles up from `node` (`ui!` writes `on:knob-change`). Returns whether
    /// it was logged: not when the event log is off, `node` isn't an element in the page, or `name` has no
    /// hyphen in it (or a space).
    ///
    /// ```
    /// use ruin::{Document, EventKind, User};
    ///
    /// let mut doc = Document::from_html("knob.html", "<body><my-knob id=k></my-knob></body>");
    /// let knob = doc.element_by_id("k").unwrap();
    /// assert!(doc.emit(User::FIRST, knob, "knob-change", "0.75"));
    /// let EventKind::Custom { name, detail } = &doc.events()[0].kind else { unreachable!() };
    /// assert_eq!((&**name, &**detail), ("knob-change", "0.75"));
    /// ```
    pub fn emit(&mut self, user: User, node: NodeId, name: &str, detail: &str) -> bool {
        let element = self.tree.element(node).is_some();
        if !self.events.enabled() || !element || !name.contains('-') || name.contains(char::is_whitespace) {
            return false;
        }
        self.emit_event(Event::new(
            user,
            node,
            EventKind::Custom {
                name: name.into(),
                detail: detail.into(),
            },
        ));
        true
    }

    /// Fan out without turning a development observer into an application log reader.
    pub(crate) fn emit_event(&mut self, mut event: Event) {
        event.mods = self.modifiers(event.user);
        // A host that sends only `Input::Nav` says nothing else of Shift.
        event.mods.shift |= matches!(event.kind, EventKind::Key { shift: true, .. });
        #[cfg(feature = "event-trace")]
        self.trace_input_event(&event);
        let scene = if self.scenes.is_empty() {
            Vec::new()
        } else {
            self.scene_input(&event)
        };
        if self.events.on {
            let list = if self.events.carry {
                &mut self.events.carried
            } else {
                &mut self.events.events
            };
            list.push(event);
            list.extend(scene);
        }
    }

    /// Logs what an input of `user`'s did: `pressed` is what their press was on before it (and `moved`, whether it
    /// was a pointer move), `adjusted` the element a touch was moved onto and where it really was, and `r` what it
    /// returned.
    pub(crate) fn log_input(
        &mut self,
        user: User,
        pressed: Option<NodeId>,
        moved: bool,
        adjusted: Option<(NodeId, (f32, f32))>,
        r: &Response,
    ) {
        let clicked = self.take_clicked();
        let u = &self.users[user.index()];
        let now = u.press_target;
        let (x, y) = u.pointer.unwrap_or_default();
        let button_down = u.button_down;
        let mut push = |node, kind| self.emit_event(Event::new(user, node, kind));
        if let Some(n) = pressed
            && now != pressed
        {
            push(n, EventKind::Release);
        }
        if let Some((n, (x, y), count)) = clicked {
            push(n, EventKind::Clicked { x, y, count });
        }
        if let Some((n, (x, y))) = adjusted {
            push(n, EventKind::TouchAdjusted { x, y });
        }
        match now {
            Some(n) if now != pressed => push(n, EventKind::Press { x, y }),
            Some(n) if moved && button_down => push(n, EventKind::Drag { x, y }),
            _ => {}
        }
        let (node, kind) = match r.outcome {
            KeyOutcome::Activated(n) => (n, EventKind::Activated),
            KeyOutcome::Edited(n) => (n, EventKind::Edited),
            KeyOutcome::Submitted(n) => (n, EventKind::Submitted),
            KeyOutcome::Focused(n) => (n, EventKind::Focused),
            _ => return,
        };
        push(node, kind);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Submit;
    use crate::document::{Button, Input, Pointer, Viewport};

    fn viewport() -> Viewport {
        Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        }
    }

    const PAGE: &str = "<html><head><style>body { margin: 0 } button { display: block; width: 100px; \
        height: 40px } .track { width: 200px; height: 20px }</style></head><body><button id=b>Go</button>\
        <div class=track id=t><div id=k style='width: 10px; height: 20px'></div></div>\
        <input id=f></body></html>";

    fn doc() -> Document {
        let mut doc = Document::from_html("events.html", PAGE);
        doc.update(viewport());
        doc
    }

    fn id(doc: &Document, id: &str) -> NodeId {
        doc.element_by_id(id).unwrap()
    }

    fn drain(doc: &mut Document) -> Vec<Event> {
        let out = doc.events().to_vec();
        doc.update(viewport());
        out
    }

    fn down(doc: &mut Document, x: f32, y: f32) {
        doc.input(
            User::FIRST,
            Input::PointerDown {
                pointer: Pointer::mouse(x, y),
                button: Button::Primary,
            },
        );
    }

    fn up(doc: &mut Document, x: f32, y: f32) {
        doc.input(
            User::FIRST,
            Input::PointerUp {
                pointer: Pointer::mouse(x, y),
                button: Button::Primary,
            },
        );
    }

    fn kinds(events: &[Event]) -> Vec<(NodeId, EventKind)> {
        events.iter().map(|e| (e.node, e.kind.clone())).collect()
    }

    #[test]
    fn kept_from_the_start_until_turned_off() {
        let mut doc = doc();
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 10.0);
        let b = id(&doc, "b");
        assert!(drain(&mut doc).contains(&Event::new(User::FIRST, b, EventKind::Activated)));
        assert_eq!(doc.set_event_log(true), Change::Unchanged);
        assert_eq!(doc.set_event_log(false), Change::Changed);
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 10.0);
        assert!(drain(&mut doc).is_empty());
    }

    #[test]
    fn a_click_is_press_release_activate() {
        let mut doc = doc();
        doc.set_event_log(true);
        let b = id(&doc, "b");
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(10.0, 10.0)));
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 10.0);
        let b_text = doc.tree().node(b).first_child().unwrap();
        let events = drain(&mut doc);
        // The press lands on the deepest node under the pointer that's an element: the button.
        let pressed = events[0].node;
        assert!(pressed == b || pressed == b_text, "{events:?}");
        assert_eq!(
            kinds(&events),
            vec![
                (pressed, EventKind::Press { x: 10.0, y: 10.0 }),
                (b, EventKind::Focused),
                (pressed, EventKind::Release),
                (pressed, clicked(10.0, 10.0, 1)),
                (b, EventKind::Activated),
            ]
        );
        assert!(drain(&mut doc).is_empty(), "the update started the next frame's");
    }

    fn clicked(x: f32, y: f32, count: u8) -> EventKind {
        EventKind::Clicked { x, y, count }
    }

    fn clicks(events: &[Event]) -> Vec<(NodeId, EventKind)> {
        let clicks = events.iter().filter(|e| matches!(e.kind, EventKind::Clicked { .. }));
        clicks.map(|e| (e.node, e.kind.clone())).collect()
    }

    #[test]
    fn anything_can_be_clicked_and_clicks_in_a_row_are_counted() {
        let mut doc = doc();
        let t = id(&doc, "t");
        let mut click = |time: f64, x: f32| {
            doc.set_time(time);
            down(&mut doc, x, 50.0);
            up(&mut doc, x, 50.0);
            clicks(&drain(&mut doc))
        };
        assert_eq!(click(1.0, 100.0), [(t, clicked(100.0, 50.0, 1))]);
        assert_eq!(click(1.1, 101.0), [(t, clicked(101.0, 50.0, 2))]);
        assert_eq!(click(1.2, 101.0), [(t, clicked(101.0, 50.0, 3))]);
        assert_eq!(click(1.3, 101.0), [(t, clicked(101.0, 50.0, 1))]);
        assert_eq!(
            click(1.4, 180.0),
            [(t, clicked(180.0, 50.0, 1))],
            "too far from the last one"
        );
        assert_eq!(
            click(5.0, 180.0),
            [(t, clicked(180.0, 50.0, 1))],
            "too long after the last one"
        );
    }

    #[test]
    fn a_double_click_that_selects_a_word_is_told_and_text_dragged_over_is_not() {
        let mut doc = Document::from_html(
            "text.html",
            "<body style='margin: 0'><p id=p style='margin: 0'>Some words</p></body>",
        );
        doc.update(viewport());
        let p = id(&doc, "p");
        let mut press = |from: f32, to: f32| {
            down(&mut doc, from, 8.0);
            doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(to, 8.0)));
            up(&mut doc, to, 8.0);
            let told = clicks(&drain(&mut doc));
            (told, doc.page_selection(User::FIRST))
        };
        assert_eq!(press(12.0, 12.0).0, [(p, clicked(12.0, 8.0, 1))]);
        let (told, text) = press(12.0, 12.0);
        assert_eq!(told, [(p, clicked(12.0, 8.0, 2))]);
        assert_eq!(text.as_deref(), Some("Some"));
        // Dragged on from there, it takes whole words.
        press(12.0, 12.0);
        press(12.0, 12.0);
        let (told, text) = press(12.0, 60.0);
        assert!(told.is_empty(), "{told:?}");
        assert_eq!(text.as_deref(), Some("Some words"));
        let (told, text) = press(60.0, 2.0);
        assert!(told.is_empty() && text.is_some(), "{told:?} {text:?}");
    }

    #[test]
    fn a_press_let_go_elsewhere_clicks_what_is_around_both() {
        let mut doc = Document::from_html(
            "parts.html",
            "<style>body { margin: 0 } button { display: block; padding: 0; border: 0 } i, b { display: block; width: 100px; \
             height: 20px }</style><body><button id=go><i id=picture></i><b id=label></b></button><button id=other><i></i></button></body>",
        );
        doc.update(viewport());
        let (go, picture) = (id(&doc, "go"), id(&doc, "picture"));
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 30.0);
        let events = drain(&mut doc);
        assert_eq!(clicks(&events), [(go, clicked(10.0, 30.0, 1))]);
        assert!(events.contains(&Event::new(User::FIRST, go, EventKind::Activated)));
        // Over another button, that's the body, and neither does anything.
        doc.set_time(5.0);
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 50.0);
        let events = drain(&mut doc);
        assert_eq!(clicks(&events), [(doc.body().unwrap(), clicked(10.0, 50.0, 1))]);
        assert!(!events.iter().any(|e| e.kind == EventKind::Activated));
        // What was pressed has left the page.
        down(&mut doc, 10.0, 10.0);
        doc.remove(picture).unwrap();
        doc.update(viewport());
        up(&mut doc, 10.0, 10.0);
        assert!(clicks(&drain(&mut doc)).is_empty());
    }

    #[test]
    fn nothing_in_a_disabled_control_is_clicked() {
        let mut doc = doc();
        let b = id(&doc, "b");
        doc.set_attr(b, "disabled", Some(""));
        doc.update(viewport());
        down(&mut doc, 10.0, 10.0);
        up(&mut doc, 10.0, 10.0);
        assert!(clicks(&drain(&mut doc)).is_empty());
    }

    #[test]
    fn a_tap_is_a_click_and_a_finger_that_goes_on_is_not() {
        let mut doc = doc();
        let (t, f) = (id(&doc, "t"), id(&doc, "f"));
        // A finger near a field or a button is taken to mean it.
        doc.set_attr(f, "hidden", Some(""));
        doc.update(viewport());
        let mut touch = |time: f64, from: (f32, f32), to: (f32, f32)| {
            doc.set_time(time);
            let (pointer, button) = (Pointer::touch(1, from.0, from.1), Button::Primary);
            doc.input(User::FIRST, Input::PointerDown { pointer, button });
            let pointer = Pointer::touch(1, to.0, to.1);
            doc.input(User::FIRST, Input::PointerMove(pointer));
            doc.input(User::FIRST, Input::PointerUp { pointer, button });
            clicks(&drain(&mut doc))
        };
        assert_eq!(touch(1.0, (180.0, 50.0), (180.0, 50.0)), [(t, clicked(180.0, 50.0, 1))]);
        assert_eq!(touch(1.2, (186.0, 50.0), (186.0, 50.0)), [(t, clicked(186.0, 50.0, 2))]);
        assert!(touch(3.0, (180.0, 50.0), (180.0, 250.0)).is_empty());
    }

    #[test]
    fn every_key_is_told_with_and_without_a_focus() {
        use crate::document::{Key, KeyEvent};
        let mut doc = doc();
        let (body, f) = (doc.body().unwrap(), id(&doc, "f"));
        let told = |key: &str, code: &str, down, repeat, nav| EventKind::Keyboard {
            key: key.into(),
            code: code.into(),
            down,
            repeat,
            nav,
        };
        let w = KeyEvent::down("w", "KeyW");
        doc.input(User::FIRST, Input::Key(w));
        doc.input(User::FIRST, Input::Key(KeyEvent { repeat: true, ..w }));
        doc.input(User::FIRST, Input::Key(KeyEvent { down: false, ..w }));
        let all = [(true, false), (true, true), (false, false)];
        let all = all.map(|(down, repeat)| (body, told("w", "KeyW", down, repeat, None)));
        assert_eq!(kinds(&drain(&mut doc)), all);

        // In a field it's told before what it does there, and what it's called comes with it.
        doc.focus(User::FIRST, Some(f), crate::document::FocusFrom::Script);
        doc.input(User::FIRST, Input::Key(KeyEvent::down("Enter", "Enter")));
        let events = kinds(&drain(&mut doc));
        assert_eq!(events[0], (f, told("Enter", "Enter", true, false, Some(Key::Enter))));
        assert_eq!(events.last(), Some(&(f, EventKind::Submitted)));
    }

    #[test]
    fn a_drag_follows_the_pointer_off_what_it_pressed() {
        let mut doc = doc();
        doc.set_event_log(true);
        let k = id(&doc, "k");
        down(&mut doc, 5.0, 50.0);
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(150.0, 52.0)));
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(300.0, 200.0)));
        up(&mut doc, 300.0, 200.0);
        assert_eq!(
            kinds(&drain(&mut doc)),
            vec![
                (k, EventKind::Press { x: 5.0, y: 50.0 }),
                (k, EventKind::Drag { x: 150.0, y: 52.0 }),
                (k, EventKind::Drag { x: 300.0, y: 200.0 }),
                (k, EventKind::Release),
            ]
        );
    }

    #[test]
    fn typing_is_edited() {
        let mut doc = doc();
        doc.set_event_log(true);
        let f = id(&doc, "f");
        doc.focus(User::FIRST, Some(f), crate::document::FocusFrom::Script);
        doc.input(User::FIRST, Input::Text("hi"));
        assert_eq!(kinds(&drain(&mut doc)), vec![(f, EventKind::Edited)]);
    }

    /// A console's or a phone's keyboard hands over a whole value, and a browser's paste event a piece: each is logged once,
    /// as typing is, and so is the submit after it.
    #[test]
    fn what_a_system_keyboard_or_a_paste_hands_over_is_edited() {
        const U: User = User::FIRST;
        let mut doc = doc();
        doc.set_event_log(true);
        let f = id(&doc, "f");
        assert_eq!(doc.commit_text(U, "no field", Submit::Yes), KeyOutcome::Ignored);
        assert!(drain(&mut doc).is_empty());
        doc.focus(U, Some(f), crate::document::FocusFrom::Script);

        assert_eq!(doc.commit_text(U, "hi", Submit::No), KeyOutcome::Edited(f));
        assert_eq!(kinds(&drain(&mut doc)), vec![(f, EventKind::Edited)]);
        assert_eq!(doc.commit_text(U, "hi", Submit::No), KeyOutcome::Caret(f));
        assert!(drain(&mut doc).is_empty(), "it was that already");

        assert_eq!(doc.commit_text(U, "done", Submit::Yes), KeyOutcome::Submitted(f));
        let both = vec![(f, EventKind::Edited), (f, EventKind::Submitted)];
        assert_eq!(kinds(&drain(&mut doc)), both);
        assert_eq!(doc.commit_text(U, "done", Submit::Yes), KeyOutcome::Submitted(f));
        assert_eq!(kinds(&drain(&mut doc)), vec![(f, EventKind::Submitted)]);

        assert_eq!(doc.paste(U, "!"), KeyOutcome::Edited(f));
        assert_eq!(kinds(&drain(&mut doc)), vec![(f, EventKind::Edited)]);
        assert_eq!(doc.value(f), Some("done!"));
    }

    #[test]
    fn every_reader_reads_each_event_once() {
        let mut doc = doc();
        doc.set_event_log(true);
        let f = id(&doc, "f");
        let (mut im, mut widgets) = (EventCursor::default(), EventCursor::default());
        doc.focus(User::FIRST, Some(f), crate::document::FocusFrom::Script);
        doc.input(User::FIRST, Input::Text("a"));
        // Both read the frame's event; the first reading again, before more input, reads nothing.
        assert_eq!(kinds(im.read(&doc)), vec![(f, EventKind::Edited)]);
        assert!(im.read(&doc).is_empty());
        assert_eq!(kinds(widgets.read(&doc)), vec![(f, EventKind::Edited)]);
        // More input in the same frame: each reads just what's new.
        doc.input(User::FIRST, Input::Text("b"));
        assert_eq!(im.read(&doc).len(), 1);
        assert_eq!(widgets.read(&doc).len(), 1);
        assert_eq!(doc.events().len(), 2);
        // The update starts the next frame's list, and the cursors start on it.
        assert!(!im.new_frame(&doc));
        doc.update(viewport());
        assert!(im.new_frame(&doc));
        assert!(doc.events().is_empty());
        doc.input(User::FIRST, Input::Text("c"));
        assert_eq!(im.read(&doc).len(), 1);
        assert_eq!(widgets.read(&doc).len(), 1);
    }

    #[test]
    fn keys_go_to_the_focused_element() {
        let mut doc = Document::from_html(
            "keys.html",
            "<body style='margin: 0'><div id=tree navkeys=app><button id=a>A</button><button id=b>B</button>             </div><button id=c>C</button></body>",
        );
        doc.update(viewport());
        doc.set_event_log(true);
        let (a, c) = (id(&doc, "a"), id(&doc, "c"));
        doc.focus(User::FIRST, Some(a), crate::document::FocusFrom::Keyboard);
        // Inside `navkeys="app"`, an arrow is the app's: logged, and the focus stays.
        let r = doc.input(
            User::FIRST,
            Input::Key(crate::document::KeyEvent::down("ArrowDown", "ArrowDown")),
        );
        assert!(r.taken);
        assert_eq!(doc.focused(User::FIRST), Some(a));
        let key = |key, shift| EventKind::Key { key, shift };
        let keyboard = EventKind::Keyboard {
            key: "ArrowDown".into(),
            code: "ArrowDown".into(),
            down: true,
            repeat: false,
            nav: Some(crate::document::Key::Down),
        };
        assert_eq!(
            kinds(&drain(&mut doc)),
            vec![(a, keyboard), (a, key(crate::document::Key::Down, false))]
        );
        // Outside, it's logged and moves the focus as before.
        doc.focus(User::FIRST, Some(c), crate::document::FocusFrom::Keyboard);
        doc.input(
            User::FIRST,
            Input::Nav {
                key: crate::document::Key::Up,
                down: true,
                shift: false,
            },
        );
        let events = drain(&mut doc);
        assert_eq!(events[0].node, c);
        assert_eq!(events[0].kind, key(crate::document::Key::Up, false));
        assert_ne!(doc.focused(User::FIRST), Some(c));
    }

    #[test]
    fn app_page_keys_do_not_also_scroll_the_parent() {
        let mut doc = Document::from_html(
            "page-keys.html",
            concat!(
                "<div id=scroll style='height:100px;overflow:auto'><div navkeys=app id=app>",
                "<input id=field value=hello></div><div style='height:600px'>tail</div></div>"
            ),
        );
        doc.update(viewport());
        doc.set_event_log(true);
        let (field, scroll, app) = (id(&doc, "field"), id(&doc, "scroll"), id(&doc, "app"));
        doc.focus(User::FIRST, Some(field), crate::document::FocusFrom::Keyboard);
        for key in [crate::document::Key::PageDown, crate::document::Key::PageUp] {
            doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down: true,
                    shift: false,
                },
            );
            doc.input(
                User::FIRST,
                Input::Nav {
                    key,
                    down: false,
                    shift: false,
                },
            );
            assert_eq!(doc.scroll_offset(scroll), (0.0, 0.0));
            assert_eq!(doc.focused(User::FIRST), Some(field));
            assert!(
                doc.events()
                    .iter()
                    .any(|e| e.node == field && e.kind == EventKind::Key { key, shift: false })
            );
        }
        doc.input(
            User::FIRST,
            Input::Nav {
                key: crate::document::Key::End,
                down: true,
                shift: false,
            },
        );
        assert_eq!(
            doc.selection(User::FIRST).unwrap().caret,
            5,
            "native field keys still take priority"
        );
        doc.set_attr(app, "navkeys", Some("auto"));
        doc.input(
            User::FIRST,
            Input::Nav {
                key: crate::document::Key::PageDown,
                down: true,
                shift: false,
            },
        );
        assert!(
            doc.scroll_offset(scroll).1 > 0.0,
            "ordinary page navigation still scrolls"
        );
    }

    #[test]
    fn the_secondary_button_asks_for_a_context_menu() {
        let mut doc = doc();
        doc.set_event_log(true);
        let b = id(&doc, "b");
        doc.input(
            User::FIRST,
            Input::PointerDown {
                pointer: Pointer::mouse(10.0, 10.0),
                button: Button::Secondary,
            },
        );
        let events = drain(&mut doc);
        let at = doc.tree().node(b).first_child().unwrap();
        assert!(events[0].node == b || events[0].node == at, "{events:?}");
        assert_eq!(
            events[0].kind,
            EventKind::ContextMenu {
                x: 10.0,
                y: 10.0,
                keyboard: false
            }
        );
    }

    #[test]
    fn a_wheel_nothing_scrolls_by_comes_to_the_element_under_the_pointer() {
        let mut doc = Document::from_html(
            "wheel.html",
            r#"<html><head><style>
            body { margin: 0 }
            #map { width: 300px; height: 200px }
            #list { width: 300px; height: 100px; overflow: auto }
            #list div { height: 400px }
            </style></head><body><div id="map"></div><div id="list"><div></div></div></body></html>"#,
        );
        doc.update(viewport());
        doc.set_event_log(true);
        let map = id(&doc, "map");
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(50.0, 50.0)));
        doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: -120.0 });
        let wheels: Vec<_> = drain(&mut doc)
            .into_iter()
            .filter(|e| matches!(e.kind, EventKind::Wheel { .. }))
            .collect();
        assert_eq!(wheels.len(), 1, "{wheels:?}");
        assert_eq!(wheels[0].node, map);
        assert_eq!(
            wheels[0].kind,
            EventKind::Wheel {
                x: 50.0,
                y: 50.0,
                dx: 0.0,
                dy: -120.0
            }
        );
        // Over the list, which scrolls by all of it, nothing's left.
        doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(50.0, 250.0)));
        doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 120.0 });
        assert!(
            !drain(&mut doc)
                .iter()
                .any(|e| matches!(e.kind, EventKind::Wheel { .. })),
            "the list took it"
        );
    }

    #[test]
    fn modifiers_follow_the_keys() {
        let mut doc = doc();
        let ctrl = Modifiers::CTRL;
        assert_eq!(doc.modifiers(User::FIRST), Modifiers::NONE);
        doc.input(
            User::FIRST,
            Input::Key(crate::document::KeyEvent::down("Control", "ControlLeft")),
        );
        assert_eq!(doc.modifiers(User::FIRST), ctrl);
        let up = crate::document::KeyEvent::down("Control", "ControlLeft").with_mods(ctrl);
        doc.input(User::FIRST, Input::Key(crate::document::KeyEvent { down: false, ..up }));
        assert_eq!(doc.modifiers(User::FIRST), Modifiers::NONE);
        doc.input(
            User::FIRST,
            Input::Key(crate::document::KeyEvent::down("Shift", "ShiftLeft")),
        );
        doc.input(User::FIRST, Input::Blur);
        assert_eq!(doc.modifiers(User::FIRST), Modifiers::NONE);
    }

    #[test]
    fn an_event_keeps_the_modifiers_it_happened_with() {
        let mut doc = doc();
        doc.set_event_log(true);
        let key = |down| {
            let key = crate::document::KeyEvent::down("Control", "ControlLeft");
            Input::Key(crate::document::KeyEvent { down, ..key })
        };
        doc.input(User::FIRST, key(true));
        down(&mut doc, 10.0, 10.0);
        doc.input(User::FIRST, key(false));
        up(&mut doc, 10.0, 10.0);
        let mods = |kind: &EventKind| doc.events().iter().find(|e| e.kind == *kind).map(|e| e.mods);
        assert_eq!(mods(&EventKind::Press { x: 10.0, y: 10.0 }), Some(Modifiers::CTRL));
        assert_eq!(
            mods(&EventKind::Activated),
            Some(Modifiers::NONE),
            "it was let go by then"
        );
        doc.update(viewport());

        // A host with key names of its own says only whether Shift was held.
        doc.input(
            User::FIRST,
            Input::Nav {
                key: crate::document::Key::Down,
                down: true,
                shift: true,
            },
        );
        let e = doc.events().iter().find(|e| matches!(e.kind, EventKind::Key { .. }));
        assert_eq!(e.map(|e| e.mods), Some(Modifiers::SHIFT));
    }

    #[test]
    fn turning_off_drops_the_log() {
        let mut doc = doc();
        doc.set_event_log(true);
        down(&mut doc, 10.0, 10.0);
        doc.set_event_log(false);
        doc.set_event_log(true);
        assert!(drain(&mut doc).is_empty());
    }
}

#[cfg(test)]
mod text_tests {
    use crate::document::{Document, EventCursor, EventKind, FocusFrom, Input, KeyOutcome, User, Viewport};
    #[test]
    fn custom_text_is_owned_per_user_and_native_controls_keep_precedence() {
        let mut doc = Document::from_html(
            "text.html",
            "<div navkeys=app><button id=b>B</button><input id=f><select id=s><option>Alpha</option><option>Beta</option></select><button navkeys=auto id=n>N</button></div>",
        );
        let vp = Viewport {
            width: 500.0,
            height: 300.0,
            auto_height: false,
        };
        doc.update(vp);
        let b = doc.element_by_id("b").unwrap();
        let user = User::new(2).unwrap();
        doc.focus(user, Some(b), FocusFrom::Keyboard);
        doc.set_event_log(false);
        assert_eq!(doc.input(user, Input::Text("off")).outcome, KeyOutcome::Pressed);
        assert!(doc.events().is_empty());
        doc.set_event_log(true);
        doc.set_time(0.25);
        assert_eq!(doc.input(user, Input::Text("Éc")).outcome, KeyOutcome::Pressed);
        assert!(doc.text_input(user).is_none());
        let mut a = EventCursor::default();
        let mut b_cursor = EventCursor::default();
        let retained = a.read(&doc).to_vec();
        assert_eq!(retained, b_cursor.read(&doc));
        assert!(a.read(&doc).is_empty());
        assert_eq!(retained[0].user, user);
        assert_eq!(retained[0].node, b);
        assert!(matches!(&retained[0].kind, EventKind::Text { text, time } if &**text == "Éc" && *time == 0.25));
        doc.update(vp);
        for name in ["f", "s", "n"] {
            doc.focus(user, doc.element_by_id(name), FocusFrom::Keyboard);
            doc.input(user, Input::Text("Beta"));
            assert!(!doc.events().iter().any(|e| matches!(e.kind, EventKind::Text { .. })));
            doc.update(vp);
        }
        doc.focus(user, Some(b), FocusFrom::Keyboard);
        for text in ["", "\n", "a\tb"] {
            assert_eq!(doc.input(user, Input::Text(text)).outcome, KeyOutcome::Ignored);
        }
        doc.input(
            user,
            Input::Compose {
                text: "preedit",
                cursor: Some((7, 7)),
            },
        );
        assert!(doc.events().is_empty());
        drop(doc);
        assert!(matches!(&retained[0].kind, EventKind::Text { text, .. } if &**text == "Éc"));
    }
}
