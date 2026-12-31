//! Bevy's input, given to pages, and what's left of it for the game.
//!
//! Pages get each event from the top one down until one takes it. The window's events come from Bevy's
//! [`WindowEvent`] messages, which keep the order they happened in: a click that follows a move, a key and the text it
//! typed.

mod names;
#[cfg(test)]
pub(crate) mod tests;
mod touch_pad;

use bevy::clipboard::{Clipboard, ClipboardRead};
use bevy::input::ButtonState;
use bevy::input::gamepad::{Gamepad, GamepadAxisChangedEvent, GamepadButtonStateChangedEvent};
use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input::mouse::{MouseButton, MouseScrollUnit, MouseWheel};
use bevy::input::touch::{ForceTouch, TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::time::Real;
use bevy::window::{Ime, WindowEvent};
use ruin::{
    Button, FocusDomain, Gesture, Input, KeyEvent, KeyOutcome, Modifiers, PadKind, PlayingWith, Pointer, Response,
    Takes, User, WHEEL_LINE,
};

use crate::Absorb;
use crate::page::RuinPage;
pub use touch_pad::RuinTouchPad;
pub(crate) use touch_pad::update_touch_pads;

/// Which of Bevy's input a page takes: all of it, unless said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageInput {
    /// The mouse, touches and touchpad gestures.
    pub pointer: bool,
    /// Keys. A page always gets them while a player types in one of its fields. For a HUD over a game played with the
    /// keyboard turn it off, or Tab and the arrow keys move the focus among the page's buttons. Those with an `accesskey`
    /// hear their key and their gamepad's button either way.
    pub keyboard: bool,
    /// Gamepads: they move the focus, activate and scroll.
    pub gamepad: bool,
}

impl PageInput {
    pub const ALL: PageInput = PageInput {
        pointer: true,
        keyboard: true,
        gamepad: true,
    };
    /// A HUD's: the mouse and touches, with the keyboard and gamepads left to the game.
    pub const POINTER: PageInput = PageInput {
        pointer: true,
        keyboard: false,
        gamepad: false,
    };
    /// Nothing: a page that's only looked at.
    pub const NONE: PageInput = PageInput {
        pointer: false,
        keyboard: false,
        gamepad: false,
    };
}

impl Default for PageInput {
    fn default() -> PageInput {
        PageInput::ALL
    }
}

/// Which player a gamepad belongs to, from 1 to 8, on the gamepad's entity: each has their own focus on a page. A
/// gamepad without it is player 1's, as the mouse and keyboard are.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinPlayer(pub u8);

/// What pages took of this frame's input, for the game to leave alone.
///
/// The run conditions [`pointer_free`], [`keyboard_free`] and [`gamepad_free`] ask it for a system:
/// `fire.run_if(pointer_free)`.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UiInput {
    /// The mouse is on a page's element, or it or a touch is dragging one. A drag that began in the game stays the
    /// game's over a page.
    pub pointer: bool,
    /// A player is typing in a field, or a page took a key.
    pub keyboard: bool,
    /// A page took a gamepad's button or stick.
    pub gamepad: bool,
}

/// Run condition: no page has the mouse.
pub fn pointer_free(ui: Res<UiInput>) -> bool {
    !ui.pointer
}

/// Run condition: no page has the keyboard.
pub fn keyboard_free(ui: Res<UiInput>) -> bool {
    !ui.keyboard
}

/// Run condition: no page has taken a gamepad's input.
pub fn gamepad_free(ui: Res<UiInput>) -> bool {
    !ui.gamepad
}

/// Who has a pointer that's down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    Page(Entity),
    Game,
}

/// What lasts from one frame's input to the next's.
#[derive(Default)]
pub(crate) struct Router {
    /// The pages share each player's focus: a click on one's field ends the typing in another's.
    focus: FocusDomain,
    /// The mouse, in a window's logical pixels.
    mouse: Option<(Entity, Vec2)>,
    /// The mouse buttons down, and whose they are: whoever took the first.
    buttons: Vec<MouseButton>,
    press: Option<Press>,
    touches: Vec<(u64, Press)>,
    held: Vec<Key>,
    /// The keys whose presses pages took, until they come up.
    taken: Vec<KeyCode>,
    /// An input method is composing.
    composing: bool,
    /// Text a page asked to paste that the clipboard hasn't given yet, as on the web.
    paste: Option<(Entity, ClipboardRead)>,
    /// What each player plays with, by all their input, and the gamepad they used last: a page that leaves the
    /// gamepad to the game shows its buttons' pictures too.
    playing: [PlayingWith; 8],
    /// `playing` as the pages were told it last.
    told: [PlayingWith; 8],
    pads: [Option<Entity>; 8],
}

