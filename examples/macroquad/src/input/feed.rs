//! Input as macroquad passes it on, in the order it happened.

use std::cell::RefCell;

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::math::{Vec2, vec2};
use macroquad::miniquad::{EventHandler, KeyCode, KeyMods, MouseButton, TouchPhase};
use ruin::WHEEL_LINE;

/// One thing the player did. Positions are the window's, in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Event {
    Move(Vec2),
    Down(MouseButton, Vec2),
    Up(MouseButton, Vec2),
    /// How far to scroll, positive right and down: by CSS pixels for a wheel's notches, and otherwise by the
    /// window's logical pixels, whatever the page's zoom.
    Wheel {
        by: Vec2,
        notches: bool,
    },
    Touch(TouchPhase, u64, Vec2),
    Key {
        key: KeyCode,
        mods: KeyMods,
        down: bool,
        repeat: bool,
    },
    Char(char),
    /// The window lost the keyboard, or went to the background.
    Blur,
}

thread_local! {
    /// The queues of pages that are gone. macroquad has no way to end one, so the next page takes it.
    static FREE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// A page's own queue of macroquad's input.
#[derive(Default)]
pub(crate) struct Feed {
    queue: Option<usize>,
    events: Vec<Event>,
}

impl Feed {
    /// What came since the last call.
    pub fn read(&mut self) -> &[Event] {
        let queue = *self.queue.get_or_insert_with(|| {
            let free = FREE.with_borrow_mut(Vec::pop);
            // What came before this page isn't its.
            free.inspect(|&q| repeat_all_miniquad_input(&mut Ignore, q))
                .unwrap_or_else(register_input_subscriber)
        });
        // macroquad fills these for as long as the game runs.
        FREE.with_borrow(|free| {
            for &q in free {
                repeat_all_miniquad_input(&mut Ignore, q);
            }
        });
        self.events.clear();
        repeat_all_miniquad_input(&mut Collect(&mut self.events), queue);
        &self.events
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        if let Some(queue) = self.queue {
            let _ = FREE.try_with(|free| free.borrow_mut().push(queue));
        }
    }
}

struct Ignore;

impl EventHandler for Ignore {
    fn update(&mut self) {}
    fn draw(&mut self) {}
}

/// Takes down events as macroquad repeats them.
pub(super) struct Collect<'a>(pub &'a mut Vec<Event>);

impl EventHandler for Collect<'_> {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        self.0.push(Event::Move(vec2(x, y)));
    }

    fn mouse_wheel_event(&mut self, x: f32, y: f32) {
        self.0.push(wheel(x, y));
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        self.0.push(Event::Down(button, vec2(x, y)));
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, x: f32, y: f32) {
        self.0.push(Event::Up(button, vec2(x, y)));
    }

    fn char_event(&mut self, c: char, _mods: KeyMods, _repeat: bool) {
        self.0.push(Event::Char(c));
    }

    fn key_down_event(&mut self, key: KeyCode, mods: KeyMods, repeat: bool) {
        self.0.push(Event::Key {
            key,
            mods,
            down: true,
            repeat,
        });
    }

    fn key_up_event(&mut self, key: KeyCode, mods: KeyMods) {
        self.0.push(Event::Key {
            key,
            mods,
            down: false,
            repeat: false,
        });
    }

    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        // Unless the game turned that off, macroquad has each touch move and press the mouse too, just before it.
        let at = vec2(x, y);
        let echo = match phase {
            TouchPhase::Started => Some(Event::Down(MouseButton::Left, at)),
            TouchPhase::Moved => Some(Event::Move(at)),
            TouchPhase::Ended => Some(Event::Up(MouseButton::Left, at)),
            TouchPhase::Cancelled => None,
        };
        if echo.is_some() && self.0.last() == echo.as_ref() {
            self.0.pop();
        }
        self.0.push(Event::Touch(phase, id, at));
    }

    fn window_minimized_event(&mut self) {
        self.0.push(Event::Blur);
    }
}

/// The wheel's turn, which every platform has in units and directions of its own.
fn wheel(x: f32, y: f32) -> Event {
    let notches = |x: f32, y: f32| Event::Wheel {
        by: vec2(x, y) * WHEEL_LINE,
        notches: true,
    };
    if cfg!(target_os = "windows") {
        notches(x / 120.0, -y / 120.0)
    } else if cfg!(target_os = "linux") {
        // X11 has 1 a notch, and Wayland 15, with left and right the other way round.
        if x.abs() <= 1.0 && y.abs() <= 1.0 {
            notches(-x, -y)
        } else {
            notches(x / 15.0, -y / 15.0)
        }
    } else {
        Event::Wheel {
            by: vec2(-x, -y),
            notches: false,
        }
    }
}
