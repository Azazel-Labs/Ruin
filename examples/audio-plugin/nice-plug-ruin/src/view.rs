//! The page in the editor's window.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use baseview::{
    Event, EventStatus, HandlerError, MouseButton, MouseCursor, MouseEvent, PlatformHandle, ScrollDelta, TimerHandle,
    WindowContext, WindowEvent, WindowHandler, WindowSize,
};
use nice_plug_core::context::gui::GuiContext;
use nice_plug_core::params::Params;
use ruin::jobs::{Pool, Scoped};
use ruin::surface::Surface;
use ruin::{Button, Input, KeyEvent, MediaResolution, Modifiers, Pointer, Viewport, WHEEL_LINE};

use crate::editor::{EditorSize, Mail};
use crate::keyboard::Keyboard;
use crate::page::Page;
use crate::params::Controls;
use crate::shown::{Shown, USER};

/// Frames come on a timer rather than by asking the system to paint: on Windows its own paints, of a window that lost
/// what it showed, couldn't be told from those asked for.
const FRAME_EVERY: Duration = Duration::from_millis(15);
/// How often a page that's still looks for something new: a note that starts to sound, a file saved.
const LOOK_EVERY: Duration = Duration::from_millis(50);
const LOOK_AT_FILES_EVERY: Duration = Duration::from_millis(500);

/// How many threads draw the whole page, as when it opens or is resized. They end with the drawing, so none is left when
/// the host unloads the plugin, and they're few, as the host's sound needs the processor more.
const DRAWING_THREADS: usize = 4;

/// The window's handler. baseview calls it on one thread, but may call it from inside its own calls (the system tells of
/// the focus while it's being asked for, a host asks for a size while it's told of a parameter), so what finds the page
/// in use waits.
pub(crate) struct View<P: Params> {
    window: WindowContext,
    live: RefCell<Live<P>>,
    /// The events that found the page in use.
    waiting: RefCell<VecDeque<Event>>,
    /// Something moves, or came in: the next frame isn't left out.
    moves: Cell<bool>,
    /// The window lost what it showed.
    lost: Cell<bool>,
}

struct Live<P: Params> {
    page: Arc<Page<P>>,
    params: Arc<P>,
    size: EditorSize,
    mail: Arc<Mail>,
    controls: Arc<Controls>,
    surface: Surface<PlatformHandle>,
    keyboard: Keyboard,
    shown: Shown<P>,
    /// The window's pixels to a CSS one, and where the mouse is on the page.
    scale: f32,
    mouse: (f32, f32),
    cursor: MouseCursor,
    started: Instant,
    last: Instant,
    looked: Instant,
}

impl<P: Params> View<P> {
    pub fn new(
        window: WindowContext,
        page: Arc<Page<P>>,
        params: Arc<P>,
        size: EditorSize,
        mail: Arc<Mail>,
        host: GuiContext,
    ) -> Result<View<P>, HandlerError> {
        let controls = page.controls.iter().map(|make| make(&params, &host)).collect();
        let controls = Arc::new(Controls::new(controls));
        size.opened(window.size(), page.size);
        window.create_timer(FRAME_EVERY)?;
        let now = Instant::now();
        let mut surface = Surface::new(window.platform_handle())?;
        surface.set_jobs(Pool::new(Scoped(DRAWING_THREADS)));
        Ok(View {
            live: RefCell::new(Live {
                surface,
                shown: Shown::new(&page, page.text(), &controls),
                page,
                params,
                size,
                mail,
                controls,
                keyboard: Keyboard::default(),
                scale: 1.0,
                mouse: (0.0, 0.0),
                cursor: MouseCursor::Default,
                started: now,
                last: now,
                looked: now,
            }),
            window,
            waiting: RefCell::default(),
            moves: Cell::new(true),
            lost: Cell::new(false),
        })
    }

    fn frame(&self) {
        // In use, it's drawn at the next turn.
        let Ok(mut live) = self.live.try_borrow_mut() else {
            return;
        };
        if self.lost.take() {
            live.surface.expose();
        }
        // What comes in while it's drawn sets it again.
        self.moves.set(false);
        if live.frame(&self.window) {
            self.moves.set(true);
        }
        self.take_waiting(&mut live);
    }
}