impl Router {
    /// `user` used `pad`.
    fn picked_up(&mut self, user: User, pad: Entity) {
        let at = usize::from(user.number() - 1);
        self.pads[at] = Some(pad);
        self.playing[at].use_pad();
    }

    /// Finds the kind of each player's gamepad: the one they used last, while it's connected, or any of theirs.
    fn find_pads(&mut self, pads: &Pads, user: impl Fn(Entity) -> User) {
        for (player, (playing, last)) in User::ALL.into_iter().zip(self.playing.iter_mut().zip(&mut self.pads)) {
            let theirs = |&(entity, ..): &(Entity, &Gamepad, Option<&Name>)| user(entity) == player;
            let pad = (last.and_then(|p| pads.get(p).ok()).filter(theirs)).or_else(|| pads.iter().find(theirs));
            *last = pad.map(|p| p.0);
            let kind = pad.map(|(_, pad, name)| {
                let id = |id: Option<u16>| id.unwrap_or(0);
                PadKind::identify(id(pad.vendor_id()), id(pad.product_id()), name.map_or("", Name::as_str))
            });
            if playing.pad() != kind {
                playing.set_pad(kind);
            }
        }
    }
}

/// What a window's event says of what player 1 plays with: the keyboard and mouse, or the screen.
trait Follow {
    fn follow(&mut self, event: &WindowEvent);
}

impl Follow for PlayingWith {
    fn follow(&mut self, event: &WindowEvent) {
        let mouse = |p: Vec2| Pointer::mouse(p.x, p.y);
        match event {
            WindowEvent::CursorMoved(e) => self.take(&Input::PointerMove(mouse(e.position))),
            WindowEvent::MouseButtonInput(e) if e.state == ButtonState::Pressed => self.take(&Input::PointerDown {
                pointer: mouse(Vec2::ZERO),
                button: Button::Primary,
            }),
            WindowEvent::MouseWheel(e) => self.take(&Input::Wheel { dx: e.x, dy: e.y }),
            WindowEvent::KeyboardInput(e) if e.state == ButtonState::Pressed => {
                self.take(&Input::Key(KeyEvent::down(&names::key(&e.logical_key), "")));
            }
            WindowEvent::TouchInput(e) if e.phase == TouchPhase::Started => self.take(&Input::PointerDown {
                pointer: Pointer::touch(e.id, 0.0, 0.0),
                button: Button::Primary,
            }),
            _ => {}
        }
    }
}

impl Router {
    /// `button` came up. Returns whether it was the last one down.
    fn release(&mut self, button: MouseButton) -> bool {
        self.buttons.retain(|b| *b != button);
        let last = self.buttons.is_empty();
        if last {
            self.press = None;
        }
        last
    }
}

/// The pages, from the top one down, and what a response may need.
struct Pages<'a, 'w, 's> {
    query: &'a mut Query<'w, 's, (Entity, &'static mut RuinPage)>,
    order: Vec<Entity>,
    clipboard: Option<&'a mut Clipboard>,
    paste: &'a mut Option<(Entity, ClipboardRead)>,
    now: f64,
    #[cfg(feature = "inspector")]
    inspectors: &'a mut crate::inspect::Inspectors,
}

/// What pages' inspectors take, before any page: nothing without the feature.
#[cfg(not(feature = "inspector"))]
impl Pages<'_, '_, '_> {
    fn inspect_at(&mut self, _: Entity, _: Vec2, _: impl Fn(Vec2, f32) -> Input<'static>) -> bool {
        false
    }

    fn inspect_leave(&mut self, _: Entity) {}

    fn inspect_key(&mut self, _: Entity, _: Option<Vec2>, _: KeyEvent<'_>, _: Option<&str>) -> bool {
        false
    }

    fn inspect_text(&mut self, _: Entity, _: Input<'_>) -> bool {
        false
    }

    fn inspect_blur(&mut self) {}

    /// Whether one has the mouse, and whether one has the keyboard.
    fn inspecting(&self) -> (bool, bool) {
        (false, false)
    }
}

