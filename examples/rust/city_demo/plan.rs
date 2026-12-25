//! What's chosen by hand of the island's roads: the city's quarters and the towns, the highway, and which places the
//! country roads join. [`super::roads`] lays the streets out from it.

use super::land::{P, noise};

/// What's built on a quarter's blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Towers.
    Center,
    /// Blocks of flats and offices, a few floors high.
    Mid,
    /// Old streets, close together.
    Old,
    /// Sheds.
    Works,
    /// Houses with gardens.
    Homes,
    /// Hotels along the beach.
    Resort,
    /// A country town.
    Town,
    Park,
}

/// A quarter of the city or a town: its name, its middle, its streets' turn in degrees and how far apart they are.
pub struct Quarter {
    pub name: &'static str,
    pub at: P,
    pub turn: f32,
    pub block: P,
    pub kind: Kind,
    /// How far a town reaches; 0 for a quarter of the city, which reaches to its neighbors.
    pub reach: f32,
}

const fn quarter(name: &'static str, at: P, turn: f32, block: P, kind: Kind) -> Quarter {
    Quarter {
        name,
        at,
        turn,
        block,
        kind,
        reach: 0.0,
    }
}

const fn town(name: &'static str, at: P, turn: f32, reach: f32) -> Quarter {
    Quarter {
        name,
        at,
        turn,
        block: [8.0, 6.0],
        kind: Kind::Town,
        reach,
    }
}

/// The quarters of Saltmere, then the island's towns.
pub const QUARTERS: [Quarter; 37] = [
    quarter("Glass Quarter", [136.0, 26.0], 6.0, [9.0, 6.6], Kind::Center),
    quarter("Exchange", [128.0, -24.0], 6.0, [9.0, 6.6], Kind::Center),
    quarter("Mercer Park", [92.0, 2.0], 6.0, [12.0, 12.0], Kind::Park),
    quarter("Old Harbor", [194.0, -40.0], -14.0, [7.0, 5.0], Kind::Old),
    quarter("Ferrygate", [160.0, -74.0], -14.0, [8.0, 5.4], Kind::Mid),
    quarter("Northgate", [108.0, -78.0], 3.0, [8.6, 5.4], Kind::Mid),
    quarter("Cannery Row", [248.0, -52.0], 5.0, [13.0, 9.0], Kind::Works),
    quarter("Drydock", [306.0, -26.0], -20.0, [14.0, 10.0], Kind::Works),
    quarter("Kestrel Heights", [226.0, -104.0], 20.0, [9.4, 6.2], Kind::Homes),
    quarter("Larkfield", [160.0, -126.0], 11.0, [9.4, 6.2], Kind::Homes),
    quarter("Easterly", [290.0, -92.0], -9.0, [9.4, 6.2], Kind::Homes),
    quarter("Headland", [352.0, -46.0], 30.0, [9.4, 6.4], Kind::Homes),
    quarter("Millrace", [74.0, 42.0], -8.0, [8.0, 5.4], Kind::Mid),
    quarter("Wendside", [112.0, 88.0], 14.0, [8.0, 5.4], Kind::Mid),
    quarter("Southbank", [158.0, 104.0], -18.0, [8.0, 5.4], Kind::Mid),
    quarter("Brine Street", [196.0, 144.0], 4.0, [7.0, 5.0], Kind::Old),
    quarter("Halyard Marina", [250.0, 148.0], -5.0, [8.4, 5.6], Kind::Mid),
    quarter("Lantern Point", [318.0, 150.0], 12.0, [10.0, 7.0], Kind::Resort),
    quarter("Saint Orsa", [148.0, 156.0], -10.0, [8.8, 5.8], Kind::Homes),
    quarter("Copper Fields", [206.0, 196.0], 2.0, [9.4, 6.2], Kind::Homes),
    quarter("Tannery", [92.0, 132.0], 24.0, [9.0, 6.0], Kind::Homes),
    quarter("Seagrass", [270.0, 194.0], -14.0, [9.4, 6.4], Kind::Homes),
    quarter("Westmoor", [34.0, -8.0], -6.0, [9.4, 6.2], Kind::Homes),
    quarter("Fairview", [52.0, -56.0], 15.0, [9.4, 6.2], Kind::Homes),
    quarter("Tern Lanes", [32.0, 92.0], -20.0, [9.4, 6.2], Kind::Homes),
    quarter("Orchard Hill", [96.0, -126.0], -14.0, [9.4, 6.2], Kind::Homes),
    town("Fennick", [38.0, -316.0], 12.0, 26.0),
    town("Port Olwen", [-390.0, 122.0], 38.0, 24.0),
    town("Marram", [-62.0, 276.0], -4.0, 28.0),
    town("Tarnside", [-116.0, 52.0], -9.0, 15.0),
    town("Easterhope", [326.0, -240.0], 24.0, 21.0),
    town("Skerry Cross", [-236.0, 262.0], 18.0, 19.0),
    town("Wickery", [2.0, -188.0], -12.0, 17.0),
    town("Upper Wend", [-34.0, 74.0], 21.0, 13.0),
    town("Ashlow", [44.0, 222.0], 31.0, 15.0),
    town("Halesfoot", [-128.0, -256.0], 8.0, 14.0),
    town("Stack", [-404.0, -54.0], -24.0, 13.0),
];

/// How many of [`QUARTERS`] are the city's.
pub const CITY: usize = 26;

