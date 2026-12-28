//! The page, filled in with what's going on at home at some minute.
use crate::home::{self, DAY, Dishes, PLANS, Sky};
use crate::page::*;
use crate::paint;
use alloc::format;
use alloc::string::String;
use ruin_small::epaper::{Panel, Sheet};
use ruin_small::{NONE, Page};

/// What the panel can take. Its maker asks for 3 minutes between refreshes and a full one a day, and for a full one
/// "after several partial ones": this many keep the ghosts faint, and it flashes about once an hour.
pub const PANEL: Panel = Panel {
    partials: 10,
    rest: 180,
    longest: 24 * 60 * 60,
};

const ROWS: [usize; 6] = [P0, P1, P2, P3, P4, P5];
/// The hours to come: when, their pictures, and how warm.
const HOURS: [[usize; 3]; 5] = [[H0, I0, T0], [H1, I1, T1], [H2, I2, T2], [H3, I3, T3], [H4, I4, T4]];

/// The page. The panel keeps its picture through a deep sleep, and the chip keeps next to nothing, so the same minute
/// always gives the same sheet: what the panel shows can be drawn again, to compare with.
pub struct Dashboard {
    page: Page<Ui>,
}

/// A time, as `8:05`.
fn clock(minute: u32) -> String {
    format!("{}:{:02}", minute / 60, minute % 60)
}

fn degrees(t: i32) -> String {
    // A minus sign, which is as wide as a digit.
    format!("{}{}°", if t < 0 { "−" } else { "" }, t.abs())
}

/// The small and the large picture of a sky, and its name.
fn sky(sky: Sky) -> ([u8; 2], &'static str) {
    match sky {
        Sky::Clear => ([MOON_44, MOON_128], "Clear"),
        Sky::Sunny => ([SUN_44, SUN_128], "Sunny"),
        Sky::SunnySpells => ([CLEARING_44, CLEARING_128], "Sunny spells"),
        Sky::Cloudy => ([CLOUD_44, CLOUD_128], "Cloudy"),
        Sky::Rain => ([RAIN_44, RAIN_128], "Rain"),
        Sky::Snow => ([SNOW_44, SNOW_128], "Light snow"),
    }
}

impl Dashboard {
    pub fn new() -> Dashboard {
        Dashboard { page: Page::new() }
    }

    /// Draws the page at a minute, counted from the first day's midnight, over whatever is on a sheet from
    /// [`paint::blank`]. Only what's different from the last minute it drew is laid out again.
    pub fn draw(&mut self, minute: u32, sheet: &mut Sheet) {
        self.fill(minute);
        self.page.layout();
        paint::draw(&self.page, sheet);
    }

    /// The page at a minute, on a sheet of its own.
    pub fn at(&mut self, minute: u32) -> Sheet {
        let mut sheet = paint::blank();
        self.draw(minute, &mut sheet);
        sheet
    }

    /// Whether laying out only what changed gave what laying out everything does: for tests.
    pub fn layout_is_fresh(&mut self) -> bool {
        let kept = self.page.areas.clone();
        self.page.forget();
        self.page.layout();
        kept == self.page.areas
    }

    fn text(&mut self, node: usize, text: String) {
        if self.page.text(NODES[node].first as usize) != text {
            self.page.set_text(node, text);
        }
    }

    fn fill(&mut self, minute: u32) {
        let now = minute % DAY;
        let (day, date) = home::day(minute);
        self.text(WEEKDAY, String::from(day));
        self.text(DATE, format!("{date} January"));
        self.text(AT, format!("at {}", clock(now)));

        let (weather, temp) = home::weather(now / 60);
        let (pictures, name) = sky(weather);
        self.page.pictures[ICON] = pictures[1];
        self.text(TEMP, degrees(temp));
        self.text(SKY, String::from(name));
        for (i, [when, picture, warm]) in HOURS.into_iter().enumerate() {
            let hour = (now / 60 + 1 + 2 * i as u32) % 24;
            let (weather, temp) = home::weather(hour);
            self.text(when, clock(hour * 60));
            self.page.pictures[picture] = sky(weather).0[0];
            self.text(warm, degrees(temp));
        }

        self.page.focus = NONE as usize;
        for (row, [from, to]) in ROWS.into_iter().zip(PLANS) {
            self.page.alt[row] = now >= to;
            if (from..to).contains(&now) {
                self.page.focus = row;
            }
        }

        let room = home::indoors(minute);
        self.text(ROOM, format!("{}.{}°", room / 2, room % 2 * 5));
        let oven = home::oven(minute);
        self.page.alt[OVEN_TILE] = oven.is_some();
        self.text(OVEN, oven.map_or(String::from("Off"), |t| format!("{t}°")));
        let dishes = match home::dishes(minute) {
            Dishes::Off => String::from("Off"),
            Dishes::On(left) => format!("{left} min"),
            Dishes::Done => String::from("Done"),
        };
        self.text(DISHES, dishes);
        self.text(BUS, clock(home::bus(minute)));
    }
}

impl Default for Dashboard {
    fn default() -> Dashboard {
        Dashboard::new()
    }
}
