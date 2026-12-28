//! The mouse, keyboards, touch screens and touchpads plugged in, through libinput, told to the page as a window's
//! input. What a window system would do is done here: the mouse has a place on the screen, and a held key repeats.

use std::collections::HashMap;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, OwnedFd, RawFd};
use std::path::Path;
use std::time::{Duration, Instant};

use input::event::gesture::{GestureEventCoordinates, GesturePinchEvent, GesturePinchEventTrait};
use input::event::keyboard::{KeyState, KeyboardEventTrait};
use input::event::pointer::{Axis, ButtonState, PointerScrollEvent};
use input::event::touch::{TouchEventPosition, TouchEventSlot};
use input::event::{DeviceEvent, EventTrait, GestureEvent, KeyboardEvent, PointerEvent, TouchEvent};
use input::{DeviceCapability, Event, Led, Libinput, LibinputInterface};
use winit::dpi::PhysicalPosition;
use winit::event::{MouseScrollDelta, TouchPhase};
use winit::keyboard::ModifiersState;

use super::KeyboardNames;
use super::keys::{Keyboard, Lights};
use super::seat::Seat;
use crate::document::Button;
use crate::window::input::Input;

/// How long a key's held before it types again, and how often it does from then on.
const REPEAT_AFTER: Duration = Duration::from_millis(500);
const REPEAT_EVERY: Duration = Duration::from_millis(33);

/// Opens input devices through the seat. The descriptor libinput gets is a copy of the seat's.
struct Opener {
    seat: Seat,
    open: HashMap<RawFd, libseat::Device>,
}

impl LibinputInterface for Opener {
    fn open_restricted(&mut self, path: &Path, flags: i32) -> Result<OwnedFd, i32> {
        let failed = |e: std::io::Error| e.raw_os_error().unwrap_or(rustix::io::Errno::IO.raw_os_error());
        let (fd, device) = self.seat.open_device(path).map_err(failed)?;
        // The seat opens them its own way: libinput wants reads that don't wait.
        let flags = rustix::fs::OFlags::from_bits_retain(flags as u32);
        _ = rustix::fs::fcntl_setfl(&fd, flags);
        self.open.insert(fd.as_raw_fd(), device);
        Ok(fd)
    }

    fn close_restricted(&mut self, fd: OwnedFd) {
        if let Some(device) = self.open.remove(&fd.as_raw_fd()) {
            self.seat.close(device);
        }
    }
}

/// A held key that types again.
struct Repeat {
    evdev: u32,
    at: Instant,
    input: Input,
}

pub(super) struct Devices {
    libinput: Libinput,
    keyboard: Keyboard,
    /// Those with lights to turn on.
    keyboards: Vec<input::Device>,
    lights: Lights,
    modifiers: ModifiersState,
    repeat: Option<Repeat>,
    /// The screen's size, in device pixels, and device pixels per CSS pixel.
    size: (u32, u32),
    scale: f32,
    /// Where the mouse is, in device pixels, once it moved.
    mouse: Option<(f32, f32)>,
    /// The mouse is in use, not the touch screen: its arrow shows.
    pointing: bool,
    /// The mouse moved, and the page hasn't heard yet.
    moved: bool,
    fingers: HashMap<u32, (f32, f32)>,
    /// How far apart a pinch's fingers were last, to 1 as it began.
    pinch: f64,
    /// An app runs, which hears how the mouse itself moves.
    motion: bool,
}

/// Where the devices' news goes: the page, and the console asked for, if any.
pub(super) struct Heard<'a> {
    pub(super) page: &'a mut dyn FnMut(Input),
    pub(super) console: Option<i32>,
}

