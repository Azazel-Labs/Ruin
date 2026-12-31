//! The world map's places: the continent's corners and the zones drawn through them, the towns, roads, flight
//! paths, rivers, dungeons, quests and party, and how hard a level is for the player.

/// The map's size in its own units: the svg's view box, and the map box's size before it's zoomed.
pub const SIZE: [f32; 2] = [1100.0, 640.0];
/// The player's level, which each zone's and quest's levels are colored against.
pub const LEVEL: u32 = 24;
/// The most the map zooms into a zone.
pub const DEEPEST: f32 = 3.2;
/// Zoomed in past this, the map's lines thin out.
pub const NEAR: f32 = 1.6;
/// Pixels a press may move and still be a click.
pub const SLOP: f32 = 5.0;
/// Wheel pixels that make a step in or out.
pub const NOTCH: f32 = 50.0;

/// The zones' corners: the continent's coast, clockwise from the north west, then the corners inside it, then
/// the isles'.
pub const V: [[f32; 2]; 41] = [
    [170.0, 150.0],
    [250.0, 95.0],
    [360.0, 85.0],
    [470.0, 62.0],
    [590.0, 78.0],
    [700.0, 58.0],
    [810.0, 80.0],
    [900.0, 140.0],
    [935.0, 230.0],
    [915.0, 320.0],
    [950.0, 400.0],
    [900.0, 470.0],
    [820.0, 520.0],
    [720.0, 560.0],
    [620.0, 540.0],
    [520.0, 585.0],
    [420.0, 560.0],
    [330.0, 520.0],
    [250.0, 480.0],
    [180.0, 420.0],
    [140.0, 340.0],
    [150.0, 240.0],
    [330.0, 250.0],
    [480.0, 210.0],
    [640.0, 200.0],
    [780.0, 250.0],
    [300.0, 380.0],
    [470.0, 360.0],
    [620.0, 380.0],
    [770.0, 400.0],
    [450.0, 470.0],
    [985.0, 235.0],
    [1040.0, 250.0],
    [1062.0, 300.0],
    [1030.0, 338.0],
    [985.0, 322.0],
    [968.0, 280.0],
    [1000.0, 380.0],
    [1032.0, 386.0],
    [1026.0, 412.0],
    [994.0, 406.0],
];

/// What covers a zone.
#[derive(Clone, Copy, PartialEq)]
pub enum Ground {
    Forest,
    Fields,
    Fen,
    Shore,
    Dunes,
    Gloom,
    Peaks,
    Snow,
    Cinder,
    Isles,
}

pub struct Zone {
    pub name: &'static str,
    pub levels: (u32, u32),
    pub ground: Ground,
    /// Its outlines, as corners of [`V`]: one, or one an island.
    pub rings: &'static [&'static [usize]],
    pub side: &'static str,
    /// How much of it the player has been to, in percent.
    pub explored: u32,
    pub label: [f32; 2],
}

pub const ZONES: [Zone; 10] = [
    Zone {
        name: "Verdant March",
        levels: (1, 10),
        ground: Ground::Forest,
        rings: &[&[21, 22, 26, 19, 20]],
        side: "Wardens territory",
        explored: 100,
        label: [240.0, 338.0],
    },
    Zone {
        name: "Highmere Vale",
        levels: (8, 16),
        ground: Ground::Fields,
        rings: &[&[22, 23, 24, 28, 27, 26]],
        side: "Wardens territory",
        explored: 92,
        label: [540.0, 250.0],
    },
    Zone {
        name: "Mirefen",
        levels: (14, 22),
        ground: Ground::Fen,
        rings: &[&[26, 27, 30, 16, 17, 18, 19]],
        side: "Contested",
        explored: 70,
        label: [362.0, 408.0],
    },
    Zone {
        name: "Gullwater Coast",
        levels: (18, 26),
        ground: Ground::Shore,
        rings: &[&[30, 27, 28, 14, 15, 16]],
        side: "Wardens territory",
        explored: 64,
        label: [540.0, 466.0],
    },
    Zone {
        name: "Ember Wastes",
        levels: (24, 32),
        ground: Ground::Dunes,
        rings: &[&[24, 25, 29, 28]],
        side: "Contested",
        explored: 45,
        label: [695.0, 275.0],
    },
    Zone {
        name: "Gloamwood",
        levels: (28, 36),
        ground: Ground::Gloom,
        rings: &[&[28, 29, 11, 12, 13, 14]],
        side: "Contested",
        explored: 30,
        label: [792.0, 462.0],
    },
    Zone {
        name: "Frostfang Peaks",
        levels: (32, 40),
        ground: Ground::Peaks,
        rings: &[&[21, 0, 1, 2, 3, 23, 22]],
        side: "Hostile",
        explored: 20,
        label: [290.0, 165.0],
    },
    Zone {
        name: "The Pale Reach",
        levels: (40, 48),
        ground: Ground::Snow,
        rings: &[&[3, 4, 5, 6, 7, 8, 25, 24, 23]],
        side: "Hostile",
        explored: 0,
        label: [690.0, 130.0],
    },
    Zone {
        name: "Cinder Coast",
        levels: (46, 54),
        ground: Ground::Cinder,
        rings: &[&[25, 8, 9, 10, 11, 29]],
        side: "Hostile",
        explored: 0,
        label: [845.0, 342.0],
    },
    Zone {
        name: "Sunken Isles",
        levels: (55, 60),
        ground: Ground::Isles,
        rings: &[&[31, 32, 33, 34, 35, 36], &[37, 38, 39, 40]],
        side: "Unclaimed",
        explored: 0,
        label: [996.0, 214.0],
    },
];

