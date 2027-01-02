//! What's going on at home. It's made up, the same every day: a dashboard of your own would ask the network here.

/// Minutes in a day.
pub const DAY: u32 = 24 * 60;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Clear,
    Sunny,
    SunnySpells,
    Cloudy,
    Rain,
    Snow,
}

/// The sky and the temperature, hour by hour.
const WEATHER: [(Sky, i32); 24] = {
    use Sky::*;
    [
        (Clear, -4),
        (Clear, -4),
        (Clear, -5),
        (Clear, -5),
        (Cloudy, -5),
        (Cloudy, -4),
        (Snow, -4),
        (Snow, -3),
        (Snow, -3),
        (Snow, -2),
        (Cloudy, -1),
        (Cloudy, 0),
        (SunnySpells, 1),
        (SunnySpells, 2),
        (Sunny, 3),
        (Sunny, 3),
        (SunnySpells, 2),
        (Cloudy, 1),
        (Rain, 1),
        (Rain, 1),
        (Cloudy, 0),
        (Cloudy, -1),
        (Clear, -2),
        (Clear, -3),
    ]
};

/// When each plan on the page starts and ends.
pub const PLANS: [[u32; 2]; 6] = [[435, 445], [495, 540], [570, 600], [750, 810], [945, 990], [1140, 1200]];

const DAYS: [&str; 7] = [
    "Friday",
    "Saturday",
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
];

pub fn weather(hour: u32) -> (Sky, i32) {
    WEATHER[hour as usize % 24]
}

/// The day's name, and which of January. The first is Friday the 8th. After the 31st comes the 1st again.
pub fn day(minute: u32) -> (&'static str, u32) {
    let day = minute / DAY;
    (DAYS[day as usize % 7], (day + 7) % 31 + 1)
}

/// How warm it is indoors, in half degrees. The heating comes on at 6 and goes off at 22.
pub fn indoors(minute: u32) -> u32 {
    match minute % DAY {
        now @ 360..1320 => 35 + ((now - 360) / 25).min(6),
        now @ 1320.. => 41 - (now - 1320) / 60,
        now => 39 - (now / 75).min(4),
    }
}

/// How hot the oven is while it's on.
pub fn oven(minute: u32) -> Option<u32> {
    match minute % DAY {
        1050..1060 => Some(120),
        1060..1100 => Some(180),
        _ => None,
    }
}

pub enum Dishes {
    Off,
    /// Minutes to go.
    On(u32),
    Done,
}

pub fn dishes(minute: u32) -> Dishes {
    match minute % DAY {
        now @ 530..625 => Dishes::On(625 - now),
        625..780 => Dishes::Done,
        _ => Dishes::Off,
    }
}

/// When the next bus comes, on any day. They run from 6:12 to 23:12, three an hour.
pub fn bus(minute: u32) -> u32 {
    let now = minute % DAY;
    if now >= 1392 {
        return 372;
    }
    372 + now.saturating_sub(372).div_ceil(20) * 20
}

/// The minute after this one to look again: every 5 by day, and on the hour at night, when nobody does.
pub fn next(minute: u32) -> u32 {
    let step = if (360..1380).contains(&(minute % DAY)) { 5 } else { 60 };
    (minute / step + 1) * step
}
