//! Where there is to sail to.

pub struct Place {
    pub name: &'static str,
    pub far: &'static str,
    pub about: &'static str,
    /// The postcard's picture, 360 by 220: what goes in an `<svg>`.
    pub art: &'static str,
}

pub const PLACES: [Place; 6] = [
    Place {
        name: "Gull Rock",
        far: "A day's sail",
        about: "The keeper trades lamp oil for news. Bring good news.",
        art: r##"<rect width="360" height="220" fill="#f2a65a"/><rect width="360" height="90" fill="#e8795a"/><circle cx="262" cy="112" r="34" fill="#ffe3a0"/><rect y="140" width="360" height="80" fill="#2f5d8c"/><path d="M60 146c10-34 40-52 78-52s74 22 86 52z" fill="#4a3a52"/><path d="M128 96l6-62h20l6 62z" fill="#f4ecd6"/><path d="M131 66h26l2 16h-30z" fill="#c8503c"/><rect x="132" y="22" width="24" height="12" rx="2" fill="#ffe08a"/><path d="M128 22l16-12 16 12z" fill="#4a3a52"/><path d="M236 62q8-9 15 0q8-9 15 0M276 44q6-7 12 0q6-7 12 0" stroke="#4a3a52" stroke-width="3" fill="none"/><path d="M240 160h60M224 174h92M250 188h44" stroke="#ffe3a0" stroke-width="4" stroke-linecap="round"/>"##,
    },
    Place {
        name: "The Glass Reef",
        far: "Three days",
        about: "The coral rings when a shoal goes by. Nobody has found the tune.",
        art: r##"<rect width="360" height="220" fill="#1f8a9c"/><rect width="360" height="70" fill="#3fb6b8"/><path d="M40 0l-30 150h60l20-150zM180 0l-14 170h70l-10-170zM300 0l20 140h40v-140z" fill="#7fe0d6" opacity=".25"/><path d="M0 184c60-24 120-12 180 0s130 12 180-8v44H0z" fill="#e8c98a"/><path d="M62 192c-8-40 4-60-10-84M62 170c12-14 10-30 20-44M62 158c-16-8-20-22-34-28" stroke="#f0708a" stroke-width="9" stroke-linecap="round" fill="none"/><path d="M286 192c0-34 14-44 8-76M288 164c-14-10-14-28-26-36M291 148c12-6 16-20 28-24" stroke="#f5b544" stroke-width="9" stroke-linecap="round" fill="none"/><path d="M150 96c16-16 44-16 58 0c-14 16-42 16-58 0z" fill="#ffd27a"/><path d="M150 96l-18-12v24z" fill="#ffd27a"/><circle cx="194" cy="92" r="3" fill="#231500"/><path d="M206 136c10-10 28-10 38 0c-10 10-28 10-38 0z" fill="#fdf8ea"/><path d="M206 136l-12-8v16z" fill="#fdf8ea"/><circle cx="120" cy="60" r="5" fill="#d6fff4"/><circle cx="132" cy="40" r="3" fill="#d6fff4"/>"##,
    },
    Place {
        name: "Foghorn Strait",
        far: "Four days",
        about: "Steer by ear. The left cliff hums, and the right one doesn't.",
        art: r##"<rect width="360" height="220" fill="#aab8c8"/><path d="M0 40l70-20 40 70 14 70 -20 60H0z" fill="#5a6a80"/><path d="M360 20l-60 10-52 66-8 60 24 64h96z" fill="#44536a"/><rect y="164" width="360" height="56" fill="#6f8ba6"/><path d="M152 168h64l-12 20h-42z" fill="#8f3a2c"/><path d="M184 166V96l34 58h-34zM180 160v-52l-24 52z" fill="#f4ecd6"/><path d="M-20 120h180M120 138h260M-10 176h140M210 192h170" stroke="#e6edf4" stroke-width="16" stroke-linecap="round" opacity=".55"/>"##,
    },
    Place {
        name: "Cinder Isle",
        far: "Six days",
        about: "Warm sand, warm sea, warm wind. Don't sit down for long.",
        art: r##"<rect width="360" height="220" fill="#3a2348"/><rect y="70" width="360" height="100" fill="#7a3350"/><path d="M60 170L150 58h52l98 112z" fill="#2a1a34"/><path d="M150 58h52l-10 14-12-6-10 10-10-8z" fill="#ff8a3c"/><path d="M172 74c-4 30 12 40 4 96" stroke="#ff8a3c" stroke-width="7" fill="none" stroke-linecap="round"/><path d="M186 70c10 26 4 44 30 70" stroke="#ffb45a" stroke-width="5" fill="none" stroke-linecap="round"/><circle cx="178" cy="34" r="16" fill="#6a4a5e"/><circle cx="200" cy="22" r="20" fill="#7c5a6c"/><circle cx="226" cy="14" r="14" fill="#8c6a7a"/><rect y="168" width="360" height="52" fill="#1f2c58"/><path d="M150 184h60M136 196h84M160 208h40" stroke="#ff8a3c" stroke-width="4" stroke-linecap="round"/>"##,
    },
    Place {
        name: "Winter Harbor",
        far: "Nine days",
        about: "The ice sings at night, and the inn has eleven kinds of soup.",
        art: r##"<rect width="360" height="220" fill="#101d42"/><path d="M0 60c60-50 120 20 190-20s120-20 170-30v50c-60 0-110 10-170 40S60 80 0 110z" fill="#3fb6a8" opacity=".55"/><path d="M0 90c70-40 140 20 210-14s110-16 150-20v24c-50 4-90 10-150 34S70 110 0 128z" fill="#8a6fb5" opacity=".5"/><path d="M0 168l50-62 36 40 30-26 48 48z" fill="#dfeaf6"/><path d="M210 168l54-84 40 46 20-18 36 40v16z" fill="#c4d6ea"/><path d="M264 84l-20 84h-34zM50 106l-12 62H0z" fill="#fff"/><rect y="166" width="360" height="54" fill="#1f3a6c"/><path d="M140 166v-22l18-14 18 14v22z" fill="#8f3a2c"/><path d="M134 146l24-20 24 20z" fill="#fff"/><rect x="152" y="148" width="12" height="12" fill="#ffd27a"/><circle cx="30" cy="30" r="2" fill="#fff"/><circle cx="120" cy="20" r="2" fill="#fff"/><circle cx="330" cy="70" r="2" fill="#fff"/>"##,
    },
    Place {
        name: "The Market Raft",
        far: "Wherever it is",
        about: "It drifts. Ask three captains and sail between their answers.",
        art: r##"<rect width="360" height="220" fill="#8fd0e0"/><circle cx="60" cy="48" r="24" fill="#fff3c4"/><path d="M220 50a18 18 0 0 1 34-6a16 16 0 0 1 24 14h-70z" fill="#fff"/><rect y="150" width="360" height="70" fill="#2f7d9c"/><rect x="40" y="144" width="280" height="16" rx="4" fill="#8f6627"/><path d="M60 144v-46h70v46zM146 144v-58h70v58zM232 144v-40h64v40z" fill="#5a3f2a"/><path d="M52 98h86l-8-22H60z" fill="#c8503c"/><path d="M74 76l-6 22h18l2-22zM102 76l2 22h18l-6-22z" fill="#f4ecd6"/><path d="M138 86h86l-8-22h-70z" fill="#3a6cb4"/><path d="M160 64l-6 22h18l2-22zM188 64l2 22h18l-6-22z" fill="#f4ecd6"/><path d="M224 104h80l-8-20h-64z" fill="#3f9a6c"/><circle cx="84" cy="130" r="7" fill="#f5b544"/><circle cx="102" cy="130" r="7" fill="#f0708a"/><circle cx="172" cy="126" r="8" fill="#6fc36a"/><circle cx="194" cy="126" r="8" fill="#f5b544"/><rect x="248" y="120" width="34" height="14" fill="#f4ecd6"/><path d="M30 180h70M150 192h90M270 178h60" stroke="#bfe9f2" stroke-width="4" stroke-linecap="round"/>"##,
    },
];
