//! What's on: made up, all of it.

pub struct Show {
    pub name: &'static str,
    pub facts: &'static str,
    pub story: &'static str,
    /// How long it is, in seconds.
    pub length: f64,
    /// The picture, whose parts move while the show plays.
    pub art: &'static str,
}

pub const SHOWS: [Show; 8] = [
    Show {
        name: "The Last Lighthouse",
        facts: "Drama · 1 h 34 min",
        story: "The light has been automatic for years. Its keeper hasn't told anyone that it isn't.",
        length: 5640.0,
        art: include_str!("../shows/lighthouse.svg"),
    },
    Show {
        name: "Night Train North",
        facts: "Mystery · 6 parts",
        story: "Eleven people board. Twelve order breakfast.",
        length: 2820.0,
        art: include_str!("../shows/train.svg"),
    },
    Show {
        name: "Low Orbit",
        facts: "Comedy · 8 parts",
        story: "Two repair workers share one small satellite, one large window and no privacy.",
        length: 1500.0,
        art: include_str!("../shows/orbit.svg"),
    },
    Show {
        name: "Small Hours",
        facts: "Documentary · 58 min",
        story: "A city between two and five in the morning, told by the people who keep it running.",
        length: 3480.0,
        art: include_str!("../shows/hours.svg"),
    },
    Show {
        name: "Paper Boats",
        facts: "Family · 1 h 12 min",
        story: "Three letters, folded and sent downriver, and the summer it takes for an answer.",
        length: 4320.0,
        art: include_str!("../shows/boats.svg"),
    },
    Show {
        name: "Above the Weather",
        facts: "Nature · 4 parts",
        story: "What lives where the clouds stop, filmed by those with the patience to wait for it.",
        length: 3000.0,
        art: include_str!("../shows/cloud.svg"),
    },
    Show {
        name: "Ember",
        facts: "Slow TV · 3 h",
        story: "A fire, some trees, and nothing else happens. Best with the lights off.",
        length: 10800.0,
        art: include_str!("../shows/ember.svg"),
    },
    Show {
        name: "Dune Post",
        facts: "Adventure · 1 h 48 min",
        story: "The mail goes by kite now. Somebody has to hold the other end.",
        length: 6480.0,
        art: include_str!("../shows/dune.svg"),
    },
];

/// The rows, by their shows' places in [`SHOWS`].
pub const ROWS: [(&str, &[usize]); 3] = [
    ("Go on watching", &[0, 4, 2]),
    ("For a dark evening", &[6, 1, 3, 0, 7, 2]),
    ("With the whole couch", &[5, 7, 4, 2, 1, 6]),
];
