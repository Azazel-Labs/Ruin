//! Fingers and buttons, as the kernel tells of them.

use std::sync::mpsc::Sender;

use evdev::{AbsoluteAxisType, Device, InputEventKind, Key};

use super::Panel;
use crate::reader::{Button, Touch};
use crate::show::Heard;

/// Where a finger is, as the touch panel tells it bit by bit.
#[derive(Clone, Copy, Debug, Default)]
pub struct Finger {
    /// Whose values come now. A panel has a slot for each finger there may be.
    slot: usize,
    /// Where each was last: the kernel doesn't tell a value again that's the same.
    at: [(i32, i32); 16],
    /// The one that counts, which was the first to go down.
    held: usize,
    is_down: bool,
    was_down: bool,
}

impl Finger {
    /// Takes a value.
    pub fn hear(&mut self, axis: AbsoluteAxisType, value: i32) {
        if axis == AbsoluteAxisType::ABS_MT_SLOT {
            self.slot = value.max(0) as usize;
        }
        let Some(at) = self.at.get_mut(self.slot) else { return };
        match axis {
            AbsoluteAxisType::ABS_MT_POSITION_X => at.0 = value,
            AbsoluteAxisType::ABS_MT_POSITION_Y => at.1 = value,
            AbsoluteAxisType::ABS_MT_TRACKING_ID if value < 0 => self.is_down &= self.slot != self.held,
            AbsoluteAxisType::ABS_MT_TRACKING_ID if !self.is_down => (self.held, self.is_down) = (self.slot, true),
            _ => {}
        }
    }

    /// All there was to tell for now is told: what the finger did, on a screen of `size` with a panel that counts up to
    /// `most`.
    pub fn done(&mut self, panel: Panel, most: (i32, i32), size: (u32, u32)) -> Option<Touch> {
        let part = |at: i32, most: i32| at as f32 / most.max(1) as f32;
        let (x, y) = self.at[self.held];
        let (x, y) = (part(x, most.0), part(y, most.1));
        let (x, y) = if panel.turned { (y, x) } else { (x, y) };
        let x = if panel.from_right { 1.0 - x } else { x } * size.0 as f32;
        let y = if panel.from_bottom { 1.0 - y } else { y } * size.1 as f32;
        let was_down = std::mem::replace(&mut self.was_down, self.is_down);
        match (was_down, self.is_down) {
            (false, true) => Some(Touch::Down(x, y)),
            (true, true) => Some(Touch::Move(x, y)),
            (true, false) => Some(Touch::Up(x, y)),
            (false, false) => None,
        }
    }
}

/// Which button a key is. The reMarkable 1 has three under its screen, and some Kobos have two beside it.
pub fn button(key: Key) -> Option<Button> {
    Some(match key {
        Key::KEY_LEFT | Key::KEY_F23 => Button::Back,
        Key::KEY_RIGHT | Key::KEY_F24 => Button::Forward,
        Key::KEY_HOME => Button::Home,
        _ => return None,
    })
}

/// Reads the touch panel and the buttons, each on a thread that sleeps until it's touched.
pub fn start(panel: Panel, size: (u32, u32), to: &Sender<Heard>) -> Result<(), String> {
    let mut panels = 0;
    for (path, mut device) in evdev::enumerate() {
        let axes = device.supported_absolute_axes();
        let is_panel = axes.is_some_and(|a| a.contains(AbsoluteAxisType::ABS_MT_POSITION_X));
        let keys = device.supported_keys();
        let has_buttons = keys.is_some_and(|keys| keys.iter().any(|k| button(k).is_some()));
        if !is_panel && !has_buttons {
            continue;
        }
        panels += u32::from(is_panel);
        if is_panel && let Err(e) = device.grab() {
            // Another program hears the fingers too, as the e-reader's own would.
            eprintln!("can't have {} alone: {e}", path.display());
        }
        let to = to.clone();
        let read = move || {
            if let Err(e) = read(device, panel, size, &to) {
                eprintln!("can't read {}: {e}", path.display());
            }
        };
        let thread = std::thread::Builder::new().name("touch".to_owned());
        thread.spawn(read).map_err(|e| e.to_string())?;
    }
    if panels == 0 {
        return Err("there's no touch panel to read".to_owned());
    }
    Ok(())
}

