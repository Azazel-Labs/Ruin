//! A finger of its own, for the program in a simulator that has no panel to touch: it ticks something off and flings the
//! list. Each step is [`STEP`] long whatever the clock says, so the list ends up the same everywhere. They're few and long,
//! as the simulator is far slower than the chip.
use crate::app::App;

/// How long a step is, in milliseconds, and how many there are.
pub const STEP: u32 = 100;
pub const STEPS: u32 = 26;

pub fn finger(app: &App, step: u32) -> Option<[i32; 2]> {
    match step {
        2 => Some(app.middle(Some(0))),
        9..13 => Some([270, 700 - 60 * (step as i32 - 9)]),
        _ => None,
    }
}

/// A number for the picture of the page, to tell it from another.
pub fn sum(app: &App) -> u32 {
    let mix = |sum: u32, &b: &u8| (sum ^ u32::from(b)).wrapping_mul(0x0100_0193);
    app.sheet().bytes().iter().fold(0x811c_9dc5, mix)
}
