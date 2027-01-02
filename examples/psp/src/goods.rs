//! What the market sells, and the pictures of it.

/// A thing to buy. `art` is what goes in an SVG 48 by 48.
pub struct Good {
    pub name: &'static str,
    pub about: &'static str,
    pub price: u32,
    pub art: &'static str,
}

/// The stalls, each with its things.
pub const STALLS: [(&str, [Good; 4]); 3] = [
    (
        "Food",
        [
            Good {
                name: "Squid skewer",
                about: "Grilled over driftwood. The sauce is a family secret, badly kept.",
                price: 12,
                art: "<path d='M8 42L40 8' stroke='#c9a26a' stroke-width='2.500' stroke-linecap='round'/><ellipse cx='17' cy='32' rx='8' ry='6' fill='#e8765a' transform='rotate(-45 17 32)'/><ellipse cx='25' cy='24' rx='8' ry='6' fill='#f08c66' transform='rotate(-45 25 24)'/><ellipse cx='33' cy='15' rx='7' ry='5' fill='#e8765a' transform='rotate(-45 33 15)'/>",
            },
            Good {
                name: "Dumplings",
                about: "Six to a basket. Nobody has ever eaten only five.",
                price: 18,
                art: "<ellipse cx='24' cy='34' rx='19' ry='8' fill='#8a5a34'/><ellipse cx='24' cy='31' rx='19' ry='8' fill='#c9a26a'/><path d='M8 29q0-9 8-9t8 9z' fill='#fbf2dc'/><path d='M24 29q0-9 8-9t8 9z' fill='#fbf2dc'/><path d='M15 25q0-11 9-11t9 11z' fill='#fff9ea'/><path d='M21 15l3-4 3 4z' fill='#fff9ea'/>",
            },
            Good {
                name: "Moon melon",
                about: "Sweetest at the full moon, and only watery at the new one.",
                price: 9,
                art: "<path d='M5 17h38a19 19 0 0 1-38 0z' fill='#3f9e62'/><path d='M8 17h32a16 16 0 0 1-32 0z' fill='#fbf2dc'/><path d='M10 17h28a14 14 0 0 1-28 0z' fill='#ef5a6a'/><path d='M17 21v3M24 23v3M31 21v3' stroke='#3a1420' stroke-width='2.500' stroke-linecap='round'/>",
            },
            Good {
                name: "Smoke tea",
                about: "Tastes of a campfire you weren't invited to.",
                price: 6,
                art: "<path d='M10 22h24v10a10 10 0 0 1-10 10h-4a10 10 0 0 1-10-10z' fill='#5a8fd8'/><path d='M34 26h3a4 4 0 0 1 0 8h-3' stroke='#5a8fd8' stroke-width='3' fill='none'/><ellipse cx='22' cy='22' rx='12' ry='4' fill='#8a4a24'/><path d='M18 15q-3-3 0-6M26 15q3-3 0-6' stroke='#cdbfe8' stroke-width='2' fill='none' stroke-linecap='round'/>",
            },
        ],
    ),
    (
        "Gear",
        [
            Good {
                name: "Storm boots",
                about: "Dry inside in any weather, so take off wet socks first.",
                price: 60,
                art: "<path d='M16 6h14v22l10 5q4 2 4 8H16z' fill='#e0b23c'/><path d='M16 37h28v5H16z' fill='#6a4a1c'/><path d='M16 6h14v5H16z' fill='#f7d774'/>",
            },
            Good {
                name: "Paper kite",
                about: "Scouts ahead for you. It can't keep a secret from the wind.",
                price: 25,
                art: "<path d='M26 4L42 20 22 32 10 14z' fill='#ef5a6a'/><path d='M26 4L22 32 10 14z' fill='#f58a7a'/><path d='M22 32q-6 4-2 8t-6 5' stroke='#ffd27a' stroke-width='2' fill='none' stroke-linecap='round'/><path d='M26 4L22 32M10 14L42 20' stroke='#7a2430' stroke-width='1.500'/>",
            },
            Good {
                name: "Long hook",
                about: "For boats, hats, and the top shelf.",
                price: 40,
                art: "<path d='M10 44L30 16' stroke='#a8764a' stroke-width='4' stroke-linecap='round'/><path d='M29 17q8-10 1-12t-9 5' stroke='#c3cde0' stroke-width='3.500' fill='none' stroke-linecap='round'/>",
            },
            Good {
                name: "Fog lamp",
                about: "Doesn't clear the fog. It does make friends with it.",
                price: 75,
                art: "<path d='M16 12q8-10 16 0' stroke='#b98a3a' stroke-width='3' fill='none'/><rect x='14' y='12' width='20' height='5' rx='2' fill='#b98a3a'/><rect x='16' y='17' width='16' height='18' rx='3' fill='#bfe6ea'/><circle cx='24' cy='26' r='5' fill='#fff3c4'/><rect x='13' y='35' width='22' height='6' rx='2' fill='#b98a3a'/>",
            },
        ],
    ),
    (
        "Charms",
        [
            Good {
                name: "Quiet bell",
                about: "Rings only for people who are about to be late.",
                price: 30,
                art: "<path d='M24 6a12 12 0 0 1 12 12q0 12 5 16H7q5-4 5-16A12 12 0 0 1 24 6z' fill='#e8c04c'/><circle cx='24' cy='38' r='4' fill='#b98a3a'/><rect x='6' y='32' width='36' height='4' rx='2' fill='#c99a34'/><circle cx='24' cy='6' r='3' fill='#b98a3a'/>",
            },
            Good {
                name: "Paper fox",
                about: "Folded from a page of somebody's diary. It knows things.",
                price: 45,
                art: "<path d='M6 10l12 8h12l12-8-4 20-14 12-14-12z' fill='#f0884a'/><path d='M6 10l12 8-8 12zM42 10l-12 8 8 12z' fill='#d86a30'/><path d='M10 30l14 12 14-12-14 4z' fill='#fff3e0'/><circle cx='18' cy='25' r='2' fill='#2a1420'/><circle cx='30' cy='25' r='2' fill='#2a1420'/>",
            },
            Good {
                name: "Comet jar",
                about: "The comet's a small one. Feed it wishes.",
                price: 90,
                art: "<rect x='16' y='5' width='16' height='6' rx='2' fill='#a8764a'/><path d='M14 11h20q6 6 6 16v8a8 8 0 0 1-8 8H16a8 8 0 0 1-8-8v-8q0-10 6-16z' fill='#3c5a9e'/><path d='M12 34Q20 32 27 24' stroke='#9fd0ff' stroke-width='4' stroke-linecap='round' fill='none'/><circle cx='29' cy='22' r='5' fill='#fff3c4'/>",
            },
            Good {
                name: "Odd button",
                about: "From the coat of a giant. The giant has not asked for it yet.",
                price: 15,
                art: "<circle cx='24' cy='24' r='18' fill='#4aa89a'/><circle cx='24' cy='24' r='13' fill='#66c4b4'/><circle cx='19' cy='19' r='2.500' fill='#1c4a44'/><circle cx='29' cy='19' r='2.500' fill='#1c4a44'/><circle cx='19' cy='29' r='2.500' fill='#1c4a44'/><circle cx='29' cy='29' r='2.500' fill='#1c4a44'/>",
            },
        ],
    ),
];
