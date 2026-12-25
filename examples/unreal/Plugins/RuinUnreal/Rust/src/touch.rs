//! Fingers, and the page's touch controls (`touch-control`, docs/touch-controls.md): what `RuinViewTouch.cpp` tells the
//! game as a gamepad.

use ruin::document::PadAxis;
use ruin::{Button, Document, Input, Pointer, User};

/// What a finger did, by its number and where it is in CSS pixels: `phase` 0 moved, 1 went down, 2 lifted, 3 was taken
/// away. `force` is how hard it presses, from 0 to 1, or 0 for a screen that can't tell.
pub fn finger(phase: i32, id: i32, x: f32, y: f32, force: f32) -> Input<'static> {
    // Any number names a finger, a negative one too.
    let pointer = Pointer::touch(u64::from(id.cast_unsigned()), x, y);
    let pointer = if force > 0.0 {
        pointer.with_pressure(force.min(1.0))
    } else {
        pointer
    };
    let button = Button::Primary;
    match phase {
        1 => Input::PointerDown { pointer, button },
        2 => Input::PointerUp { pointer, button },
        3 => Input::PointerCancel(pointer),
        _ => Input::PointerMove(pointer),
    }
}

/// What the page's touch controls hold: a bit for each button, by its number on the W3C standard gamepad, and the sticks'
/// axes (left x and y, right x and y), right and down positive. A float has room for all 17 bits.
pub fn held(doc: &Document) -> [f32; 5] {
    let pad = doc.touch_pad(User::FIRST);
    let axis = |i| PadAxis::standard(i).map_or(0.0, |a| pad.axis(a));
    [pad.buttons() as f32, axis(0), axis(1), axis(2), axis(3)]
}

#[cfg(test)]
mod tests {
    use ruin::{Document, PadButton, User, Viewport};

    use super::{finger, held};

    #[test]
    fn two_fingers_hold_a_stick_and_a_button() {
        let page = "<style>body { margin: 0 } div { position: absolute; left: 0; top: 0; width: 100px; height: 100px }
            #jump { left: 200px }</style><div touch-control='left-stick' touch-dead-zone='0'></div>
            <div id='jump' touch-control='south look'></div>";
        let mut doc = Document::from_html("hud.html", page);
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        let mut touch = |phase, id, x, y| {
            let taken = doc.input(User::FIRST, finger(phase, id, x, y, 0.0)).taken;
            (taken, held(&doc))
        };
        assert_eq!(
            touch(1, 0, 150.0, 200.0),
            (false, [0.0; 5]),
            "the game's, beside the controls"
        );
        assert!(!touch(3, 0, 150.0, 200.0).0);
        assert!(touch(1, 1, 50.0, 50.0).0);
        assert!(touch(1, -1, 250.0, 50.0).0);
        assert!(touch(0, -1, 240.0, 50.0).0);
        let south = f32::from(1u8 << PadButton::South as u8);
        assert_eq!(touch(0, 1, 50.0, 25.0), (true, [south, 0.0, -0.5, 0.0, 0.0]));
        assert_eq!(touch(2, 1, 50.0, 25.0).1, [south, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(touch(3, -1, 0.0, 0.0).1, [0.0; 5]);
        assert_eq!(doc.take_look(User::FIRST), (-10.0, 0.0));
        assert!(doc.take_touch_tick());
    }
}