/// What pages' inspectors take, before any page.
#[cfg(feature = "inspector")]
impl Pages<'_, '_, '_> {
    /// The pages in `window`, whatever input they take, from the top.
    fn all_within(&mut self, window: Entity) -> Vec<Entity> {
        let query = &mut *self.query;
        let listed = self.order.iter().copied().filter(|&e| {
            let place = query.get_mut(e).ok().and_then(|(_, mut p)| p.live_mut()?.place);
            // It isn't drawn on a page in the world.
            place.is_some_and(|p| p.window == Some(window) && p.standing.is_none())
        });
        listed.collect()
    }

    fn with_inspectors<R>(
        &mut self,
        page: Entity,
        f: impl FnOnce(&mut crate::inspect::Inspectors, &mut crate::page::Live) -> R,
    ) -> R {
        let (_, mut p) = self.query.get_mut(page).expect("a page listed this frame");
        f(self.inspectors, p.live_mut().expect("a page listed this frame"))
    }

    /// Offers input at `at` in `window` to the inspectors of the pages there. `make` is given a page's CSS pixels and
    /// scale. Returns whether one took it.
    fn inspect_at(&mut self, window: Entity, at: Vec2, make: impl Fn(Vec2, f32) -> Input<'static>) -> bool {
        let mut taken = false;
        for page in self.all_within(window) {
            taken |= self.with_inspectors(page, |inspectors, live| {
                if taken {
                    inspectors.leave(page, live);
                    return false;
                }
                inspectors.at(page, live, at, &make)
            });
        }
        taken
    }

    /// The mouse left `window`.
    fn inspect_leave(&mut self, window: Entity) {
        for page in self.all_within(window) {
            self.with_inspectors(page, |inspectors, live| inspectors.leave(page, live));
        }
    }

    /// Offers a key, and the text it typed, to the open inspectors in `window`; the one that opens an inspector goes to
    /// the page under the mouse, which is at `mouse`, or to the top one.
    fn inspect_key(&mut self, window: Entity, mouse: Option<Vec2>, key: KeyEvent<'_>, text: Option<&str>) -> bool {
        let mut pages = self.all_within(window);
        if crate::inspect::Inspectors::is_shortcut(&key) && !pages.iter().any(|&p| self.inspectors.wants_keys(p)) {
            let under = |&p: &Entity| mouse.is_some_and(|at| self.on_page(p, at).1);
            let of = pages.iter().copied().find(under).or(pages.first().copied());
            pages = of.into_iter().collect();
        } else {
            pages.retain(|&p| self.inspectors.wants_keys(p));
            pages.sort_by_key(|&p| !self.inspectors.is_open(p));
        }
        for page in pages {
            let mut clipboard = self.clipboard.take();
            let taken = self.with_inspectors(page, |inspectors, live| {
                let mut taken = inspectors.typed(page, live, Input::Key(key), clipboard.as_deref_mut());
                if let Some(text) = text {
                    taken |= inspectors.typed(page, live, Input::Text(text), None);
                }
                taken
            });
            self.clipboard = clipboard;
            if taken {
                return true;
            }
        }
        false
    }

    /// Offers an input method's text to the open inspectors in `window`.
    fn inspect_text(&mut self, window: Entity, input: Input<'_>) -> bool {
        self.all_within(window).into_iter().any(|page| {
            self.inspectors.wants_keys(page)
                && self.with_inspectors(page, |inspectors, live| inspectors.typed(page, live, input, None))
        })
    }

    fn inspect_blur(&mut self) {
        for page in self.order.clone() {
            self.with_inspectors(page, |inspectors, live| inspectors.blur(page, live));
        }
    }

    /// Whether one has the mouse, and whether one has the keyboard.
    fn inspecting(&self) -> (bool, bool) {
        let any = |f: &dyn Fn(Entity) -> bool| self.order.iter().any(|&p| f(p));
        (
            any(&|p| self.inspectors.has_pointer(p)),
            any(&|p| self.inspectors.has_keyboard(p)),
        )
    }
}

