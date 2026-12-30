//! The stars, and drawing them: each where it is in the sky, as bright and as red or blue as it is.
use ruin_small::Area;

/// Right ascension and declination in degrees, magnitude (lower is brighter) and B-V color (higher is redder), from the
/// Hipparcos catalogue.
pub struct Star(f32, f32, f32, f32);

pub struct Constellation {
    pub name: &'static str,
    pub text: &'static str,
    /// The star to look at, by its place in `stars`, with its name and what's said of it.
    pub star: usize,
    pub star_name: &'static str,
    pub star_text: &'static str,
    pub stars: &'static [Star],
    /// Between which stars, in the order they're drawn.
    pub lines: &'static [(u8, u8)],
}

pub static SKY: [Constellation; 5] = [
    Constellation {
        name: "Orion",
        text: "The hunter. Three stars in a row are his belt. He's up on winter evenings.",
        star: 0,
        star_name: "Betelgeuse",
        star_text: "The hunter's shoulder. It's so big that in the Sun's place it would swallow Mars.",
        stars: &[
            Star(88.793, 7.407, 0.45, 1.5),
            Star(78.635, -8.202, 0.18, -0.03),
            Star(81.283, 6.35, 1.64, -0.224),
            Star(83.002, -0.299, 2.25, -0.175),
            Star(84.053, -1.202, 1.69, -0.184),
            Star(85.19, -1.943, 1.74, -0.199),
            Star(86.939, -9.67, 2.07, -0.168),
            Star(83.784, 9.934, 3.39, -0.16),
        ],
        lines: &[(3, 4), (4, 5), (5, 0), (0, 7), (7, 2), (2, 3), (3, 1), (1, 6), (6, 5)],
    },
    Constellation {
        name: "Cassiopeia",
        text: "The queen on her throne: a W, or an M when she's upside down.",
        star: 2,
        star_name: "Navi",
        star_text: "An astronaut, Gus Grissom, named it as a joke: it's Ivan, his middle name, backwards.",
        stars: &[
            Star(2.295, 59.15, 2.28, 0.38),
            Star(10.127, 56.537, 2.24, 1.17),
            Star(14.177, 60.717, 2.15, -0.046),
            Star(21.454, 60.235, 2.66, 0.16),
            Star(28.599, 63.67, 3.35, -0.15),
        ],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4)],
    },
    Constellation {
        name: "Big Dipper",
        text: "Seven bright stars. The two at the end of the bowl point to the North Star.",
        star: 1,
        star_name: "Mizar",
        star_text: "The bend in the handle. Look closely: a fainter star, Alcor, is right beside it.",
        stars: &[
            Star(206.885, 49.313, 1.85, -0.099),
            Star(200.981, 54.925, 2.23, 0.057),
            Star(193.507, 55.96, 1.76, -0.022),
            Star(183.857, 57.033, 3.32, 0.077),
            Star(178.458, 53.695, 2.41, 0.044),
            Star(165.46, 56.382, 2.34, 0.033),
            Star(165.932, 61.751, 1.81, 1.061),
        ],
        lines: &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 3)],
    },
    Constellation {
        name: "Cygnus",
        text: "The swan, flying down the Milky Way on summer evenings with its wings out.",
        star: 3,
        star_name: "Albireo",
        star_text: "The swan's beak. In a small telescope it's two stars, one gold and one blue.",
        stars: &[
            Star(310.358, 45.28, 1.25, 0.092),
            Star(305.557, 40.257, 2.23, 0.673),
            Star(299.077, 35.083, 3.89, 1.019),
            Star(292.68, 27.96, 3.05, 1.088),
            Star(296.244, 45.131, 2.86, -0.002),
            Star(311.553, 33.97, 2.48, 1.021),
        ],
        lines: &[(0, 1), (1, 2), (2, 3), (4, 1), (1, 5)],
    },
    Constellation {
        name: "Scorpius",
        text: "The scorpion, low in the south on summer evenings, with its tail curled up.",
        star: 4,
        star_name: "Antares",
        star_text: "The scorpion's heart. Its name means rival of Mars, as both of them are red.",
        stars: &[
            Star(241.359, -19.805, 2.56, -0.065),
            Star(240.083, -22.622, 2.29, -0.117),
            Star(239.713, -26.114, 2.89, -0.18),
            Star(245.297, -25.593, 2.9, 0.299),
            Star(247.352, -26.432, 1.06, 1.865),
            Star(248.971, -28.216, 2.82, -0.206),
            Star(252.541, -34.293, 2.29, 1.144),
            Star(252.968, -38.047, 3.0, -0.2),
            Star(253.646, -42.361, 3.62, 1.393),
            Star(258.038, -43.239, 3.32, 0.441),
            Star(264.33, -42.998, 1.86, 0.406),
            Star(266.896, -40.127, 2.99, 0.509),
            Star(265.622, -39.03, 2.39, -0.171),
            Star(263.402, -37.104, 1.62, -0.231),
        ],
        lines: &[
            (0, 1),
            (2, 1),
            (1, 3),
            (3, 4),
            (4, 5),
            (5, 6),
            (6, 7),
            (7, 8),
            (8, 9),
            (9, 10),
            (10, 11),
            (11, 12),
            (12, 13),
        ],
    },
];

