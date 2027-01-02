//! A pretend console, which shows what a real one would.
use menu::app::App;
use menu::paint::{BAR, Band, H, Layer, TOGETHER, W};
use menu::tiles::{AROUND, COLUMNS, Change, LINES, Memory, Tiles};
use ruin_small::Area;

/// The console's screen: tiles, two layers of them, and colors.
pub struct Console {
    tiles: Vec<[u32; 16]>,
    pub colors: [u16; 256],
    layers: [[usize; AROUND]; 2],
    /// Which tiles are on the screen, so that drawing in one of those is noticed.
    showing: Vec<usize>,
    pub drawn_while_showing: u32,
}

impl Memory for Console {
    fn line(&mut self, first: usize, rows: &[[u32; 60]; 8]) {
        self.drawn_while_showing += u32::from(self.showing.contains(&first));
        for x in 0..COLUMNS {
            self.tiles[first + x] = std::array::from_fn(|i| rows[i / 2][x * 2 + i % 2]);
        }
    }

    fn color(&mut self, n: usize, color: u16) {
        self.colors[n] = color;
    }
}

impl Console {
    pub fn new() -> Console {
        Console {
            tiles: vec![[0; 16]; 1 + LINES * COLUMNS],
            colors: [0; 256],
            layers: [[0; AROUND]; 2],
            showing: Vec::new(),
            drawn_while_showing: 0,
        }
    }

    pub fn change(&mut self, changes: &[Change]) {
        for c in changes {
            self.layers[usize::from(c.layer == Layer::List)][c.line] = c.tile;
        }
    }

    fn pixel(&self, layer: usize, x: i32, y: i32) -> u8 {
        let first = self.layers[layer][(y >> 3) as usize % AROUND];
        if first == 0 {
            return 0;
        }
        let tile = &self.tiles[first + x as usize / 8];
        (tile[(y as usize & 7) * 2 + (x as usize & 7) / 4] >> (x as usize % 4 * 8)) as u8
    }

    /// What's on the screen: the list where it's scrolled to, the bar over it, and the rest over both.
    pub fn picture(&self, app: &App) -> Vec<u16> {
        let view = app.view();
        let mut all = Vec::new();
        for y in 0..H {
            for x in 0..W {
                let mut n = self.pixel(0, x, y);
                if n == 0 {
                    n = self.pixel(1, x, y - view.0[1] + app.scrolled().0);
                    if app.bar().is_some_and(|b| b.holds(Area([x, y, x + 1, y + 1]))) {
                        all.push(BAR);
                        continue;
                    }
                }
                all.push(self.colors[n as usize]);
            }
        }
        all
    }

    pub fn show(&mut self, app: &App, tiles: &Tiles) {
        self.change(&tiles.changes);
        let top = app.view().0[1];
        self.showing.clear();
        for y in 0..H {
            let list = y - top + app.scrolled().0;
            let line = |layer: usize, y: i32| self.layers[layer][(y >> 3) as usize % AROUND];
            let first = if app.view().holds(Area([0, y, 1, y + 1])) {
                line(1, list)
            } else {
                line(0, y)
            };
            if first != 0 && !self.showing.contains(&first) {
                self.showing.extend(first..first + COLUMNS);
            }
        }
    }
}

pub fn band() -> Box<Band> {
    Box::new([[0; 60]; 8 * TOGETHER])
}
