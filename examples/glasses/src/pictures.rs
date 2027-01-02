//! The G2's screen as its app takes it: pictures of up to 288 by 144 pixels, so four of them fill it, in 16 levels of green,
//! two pixels to a byte.
use crate::paint::{H, SCREEN, W};
use ruin_small::Area;

pub const WIDTH: i32 = 288;
pub const HEIGHT: i32 = 144;
pub const COUNT: usize = 4;

/// Where a picture is on the screen.
pub fn area(picture: usize) -> Area {
    let (x, y) = (picture as i32 % 2 * WIDTH, picture as i32 / 2 * HEIGHT);
    Area([x, y, x + WIDTH, y + HEIGHT])
}

/// Which of the 16 levels each value of a color is. The levels are amounts of light, which a color's values aren't: half of
/// 255 looks half as bright as white, with a fifth of its light.
fn levels() -> [u8; 256] {
    std::array::from_fn(|v| ((v as f32 / 255.0).powf(2.2) * 15.0).round() as u8)
}

/// What each picture was when it was last sent, so that one is sent only when it's another.
#[derive(Default)]
pub struct Pictures([Vec<u8>; COUNT]);

impl Pictures {
    /// The first picture that isn't as it was sent, if there's one. It's taken as sent.
    pub fn next(&mut self, screen: &[u8]) -> Option<(usize, &[u8])> {
        let (i, new) = (0..COUNT)
            .map(|i| (i, cut(screen, area(i))))
            .find(|(i, new)| self.0[*i] != *new)?;
        self.0[i] = new;
        Some((i, &self.0[i]))
    }

    /// Has a picture sent again: it didn't arrive.
    pub fn lost(&mut self, picture: usize) {
        self.0[picture].clear();
    }
}

fn cut(screen: &[u8], area: Area) -> Vec<u8> {
    debug_assert!(SCREEN.holds(area) && screen.len() == (W * H * 4) as usize);
    let [l, t, r, b] = area.0;
    let levels = levels();
    let level = |x: i32, y: i32| {
        let at = (y * W + x) as usize * 4;
        let [r, g, b] = [0, 1, 2].map(|i| screen[at + i] as u32);
        levels[((r * 54 + g * 183 + b * 19 + 128) / 256) as usize]
    };
    let two = |x: i32, y: i32| level(x, y) << 4 | level(x + 1, y);
    (t..b).flat_map(|y| (l..r).step_by(2).map(move |x| two(x, y))).collect()
}
