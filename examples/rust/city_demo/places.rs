//! What's marked on the map: its places, sorted as the legend lists them, and the names of the island's regions.

use super::land::P;

/// A kind of place: its name in the legend, its class on the page (which has its color and its icon), and from how far
/// off its places show.
pub struct Sort {
    pub name: &'static str,
    pub class: &'static str,
    pub far: f32,
}

const fn sort(name: &'static str, class: &'static str, far: f32) -> Sort {
    Sort { name, class, far }
}

pub const SORTS: [Sort; 9] = [
    sort("Story", "story", 9000.0),
    sort("Odd jobs", "side", 900.0),
    sort("Safehouses", "home", 9000.0),
    sort("Food", "food", 420.0),
    sort("Shops", "shop", 420.0),
    sort("Garages and fuel", "car", 420.0),
    sort("Hospitals", "care", 620.0),
    sort("Ferries and buses", "travel", 1100.0),
    sort("Sights", "sight", 1100.0),
];

pub struct Place {
    pub name: &'static str,
    pub sort: usize,
    pub at: P,
    /// A line about it, for its card.
    pub about: &'static str,
}

const fn place(sort: usize, name: &'static str, at: P, about: &'static str) -> Place {
    Place { name, sort, at, about }
}

pub const PLACES: [Place; 55] = [
    place(
        0,
        "Paper Trail",
        [141.0, 34.0],
        "Dell has a name, and an hour to use it.",
    ),
    place(0, "The Long Pier", [204.0, -31.0], "Meet Rosa where the lights stop."),
    place(0, "Cold Water", [-108.0, 50.0], "Something came up in Hallow Water."),
    place(
        0,
        "Lights Out",
        [30.0, 398.0],
        "Get to the lighthouse before the boat does.",
    ),
    place(
        1,
        "A Cat Named Admiral",
        [226.0, -100.0],
        "Last seen on a roof. Any roof.",
    ),
    place(
        1,
        "Slow Freight",
        [306.0, -20.0],
        "One crate, no questions, no potholes.",
    ),
    place(
        1,
        "Bell, Book, Bakery",
        [-392.0, 116.0],
        "The baker's bell is missing again.",
    ),
    place(1, "Night Shift", [40.0, -312.0], "Hold the counter until six."),
    place(
        1,
        "The Surveyor's Bet",
        [-106.0, -244.0],
        "The top of the Stacks, by road, in one go.",
    ),
    place(2, "Harbor Loft", [184.0, -36.0], "Your place over the chandler's."),
    place(2, "Boathouse", [-122.0, 44.0], "Quiet, damp, and nobody knows."),
    place(2, "Room Nine", [298.0, 188.0], "Weekly rates, sea view, no names."),
    place(3, "Kettle & Crab", [189.0, -46.0], "Chowder until it runs out."),
    place(3, "Mill Café", [78.0, 38.0], "Second cup's free on market days."),
    place(3, "The Tilting Table", [168.0, 100.0], "Order anything but the eel."),
    place(3, "Brine Street Fry", [252.0, 160.0], "Open late, loud, worth it."),
    place(3, "Orsa's", [154.0, 182.0], "Everyone's grandmother cooks here."),
    place(3, "Last Orders", [-60.0, 280.0], "Marram's only bar with a view."),
    place(3, "Wickery Arms", [4.0, -186.0], "Pies, and a fire in winter."),
    place(
        4,
        "Topside Outfitters",
        [131.0, 20.0],
        "Coats for people who own boats.",
    ),
    place(
        4,
        "Brine Street Market",
        [240.0, 158.0],
        "If it's lost, it's for sale here.",
    ),
    place(
        4,
        "Second Hand Clocks",
        [164.0, -70.0],
        "All of them right twice a day.",
    ),
    place(4, "Halyard Supply", [248.0, 142.0], "Rope, paint, and advice."),
    place(4, "Fennick Stores", [34.0, -320.0], "Post office, hardware, gossip."),
    place(
        5,
        "Drydock Motors",
        [298.0, -34.0],
        "They don't ask where the dents came from.",
    ),
    place(5, "Quayside Fuel", [214.0, -52.0], "The cheapest on the bay."),
    place(5, "Northgate Garage", [112.0, -82.0], "Fixed by five, mostly."),
    place(
        5,
        "Ring Road Services",
        [122.0, 247.5],
        "The last fuel before the west.",
    ),
    place(5, "Lakeside Garage", [-110.0, 58.0], "Tow truck on call."),
    place(5, "Tern Lanes Fuel", [38.0, 86.0], "Air's free."),
    place(6, "Saint Orsa General", [144.0, 190.0], "The island's biggest."),
    place(6, "Northgate Clinic", [101.0, -73.0], "Walk in, or be carried."),
    place(
        6,
        "Port Olwen Cottage Hospital",
        [-386.0, 127.0],
        "Two beds and a very good nurse.",
    ),
    place(
        7,
        "Gull Bay Ferry",
        [180.0, 12.0],
        "Across the bay every twenty minutes.",
    ),
    place(7, "Halyard Quay", [246.0, 134.0], "The ferry's south side."),
    place(7, "Olwen Ferry", [-402.0, 124.0], "To the Outer Holms, when it's calm."),
    place(7, "Saltmere Coaches", [122.0, -30.0], "Round the island in two hours."),
    place(7, "Fennick Landing", [30.0, -326.0], "The mail boat, mornings."),
    place(8, "The Glass Stair", [148.0, 16.0], "Ninety floors, one elevator."),
    place(8, "Mercer Bandstand", [92.0, 2.0], "Brass on Sundays."),
    place(8, "Spit Light", [32.0, 404.0], "Lit since the wreck of the Dunlin."),
    place(8, "Stackhead", [-300.0, -190.0], "The top of the island."),
    place(8, "Hallow Water", [-92.0, 26.0], "Deeper than anyone's measured."),
    place(
        5,
        "Last Chance Fuel",
        [322.0, -230.0],
        "It really is, if you're going into the red.",
    ),
    place(7, "Kestrel Field", [394.0, -110.0], "Two flights a day, wind allowing."),
    place(8, "Drowned Bell", [390.0, 48.0], "You can hear it at low tide."),
    place(8, "The Gate", [353.0, 66.0], "The whole city, from the middle."),
    place(8, "Skald Arch", [-151.0, -276.0], "One arch, and a long way down."),
    place(8, "Holm Crossing", [-462.0, 98.0], "Closed when the wind sings in it."),
    place(8, "The Kilns", [286.0, -206.0], "Red rock, and no shade at all."),
    place(8, "The Big Wheel", [312.0, 212.0], "Best at dusk."),
    place(8, "Last Light", [564.0, 388.0], "Where the road runs out."),
    place(
        8,
        "Ashlow Stones",
        [52.0, 218.0],
        "Older than the roads that miss them.",
    ),
    place(8, "Skerry Lookout", [-250.0, 276.0], "Seals, most days."),
    place(8, "Easterhope Beacon", [340.0, -250.0], "First light on the island."),
];

