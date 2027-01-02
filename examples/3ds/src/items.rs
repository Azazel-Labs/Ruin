//! What's in the satchel.

pub struct Item {
    pub name: &'static str,
    pub kind: &'static str,
    pub about: &'static str,
    /// How many there are at the start.
    pub count: u32,
    /// What one sells for.
    pub price: u32,
    /// Whether using it puts it on or takes it off, rather than using it up.
    pub worn: bool,
    /// Its picture, 48 by 48: what goes in an `<svg>`.
    pub art: &'static str,
}

pub const ITEMS: [Item; 8] = [
    Item {
        name: "Storm Lantern",
        kind: "Tool",
        about: "Stays lit in any wind. Moths follow whoever carries it.",
        count: 1,
        price: 120,
        worn: true,
        art: r##"<path d="M17 12a7 7 0 0 1 14 0" fill="none" stroke="#b98a3a" stroke-width="3"/><rect x="14" y="12" width="20" height="5" rx="2" fill="#b98a3a"/><rect x="15" y="17" width="18" height="20" rx="4" fill="#f0a430"/><path d="M24 20c4 5 5 7 5 9a5 5 0 0 1-10 0c0-2 1-4 5-9z" fill="#fff3c4"/><rect x="12" y="37" width="24" height="6" rx="2" fill="#8f6627"/>"##,
    },
    Item {
        name: "Spyglass",
        kind: "Tool",
        about: "Shows ships a day before they reach the bay.",
        count: 1,
        price: 90,
        worn: true,
        art: r##"<path d="M8 33l5 7 10-7-5-7z" fill="#8f6627"/><path d="M17 26l7 9 10-7-7-9z" fill="#c98a22"/><path d="M26 18l9 11 8-6-9-12z" fill="#f5b544"/><path d="M34 11l9 12 2-2-9-12z" fill="#bfe4ee"/>"##,
    },
    Item {
        name: "Compass",
        kind: "Charm",
        about: "Points to the last place you were happy, which is rarely north.",
        count: 1,
        price: 75,
        worn: true,
        art: r##"<circle cx="24" cy="25" r="18" fill="#c98a22"/><circle cx="24" cy="25" r="14" fill="#f4ecd6"/><path d="M24 14l4 11h-8z" fill="#c8503c"/><path d="M24 36l4-11h-8z" fill="#3a4c92"/><circle cx="24" cy="25" r="2" fill="#231500"/><rect x="21" y="3" width="6" height="5" rx="2" fill="#8f6627"/>"##,
    },
    Item {
        name: "Sea Tonic",
        kind: "Potion",
        about: "Tastes of salt and mint. Mends what a wave has broken.",
        count: 3,
        price: 15,
        worn: false,
        art: r##"<rect x="19" y="4" width="10" height="7" rx="2" fill="#b98a3a"/><path d="M20 11h8v8l9 14a7 7 0 0 1-6 11H17a7 7 0 0 1-6-11l9-14z" fill="#bfe4ee"/><path d="M15 29h18l3 5a6 6 0 0 1-5 9H17a6 6 0 0 1-5-9z" fill="#3fb6a8"/><circle cx="21" cy="36" r="2" fill="#d6fff4"/><circle cx="28" cy="33" r="1.5" fill="#d6fff4"/>"##,
    },
    Item {
        name: "Moon Pearl",
        kind: "Treasure",
        about: "Glows when the tide turns. The jeweler asks about it often.",
        count: 2,
        price: 60,
        worn: false,
        art: r##"<path d="M5 26a19 17 0 0 0 38 0z" fill="#8a6fb5"/><path d="M5 26a19 15 0 0 1 38 0z" fill="#b79ad8"/><path d="M12 26a12 9 0 0 1 24 0z" fill="#6a4f86"/><circle cx="24" cy="23" r="7" fill="#fdf8ea"/><circle cx="22" cy="21" r="2" fill="#fff"/>"##,
    },
    Item {
        name: "Salt Bread",
        kind: "Food",
        about: "Baked this morning. The gulls already know you have it.",
        count: 4,
        price: 4,
        worn: false,
        art: r##"<path d="M6 30c0-10 8-16 18-16s18 6 18 16c0 4-3 6-6 6H12c-3 0-6-2-6-6z" fill="#d99a4a"/><path d="M15 20l5 8M23 18l5 9M31 20l4 7" stroke="#f7dca4" stroke-width="3" stroke-linecap="round" fill="none"/>"##,
    },
    Item {
        name: "Rope",
        kind: "Tool",
        about: "Twelve arms of good hemp. It has never let anybody down.",
        count: 1,
        price: 20,
        worn: true,
        art: r##"<circle cx="24" cy="24" r="14" fill="none" stroke="#a87a3c" stroke-width="10"/><circle cx="24" cy="24" r="14" fill="none" stroke="#e0bd84" stroke-width="3"/><path d="M35 33l7 9" stroke="#a87a3c" stroke-width="5" stroke-linecap="round"/>"##,
    },
    Item {
        name: "Old Chart",
        kind: "Map",
        about: "Half of it is wrong. Nobody agrees which half.",
        count: 1,
        price: 45,
        worn: false,
        art: r##"<path d="M6 12l12-4 12 4 12-4v28l-12 4-12-4-12 4z" fill="#f0dfb8"/><path d="M18 8v28M30 12v28" stroke="#c9ae78" stroke-width="2" fill="none"/><path d="M11 30c5-1 6-9 12-8s5 8 9 3" stroke="#c8503c" stroke-width="2" fill="none"/><path d="M33 17l5 5M38 17l-5 5" stroke="#c8503c" stroke-width="2.500" fill="none"/>"##,
    },
];