pub struct Town {
    pub name: &'static str,
    pub zone: usize,
    pub at: [f32; 2],
    pub capital: bool,
    /// Whether it has a flight master, and whether the player has found them.
    pub flight: Option<bool>,
}

pub const TOWNS: [Town; 11] = [
    Town {
        name: "Thornwall",
        zone: 0,
        at: [240.0, 292.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Oakhollow",
        zone: 0,
        at: [210.0, 388.0],
        capital: false,
        flight: None,
    },
    Town {
        name: "Highmere",
        zone: 1,
        at: [458.0, 296.0],
        capital: true,
        flight: Some(true),
    },
    Town {
        name: "Millbrook",
        zone: 1,
        at: [372.0, 322.0],
        capital: false,
        flight: None,
    },
    Town {
        name: "Bogwater",
        zone: 2,
        at: [365.0, 468.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Duskport",
        zone: 3,
        at: [510.0, 548.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Sunreach",
        zone: 4,
        at: [692.0, 345.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Ravencroft",
        zone: 5,
        at: [728.0, 492.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Frostgate",
        zone: 6,
        at: [392.0, 182.0],
        capital: false,
        flight: Some(true),
    },
    Town {
        name: "Whitecairn",
        zone: 7,
        at: [720.0, 165.0],
        capital: false,
        flight: Some(false),
    },
    Town {
        name: "Ashfall",
        zone: 8,
        at: [868.0, 385.0],
        capital: false,
        flight: Some(false),
    },
];

/// Where a town's flight master stands, from the town.
pub const FLIGHT_OFFSET: [f32; 2] = [10.0, -8.0];

pub const ROADS: [(usize, usize); 11] = [
    (0, 3),
    (3, 2),
    (1, 0),
    (2, 8),
    (2, 6),
    (3, 4),
    (4, 5),
    (5, 7),
    (6, 7),
    (6, 10),
    (8, 9),
];
pub const FLIGHTS: [(usize, usize); 9] = [(0, 2), (2, 8), (2, 6), (2, 4), (4, 5), (5, 7), (6, 7), (6, 9), (7, 10)];

pub const RIVERS: [&[[f32; 2]]; 3] = [
    &[
        [560.0, 120.0],
        [566.0, 170.0],
        [562.0, 215.0],
        [570.0, 255.0],
        [574.0, 282.0],
    ],
    &[
        [560.0, 307.0],
        [540.0, 345.0],
        [515.0, 390.0],
        [505.0, 440.0],
        [500.0, 490.0],
        [492.0, 540.0],
        [486.0, 580.0],
    ],
    &[
        [268.0, 252.0],
        [250.0, 300.0],
        [228.0, 345.0],
        [205.0, 392.0],
        [184.0, 428.0],
    ],
];
pub const LAKE: ([f32; 2], [f32; 2]) = ([575.0, 295.0], [26.0, 14.0]);

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// A part of a zone, named on the map.
    Area,
    Inn,
    Vendor,
    Grave,
    Giver,
}

/// What the map shows only inside its zone.
pub struct Spot {
    pub zone: usize,
    pub kind: Kind,
    pub name: &'static str,
    pub note: &'static str,
    pub at: [f32; 2],
}

pub const SPOTS: [Spot; 30] = [
    Spot {
        zone: 0,
        kind: Kind::Area,
        name: "The Elder Grove",
        note: "",
        at: [205.0, 262.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Area,
        name: "Fernbrake",
        note: "",
        at: [285.0, 350.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Area,
        name: "Mosswater",
        note: "",
        at: [172.0, 330.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Inn,
        name: "The Thorn & Thistle",
        note: "Rest here to bind your hearthstone.",
        at: [252.0, 304.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Vendor,
        name: "Pell's Provisions",
        note: "Bread, rope, arrows and lamp oil.",
        at: [226.0, 280.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Grave,
        name: "Thornwall Graveyard",
        note: "Where the March sends its fallen back.",
        at: [270.0, 325.0],
    },
    Spot {
        zone: 0,
        kind: Kind::Giver,
        name: "Warden Elsbeth",
        note: "Has work for anyone who can hold a bow.",
        at: [300.0, 300.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Area,
        name: "Kingsfield",
        note: "",
        at: [528.0, 238.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Area,
        name: "Mirror Lake",
        note: "",
        at: [578.0, 322.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Area,
        name: "Southwatch",
        note: "",
        at: [540.0, 352.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Inn,
        name: "The Gilded Stag",
        note: "The capital's inn, and its loudest.",
        at: [472.0, 314.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Vendor,
        name: "Highmere Market",
        note: "Every trade, and the auction house.",
        at: [438.0, 278.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Grave,
        name: "Chapel of the Vale",
        note: "Where the Vale sends its fallen back.",
        at: [600.0, 255.0],
    },
    Spot {
        zone: 1,
        kind: Kind::Giver,
        name: "Farmer Oswin",
        note: "Something keeps taking his sheep.",
        at: [392.0, 300.0],
    },
    Spot {
        zone: 2,
        kind: Kind::Area,
        name: "The Sunken Walk",
        note: "",
        at: [250.0, 440.0],
    },
    Spot {
        zone: 2,
        kind: Kind::Area,
        name: "Witchlight Bog",
        note: "",
        at: [412.0, 412.0],
    },
    Spot {
        zone: 2,
        kind: Kind::Inn,
        name: "The Leaky Lantern",
        note: "Stilts, damp beds and good stew.",
        at: [346.0, 484.0],
    },
    Spot {
        zone: 2,
        kind: Kind::Grave,
        name: "Bogwater Barrows",
        note: "Where the fen sends its fallen back.",
        at: [418.0, 500.0],
    },
    Spot {
        zone: 2,
        kind: Kind::Giver,
        name: "Hedge-witch Maud",
        note: "Knows what lies under the crypt.",
        at: [330.0, 420.0],
    },
    Spot {
        zone: 3,
        kind: Kind::Area,
        name: "Gullwater Strand",
        note: "",
        at: [590.0, 500.0],
    },
    Spot {
        zone: 3,
        kind: Kind::Area,
        name: "Reedmouth",
        note: "",
        at: [452.0, 515.0],
    },
    Spot {
        zone: 3,
        kind: Kind::Inn,
        name: "The Salt Barrel",
        note: "Sailors' rooms over the harbor.",
        at: [530.0, 535.0],
    },
    Spot {
        zone: 3,
        kind: Kind::Vendor,
        name: "The Salt Market",
        note: "Spices, charts and rumors off the ships.",
        at: [496.0, 562.0],
    },
    Spot {
        zone: 3,
        kind: Kind::Giver,
        name: "Harbormaster Quill",
        note: "Wants Old Hob's debt settled.",
        at: [560.0, 420.0],
    },
    Spot {
        zone: 4,
        kind: Kind::Area,
        name: "The Glass Flats",
        note: "",
        at: [712.0, 226.0],
    },
    Spot {
        zone: 4,
        kind: Kind::Inn,
        name: "Sunreach Caravanserai",
        note: "Shade, water and camels for hire.",
        at: [676.0, 360.0],
    },
    Spot {
        zone: 4,
        kind: Kind::Grave,
        name: "The Bone Garden",
        note: "Where the waste sends its fallen back.",
        at: [650.0, 300.0],
    },
    Spot {
        zone: 5,
        kind: Kind::Area,
        name: "Hollow Chapel",
        note: "",
        at: [660.0, 440.0],
    },
    Spot {
        zone: 5,
        kind: Kind::Inn,
        name: "The Last Light",
        note: "Its lamps never go out. Nobody asks why.",
        at: [744.0, 506.0],
    },
    Spot {
        zone: 5,
        kind: Kind::Giver,
        name: "Lamplighter Ives",
        note: "Needs the wood's old lanterns lit.",
        at: [705.0, 470.0],
    },
];

pub struct Dungeon {
    pub name: &'static str,
    pub zone: usize,
    pub levels: (u32, u32),
    pub at: [f32; 2],
    pub raid: bool,
    pub note: &'static str,
}

pub const DUNGEONS: [Dungeon; 5] = [
    Dungeon {
        name: "Thornroot Den",
        zone: 0,
        levels: (8, 12),
        at: [190.0, 296.0],
        raid: false,
        note: "Boars, and something that eats them.",
    },
    Dungeon {
        name: "The Drowned Crypt",
        zone: 2,
        levels: (18, 22),
        at: [296.0, 478.0],
        raid: false,
        note: "A warden's tomb the fen swallowed whole.",
    },
    Dungeon {
        name: "Tomb of Sunken Glass",
        zone: 4,
        levels: (28, 32),
        at: [748.0, 300.0],
        raid: false,
        note: "It opens only when the wind blows east.",
    },
    Dungeon {
        name: "Hollowdeep Mine",
        zone: 6,
        levels: (34, 38),
        at: [440.0, 128.0],
        raid: false,
        note: "The miners went down for silver and came back changed.",
    },
    Dungeon {
        name: "Throne of Cinders",
        zone: 8,
        levels: (55, 60),
        at: [880.0, 300.0],
        raid: true,
        note: "The fire king waits for twenty who dare.",
    },
];

pub struct Quest {
    pub title: &'static str,
    pub zone: usize,
    pub level: u32,
    pub goal: &'static str,
    pub done: u32,
    pub need: u32,
    pub at: [f32; 2],
    pub size: [f32; 2],
}

pub const QUESTS: [Quest; 5] = [
    Quest {
        title: "Wolves at the Mill",
        zone: 1,
        level: 20,
        goal: "Grey wolves slain",
        done: 6,
        need: 10,
        at: [348.0, 292.0],
        size: [30.0, 20.0],
    },
    Quest {
        title: "The Drowned Crypt",
        zone: 2,
        level: 22,
        goal: "Recover the Warden's seal",
        done: 0,
        need: 1,
        at: [300.0, 476.0],
        size: [28.0, 20.0],
    },
    Quest {
        title: "A Ferryman's Debt",
        zone: 3,
        level: 23,
        goal: "Settle Old Hob's debt",
        done: 0,
        need: 1,
        at: [498.0, 505.0],
        size: [26.0, 18.0],
    },
    Quest {
        title: "Glass in the Sand",
        zone: 4,
        level: 25,
        goal: "Glass shards",
        done: 3,
        need: 8,
        at: [703.0, 262.0],
        size: [38.0, 26.0],
    },
    Quest {
        title: "Lanterns of Gloamwood",
        zone: 5,
        level: 27,
        goal: "Lanterns lit",
        done: 1,
        need: 5,
        at: [770.0, 445.0],
        size: [36.0, 26.0],
    },
];

/// The party: name, class, where they are, and their color.
pub const PARTY: [(&str, &str, [f32; 2], &str); 3] = [
    ("Wren", "Priest", [440.0, 338.0], "oklch(80% 0.14 330)"),
    ("Tobin", "Warrior", [330.0, 442.0], "oklch(78% 0.14 60)"),
    ("Mara", "Ranger", [548.0, 520.0], "oklch(80% 0.15 150)"),
];
pub const PLAYER: [f32; 2] = [414.0, 342.0];

/// How hard levels `lo` to `hi` are for the player: a class of the page, a word, and its color.
pub fn difficulty(lo: u32, hi: u32) -> (&'static str, &'static str, &'static str) {
    if LEVEL > hi {
        if hi + 6 < LEVEL {
            ("trivial", "Trivial", "oklch(72% 0.01 250)")
        } else {
            ("easy", "Easy", "oklch(78% 0.17 145)")
        }
    } else if LEVEL + 2 >= lo {
        ("even", "Your level", "oklch(87% 0.16 95)")
    } else if lo <= LEVEL + 6 {
        ("hard", "Hard", "oklch(76% 0.16 55)")
    } else {
        ("deadly", "Deadly", "oklch(67% 0.2 28)")
    }
}