fn read(mut device: Device, panel: Panel, size: (u32, u32), to: &Sender<Heard>) -> std::io::Result<()> {
    // Only the panel has them.
    let axes = device.get_abs_state().ok();
    let most = |axis: AbsoluteAxisType| axes.map_or(1, |axes| axes[usize::from(axis.0)].maximum);
    let most = (
        most(AbsoluteAxisType::ABS_MT_POSITION_X),
        most(AbsoluteAxisType::ABS_MT_POSITION_Y),
    );
    let mut finger = Finger::default();
    if let Some(axes) = axes {
        finger.hear(
            AbsoluteAxisType::ABS_MT_SLOT,
            axes[usize::from(AbsoluteAxisType::ABS_MT_SLOT.0)].value,
        );
    }
    loop {
        for event in device.fetch_events()? {
            let heard = match event.kind() {
                InputEventKind::AbsAxis(axis) => {
                    finger.hear(axis, event.value());
                    None
                }
                InputEventKind::Key(key) if event.value() == 1 => button(key).map(Heard::Button),
                InputEventKind::Synchronization(_) => finger.done(panel, most, size).map(Heard::Touch),
                _ => None,
            };
            // Nobody listens once the app is closed.
            if let Some(heard) = heard
                && to.send(heard).is_err()
            {
                return Ok(());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finger_is_where_the_screen_has_it() {
        let size = (1404, 1872);
        let at = |panel: Panel, x: i32, y: i32, most: (i32, i32)| {
            let mut finger = Finger::default();
            finger.hear(AbsoluteAxisType::ABS_MT_TRACKING_ID, 7);
            finger.hear(AbsoluteAxisType::ABS_MT_POSITION_X, x);
            finger.hear(AbsoluteAxisType::ABS_MT_POSITION_Y, y);
            // Another finger changes nothing.
            finger.hear(AbsoluteAxisType::ABS_MT_SLOT, 1);
            finger.hear(AbsoluteAxisType::ABS_MT_POSITION_X, 0);
            finger.done(panel, most, size)
        };
        let two = Panel {
            from_bottom: true,
            ..Panel::default()
        };
        assert_eq!(at(two, 0, 0, (1403, 1871)), Some(Touch::Down(0.0, 1872.0)));
        assert_eq!(at(two, 1403, 1871, (1403, 1871)), Some(Touch::Down(1404.0, 0.0)));
        let turned = Panel {
            turned: true,
            from_right: true,
            from_bottom: false,
        };
        assert_eq!(at(turned, 0, 0, (1447, 1071)), Some(Touch::Down(1404.0, 0.0)));
        assert_eq!(at(turned, 1447, 1071, (1447, 1071)), Some(Touch::Down(0.0, 1872.0)));
    }

    #[test]
    fn a_finger_goes_down_and_up_once() {
        let mut finger = Finger::default();
        let done = |finger: &mut Finger| finger.done(Panel::default(), (100, 100), (100, 100));
        assert_eq!(done(&mut finger), None);
        finger.hear(AbsoluteAxisType::ABS_MT_TRACKING_ID, 1);
        assert!(matches!(done(&mut finger), Some(Touch::Down(..))));
        finger.hear(AbsoluteAxisType::ABS_MT_POSITION_X, 40);
        assert_eq!(done(&mut finger), Some(Touch::Move(40.0, 0.0)));
        finger.hear(AbsoluteAxisType::ABS_MT_TRACKING_ID, -1);
        assert_eq!(done(&mut finger), Some(Touch::Up(40.0, 0.0)));
        assert_eq!(done(&mut finger), None);
        // The next is another finger, in another slot, and goes up as rm2fb's does: with a last word of the first slot.
        finger.hear(AbsoluteAxisType::ABS_MT_SLOT, 1);
        finger.hear(AbsoluteAxisType::ABS_MT_TRACKING_ID, 2);
        finger.hear(AbsoluteAxisType::ABS_MT_POSITION_X, 70);
        assert_eq!(done(&mut finger), Some(Touch::Down(70.0, 0.0)));
        finger.hear(AbsoluteAxisType::ABS_MT_TRACKING_ID, -1);
        finger.hear(AbsoluteAxisType::ABS_MT_SLOT, 0);
        finger.hear(AbsoluteAxisType::ABS_MT_POSITION_X, 90);
        assert_eq!(done(&mut finger), Some(Touch::Up(70.0, 0.0)));
    }
}