impl<P: Params> View<P> {
    /// Gives the page the events that came in while it was in use.
    fn take_waiting(&self, live: &mut Live<P>) {
        loop {
            // Not held while the page has it, as that may bring in another.
            let Some(event) = self.waiting.borrow_mut().pop_front() else {
                return;
            };
            live.event(&event);
            live.follow_input(&self.window);
            self.moves.set(true);
        }
    }
}

impl<P: Params> WindowHandler for View<P> {
    fn draw(&self) -> Result<(), HandlerError> {
        self.lost.set(true);
        self.moves.set(true);
        self.frame();
        Ok(())
    }

    fn resized(&self, new_size: WindowSize) -> Result<(), HandlerError> {
        if let Ok(live) = self.live.try_borrow() {
            live.size.resized(new_size, live.page.size);
        }
        self.moves.set(true);
        Ok(())
    }

    fn on_event(&self, event: Event) -> EventStatus {
        let Ok(mut live) = self.live.try_borrow_mut() else {
            self.waiting.borrow_mut().push_back(event);
            return EventStatus::Captured;
        };
        let taken = live.event(&event);
        live.follow_input(&self.window);
        self.take_waiting(&mut live);
        self.moves.set(true);
        if taken {
            EventStatus::Captured
        } else {
            EventStatus::Ignored
        }
    }

    fn on_timer(&self, _: &TimerHandle) {
        let due = |live: &Live<P>| live.mail.news.swap(false, Ordering::Relaxed) || live.last.elapsed() >= LOOK_EVERY;
        if self.moves.get() || self.live.try_borrow().is_ok_and(|live| due(&live)) {
            self.frame();
        }
    }
}

impl<P: Params> Live<P> {
    /// Brings the page up to now, and shows what changed. Returns whether something in it moves.
    fn frame(&mut self, window: &WindowContext) -> bool {
        let now = Instant::now();
        let passed = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        if self.page.is_live() && now.duration_since(self.looked) > LOOK_AT_FILES_EVERY {
            self.looked = now;
            self.look_at_files();
        }
        let keys = self.mail.keys.lock().map(|mut keys| std::mem::take(&mut *keys));
        for (key, shift) in keys.unwrap_or_default() {
            for down in [true, false] {
                self.shown.doc.input(USER, Input::Nav { key, down, shift });
            }
        }
        self.follow_input(window);
        let moves = self.shown.advance(&self.params, &self.controls, passed);

        let size = window.size().physical;
        if size.width == 0 || size.height == 0 {
            return false;
        }
        self.scale = (size.width as f32 / self.page.size.0).min(size.height as f32 / self.page.size.1);
        let doc = &mut self.shown.doc;
        if let Some(resolution) = MediaResolution::dppx(self.scale) {
            doc.set_media_resolution(resolution);
        }
        doc.set_time(now.duration_since(self.started).as_secs_f64());
        let damage = doc.update(Viewport {
            width: size.width as f32 / self.scale,
            height: size.height as f32 / self.scale,
            auto_height: false,
        });
        // A window that's on its way out takes no pixels, and there's nothing to do about it.
        let drawn = self.surface.draw(doc, damage, self.scale, (size.width, size.height));
        if drawn.is_err() {
            self.surface.expose();
        }
        let cursor = cursor(doc.cursor(USER));
        if cursor != self.cursor {
            self.cursor = cursor;
            let _ = window.set_mouse_cursor(cursor);
        }
        moves || doc.is_animating()
    }

    /// Makes the page again if its files changed.
    fn look_at_files(&mut self) {
        let text = self.page.text();
        if text != self.shown.text {
            let mut shown = Shown::new(&self.page, text, &self.controls);
            shown.doc.keep_state_from(&self.shown.doc);
            self.shown = shown;
            self.surface.forget();
        }
    }

