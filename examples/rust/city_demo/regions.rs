//! What each part of the island is like: a red desert in the northeast, mountains with snow and a fjord in the northwest,
//! pine forest down the west side, farmland in the middle, a salt marsh in the south, and a warm shore with a chain of
//! keys off the southeast. One fades into the next. The ground's height and color, what grows on it and what houses are
//! built of all come from here.

use ruin::view3d::Color;

use super::land::{P, dist, noise, step, to_segment};
use super::tiles::{color, mix};

/// How much of each kind of country a place is, from 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Climate {
    /// Red desert.
    pub dry: f32,
    /// Salt marsh.
    pub fen: f32,
    /// Pine forest.
    pub pine: f32,
    /// Fields and orchards.
    pub farm: f32,
    /// Beaches and palms.
    pub warm: f32,
    /// Bare lava.
    pub ash: f32,
}

/// Circles of a kind of country: their middles and how far they reach.
type Circles = &'static [(P, f32)];

const DRY: Circles = &[
    ([318.0, -222.0], 92.0),
    ([250.0, -252.0], 62.0),
    ([404.0, -148.0], 62.0),
];
const FEN: Circles = &[([-168.0, 352.0], 84.0), ([-92.0, 346.0], 56.0), ([-226.0, 350.0], 50.0)];
const PINE: Circles = &[
    ([-352.0, 176.0], 66.0),
    ([-330.0, 60.0], 66.0),
    ([-392.0, -120.0], 70.0),
    ([-230.0, -250.0], 80.0),
    ([-70.0, -310.0], 50.0),
    ([-546.0, 74.0], 50.0),
];
const FARM: Circles = &[
    ([-20.0, -104.0], 100.0),
    ([-30.0, -200.0], 60.0),
    ([52.0, -270.0], 60.0),
    ([20.0, 190.0], 80.0),
    ([120.0, 200.0], 60.0),
];
const WARM: Circles = &[
    ([272.0, 176.0], 78.0),
    ([360.0, 180.0], 56.0),
    ([430.0, 268.0], 90.0),
    ([530.0, 360.0], 110.0),
];

/// The volcano on Cinder Isle: its middle, how high its rim is and how far it reaches.
pub const CINDER: (P, f32, f32) = ([196.0, -394.0], 21.0, 27.0);
/// The middle of Skald Fjord, from the sea to its head.
pub const FJORD: [P; 2] = [[-151.0, -330.0], [-147.0, -212.0]];
/// The runway of Kestrel Field.
pub const RUNWAY: [P; 2] = [[388.0, -62.0], [434.0, -128.0]];

pub fn climate(p: P) -> Climate {
    let bend = 13.0 * noise(p[0] / 40.0, p[1] / 40.0, 601);
    let of = |circles: Circles| {
        (circles.iter())
            .map(|&(c, r)| 1.0 - step(r * 0.74, r * 1.2, dist(p, c) + bend))
            .fold(0.0, f32::max)
    };
    let dry = of(DRY);
    Climate {
        dry,
        fen: of(FEN),
        pine: of(PINE),
        farm: of(FARM) * (1.0 - dry),
        warm: of(WARM),
        ash: 1.0 - step(42.0, 50.0, dist(p, CINDER.0)),
    }
}

impl Climate {
    /// What it's called, where it's enough of one thing to have a name; `h` is how high it is.
    pub fn name(&self, h: f32) -> &'static str {
        let kinds = [
            (self.ash, "Lava field"),
            (self.dry, "Red desert"),
            (self.fen, "Salt marsh"),
            (self.warm, "Palm coast"),
            (if h > 24.0 { 0.9 } else { 0.0 }, "High ground"),
            (self.pine, "Pine forest"),
            (self.farm, "Farmland"),
        ];
        kinds.into_iter().find(|k| k.0 > 0.5).map_or("Countryside", |k| k.1)
    }
}

