//! The page's touch controls (`touch-control`, docs/touch-controls.md) in the game: a gamepad of Godot's, whose events
//! the project's input actions hear, and signals for what isn't one's.

use godot::classes::{Input as GodotInput, InputEvent, InputEventJoypadButton, InputEventJoypadMotion};
use godot::global::{JoyAxis, JoyButton};
use godot::prelude::*;
use ruin::{PadAxis, PadButton, TouchEventKind, TouchPad, TouchPadChange, User};

use crate::elements;
use crate::view::RuinView;

/// What marks the events of the touch controls, so that no page takes them for a gamepad's.
const OURS: &str = "ruin_touch";

/// Whether `event` is a touch control's.
pub fn is_ours(event: &Gd<InputEvent>) -> bool {
    event.has_meta(OURS)
}

/// What the game was last told that the controls hold.
#[derive(Default)]
pub struct Touch {
    told: TouchPad,
    device: i32,
}

impl RuinView {
    /// Tells the game what fingers did on the page's touch controls since the last time.
    pub(crate) fn play_touch(&mut self) {
        let (device, haptics) = self.touch_settings();
        let now = match self.open.as_ref() {
            Some(page) if device >= 0 => page.doc.touch_pad(User::FIRST),
            _ => TouchPad::default(),
        };
        // Under another number, or none, what the last one held is let go of.
        if self.touch.device != device {
            let none = TouchPad::default();
            let told = std::mem::replace(&mut self.touch.told, none);
            let last = std::mem::replace(&mut self.touch.device, device);
            self.send(none.since(&told).collect(), last);
        }
        let told = std::mem::replace(&mut self.touch.told, now);
        if told != now {
            self.send(now.since(&told).collect(), device);
        }
        let Some(page) = self.open.as_mut() else { return };
        if page.doc.take_touch_tick() && haptics {
            GodotInput::singleton()
                .vibrate_handheld_ex()
                .duration_ms(12)
                .amplitude(0.4)
                .done();
        }
        let scale = self.scale();
        while let Some(e) = self.open.as_mut().and_then(|page| page.doc.take_touch_event()) {
            let id = self
                .open
                .as_ref()
                .map_or(GString::new(), |page| elements::id_of(&page.doc, e.node))
                .to_variant();
            let at = |x: f32, y: f32| (Vector2::new(x, y) * scale).to_variant();
            match e.kind {
                TouchEventKind::Tap { x, y, count } => {
                    self.emit("tapped", &[id, at(x, y), i32::from(count).to_variant()]);
                }
                TouchEventKind::LongPress { x, y } => self.emit("long_pressed", &[id, at(x, y)]),
                TouchEventKind::Swipe { vx, vy, .. } => self.emit("swiped", &[id, at(vx, vy)]),
                TouchEventKind::Gesture(g) => {
                    let (scale, degrees) = (g.scale.to_variant(), g.rotation.to_variant());
                    self.emit("pinched", &[id, at(g.pan.0, g.pan.1), scale, degrees]);
                }
                _ => {}
            }
        }
    }

    /// Sends `changes` into Godot's input as `device`'s.
    fn send(&mut self, changes: Vec<TouchPadChange>, device: i32) {
        for change in changes {
            let mut event: Gd<InputEvent> = match change {
                TouchPadChange::Button { button, down } => {
                    // Godot's triggers are axes.
                    let trigger = match button {
                        PadButton::LeftTrigger => Some(JoyAxis::TRIGGER_LEFT),
                        PadButton::RightTrigger => Some(JoyAxis::TRIGGER_RIGHT),
                        _ => None,
                    };
                    if let Some(axis) = trigger {
                        self.send_axis(axis, f32::from(u8::from(down)), device);
                    }
                    let Some(index) = joy_button(button) else { continue };
                    let mut event = InputEventJoypadButton::new_gd();
                    event.set_button_index(index);
                    event.set_pressed(down);
                    event.set_pressure(f32::from(u8::from(down)));
                    event.upcast()
                }
                TouchPadChange::Axis { axis, value } => {
                    let axis = match axis {
                        PadAxis::LeftX => JoyAxis::LEFT_X,
                        PadAxis::LeftY => JoyAxis::LEFT_Y,
                        PadAxis::RightX => JoyAxis::RIGHT_X,
                        PadAxis::RightY => JoyAxis::RIGHT_Y,
                        _ => continue,
                    };
                    self.send_axis(axis, value, device);
                    continue;
                }
            };
            event.set_device(device);
            self.parse(event);
        }
    }

    fn send_axis(&mut self, axis: JoyAxis, value: f32, device: i32) {
        let mut event = InputEventJoypadMotion::new_gd();
        event.set_axis(axis);
        event.set_axis_value(value);
        event.set_device(device);
        self.parse(event.upcast());
    }

    /// Gives Godot `event`, which may come back here at once.
    fn parse(&mut self, mut event: Gd<InputEvent>) {
        event.set_meta(OURS, &true.to_variant());
        self.with_host(|_| GodotInput::singleton().parse_input_event(&event));
    }
}

/// `button` as Godot numbers it; the triggers are axes there, not buttons.
fn joy_button(button: PadButton) -> Option<JoyButton> {
    Some(match button {
        PadButton::South => JoyButton::A,
        PadButton::East => JoyButton::B,
        PadButton::West => JoyButton::X,
        PadButton::North => JoyButton::Y,
        PadButton::LeftBumper => JoyButton::LEFT_SHOULDER,
        PadButton::RightBumper => JoyButton::RIGHT_SHOULDER,
        PadButton::Select => JoyButton::BACK,
        PadButton::Start => JoyButton::START,
        PadButton::Home => JoyButton::GUIDE,
        PadButton::LeftStick => JoyButton::LEFT_STICK,
        PadButton::RightStick => JoyButton::RIGHT_STICK,
        PadButton::Up => JoyButton::DPAD_UP,
        PadButton::Down => JoyButton::DPAD_DOWN,
        PadButton::Left => JoyButton::DPAD_LEFT,
        PadButton::Right => JoyButton::DPAD_RIGHT,
        _ => return None,
    })
}