impl Devices {
    pub(super) fn open(
        seat: &Seat,
        size: (u32, u32),
        scale: f32,
        names: &KeyboardNames,
        motion: bool,
    ) -> Result<Devices, String> {
        let keyboard = Keyboard::new(names)?;
        let mut libinput = Libinput::new_with_udev(Opener {
            seat: seat.clone(),
            open: HashMap::new(),
        });
        libinput
            .udev_assign_seat(&seat.name())
            .map_err(|()| "libinput can't list the keyboards and mice plugged in")?;
        Ok(Devices {
            libinput,
            modifiers: keyboard.modifiers(),
            keyboard,
            keyboards: Vec::new(),
            lights: Lights::default(),
            repeat: None,
            size,
            scale,
            mouse: None,
            pointing: false,
            moved: false,
            fingers: HashMap::new(),
            pinch: 1.0,
            motion,
        })
    }

    pub(super) fn fd(&self) -> BorrowedFd<'_> {
        self.libinput.as_fd()
    }

    /// Where to draw the arrow, in device pixels.
    pub(super) fn arrow(&self) -> Option<(f32, f32)> {
        self.mouse.filter(|_| self.pointing)
    }

    pub(super) fn change_keyboard(&mut self, names: &KeyboardNames) {
        self.repeat = None;
        if let Err(e) = self.keyboard.change(names) {
            eprintln!("{e}");
        }
    }

    /// Lets go of the devices, as another console is shown. Keys and buttons held down are let go of.
    pub(super) fn pause(&mut self, heard: &mut Heard<'_>) -> Result<(), String> {
        self.libinput.suspend();
        self.read(heard)?;
        self.repeat = None;
        for (id, at) in std::mem::take(&mut self.fingers) {
            (heard.page)(touch(id, TouchPhase::Cancelled, at));
        }
        (heard.page)(Input::Blur);
        Ok(())
    }

    /// Takes the devices again, as our console is shown.
    pub(super) fn resume(&mut self, heard: &mut Heard<'_>) -> Result<(), String> {
        self.libinput
            .resume()
            .map_err(|()| "libinput can't have the keyboard and mouse again")?;
        (heard.page)(Input::Focused);
        Ok(())
    }

    /// When a held key next types.
    pub(super) fn deadline(&self) -> Option<Instant> {
        self.repeat.as_ref().map(|r| r.at)
    }

    /// Tells the page of a held key that's due to type again.
    pub(super) fn repeat(&mut self, now: Instant, heard: &mut Heard<'_>) {
        if let Some(repeat) = &mut self.repeat
            && repeat.at <= now
        {
            (heard.page)(repeat.input.clone());
            // From now, not from when it was due: a machine that fell behind mustn't pour the key out after.
            repeat.at = now + REPEAT_EVERY;
        }
    }

    /// Reads what the devices did.
    pub(super) fn read(&mut self, heard: &mut Heard<'_>) -> Result<(), String> {
        self.libinput
            .dispatch()
            .map_err(|e| format!("reading the keyboard and mouse: {e}"))?;
        while let Some(event) = self.libinput.next() {
            match event {
                Event::Pointer(e) => self.pointer(&e, heard),
                Event::Keyboard(KeyboardEvent::Key(e)) => {
                    self.tell_moved(heard);
                    self.key(e.key(), e.key_state() == KeyState::Pressed, heard);
                }
                Event::Touch(e) => self.touch(&e, heard),
                Event::Gesture(GestureEvent::Pinch(e)) => self.pinch(&e, heard),
                Event::Device(DeviceEvent::Added(e)) => self.added(e.device()),
                Event::Device(DeviceEvent::Removed(e)) => {
                    let gone = e.device();
                    self.keyboards.retain(|k| *k != gone);
                }
                _ => {}
            }
        }
        // A mouse tells its place a thousand times a second: the page hears the last of what was read at once.
        self.tell_moved(heard);
        Ok(())
    }

    fn added(&mut self, mut device: input::Device) {
        if device.has_capability(DeviceCapability::Keyboard) {
            device.led_update(leds(self.lights));
            self.keyboards.push(device.clone());
        }
        if device.config_tap_finger_count() > 0 {
            // A touchpad clicks when it's tapped and moves the page with the fingers, as desktops have it.
            _ = device.config_tap_set_enabled(true);
            if device.config_scroll_has_natural_scroll() {
                _ = device.config_scroll_set_natural_scroll_enabled(true);
            }
        }
    }

    fn move_to(&mut self, at: (f64, f64)) {
        let within = |v: f64, size: u32| (v as f32).clamp(0.0, size as f32 - 1.0);
        self.mouse = Some((within(at.0, self.size.0), within(at.1, self.size.1)));
        self.pointing = true;
        self.moved = true;
    }

    /// Tells the page where the mouse is, if it moved since.
    fn tell_moved(&mut self, heard: &mut Heard<'_>) {
        if std::mem::take(&mut self.moved) {
            (heard.page)(Input::Cursor(self.arrow()));
        }
    }

    /// The mouse's place, before it does anything there: it starts in the middle.
    fn point(&mut self) -> (f32, f32) {
        let middle = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
        let at = self.mouse.unwrap_or(middle);
        if !self.pointing {
            self.move_to((at.0.into(), at.1.into()));
        }
        at
    }

    fn pointer(&mut self, event: &PointerEvent, heard: &mut Heard<'_>) {
        match event {
            PointerEvent::Motion(e) => {
                let (x, y) = self.point();
                // libinput's distances are for a screen of ordinary density.
                let scale = f64::from(self.scale);
                self.move_to((f64::from(x) + e.dx() * scale, f64::from(y) + e.dy() * scale));
                if self.motion {
                    (heard.page)(Input::Motion(e.dx_unaccelerated(), e.dy_unaccelerated()));
                }
            }
            PointerEvent::MotionAbsolute(e) => {
                self.move_to((
                    e.absolute_x_transformed(self.size.0),
                    e.absolute_y_transformed(self.size.1),
                ));
            }
            PointerEvent::Button(e) => {
                // As linux/input-event-codes.h numbers them.
                let button = match e.button() {
                    0x110 => Button::Primary,
                    0x111 => Button::Secondary,
                    0x112 => Button::Middle,
                    0x113 | 0x116 => Button::Back,
                    0x114 | 0x115 => Button::Forward,
                    _ => return,
                };
                self.point();
                self.tell_moved(heard);
                let down = e.button_state() == ButtonState::Pressed;
                (heard.page)(Input::Button { button, down });
            }
            PointerEvent::ScrollWheel(e) => {
                let notches = |axis| {
                    if e.has_axis(axis) {
                        e.scroll_value_v120(axis) as f32 / 120.0
                    } else {
                        0.0
                    }
                };
                // Positive is down and right here, and up and left for a window's.
                let by = MouseScrollDelta::LineDelta(-notches(Axis::Horizontal), -notches(Axis::Vertical));
                self.wheel(by, heard);
            }
            PointerEvent::ScrollFinger(e) => self.slide(e, heard),
            PointerEvent::ScrollContinuous(e) => self.slide(e, heard),
            _ => {}
        }
    }

    /// Fingers sliding on a touchpad, or a mouse that scrolls while a button's held.
    fn slide(&mut self, event: &impl PointerScrollEvent, heard: &mut Heard<'_>) {
        let along = |axis| {
            if event.has_axis(axis) {
                -event.scroll_value(axis) * f64::from(self.scale)
            } else {
                0.0
            }
        };
        let (x, y) = (along(Axis::Horizontal), along(Axis::Vertical));
        if (x, y) != (0.0, 0.0) {
            self.wheel(MouseScrollDelta::PixelDelta(PhysicalPosition::new(x, y)), heard);
        }
    }

    fn wheel(&mut self, delta: MouseScrollDelta, heard: &mut Heard<'_>) {
        self.point();
        self.tell_moved(heard);
        (heard.page)(Input::Wheel(delta));
    }

    fn pinch(&mut self, event: &GesturePinchEvent, heard: &mut Heard<'_>) {
        match event {
            GesturePinchEvent::Begin(_) => self.pinch = 1.0,
            GesturePinchEvent::Update(e) => {
                self.point();
                self.tell_moved(heard);
                let (before, now) = (self.pinch, e.scale().max(0.01));
                self.pinch = now;
                let moved = |d: f64| d as f32 * self.scale;
                (heard.page)(Input::Gesture {
                    pan: (moved(e.dx()), moved(e.dy())),
                    scale: (now / before) as f32,
                    rotation: e.angle_delta() as f32,
                });
            }
            _ => {}
        }
    }

    fn touch(&mut self, event: &TouchEvent, heard: &mut Heard<'_>) {
        match event {
            TouchEvent::Down(e) => {
                if self.pointing {
                    // The arrow goes, and nothing's under it.
                    self.pointing = false;
                    self.moved = false;
                    (heard.page)(Input::Cursor(None));
                }
                let (id, at) = (e.slot().unwrap_or(0), self.place(e));
                self.fingers.insert(id, at);
                (heard.page)(touch(id, TouchPhase::Started, at));
            }
            TouchEvent::Motion(e) => {
                let (id, at) = (e.slot().unwrap_or(0), self.place(e));
                self.fingers.insert(id, at);
                (heard.page)(touch(id, TouchPhase::Moved, at));
            }
            TouchEvent::Up(e) => self.lift(e.slot(), TouchPhase::Ended, heard),
            TouchEvent::Cancel(e) => self.lift(e.slot(), TouchPhase::Cancelled, heard),
            _ => {}
        }
    }

    fn place(&self, event: &impl TouchEventPosition) -> (f32, f32) {
        (
            event.x_transformed(self.size.0) as f32,
            event.y_transformed(self.size.1) as f32,
        )
    }

    /// A finger's gone: from where it last was, as it doesn't say.
    fn lift(&mut self, slot: Option<u32>, phase: TouchPhase, heard: &mut Heard<'_>) {
        let id = slot.unwrap_or(0);
        if let Some(at) = self.fingers.remove(&id) {
            (heard.page)(touch(id, phase, at));
        }
    }

    fn key(&mut self, evdev: u32, down: bool, heard: &mut Heard<'_>) {
        let key = self.keyboard.key(evdev, down);
        if !down && self.repeat.as_ref().is_some_and(|r| r.evdev == evdev) {
            self.repeat = None;
        }
        if key.console.is_some() {
            heard.console = key.console;
        } else {
            if key.repeats {
                let mut input = key.input.clone();
                if let Input::Key { repeat, .. } = &mut input {
                    *repeat = true;
                }
                self.repeat = Some(Repeat {
                    evdev,
                    at: Instant::now() + REPEAT_AFTER,
                    input,
                });
            }
            (heard.page)(key.input);
        }
        let modifiers = self.keyboard.modifiers();
        if modifiers != self.modifiers {
            self.modifiers = modifiers;
            // What a held key types was with the modifiers as they were.
            self.repeat = None;
            (heard.page)(Input::Modifiers(modifiers));
        }
        let lights = self.keyboard.lights();
        if lights != self.lights {
            self.lights = lights;
            for keyboard in &mut self.keyboards {
                keyboard.led_update(leds(lights));
            }
        }
    }
}

fn touch(id: u32, phase: TouchPhase, at: (f32, f32)) -> Input {
    Input::Touch {
        id: u64::from(id),
        phase,
        at,
        force: None,
    }
}

fn leds(lights: Lights) -> Led {
    let mut leds = Led::empty();
    leds.set(Led::NUMLOCK, lights.num);
    leds.set(Led::CAPSLOCK, lights.caps);
    leds.set(Led::SCROLLLOCK, lights.scroll);
    leds
}