impl Quarter {
    /// The point `u` blocks along and `v` across from its middle, where its streets run: a little bent among houses.
    pub fn map(&self, u: f32, v: f32) -> P {
        let (s, c) = self.turn.to_radians().sin_cos();
        let (x, z) = (u * self.block[0], v * self.block[1]);
        let p = [self.at[0] + x * c - z * s, self.at[1] + x * s + z * c];
        let bend = match self.kind {
            Kind::Homes => 4.6,
            Kind::Town => 3.0,
            Kind::Old => 1.4,
            Kind::Resort => 2.0,
            _ => 0.0,
        };
        if bend == 0.0 {
            return p;
        }
        [
            p[0] + bend * noise(p[0] / 27.0, p[1] / 27.0, 201),
            p[1] + bend * noise(p[0] / 27.0, p[1] / 27.0, 202),
        ]
    }
}

/// What the city's outer quarters reach to.
pub const BOUNDS: [P; 12] = [
    [20.0, -112.0],
    [76.0, -152.0],
    [168.0, -156.0],
    [262.0, -134.0],
    [346.0, -104.0],
    [396.0, -44.0],
    [396.0, 110.0],
    [348.0, 196.0],
    [270.0, 226.0],
    [150.0, 222.0],
    [46.0, 158.0],
    [4.0, 60.0],
];

/// The highway round the island, over the mouth of the bay, and its branch through the city.
pub const RING: [P; 30] = [
    [352.0, 66.0],
    [356.0, 14.0],
    [366.0, -46.0],
    [338.0, -110.0],
    [270.0, -152.0],
    [190.0, -178.0],
    [120.0, -188.0],
    [60.0, -228.0],
    [-20.0, -256.0],
    [-90.0, -262.0],
    [-160.0, -272.0],
    [-240.0, -300.0],
    [-330.0, -286.0],
    [-396.0, -226.0],
    [-412.0, -150.0],
    [-394.0, -84.0],
    [-372.0, -24.0],
    [-322.0, 24.0],
    [-318.0, 76.0],
    [-352.0, 134.0],
    [-300.0, 184.0],
    [-262.0, 236.0],
    [-196.0, 288.0],
    [-110.0, 272.0],
    [-30.0, 254.0],
    [40.0, 262.0],
    [120.0, 262.0],
    [200.0, 226.0],
    [290.0, 208.0],
    [338.0, 130.0],
];
pub const SPUR: [P; 8] = [
    [120.0, -188.0],
    [112.0, -150.0],
    [82.0, -106.0],
    [70.0, -40.0],
    [58.0, 14.0],
    [56.0, 80.0],
    [70.0, 150.0],
    [120.0, 262.0],
];

/// The country roads: from and to where.
pub const LINKS: [(P, P); 27] = [
    ([38.0, -316.0], [60.0, -228.0]),
    ([38.0, -316.0], [190.0, -178.0]),
    ([2.0, -188.0], [-20.0, -256.0]),
    ([2.0, -188.0], [52.0, -100.0]),
    ([-128.0, -256.0], [2.0, -188.0]),
    ([326.0, -240.0], [270.0, -152.0]),
    ([326.0, -240.0], [410.0, -130.0]),
    ([410.0, -130.0], [366.0, -46.0]),
    ([-116.0, 52.0], [-34.0, 74.0]),
    ([-34.0, 74.0], [12.0, 66.0]),
    ([-116.0, 52.0], [-318.0, 76.0]),
    ([-390.0, 122.0], [-352.0, 134.0]),
    ([-404.0, -54.0], [-394.0, -84.0]),
    ([-404.0, -54.0], [-372.0, -24.0]),
    ([-62.0, 276.0], [-30.0, 254.0]),
    ([-62.0, 276.0], [-236.0, 262.0]),
    ([44.0, 222.0], [40.0, 262.0]),
    ([44.0, 222.0], [-34.0, 74.0]),
    ([30.0, 400.0], [40.0, 262.0]),
    ([44.0, 222.0], [56.0, 150.0]),
    ([-236.0, 262.0], [-116.0, 52.0]),
    ([-116.0, 52.0], [-92.0, -30.0]),
    ([-92.0, -30.0], [2.0, -188.0]),
    ([-92.0, -30.0], [6.0, -20.0]),
    ([-128.0, -256.0], [-92.0, -30.0]),
    ([-330.0, -250.0], [-372.0, -24.0]),
    ([-262.0, 236.0], [-390.0, 122.0]),
];

/// The words streets are named from.
#[rustfmt::skip]
pub const WORDS: [&str; 72] = [
    "Alder", "Anchor", "Aster", "Barrow", "Beacon", "Bellwether", "Birch", "Bramble", "Brine", "Buoy", "Candle",
    "Canning", "Carver", "Chandler", "Cinder", "Clement", "Cobble", "Cooper", "Copper", "Curlew", "Delphine", "Dory",
    "Dunlin", "Ember", "Fallow", "Fathom", "Fennel", "Finch", "Gannet", "Garnet", "Glass", "Hawser", "Hazel",
    "Heron", "Hollis", "Juniper", "Keel", "Kelp", "Kittiwake", "Lantern", "Larch", "Linden", "Mallow", "Marlin",
    "Mason", "Mercer", "Merrow", "Mill", "Netmaker", "Oar", "Orchard", "Osprey", "Petrel", "Plover", "Quarry",
    "Quill", "Rowan", "Saffron", "Sailmaker", "Sable", "Schooner", "Sorrel", "Spindle", "Tallow", "Tanner", "Teasel",
    "Thistle", "Tiller", "Vesper", "Willet", "Windlass", "Yarrow",
];