/// A stretch of country or water: its name, where the name's laid, and its class on the page.
pub const REGIONS: [(&str, P, &str); 20] = [
    ("Saltmere", [150.0, -34.0], "city-name"),
    ("The Stacks", [-262.0, -150.0], "region"),
    ("Hallow Fells", [-180.0, 118.0], "region"),
    ("The Redlands", [292.0, -196.0], "region"),
    ("Kestrel Head", [420.0, -160.0], "region"),
    ("Halden Wood", [-356.0, 186.0], "region"),
    ("Skerry Fen", [-164.0, 348.0], "region"),
    ("Orsa Vale", [118.0, 206.0], "region"),
    ("Lantern Keys", [494.0, 296.0], "region"),
    ("Cinder Isle", [196.0, -376.0], "region"),
    ("The Levels", [-36.0, -90.0], "region"),
    ("Marram Down", [-130.0, 206.0], "region"),
    ("The Spit", [36.0, 352.0], "region"),
    ("Gull Bay", [252.0, 50.0], "water"),
    ("Hallow Water", [-92.0, 12.0], "water small"),
    ("Northern Sound", [-60.0, -430.0], "water"),
    ("Saint Orsa's Sea", [250.0, 380.0], "water"),
    ("The Westerly", [-540.0, -90.0], "water"),
    ("Outer Holms", [-546.0, 56.0], "region"),
    ("Skald Fjord", [-150.0, -300.0], "water small"),
];

/// Where the player's car starts: by the north end of the bridge over the bay.
pub const START: P = [357.0, -4.0];