type Point = [f32; 2];

/// Where a constellation's stars go in `area`, with `edge` pixels left free around them. North is up and east is left, as
/// when you look up at them.
pub fn places(of: &Constellation, area: Area, edge: f32) -> Vec<Point> {
    // Each star's direction, then the plane that touches the sky in the middle of them.
    let to = |s: &Star| {
        let (ra, dec) = (s.0.to_radians(), s.1.to_radians());
        [dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin()]
    };
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let sum = of
        .stars
        .iter()
        .map(to)
        .fold([0.0; 3], |s, d| [0, 1, 2].map(|i| s[i] + d[i]));
    let long = dot(sum, sum).sqrt();
    let middle = sum.map(|v| v / long);
    let flat = middle[0].hypot(middle[1]);
    let west = [middle[1] / flat, -middle[0] / flat, 0.0];
    let south = [middle[2] * middle[0] / flat, middle[2] * middle[1] / flat, -flat];
    let on: Vec<Point> = of
        .stars
        .iter()
        .map(|s| {
            let d = to(s);
            [west, south].map(|axis| dot(d, axis) / dot(d, middle))
        })
        .collect();
    let least = |i: usize| on.iter().map(|p| p[i]).fold(f32::MAX, f32::min);
    let most = |i: usize| on.iter().map(|p| p[i]).fold(f32::MIN, f32::max);
    let (from, size) = ([least(0), least(1)], [most(0) - least(0), most(1) - least(1)]);
    let [l, t, r, b] = area.0.map(|v| v as f32);
    let scale = ((r - l - 2.0 * edge) / size[0]).min((b - t - 2.0 * edge) / size[1]);
    let start = [(l + r - size[0] * scale) / 2.0, (t + b - size[1] * scale) / 2.0];
    on.iter()
        .map(|p| [0, 1].map(|i| start[i] + (p[i] - from[i]) * scale))
        .collect()
}

/// The screen: red, green, blue and alpha, row by row.
pub struct Screen {
    pub width: i32,
    pub pixels: Vec<u8>,
}

impl Screen {
    /// Adds light to what's in `area`: `light` says how much of `color` there is at a point.
    fn add(&mut self, area: Area, color: [f32; 3], light: impl Fn(Point) -> f32) {
        let [l, t, r, b] = area.0;
        for y in t..b {
            for x in l..r {
                let part = light([x as f32 + 0.5, y as f32 + 0.5]);
                if part <= 0.0 {
                    continue;
                }
                let at = (y * self.width + x) as usize * 4;
                for (p, c) in self.pixels[at..at + 3].iter_mut().zip(color) {
                    *p = (*p as f32 + c * part).round().min(255.0) as u8;
                }
            }
        }
    }
}

