//! The ink: which refresh the screen gets for what changed on the page.
//!
//! An e-reader's screen has three that matter. The quick one makes dots black or white, in about a tenth of a second.
//! The usual one makes any of 16 grays, in about half a second, and leaves a faint ghost of what was there. And one that
//! flashes, to black and back, clears the ghosts.

use ruin::epaper::{Area, Inks, Sheet};

/// How many screens' worth of ink may change before a flash. E-readers have it at about every sixth page.
const GHOSTS: f32 = 6.0;
/// A flash comes only when this much of the screen changes anyway, as when a page turns: never under a finger that
/// pressed a button.
const MUCH: f32 = 0.4;
/// Up to this much of the screen changes quickly at first, and gets its grays once the finger's gone.
const LITTLE: f32 = 0.1;

/// The 16 grays of an e-reader's screen, from black to white.
pub const GRAYS: Inks = Inks(&[
    [0; 3], [17; 3], [34; 3], [51; 3], [68; 3], [85; 3], [102; 3], [119; 3], [136; 3], [153; 3], [170; 3], [187; 3],
    [204; 3], [221; 3], [238; 3], [255; 3],
]);

/// A refresh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refresh {
    /// To black and white alone.
    Quick,
    /// To any gray.
    Gray,
    /// To any gray, by way of black.
    Flash,
}

/// An e-reader's screen.
pub trait Screen {
    /// How many dots it has, across and down.
    fn size(&self) -> (u32, u32);
    /// Shows an area of the sheet, which [`dot`] tells the grays of.
    fn show(&mut self, sheet: &Sheet, area: Area, refresh: Refresh) -> Result<(), String>;
}

impl Screen for Box<dyn Screen> {
    fn size(&self) -> (u32, u32) {
        (**self).size()
    }

    fn show(&mut self, sheet: &Sheet, area: Area, refresh: Refresh) -> Result<(), String> {
        (**self).show(sheet, area, refresh)
    }
}

/// How light a dot is, of 255.
pub fn dot(sheet: &Sheet, x: u32, y: u32, refresh: Refresh) -> u8 {
    match (sheet.get(x, y), refresh) {
        (ink, Refresh::Quick) => 255 * u8::from(ink > 7),
        (ink, _) => ink * 17,
    }
}

/// What the screen shows.
pub struct Ink {
    shown: Option<Sheet>,
    next: Sheet,
    /// Where quick refreshes left out the grays.
    owed: Option<Area>,
    /// Screens' worth of ink that changed since the last flash.
    ghosts: f32,
}

impl Ink {
    pub fn new((width, height): (u32, u32)) -> Ink {
        Ink {
            shown: None,
            next: Sheet::new(width, height, GRAYS),
            owed: None,
            ghosts: 0.0,
        }
    }

    /// Puts the page's picture on the screen, or what's different of it. `drawn` is where the picture may be.
    pub fn show(
        &mut self,
        pixels: &[u8],
        drawn: impl Iterator<Item = (u32, u32, u32, u32)>,
        screen: &mut dyn Screen,
    ) -> Result<(), String> {
        for (x, y, width, height) in drawn {
            self.next.draw(pixels, GRAYS, Area { x, y, width, height });
        }
        let Some(shown) = &mut self.shown else {
            // Whatever was there before, a flash clears it.
            self.shown = Some(self.next.clone());
            return screen.show(&self.next, self.next.area(), Refresh::Flash);
        };
        let Some(area) = changed(shown, &self.next) else {
            return Ok(());
        };
        *shown = self.next.clone();
        let whole = self.next.area();
        let part = (area.width * area.height) as f32 / (whole.width * whole.height) as f32;
        self.ghosts += part;
        if part >= MUCH && self.ghosts > GHOSTS {
            self.ghosts = 0.0;
            self.owed = None;
            return screen.show(&self.next, whole, Refresh::Flash);
        }
        if part <= LITTLE {
            self.owed = Some(self.owed.map_or(area, |owed| both(owed, area)));
            return screen.show(&self.next, area, Refresh::Quick);
        }
        let area = self.owed.take().map_or(area, |owed| both(owed, area));
        screen.show(&self.next, area, Refresh::Gray)
    }

    /// Gives what was shown quickly its grays. Returns whether there was anything to do.
    pub fn settle(&mut self, screen: &mut dyn Screen) -> Result<bool, String> {
        let Some(area) = self.owed.take() else { return Ok(false) };
        screen.show(&self.next, area, Refresh::Gray)?;
        Ok(true)
    }

    pub fn is_settled(&self) -> bool {
        self.owed.is_none()
    }
}

/// The area that holds both.
fn both(a: Area, b: Area) -> Area {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Area {
        x,
        y,
        width: (a.x + a.width).max(b.x + b.width) - x,
        height: (a.y + a.height).max(b.y + b.height) - y,
    }
}

/// The area that holds all that differs.
fn changed(a: &Sheet, b: &Sheet) -> Option<Area> {
    let stride = b.bytes().len() / b.height().max(1) as usize;
    let (mut left, mut right) = (usize::MAX, 0);
    let (mut top, mut bottom) = (u32::MAX, 0);
    for (y, (a, b)) in (0..).zip(a.bytes().chunks_exact(stride).zip(b.bytes().chunks_exact(stride))) {
        if a == b {
            continue;
        }
        (top, bottom) = (top.min(y), y + 1);
        // A byte is two dots.
        for (x, _) in a.iter().zip(b).enumerate().filter(|(_, (a, b))| a != b) {
            (left, right) = (left.min(x), right.max(x + 1));
        }
    }
    if bottom == 0 {
        return None;
    }
    let (x, end) = (left as u32 * 2, (right as u32 * 2).min(b.width()));
    Some(Area {
        x,
        y: top,
        width: end - x,
        height: bottom - top,
    })
}

#[cfg(test)]
mod tests;
