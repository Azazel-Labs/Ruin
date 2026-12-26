//! Where the film goes on a screen, and what goes around it.

use crate::film::{MOST_ROOM, SIZE};

/// What a phone's camera, its rounded corners or an app's own bar cover of the player, in CSS pixels from each side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Safe {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// The film's place in a player, in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
    /// How much of the scenes shows on each side of their stage, in their own pixels.
    pub room: f32,
    /// The words, the film's steps and the bar have a panel of their own under the film.
    pub panel: bool,
}

/// The least a panel is worth having for, in CSS pixels.
const PANEL: f32 = 290.0;

impl Layout {
    pub fn of(size: (f32, f32), safe: Safe) -> Layout {
        // Held sideways, the film goes on under an app's bar, as videos do.
        let under = if size.1 > size.0 { safe.top } else { 0.0 };
        let (width, height) = (size.0, (size.1 - under).max(1.0));
        let fit = (width / SIZE.0).min(height / SIZE.1);
        // On a wider screen the scenes go on at both sides.
        let room = ((width / fit - SIZE.0) / 2.0).clamp(0.0, MOST_ROOM).round();
        let wide = (fit * (SIZE.0 + 2.0 * room)).min(width);
        let high = fit * SIZE.1;
        let panel = size.1 > size.0 && height - high >= PANEL;
        Layout {
            left: (width - wide) / 2.0,
            top: under + if panel { 0.0 } else { (height - high) / 2.0 },
            width: wide,
            height: high,
            room,
            panel,
        }
    }

    pub fn bottom(&self) -> f32 {
        self.top + self.height
    }

    /// CSS pixels to each of the scenes' own.
    pub fn fit(&self) -> f32 {
        self.height / SIZE.1
    }
}