/// How the sky is at a moment. Each goes from 0 to 1.
#[derive(Clone, Copy, PartialEq)]
pub struct Moment {
    /// How far the lines have been drawn.
    pub drawn: f32,
    /// How far the ring around the star has closed in on it. The rest of the sky dims as it does.
    pub ring: f32,
}

/// The pixels around a point.
fn around([x, y]: Point, by: f32) -> Area {
    Area([
        (x - by).floor() as i32,
        (y - by).floor() as i32,
        (x + by).ceil() as i32,
        (y + by).ceil() as i32,
    ])
}

/// A star's color, from B-V: blue-white at -0.2, white at 0.4 and orange at 1.5.
fn tint(bv: f32) -> [f32; 3] {
    let (from, to, part) = if bv < 0.4 {
        ([170.0, 205.0, 255.0], [255.0, 250.0, 240.0], (bv + 0.2) / 0.6)
    } else {
        ([255.0, 250.0, 240.0], [255.0, 160.0, 90.0], (bv - 0.4) / 1.1)
    };
    let part = part.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * part)
}

/// Draws a constellation over the part of the screen in `clip`, where nothing is lit yet.
pub fn draw(screen: &mut Screen, clip: Area, of: &Constellation, at: &[Point], now: Moment) {
    let size = screen.width as f32 / 600.0;
    let dim = 1.0 - 0.5 * now.ring;
    let far = |a: Point, b: Point| (a[0] - b[0]).hypot(a[1] - b[1]);
    let radius = |s: &Star| (5.6 - s.2 * 0.95).max(1.7) * size.max(0.75);

    // The lines, one after another, each in the time its length takes. They stop short of the stars.
    let all: f32 = of.lines.iter().map(|l| far(at[l.0 as usize], at[l.1 as usize])).sum();
    let mut left = all * now.drawn;
    for &(a, b) in of.lines {
        let (a, b) = (a as usize, b as usize);
        let (p, q) = (at[a], at[b]);
        let long = far(p, q);
        let along = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
        let from = radius(&of.stars[a]) + 6.0;
        let to = (long - radius(&of.stars[b]) - 6.0).min(left);
        left -= long;
        if to > from {
            let reach = |d: f32| [p[0] + along[0] * d, p[1] + along[1] * d];
            let area = around(reach(from), 2.0).with(around(reach(to), 2.0)).and(clip);
            screen.add(area, [120.0, 150.0, 200.0].map(|c| c * dim), |[x, y]| {
                let (x, y) = (x - p[0], y - p[1]);
                let d = x * along[0] + y * along[1];
                let side = (x * along[1] - y * along[0]).abs();
                (1.3 - side).clamp(0.0, 1.0) * (d - from + 0.5).clamp(0.0, 1.0) * (to - d + 0.5).clamp(0.0, 1.0)
            });
        }
        if left <= 0.0 {
            break;
        }
    }

    for (i, (star, &place)) in of.stars.iter().zip(at).enumerate() {
        let r = radius(star);
        let shine = if i == of.star { 1.0 } else { dim };
        let glow = r * 3.2;
        // In the G2's few shades it would be a disc.
        let shimmer = if cfg!(feature = "g2") { 0.0 } else { 0.35 };
        screen.add(around(place, glow).and(clip), tint(star.3).map(|c| c * shine), |p| {
            let d = far(p, place);
            let halo = (1.0 - d / glow).max(0.0);
            (r - d + 0.5).clamp(0.0, 1.0) + halo * halo * shimmer
        });
    }

    if now.ring > 0.0 {
        let place = at[of.star];
        // It comes from three times as wide.
        let r = (radius(&of.stars[of.star]) + 12.0) * (1.0 + 2.0 * (1.0 - now.ring));
        screen.add(around(place, r + 2.0).and(clip), [255.0 * now.ring; 3], |p| {
            (1.5 - (far(p, place) - r).abs()).clamp(0.0, 1.0)
        });
    }
}
