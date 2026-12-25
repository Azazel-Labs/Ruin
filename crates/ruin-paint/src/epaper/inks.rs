//! The colors a panel has, and which of them stands for another.

/// The colors a panel can show, as red, green and blue. An ink is known by its place here. Up to 16.
///
/// They're the colors a page asks for them by, not how they look on the panel, which is duller: `red` on the page is
/// then all red ink, and not a pattern of red and something else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inks(pub &'static [[u8; 3]]);

const BLACK: [u8; 3] = [0; 3];
const WHITE: [u8; 3] = [255; 3];

/// The order in which the dots of an 8 by 8 pattern are lit as it gets lighter (Bayer's).
const ORDER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

/// Whether the dot at `x` and `y` is lit in a pattern where `part` of 64 are.
pub fn is_lit(part: u8, x: u32, y: u32) -> bool {
    ORDER[(y & 7) as usize][(x & 7) as usize] < part
}

/// A color as amounts of light, which is what the eye adds up when it blurs dots together: half black and half white
/// dots look like `#bcbcbc`, not `#808080`.
fn light(color: [u8; 3]) -> [f32; 3] {
    color.map(|c| {
        // Within 0.003 of sRGB's curve, and needs no `powf`, which not every chip has.
        let c = f32::from(c) / 255.0;
        c * (c * (c * 0.305_306_02 + 0.682_171_1) + 0.012_522_878)
    })
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn less(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A pattern of two inks that looks like some color from afar ([`Inks::mix`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mix {
    pub inks: [u8; 2],
    /// How many dots of 64 are the second.
    pub part: u8,
}

impl Mix {
    /// The ink of the dot at `x` and `y` of the panel. The dots line up across all of it, so two boxes of one color that
    /// meet show no seam.
    pub fn at(self, x: u32, y: u32) -> u8 {
        self.inks[usize::from(is_lit(self.part, x, y))]
    }
}

impl Inks {
    pub const BLACK_AND_WHITE: Inks = Inks(&[BLACK, WHITE]);
    /// Black, two grays and white.
    pub const GRAYS: Inks = Inks(&[BLACK, [0x55; 3], [0xaa; 3], WHITE]);
    /// Black, white and red.
    pub const RED: Inks = Inks(&[BLACK, WHITE, [255, 0, 0]]);
    /// Black, white and yellow.
    pub const YELLOW: Inks = Inks(&[BLACK, WHITE, [255, 255, 0]]);
    /// Black, white, red and yellow.
    pub const RED_AND_YELLOW: Inks = Inks(&[BLACK, WHITE, [255, 0, 0], [255, 255, 0]]);
    /// Black, white, yellow, red, blue and green, as E Ink's Spectra 6 has.
    pub const SIX: Inks = Inks(&[BLACK, WHITE, [255, 255, 0], [255, 0, 0], [0, 0, 255], [0, 255, 0]]);

    /// How many bits an ink takes in a [`Sheet`](super::Sheet): 1, 2 or 4.
    pub fn bits(self) -> u32 {
        match self.0.len() {
            0..=2 => 1,
            3..=4 => 2,
            _ => 4,
        }
    }

    /// The ink that looks most like a color.
    pub fn nearest(self, color: [u8; 3]) -> u8 {
        let far = |ink: &[u8; 3]| {
            let by = |i: usize| (i32::from(ink[i]) - i32::from(color[i])).pow(2);
            by(0) + by(1) + by(2)
        };
        let nearest = self.0.iter().enumerate().min_by_key(|(_, ink)| far(ink));
        nearest.map_or(0, |(i, _)| i as u8)
    }

    /// The pattern of dots for a flat color. One that's an ink has nothing else in it.
    pub fn mix(self, color: [u8; 3]) -> Mix {
        if let Some(i) = self.0.iter().position(|ink| *ink == color) {
            return Mix {
                inks: [i as u8; 2],
                part: 0,
            };
        }
        let wanted = light(color);
        let mut best = (
            f32::INFINITY,
            Mix {
                inks: [self.nearest(color); 2],
                part: 0,
            },
        );
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in self.0.iter().enumerate().skip(i + 1) {
                let (a, b) = (light(*a), light(*b));
                let across = less(b, a);
                let length = dot(across, across);
                let part = (dot(less(wanted, a), across) / length).clamp(0.0, 1.0);
                let miss = less(less(wanted, a), across.map(|c| c * part));
                // Of two that look alike from afar, the one whose dots stand out less from each other.
                let off = dot(miss, miss) + 0.02 * length * part * (1.0 - part);
                if off < best.0 {
                    let mix = Mix {
                        inks: [i as u8, j as u8],
                        part: (part * 64.0 + 0.5) as u8,
                    };
                    best = (off, mix);
                }
            }
        }
        best.1
    }
}
