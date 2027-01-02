//! Draws the page in the display's colors, 16 bits of them, with [`ruin_small::color16`]. The samples for the Raspberry Pi
//! Pico, the Analogue Pocket, the Nintendo DS, NumWorks' calculators and smart glasses have this file too.
use super::page::{Color, Ui};
pub use ruin_small::color16::{Brush, Canvas, Processor, draw};
use ruin_small::{Area, Compiled, Page, color16};

pub const W: i32 = Ui::WIDTH;
pub const H: i32 = Ui::HEIGHT;
pub const SCREEN: Area = Area([0, 0, W, H]);

/// A box with rounded corners, or the part of it in `clip`.
pub fn shape(canvas: &mut Canvas, clip: Area, area: Area, radius: i32, color: Color) {
    color16::shape::<Ui>(&mut Processor, canvas, clip, area, radius, color);
}

/// Draws an area a strip at a time, giving each to `show`. `pixels` holds one strip.
pub fn strips(page: &Page<Ui>, area: Area, pixels: &mut [u16], show: &mut impl FnMut(Area, &[u16])) {
    color16::strips(page, area, pixels, &mut Processor, show);
}