/// The mesas and gulches of the desert at `p`, over its floor.
pub fn mesas(p: P) -> f32 {
    let m = noise(p[0] / 44.0, p[1] / 44.0, 611) * 0.6 + noise(p[0] / 19.0, p[1] / 19.0, 612) * 0.16;
    let gulch = step(0.0, 0.08, noise(p[0] / 60.0, p[1] / 60.0, 613).abs());
    (7.5 * step(0.06, 0.1, m) + 6.5 * step(0.2, 0.235, m) + 5.0 * step(0.32, 0.35, m)) * gulch
}

/// How far `p` is from the nearest of the marsh's channels: less than 0 in one.
pub fn channel(p: P) -> f32 {
    let bend = [
        p[0] + 9.0 * noise(p[0] / 31.0, p[1] / 31.0, 621),
        p[1] + 9.0 * noise(p[0] / 31.0, p[1] / 31.0, 622),
    ];
    let wide = noise(bend[0] / 30.0, bend[1] / 52.0, 623).abs() - 0.09;
    let narrow = noise(bend[0] / 34.0, bend[1] / 24.0, 624).abs() - 0.055;
    (wide * 42.0).min(narrow * 38.0)
}

/// The volcano's height at `p`.
pub fn cinder(p: P) -> f32 {
    let (c, high, reach) = CINDER;
    let r = dist(p, c) + 1.6 * noise(p[0] / 8.0, p[1] / 8.0, 631);
    let cone = |r: f32| high * (1.0 - r / reach).max(0.0).powf(1.25);
    let rim = 6.5;
    if r < rim { cone(rim) - (rim - r) * 1.3 } else { cone(r) }
}

/// The open ground's color at `p` by what region it's in: over `c`, what it would be in none.
pub fn tinted(c: Color, at: &Climate, p: P, h: f32, slope: f32) -> Color {
    let mut c = c;
    if at.warm > 0.0 {
        c = mix(c, color(0x93b663), at.warm * 0.6);
    }
    if at.fen > 0.0 {
        let reeds = mix(
            color(0x74884c),
            color(0xa89c5c),
            step(-0.3, 0.4, noise(p[0] / 9.0, p[1] / 9.0, 641)),
        );
        c = mix(c, reeds, at.fen);
    }
    if at.dry > 0.0 {
        let sand = mix(
            color(0xdcae78),
            color(0xcb8f5d),
            0.5 + 0.5 * noise(p[0] / 24.0, p[1] / 24.0, 642),
        );
        // The mesas' sides are banded, and their tops are darker the higher they stand.
        let band = mix(color(0xa9502f), color(0xd58a5a), 0.5 + 0.5 * (h * 1.9).sin());
        let top = mix(sand, color(0xbd7347), step(6.0, 16.0, h));
        c = mix(c, mix(top, band, step(0.4, 1.0, slope)), at.dry);
    }
    if at.ash > 0.0 {
        let lava = mix(
            color(0x3d393c),
            color(0x5e5653),
            0.5 + 0.5 * noise(p[0] / 5.0, p[1] / 5.0, 643),
        );
        let glow = 1.0 - step(1.5, 5.0, dist(p, CINDER.0));
        c = mix(c, mix(lava, color(0xe0602c), glow), at.ash);
    }
    c
}

/// The color of the land's edge at `p`, where the sea meets it: sand, or mud, lava or the fjord's rock.
pub fn edge(p: P) -> Color {
    let at = climate(p);
    let fjord = 1.0 - step(16.0, 40.0, to_segment(p, FJORD[0], FJORD[1]).0);
    let c = mix(mix(color(0xe4d6aa), color(0x8c8a58), at.fen), color(0x4a4446), at.ash);
    mix(c, color(0x7f776c), fjord)
}

/// The sea's color `c` at `p`: green over the marsh, bright over the keys' sand.
pub fn watery(c: Color, p: P, deep: f32) -> Color {
    let at = climate(p);
    let shallow = 1.0 - step(0.5, 5.0, deep);
    let c = mix(c, color(0x53c3bd), at.warm * shallow * 0.75);
    mix(c, color(0x587f6f), at.fen * shallow * 0.75)
}

/// How far `p` is from the runway's middle line.
pub fn to_runway(p: P) -> f32 {
    to_segment(p, RUNWAY[0], RUNWAY[1]).0
}