impl Pages<'_, '_, '_> {
    /// Gives `page` an input, and does what it asks of the host.
    fn send(&mut self, page: Entity, user: User, input: Input<'_>) -> Response {
        let (_, mut page_ref) = self.query.get_mut(page).expect("a page listed this frame");
        let doc = &mut page_ref.live_mut().expect("a page listed this frame").doc;
        let r = doc.input(user, input);
        match r.outcome {
            KeyOutcome::Copied(_) | KeyOutcome::Cut(_) => {
                if let Some(clipboard) = &mut self.clipboard
                    && let Err(e) = clipboard.set_text(doc.copied().to_owned())
                {
                    warn!("can't copy to the clipboard: {e:?}");
                }
            }
            KeyOutcome::Paste(_) => {
                if let Some(clipboard) = &mut self.clipboard {
                    let mut read = clipboard.fetch_text();
                    match read.poll_result() {
                        Some(Ok(text)) => {
                            doc.input(user, Input::Text(&text));
                        }
                        // Nothing on it, or not text.
                        Some(Err(_)) => {}
                        None => *self.paste = Some((page, read)),
                    }
                }
            }
            _ => {}
        }
        r
    }

    /// The pages in `window` that take `want`, from the top.
    fn within(&mut self, window: Option<Entity>, want: impl Fn(&PageInput) -> bool) -> Vec<Entity> {
        let query = &mut *self.query;
        let listed = self.order.iter().copied().filter(|&e| {
            query.get_mut(e).is_ok_and(|(_, mut p)| {
                let typing = |l: &crate::page::Live| l.doc.text_input(User::FIRST).is_some();
                let keys = PageInput {
                    keyboard: true,
                    ..PageInput::NONE
                };
                let takes = want(&p.input) || (want(&keys) && p.live_mut().is_some_and(|l| typing(l)));
                let place = p.live_mut().and_then(|l| l.place);
                takes && place.is_some_and(|p| window.is_none() || p.window == window)
            })
        });
        listed.collect()
    }

    /// The pages in `window` that hear what a player presses, from the top, with the one they're typing in first, and
    /// whether each gets all of it, as `want` says, or its access keys alone. None is behind one that's a window.
    fn hearing(
        &mut self,
        window: Option<Entity>,
        user: User,
        want: impl Fn(&PageInput) -> bool,
    ) -> Vec<(Entity, bool)> {
        let all = self.within(window, want);
        let mut hearing = Vec::new();
        for page in self.within(window, |i| *i != PageInput::NONE) {
            hearing.push((page, all.contains(&page)));
            if self.live(page, |l| l.doc.takes()) == Some(Takes::Everywhere) {
                break;
            }
        }
        hearing.sort_by_key(|&(page, _)| self.live(page, |l| l.doc.text_input(user).is_some()) != Some(true));
        hearing
    }

    /// Gives `page` what a player pressed, or only its access keys.
    fn press_on(&mut self, (page, all): (Entity, bool), user: User, input: Input<'_>) -> bool {
        if all {
            return self.send(page, user, input).taken;
        }
        self.live(page, |l| l.doc.access_key(user, input).taken) == Some(true)
    }

    /// `at` on `page`, in CSS pixels, and whether that's in its viewport.
    fn on_page(&mut self, page: Entity, at: Vec2) -> (Vec2, bool) {
        let (_, mut p) = self.query.get_mut(page).expect("a page listed this frame");
        let place = p.live_mut().and_then(|l| l.place).expect("a placed page");
        (place.on_page(at), place.contains(at))
    }

    fn live<R>(&mut self, page: Entity, f: impl FnOnce(&mut crate::page::Live) -> R) -> Option<R> {
        let (_, mut p) = self.query.get_mut(page).ok()?;
        p.live_mut().map(f)
    }

    /// The mouse moves to `at` in `window`: to the page that has it pressed, or else to those under it until one has
    /// an element there; the rest hear that it left.
    fn move_mouse(&mut self, window: Entity, at: Vec2, press: Option<Press>) {
        let mut covered = false;
        for page in self.within(Some(window), |i| i.pointer) {
            let (p, inside) = self.on_page(page, at);
            let mine = press == Some(Press::Page(page));
            let others = matches!(press, Some(Press::Page(_))) && !mine;
            if mine || (inside && !covered && !others) {
                let pointer = Pointer::mouse(p.x, p.y).at_time(self.now);
                let over = self.send(page, User::FIRST, Input::PointerMove(pointer)).taken;
                self.live(page, |l| (l.pointed, l.over) = (true, over));
                covered |= over;
            } else {
                self.leave_mouse(page);
            }
        }
    }

    fn leave_mouse(&mut self, page: Entity) {
        let pointed = self.live(page, |l| {
            l.over = false;
            std::mem::take(&mut l.pointed)
        });
        if pointed == Some(true) {
            let away = Pointer::mouse(0.0, 0.0).at_time(self.now);
            self.send(page, User::FIRST, Input::PointerLeave(away));
        }
    }

    /// A pointer goes down at `at`: to the pages under it until one takes it, which then has the pointer.
    fn press(&mut self, window: Entity, at: Vec2, pointer: impl Fn(Vec2) -> Pointer, button: Button) -> Press {
        for page in self.within(Some(window), |i| i.pointer) {
            let (p, inside) = self.on_page(page, at);
            if inside {
                let pointer = pointer(p).at_time(self.now);
                let down = Input::PointerDown { pointer, button };
                if self.send(page, User::FIRST, down).taken {
                    return Press::Page(page);
                }
            }
        }
        Press::Game
    }

    /// The pointer that `press` has moves or comes up: to the page that has it, or to every page that saw it go down.
    fn follow(
        &mut self,
        window: Entity,
        at: Vec2,
        press: Press,
        pointer: impl Fn(Vec2) -> Pointer,
        input: impl Fn(Pointer) -> Input<'static>,
    ) {
        for page in self.within(Some(window), |i| i.pointer) {
            if matches!(press, Press::Page(p) if p != page) {
                continue;
            }
            let (p, inside) = self.on_page(page, at);
            if inside || press == Press::Page(page) {
                self.send(page, User::FIRST, input(pointer(p).at_time(self.now)));
            }
        }
    }
}

/// The gamepads players hold: not the pages' own touch controls.
type Pads<'w, 's> = Query<'w, 's, (Entity, &'static Gamepad, Option<&'static Name>), Without<RuinTouchPad>>;

