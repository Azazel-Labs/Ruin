//! The menu on the console: the screen's tiles, colors and layers, the buttons, and one frame after another.
#![no_std]
#![no_main]

use agb::interrupt::VBlank;
use core::array;
use gba::mmio::*;
use gba::prelude::*;
use menu::app::App;
use menu::paint::{BAR, Band, Layer, TOGETHER};
use menu::tiles::{COLUMNS, Memory};
use ruin_small::Area;

/// Where the two layers' lists of tiles are, in blocks of 2 KB: the memory's last, after the tiles.
const REST: usize = 30;
const LIST: usize = 31;

/// The tiles are in four blocks of 256.
const TILES: [VolBlock<Tile8, Safe, Safe, 256>; 4] =
    [CHARBLOCK0_8BPP, CHARBLOCK1_8BPP, CHARBLOCK2_8BPP, CHARBLOCK3_8BPP];

struct Video;

impl Memory for Video {
    #[inline(never)]
    fn line(&mut self, first: usize, rows: &[[u32; 60]; 8]) {
        for x in 0..COLUMNS {
            let tile = array::from_fn(|i| rows[i / 2][x * 2 + i % 2]);
            let n = first + x;
            TILES[n >> 8 & 3].index(n & 255).write(tile);
        }
    }

    fn color(&mut self, n: usize, color: u16) {
        BG_PALETTE.index(n).write(Color(color));
    }
}

/// The list's bar, as squares of 8 pixels with their left halves filled. The last ones lie over each other, so that it
/// can be any height.
fn put_bar(bar: Option<Area>) {
    let [l, t, _, b] = bar.map_or([0; 4], |b| b.0);
    for (i, y) in (0..16).map(|i| (i, t + 8 * i)) {
        let shown = if y < b {
            ObjDisplayStyle::Normal
        } else {
            ObjDisplayStyle::NotDisplayed
        };
        let y = y.min(b - 8).max(0);
        OBJ_ATTR0
            .index(i as usize)
            .write(ObjAttr0::new().with_y(y as u16).with_style(shown));
        OBJ_ATTR1.index(i as usize).write(ObjAttr1::new().with_x(l as u16));
        OBJ_ATTR2.index(i as usize).write(ObjAttr2::new().with_priority(1));
    }
}

fn set_up() {
    // Off while it's filled in.
    DISPCNT.write(DisplayControl::new().with_forced_blank(true));
    CHARBLOCK0_8BPP.index(0).write([0; 16]);
    for screen in [REST, LIST] {
        if let Some(entries) = TEXT_SCREENBLOCKS.get_frame(screen) {
            (0..32 * 32).for_each(|i| entries.index(i & 31, i >> 5).write(TextEntry::new()));
        }
    }
    OBJ_ATTR0
        .iter()
        .for_each(|o| o.write(ObjAttr0::new().with_style(ObjDisplayStyle::NotDisplayed)));
    OBJ_TILES.index(0).write([0x0000_1111; 8]);
    OBJ_PALETTE.index(1).write(Color(BAR));
    let layer = BackgroundControl::new().with_bpp8(true);
    BG0CNT.write(layer.with_screenblock(REST as u16));
    BG1CNT.write(layer.with_screenblock(LIST as u16).with_priority(2));
    // Counts 262 for each millisecond.
    TIMER0_RELOAD.write(0);
    TIMER0_CONTROL.write(TimerControl::new().with_scale(TimerScale::_64).with_enabled(true));
}

#[agb::entry]
fn main(_gba: agb::Gba) -> ! {
    // On the stack, which is in the console's quick memory.
    let mut band: Band = [[0; 60]; 8 * TOGETHER];
    set_up();
    let mut app = App::new();
    let vblank = VBlank::get();
    let mut before = 0;
    loop {
        app.draw(&mut band, &mut Video);
        let took = TIMER0_COUNT.read();
        // Between two pictures.
        vblank.wait_for_vblank();
        for c in &app.tiles.changes {
            let screen = if c.layer == Layer::List { LIST } else { REST };
            if let Some(entries) = TEXT_SCREENBLOCKS.get_frame(screen) {
                for x in 0..COLUMNS {
                    entries
                        .index(x, c.line)
                        .write(TextEntry::from_tile((c.tile + x) as u16));
                }
            }
        }
        BG1VOFS.write((app.scrolled().0 - app.view().0[1]) as u16);
        put_bar(app.bar());
        DISPCNT.write(
            DisplayControl::new()
                .with_show_bg0(true)
                .with_show_bg1(true)
                .with_show_obj(true),
        );
        app.shown();

        TIMER0_CONTROL.write(TimerControl::new());
        TIMER0_CONTROL.write(TimerControl::new().with_scale(TimerScale::_64).with_enabled(true));
        app.took(u32::from(took) * 100 / 262);
        // Bits are 0 for the buttons that are down.
        let held = u32::from(!KEYINPUT.read().to_u16()) & 0x3ff;
        app.input(held, held & !before);
        before = held;
    }
}