    /// Gives the page an event. Returns whether it's the page's, and not the host's.
    fn event(&mut self, event: &Event) -> bool {
        match event {
            Event::Mouse(event) => self.mouse(event),
            Event::Keyboard(event) => {
                let doc = &mut self.shown.doc;
                let (key, code) = (event.key.to_string(), event.code.to_string());
                let mods = modifiers(event.modifiers);
                let down = event.state.is_down();
                let event = KeyEvent::down(&key, &code).with_mods(mods).repeated(event.repeat);
                let event = if down {
                    event
                } else {
                    KeyEvent::up(&key, &code).with_mods(mods)
                };
                let taken = doc.input(USER, Input::Key(event)).taken;
                let types = down && !mods.shortcut() && key.chars().count() == 1;
                let typed = types && doc.text_input(USER).is_some() && doc.input(USER, Input::Text(&key)).taken;
                taken || typed
            }
            Event::Window(WindowEvent::Unfocused) => {
                self.shown.doc.input(USER, Input::Blur);
                self.shown.leave_field();
                true
            }
            _ => false,
        }
    }

    fn mouse(&mut self, event: &MouseEvent) -> bool {
        let at = Pointer::mouse(self.mouse.0, self.mouse.1);
        let (input, mods) = match event {
            MouseEvent::CursorMoved { position, modifiers } => {
                self.mouse = (position.x as f32 / self.scale, position.y as f32 / self.scale);
                let at = Pointer::mouse(self.mouse.0, self.mouse.1);
                (Input::PointerMove(at), Some(modifiers))
            }
            MouseEvent::ButtonPressed { button, modifiers } => {
                let Some(button) = button_of(*button) else { return false };
                (Input::PointerDown { pointer: at, button }, Some(modifiers))
            }
            MouseEvent::ButtonReleased { button, modifiers } => {
                let Some(button) = button_of(*button) else { return false };
                (Input::PointerUp { pointer: at, button }, Some(modifiers))
            }
            MouseEvent::WheelScrolled { delta, modifiers } => {
                // baseview's wheel is positive up and left.
                let (dx, dy) = match *delta {
                    ScrollDelta::Lines { x, y } => (-x * WHEEL_LINE, -y * WHEEL_LINE),
                    ScrollDelta::Pixels { x, y } => (-x / self.scale, -y / self.scale),
                };
                (Input::Wheel { dx, dy }, Some(modifiers))
            }
            MouseEvent::CursorLeft => (Input::PointerLeave(at), None),
            _ => return false,
        };
        let doc = &mut self.shown.doc;
        // While the host has the keyboard, only the mouse's own events tell of Shift.
        if let Some(mods) = mods.map(|&m| modifiers(m))
            && mods != doc.modifiers(USER)
        {
            doc.input(USER, Input::Key(KeyEvent::up("Unidentified", "").with_mods(mods)));
        }
        doc.input(USER, input).taken
    }

    /// Does what the page's events ask for: a value that was typed goes to its parameter, and the keyboard to who
    /// types.
    fn follow_input(&mut self, window: &WindowContext) {
        self.shown.follow_input(&self.controls);
        let typing = self.shown.doc.text_input(USER).is_some();
        self.mail.typing.store(typing, Ordering::Relaxed);
        self.keyboard.typing(typing, window);
    }
}

fn button_of(button: MouseButton) -> Option<Button> {
    Some(match button {
        MouseButton::Left => Button::Primary,
        MouseButton::Right => Button::Secondary,
        MouseButton::Middle => Button::Middle,
        MouseButton::Back => Button::Back,
        MouseButton::Forward => Button::Forward,
        _ => return None,
    })
}

fn modifiers(mods: keyboard_types::Modifiers) -> Modifiers {
    use keyboard_types::Modifiers as M;
    Modifiers::NONE
        .with_shift(mods.contains(M::SHIFT))
        .with_ctrl(mods.contains(M::CONTROL))
        .with_alt(mods.contains(M::ALT))
        .with_meta(mods.contains(M::META))
        .with_alt_graph(mods.contains(M::ALT_GRAPH))
}

/// The system's cursor for a CSS one.
fn cursor(name: &str) -> MouseCursor {
    match name {
        "pointer" | "grab" => MouseCursor::Hand,
        "grabbing" => MouseCursor::HandGrabbing,
        "text" => MouseCursor::Text,
        "ns-resize" | "row-resize" => MouseCursor::NsResize,
        "ew-resize" | "col-resize" => MouseCursor::EwResize,
        "crosshair" => MouseCursor::Crosshair,
        "move" => MouseCursor::Move,
        "help" => MouseCursor::Help,
        "not-allowed" => MouseCursor::NotAllowed,
        "wait" => MouseCursor::Working,
        "none" => MouseCursor::Hidden,
        _ => MouseCursor::Default,
    }
}