/// What decides which page is over another: its camera's order and its camera, whether it's over the view rather than in the
/// world, its own order, and how near it is.
type Rank = (isize, Entity, bool, i32, std::cmp::Reverse<u32>);

/// Gives this frame's input to the pages.
#[expect(clippy::too_many_arguments, reason = "a system's parameters are what it reads")]
pub(crate) fn route_input(
    mut events: MessageReader<WindowEvent>,
    mut pad_buttons: MessageReader<GamepadButtonStateChangedEvent>,
    mut pad_axes: MessageReader<GamepadAxisChangedEvent>,
    mut query: Query<(Entity, &'static mut RuinPage)>,
    pads: Pads,
    touch_pads: Query<(), With<RuinTouchPad>>,
    players: Query<&RuinPlayer>,
    mut clipboard: Option<ResMut<Clipboard>>,
    time: Res<Time<Real>>,
    absorb: Res<Absorb>,
    mut pressed: PressedInput,
    mut ui: ResMut<UiInput>,
    mut router: Local<Router>,
    #[cfg(feature = "inspector")] mut inspectors: NonSendMut<crate::inspect::Inspectors>,
) {
    let router = &mut *router;
    let mut order: Vec<(Rank, Entity)> = Vec::new();
    let mut standing = false;
    for (entity, mut page) in &mut query {
        let (rank, takes) = (page.order, page.takes);
        if let Some(live) = page.live_mut() {
            live.doc.join_focus_domain(&router.focus);
            live.doc.set_takes(takes);
        }
        if let Some(place) = page.live_mut().and_then(|l| l.place) {
            let far = place.standing.map_or(0.0, |s| s.distance);
            standing |= place.standing.is_some();
            // Floats above zero are in the order of their bits.
            let far = std::cmp::Reverse(far.to_bits());
            order.push((
                (place.camera_order, place.camera, place.standing.is_none(), rank, far),
                entity,
            ));
        }
    }
    order.sort_by(|a, b| b.cmp(a));
    let mut paste = router.paste.take();
    let mut pages = Pages {
        query: &mut query,
        order: order.into_iter().map(|(_, e)| e).collect(),
        clipboard: clipboard.as_deref_mut(),
        paste: &mut paste,
        now: time.elapsed_secs_f64(),
        #[cfg(feature = "inspector")]
        inspectors: &mut inspectors,
    };
    // A paste that was still on its way.
    if let Some((page, mut read)) = pages.paste.take() {
        match read.poll_result() {
            Some(Ok(text)) if pages.order.contains(&page) => {
                pages.send(page, User::FIRST, Input::Text(&text));
            }
            Some(_) => {}
            None => *pages.paste = Some((page, read)),
        }
    }

    let mut keys_taken = false;
    let mut pointer_taken = false;
    let mut moved = false;
    for event in events.read() {
        moved |= matches!(event, WindowEvent::CursorMoved(_));
        router.playing[0].follow(event);
        match event {
            WindowEvent::CursorMoved(e) => {
                router.mouse = Some((e.window, e.position));
                let now = pages.now;
                let to = |p: Vec2, _| Input::PointerMove(Pointer::mouse(p.x, p.y).at_time(now));
                if pages.inspect_at(e.window, e.position, to) {
                    // What's under an inspector's panel has no mouse on it.
                    for page in pages.within(Some(e.window), |i| i.pointer) {
                        pages.leave_mouse(page);
                    }
                } else {
                    pages.move_mouse(e.window, e.position, router.press);
                }
            }
            WindowEvent::CursorLeft(e) => {
                router.mouse = None;
                pages.inspect_leave(e.window);
                // A drag that began on a page goes on outside the window.
                for page in pages.within(Some(e.window), |i| i.pointer) {
                    if router.press != Some(Press::Page(page)) {
                        pages.leave_mouse(page);
                    }
                }
            }
            WindowEvent::MouseButtonInput(e) => {
                let Some((window, at)) = router.mouse.filter(|m| m.0 == e.window) else {
                    continue;
                };
                let Some(button) = names::button(e.button) else {
                    continue;
                };
                let mouse = |p: Vec2| Pointer::mouse(p.x, p.y);
                let (now, down) = (pages.now, e.state == ButtonState::Pressed);
                let pressed_at = |p: Vec2, _| {
                    let pointer = mouse(p).at_time(now);
                    match down {
                        true => Input::PointerDown { pointer, button },
                        false => Input::PointerUp { pointer, button },
                    }
                };
                if pages.inspect_at(window, at, pressed_at) {
                    pointer_taken = true;
                    if down && absorb.0 {
                        pressed.take_button(e.button);
                    }
                    if !down {
                        // One pressed on a page before the inspector opened.
                        router.release(e.button);
                    }
                } else if down {
                    let who = match router.press {
                        // Another button of a mouse a page has is that page's too.
                        Some(press @ Press::Page(_)) => {
                            pages.follow(window, at, press, mouse, |pointer| Input::PointerDown {
                                pointer,
                                button,
                            });
                            press
                        }
                        Some(Press::Game) => Press::Game,
                        None => pages.press(window, at, mouse, button),
                    };
                    router.press = Some(who);
                    if !router.buttons.contains(&e.button) {
                        router.buttons.push(e.button);
                    }
                    if who != Press::Game {
                        pointer_taken = true;
                        if absorb.0 {
                            pressed.take_button(e.button);
                        }
                    }
                } else {
                    let press = router.press.unwrap_or(Press::Game);
                    pages.follow(window, at, press, mouse, |pointer| Input::PointerUp { pointer, button });
                    if router.release(e.button) {
                        // What's under the pointer now, after a drag held it.
                        pages.move_mouse(window, at, None);
                    }
                }
            }
            WindowEvent::MouseWheel(e) => pointer_taken |= wheel(&mut pages, router, e),
            WindowEvent::TouchInput(e) => pointer_taken |= touch(&mut pages, router, e),
            WindowEvent::PinchGesture(e) if e.0.is_finite() => {
                pointer_taken |= gesture(&mut pages, router, |g, _| g.with_scale(1.0 + e.0));
            }
            // Bevy's turns are counterclockwise, Ruin's clockwise.
            WindowEvent::RotationGesture(e) => {
                pointer_taken |= gesture(&mut pages, router, |g, _| g.with_rotation(-e.0));
            }
            WindowEvent::PanGesture(e) => {
                pointer_taken |= gesture(&mut pages, router, |g, scale| g.with_pan(e.0.x / scale, e.0.y / scale));
            }
            WindowEvent::KeyboardInput(e) => {
                let taken = key(&mut pages, router, e);
                keys_taken |= taken;
                if taken && absorb.0 {
                    pressed.take_key(e);
                }
            }
            WindowEvent::Ime(e) => keys_taken |= ime(&mut pages, router, e),
            WindowEvent::WindowFocused(e) if !e.focused => blur(&mut pages, router),
            WindowEvent::KeyboardFocusLost(_) => blur(&mut pages, router),
            _ => {}
        }
    }

    // A panel moves under a mouse that's still, as its camera does.
    if standing && let Some((window, at)) = router.mouse {
        let (inspecting, _) = pages.inspecting();
        if !inspecting && !moved {
            pages.move_mouse(window, at, router.press);
        }
    }

    let user = |pad: Entity| {
        let player = players.get(pad).ok().and_then(|p| User::new(p.0));
        player.unwrap_or(User::FIRST)
    };
    let mut pads_taken = false;
    for e in pad_buttons.read().filter(|e| !touch_pads.contains(e.entity)) {
        let Some(button) = names::pad_button(e.button) else {
            continue;
        };
        let down = e.state == ButtonState::Pressed;
        if down {
            router.picked_up(user(e.entity), e.entity);
        }
        // Every page hears a button come up, so none keeps it held.
        let to_pages = match down {
            true => pages.hearing(None, user(e.entity), |i| i.gamepad),
            false => (pages.within(None, |i| i.gamepad).into_iter())
                .map(|p| (p, true))
                .collect(),
        };
        for page in to_pages {
            let taken = pages.press_on(page, user(e.entity), Input::Pad { button, down });
            pads_taken |= taken;
            if taken && down {
                break;
            }
        }
    }
    for e in pad_axes.read().filter(|e| !touch_pads.contains(e.entity)) {
        let Some((axis, sign)) = names::pad_axis(e.axis) else {
            continue;
        };
        let value = e.value * sign;
        if value.abs() >= 0.5 {
            router.picked_up(user(e.entity), e.entity);
        }
        for page in pages.within(None, |i| i.gamepad) {
            let r = pages.send(page, user(e.entity), Input::Axis { axis, value });
            pads_taken |= r.taken;
            if r.taken && value != 0.0 {
                break;
            }
        }
    }

    router.find_pads(&pads, user);
    for page in pages.order.clone() {
        pages.live(page, |l| {
            for (user, (playing, told)) in User::ALL.into_iter().zip(router.playing.into_iter().zip(router.told)) {
                // What the game's own code said stands where there's nothing to say, once a gamepad's unplugging is.
                if playing != PlayingWith::default() || playing != told {
                    l.doc.set_playing(user, playing);
                }
            }
        });
    }
    router.told = router.playing;

    let mut over = false;
    let mut typing = false;
    for page in pages.order.clone() {
        pages.live(page, |l| {
            over |= l.over;
            typing |= l.doc.text_input(User::FIRST).is_some();
        });
    }
    let (inspecting, inspected_keys) = pages.inspecting();
    let dragging = |p: &(u64, Press)| matches!(p.1, Press::Page(_));
    let now = UiInput {
        pointer: pointer_taken
            || inspecting
            || router.touches.iter().any(dragging)
            || match router.press {
                Some(Press::Page(_)) => true,
                Some(Press::Game) => false,
                None => over,
            },
        keyboard: keys_taken || typing || inspected_keys || !router.taken.is_empty(),
        gamepad: pads_taken,
    };
    ui.set_if_neq(now);
    router.paste = paste;
}

/// The wheel goes to the pages under the mouse until one scrolls. Returns whether one did, or the mouse is on one's
/// element: a list at its end doesn't zoom the game's camera.
fn wheel(pages: &mut Pages<'_, '_, '_>, router: &Router, e: &MouseWheel) -> bool {
    if router.mouse.is_none_or(|m| m.0 != e.window) {
        return false;
    }
    let shift = router.held.contains(&Key::Shift);
    let turned = |scale: f32| {
        let unit = match e.unit {
            MouseScrollUnit::Line => WHEEL_LINE,
            MouseScrollUnit::Pixel => 1.0 / scale,
        };
        // Bevy's wheel moves the content; Ruin's, as a browser's, the view.
        let (mut dx, mut dy) = (-e.x * unit, -e.y * unit);
        if shift && dx == 0.0 {
            (dx, dy) = (dy, 0.0);
        }
        Input::Wheel { dx, dy }
    };
    if let Some((window, at)) = router.mouse
        && pages.inspect_at(window, at, |_, scale| turned(scale))
    {
        return true;
    }
    for page in pages.within(Some(e.window), |i| i.pointer) {
        let Some((pointed, over, scale)) = pages.live(page, |l| (l.pointed, l.over, l.place.map_or(1.0, |p| p.scale)))
        else {
            continue;
        };
        if !pointed {
            continue;
        }
        if pages.send(page, User::FIRST, turned(scale)).taken || over {
            return true;
        }
    }
    false
}

fn touch(pages: &mut Pages<'_, '_, '_>, router: &mut Router, e: &TouchInput) -> bool {
    let force = e.force.map(|f| match f {
        ForceTouch::Calibrated {
            force,
            max_possible_force,
            ..
        } => (force / max_possible_force) as f32,
        ForceTouch::Normalized(f) => f as f32,
    });
    let pointer = |p: Vec2| {
        let touch = Pointer::touch(e.id, p.x, p.y);
        force.map_or(touch, |f| touch.with_pressure(f.clamp(0.0, 1.0)))
    };
    let now = pages.now;
    let touched = |p: Vec2, _| {
        let pointer = pointer(p).at_time(now);
        let button = Button::Primary;
        match e.phase {
            TouchPhase::Started => Input::PointerDown { pointer, button },
            TouchPhase::Moved => Input::PointerMove(pointer),
            TouchPhase::Ended => Input::PointerUp { pointer, button },
            TouchPhase::Canceled => Input::PointerCancel(pointer),
        }
    };
    if pages.inspect_at(e.window, e.position, touched) {
        if matches!(e.phase, TouchPhase::Ended | TouchPhase::Canceled) {
            router.touches.retain(|t| t.0 != e.id);
        }
        return true;
    }
    let held = router.touches.iter().position(|t| t.0 == e.id);
    let press = match (e.phase, held) {
        (TouchPhase::Started, _) => {
            let press = pages.press(e.window, e.position, pointer, Button::Primary);
            router.touches.retain(|t| t.0 != e.id);
            router.touches.push((e.id, press));
            return press != Press::Game;
        }
        (_, Some(i)) => router.touches[i].1,
        (_, None) => return false,
    };
    match e.phase {
        TouchPhase::Moved => pages.follow(e.window, e.position, press, pointer, Input::PointerMove),
        TouchPhase::Ended => pages.follow(e.window, e.position, press, pointer, |pointer| Input::PointerUp {
            pointer,
            button: Button::Primary,
        }),
        TouchPhase::Canceled => pages.follow(e.window, e.position, press, pointer, Input::PointerCancel),
        TouchPhase::Started => {}
    }
    if e.phase != TouchPhase::Moved {
        router.touches.retain(|t| t.0 != e.id);
    }
    press != Press::Game
}

/// A touchpad's gesture, at the mouse. `make` is given the page's scale.
fn gesture(pages: &mut Pages<'_, '_, '_>, router: &Router, make: impl Fn(Gesture, f32) -> Gesture) -> bool {
    let Some((window, at)) = router.mouse else { return false };
    if pages.inspect_at(window, at, |p, scale| {
        Input::Gesture(make(Gesture::at(p.x, p.y), scale))
    }) {
        return true;
    }
    for page in pages.within(Some(window), |i| i.pointer) {
        let (p, inside) = pages.on_page(page, at);
        if !inside {
            continue;
        }
        let scale = pages.live(page, |l| l.place.map_or(1.0, |p| p.scale)).unwrap_or(1.0);
        let g = make(Gesture::at(p.x, p.y), scale);
        if pages.send(page, User::FIRST, Input::Gesture(g)).taken {
            return true;
        }
    }
    false
}

/// A key, and then the text it typed. Returns whether a page took it, or took its press.
fn key(pages: &mut Pages<'_, '_, '_>, router: &mut Router, e: &KeyboardInput) -> bool {
    let down = e.state == ButtonState::Pressed;
    router.held.retain(|k| *k != e.logical_key);
    if down {
        router.held.push(e.logical_key.clone());
    }
    let mods = modifiers(&router.held);
    let name = names::key(&e.logical_key);
    let code = names::code(e.key_code);
    let event = if down {
        KeyEvent::down(&name, &code)
    } else {
        KeyEvent::up(&name, &code)
    };
    let event = event.with_mods(mods).repeated(e.repeat);
    // Text comes after its key, unless the key was a shortcut or is part of an input method's composition, which
    // commits its own.
    let text = e.text.as_deref().filter(|t| {
        down && !mods.shortcut() && !router.composing && name != "Process" && !t.chars().any(char::is_control)
    });
    let mouse = router.mouse.filter(|m| m.0 == e.window).map(|m| m.1);
    let mut taken = pages.inspect_key(e.window, mouse, event, text);
    // A page let go of its keys when an inspector took the keyboard.
    let to_pages = match (taken, down) {
        (true, _) => Vec::new(),
        (_, true) => pages.hearing(Some(e.window), User::FIRST, |i| i.keyboard),
        // Every page hears a key come up, so none keeps it held.
        (_, false) => (pages.within(Some(e.window), |i| i.keyboard).into_iter())
            .map(|p| (p, true))
            .collect(),
    };
    for page in to_pages {
        let mut took = pages.press_on(page, User::FIRST, Input::Key(event));
        if let Some(text) = text
            && page.1
        {
            took |= pages.send(page.0, User::FIRST, Input::Text(text)).taken;
        }
        taken |= took;
        if took && down {
            break;
        }
    }
    let had = router.taken.contains(&e.key_code);
    router.taken.retain(|k| *k != e.key_code);
    if down && (taken || had) {
        router.taken.push(e.key_code);
    }
    taken || had
}

fn modifiers(held: &[Key]) -> Modifiers {
    let on = |key: Key| held.contains(&key);
    Modifiers::NONE
        .with_shift(on(Key::Shift))
        .with_ctrl(on(Key::Control))
        .with_alt(on(Key::Alt))
        .with_meta(on(Key::Super) || on(Key::Meta))
        .with_alt_graph(on(Key::AltGraph))
}

fn ime(pages: &mut Pages<'_, '_, '_>, router: &mut Router, e: &Ime) -> bool {
    let (window, input) = match e {
        Ime::Preedit { window, value, cursor } => {
            let cursor = *cursor;
            (*window, Input::Compose { text: value, cursor })
        }
        Ime::Commit { window, value } => (*window, Input::Text(value)),
        Ime::Disabled { window } => (*window, Input::Compose { text: "", cursor: None }),
        Ime::Enabled { .. } => return false,
    };
    let mut taken = pages.inspect_text(window, input);
    let to_pages = if taken {
        Vec::new()
    } else {
        pages.within(Some(window), |i| i.keyboard)
    };
    for page in to_pages {
        taken = pages.send(page, User::FIRST, input).taken;
        if taken {
            break;
        }
    }
    router.composing = taken && matches!(e, Ime::Preedit { value, .. } if !value.is_empty());
    taken
}

/// The window lost the keyboard: what's pressed is let go, unclicked.
fn blur(pages: &mut Pages<'_, '_, '_>, router: &mut Router) {
    pages.inspect_blur();
    for page in pages.order.clone() {
        pages.send(page, User::FIRST, Input::Blur);
    }
    router.held.clear();
    router.taken.clear();
    router.buttons.clear();
    router.press = None;
    router.touches.clear();
    router.composing = false;
}

/// Bevy's own record of what's pressed, for [`crate::RuinPlugin::absorb_input`].
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct PressedInput<'w> {
    buttons: Option<ResMut<'w, ButtonInput<MouseButton>>>,
    codes: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    keys: Option<ResMut<'w, ButtonInput<Key>>>,
}

impl PressedInput<'_> {
    fn take_button(&mut self, button: MouseButton) {
        if let Some(buttons) = &mut self.buttons {
            buttons.reset(button);
        }
    }

    fn take_key(&mut self, e: &KeyboardInput) {
        if let Some(codes) = &mut self.codes {
            codes.reset(e.key_code);
        }
        if let Some(keys) = &mut self.keys {
            keys.reset(e.logical_key.clone());
        }
    }
}
