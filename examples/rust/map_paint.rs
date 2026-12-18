//! Painting the world map: the zones' outlines from their shared corners, what grows on each, the sea, the
//! fog, and every layer the page switches on and off, written once as the svg's content.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::world::*;

/// A number in [0, 1) that stays the same for the same arguments.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x8da6_b343) ^ b.wrapping_mul(0xd816_3841) ^ 0x2c1b_3c6d;
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xff_ffff) as f32 / 16_777_216.0
}

/// The line from `a` to `b`, broken `depth` times at its middles, each moved across by up to `rough` of its
/// length, the same way every time for the same `seed`.
pub fn wiggle(a: [f32; 2], b: [f32; 2], depth: u32, rough: f32, seed: u32) -> Vec<[f32; 2]> {
    let mut points = vec![a, b];
    for level in 0..depth {
        let mut next = Vec::with_capacity(points.len() * 2);
        for (i, pair) in points.windows(2).enumerate() {
            let (p, q) = (pair[0], pair[1]);
            let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
            let len = dx.hypot(dy).max(1e-3);
            let off = (hash(seed, level * 4096 + i as u32) - 0.5) * len * rough;
            next.push(p);
            next.push([
                (p[0] + q[0]) / 2.0 - dy / len * off,
                (p[1] + q[1]) / 2.0 + dx / len * off,
            ]);
        }
        next.push(b);
        points = next;
    }
    points
}

/// The edge from corner `a` to corner `b`: the same line from either end.
pub fn edge(a: usize, b: usize, coast: bool) -> Vec<[f32; 2]> {
    let (lo, hi) = (a.min(b), a.max(b));
    let (depth, rough) = if coast { (5, 0.32) } else { (3, 0.22) };
    let mut points = wiggle(V[lo], V[hi], depth, rough, (lo * 97 + hi) as u32);
    if a > b {
        points.reverse();
    }
    points
}

/// How many zones each edge is in: one for a coast, two for a border.
pub fn uses() -> BTreeMap<(usize, usize), u32> {
    let mut uses = BTreeMap::new();
    for zone in &ZONES {
        for ring in zone.rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                *uses.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
    }
    uses
}

/// A zone's outlines as drawn, and the box round them.
pub struct Shape {
    pub rings: Vec<Vec<[f32; 2]>>,
    pub bounds: [f32; 4],
}

impl Shape {
    pub fn of(zone: &Zone, uses: &BTreeMap<(usize, usize), u32>) -> Shape {
        let rings: Vec<Vec<[f32; 2]>> = zone
            .rings
            .iter()
            .map(|ring| {
                let mut out = Vec::new();
                for i in 0..ring.len() {
                    let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                    let coast = uses[&(a.min(b), a.max(b))] == 1;
                    let mut line = edge(a, b, coast);
                    line.pop();
                    out.extend(line);
                }
                out
            })
            .collect();
        let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
        for p in rings.iter().flatten() {
            bounds = [
                bounds[0].min(p[0]),
                bounds[1].min(p[1]),
                bounds[2].max(p[0]),
                bounds[3].max(p[1]),
            ];
        }
        Shape { rings, bounds }
    }

    pub fn contains(&self, p: [f32; 2]) -> bool {
        let mut odd = false;
        for ring in &self.rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    odd = !odd;
                }
            }
        }
        odd
    }

    /// How far `p` is from its outline.
    pub fn edge_distance(&self, p: [f32; 2]) -> f32 {
        let mut best = f32::MAX;
        for ring in &self.rings {
            for i in 0..ring.len() {
                let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                best = best.min((p[0] - a[0] - dx * t).hypot(p[1] - a[1] - dy * t));
            }
        }
        best
    }

    /// Points on a jittered grid `step` apart inside it, at least `margin` from its edge, each with a roll in
    /// [0, 1) for what grows there.
    pub fn scatter(&self, step: f32, margin: f32, seed: u32) -> Vec<([f32; 2], f32)> {
        let mut out = Vec::new();
        let [x0, y0, x1, y1] = self.bounds;
        let (mut j, mut y) = (0u32, y0);
        while y < y1 {
            let (mut i, mut x) = (0u32, x0);
            while x < x1 {
                let key = seed.wrapping_mul(7919) ^ (j << 12) ^ i;
                let p = [
                    x + (hash(key, 1) - 0.5) * step * 0.9,
                    y + (hash(key, 2) - 0.5) * step * 0.9,
                ];
                if self.contains(p) && self.edge_distance(p) >= margin {
                    out.push((p, hash(key, 3)));
                }
                x += step;
                i += 1;
            }
            y += step * 0.87;
            j += 1;
        }
        out
    }
}

/// Path data through `points`, closed or not.
pub fn path(points: &[[f32; 2]], closed: bool) -> String {
    let mut d = String::with_capacity(points.len() * 14);
    for (i, p) in points.iter().enumerate() {
        let _ = write!(d, "{}{:.1} {:.1}", if i == 0 { "M" } else { "L" }, p[0], p[1]);
    }
    if closed {
        d.push('Z');
    }
    d
}

/// Path data for an ellipse at `c`.
pub fn oval(d: &mut String, c: [f32; 2], rx: f32, ry: f32) {
    let _ = write!(
        d,
        "M{:.1} {:.1}a{rx:.1} {ry:.1} 0 1 0 {:.1} 0a{rx:.1} {ry:.1} 0 1 0 {:.1} 0",
        c[0] - rx,
        c[1],
        2.0 * rx,
        -2.0 * rx
    );
}

/// What a zone's ground is painted with: its gradient's two tones.
pub fn tones(ground: Ground) -> (&'static str, &'static str) {
    match ground {
        Ground::Forest => ("oklch(50% 0.09 140)", "oklch(42% 0.08 150)"),
        Ground::Fields => ("oklch(68% 0.1 105)", "oklch(60% 0.09 120)"),
        Ground::Fen => ("oklch(46% 0.06 155)", "oklch(38% 0.05 170)"),
        Ground::Shore => ("oklch(66% 0.08 115)", "oklch(58% 0.07 130)"),
        Ground::Dunes => ("oklch(76% 0.1 75)", "oklch(66% 0.11 58)"),
        Ground::Gloom => ("oklch(40% 0.05 300)", "oklch(32% 0.05 290)"),
        Ground::Peaks => ("oklch(64% 0.02 250)", "oklch(52% 0.02 240)"),
        Ground::Snow => ("oklch(93% 0.01 240)", "oklch(82% 0.03 230)"),
        Ground::Cinder => ("oklch(36% 0.03 30)", "oklch(28% 0.03 20)"),
        Ground::Isles => ("oklch(64% 0.1 150)", "oklch(56% 0.09 160)"),
    }
}

/// Mountains, back to front: each a lit face, a shaded face and a snow cap.
pub fn mountains(svg: &mut String, points: &[([f32; 2], f32)], snowy: bool) {
    let mut points = points.to_vec();
    points.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    for &([x, y], roll) in &points {
        let (w, h) = (9.0 + roll * 6.0, 13.0 + roll * 9.0);
        let top = [x + (roll - 0.5) * 3.0, y - h];
        let _ = write!(
            svg,
            r#"<path d="M{:.1} {:.1}L{:.1} {y:.1}L{:.1} {y:.1}Z" fill="oklch(70% 0.02 70)"/><path d="M{:.1} {:.1}L{:.1} {y:.1}L{:.1} {y:.1}Z" fill="oklch(46% 0.03 60)"/>"#,
            top[0],
            top[1],
            x - w,
            x + w * 0.15,
            top[0],
            top[1],
            x + w * 0.15,
            x + w,
        );
        if snowy || roll > 0.4 {
            let k = 0.34;
            let _ = write!(
                svg,
                r#"<path d="M{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}L{:.1} {:.1}Z" fill="oklch(97% 0.01 240)"/>"#,
                top[0],
                top[1],
                top[0] + (x + w - top[0]) * k,
                top[1] + h * k,
                top[0] + (x - top[0]) * k * 0.6,
                top[1] + h * k * 0.8,
                top[0] + (x - w - top[0]) * k,
                top[1] + h * k,
            );
        }
    }
}

/// What grows on zone `k`.
pub fn growth(svg: &mut String, k: usize, shape: &Shape) {
    let seed = k as u32 * 31 + 5;
    let trees = |svg: &mut String, points: &[([f32; 2], f32)], dark: &str, light: &str, size: f32| {
        let (mut a, mut b) = (String::new(), String::new());
        for &(p, roll) in points {
            let r = size * (0.8 + roll * 0.4);
            oval(&mut a, p, r, r);
            oval(&mut b, [p[0] - r * 0.3, p[1] - r * 0.35], r * 0.45, r * 0.45);
        }
        let _ = write!(svg, r#"<path d="{a}" fill="{dark}"/><path d="{b}" fill="{light}"/>"#);
    };
    match ZONES[k].ground {
        Ground::Forest => {
            let points = shape.scatter(11.0, 7.0, seed);
            let keep: Vec<_> = points.into_iter().filter(|p| p.1 < 0.8).collect();
            trees(svg, &keep, "oklch(34% 0.08 150)", "oklch(52% 0.1 138)", 5.0);
        }
        Ground::Gloom => {
            let points = shape.scatter(12.0, 7.0, seed);
            let keep: Vec<_> = points.iter().copied().filter(|p| p.1 < 0.75).collect();
            trees(svg, &keep, "oklch(25% 0.05 300)", "oklch(40% 0.07 295)", 5.2);
            let mut wisps = String::new();
            for &(p, roll) in points.iter().filter(|p| p.1 > 0.93) {
                oval(&mut wisps, [p[0], p[1] - 3.0], 1.2 + roll, 1.2 + roll);
            }
            let _ = write!(svg, r#"<path d="{wisps}" fill="oklch(85% 0.12 160)" opacity="0.8"/>"#);
        }
        Ground::Fields => {
            let tones = ["oklch(74% 0.12 95)", "oklch(64% 0.11 125)", "oklch(70% 0.09 80)"];
            let mut d = [String::new(), String::new(), String::new()];
            let points = shape.scatter(19.0, 8.0, seed);
            for &(p, roll) in &points {
                let (w, h) = (6.0 + roll * 3.0, 4.0 + roll * 2.0);
                let (s, c) = (0.35 + roll * 0.4f32).sin_cos();
                let corner = |u: f32, v: f32| [p[0] + u * c - v * s, p[1] + u * s + v * c];
                let quad = [corner(-w, -h), corner(w, -h), corner(w, h), corner(-w, h)];
                d[((roll * 7.0) as usize) % 3].push_str(&path(&quad, true));
            }
            for (d, tone) in d.iter().zip(tones) {
                let _ = write!(
                    svg,
                    r#"<path d="{d}" fill="{tone}" stroke="oklch(48% 0.07 110)" stroke-width="0.6"/>"#
                );
            }
            let few: Vec<_> = shape
                .scatter(23.0, 8.0, seed + 1)
                .into_iter()
                .filter(|p| p.1 > 0.7)
                .collect();
            trees(svg, &few, "oklch(40% 0.08 145)", "oklch(56% 0.1 135)", 3.6);
        }
        Ground::Fen => {
            let (mut pools, mut reeds) = (String::new(), String::new());
            for &(p, roll) in &shape.scatter(15.0, 7.0, seed) {
                if roll < 0.35 {
                    oval(&mut pools, p, 4.0 + roll * 8.0, 2.5 + roll * 4.0);
                } else if roll < 0.8 {
                    let _ = write!(
                        reeds,
                        "M{:.1} {:.1}l-1 -4M{:.1} {:.1}l0 -5M{:.1} {:.1}l1 -4",
                        p[0] - 1.5,
                        p[1],
                        p[0],
                        p[1],
                        p[0] + 1.5,
                        p[1]
                    );
                }
            }
            let _ = write!(
                svg,
                r#"<path d="{pools}" fill="oklch(38% 0.05 200)" stroke="oklch(30% 0.04 190)" stroke-width="0.8"/><path d="{reeds}" fill="none" stroke="oklch(58% 0.08 120)" stroke-width="0.9" stroke-linecap="round"/>"#
            );
            let few: Vec<_> = shape
                .scatter(17.0, 7.0, seed + 1)
                .into_iter()
                .filter(|p| p.1 > 0.82)
                .collect();
            trees(svg, &few, "oklch(30% 0.05 160)", "oklch(44% 0.06 150)", 4.0);
        }
        Ground::Shore | Ground::Isles => {
            let mut tufts = String::new();
            for &(p, _) in shape.scatter(13.0, 6.0, seed).iter().filter(|p| p.1 < 0.5) {
                let _ = write!(tufts, "M{:.1} {:.1}l1.5 -3l1.5 3", p[0] - 1.5, p[1]);
            }
            let _ = write!(
                svg,
                r#"<path d="{tufts}" fill="none" stroke="oklch(48% 0.07 130)" stroke-width="0.8"/>"#
            );
            let few: Vec<_> = shape
                .scatter(15.0, 7.0, seed + 1)
                .into_iter()
                .filter(|p| p.1 > 0.72)
                .collect();
            trees(svg, &few, "oklch(42% 0.08 150)", "oklch(58% 0.1 140)", 4.2);
        }
        Ground::Dunes => {
            let (mut lit, mut dark) = (String::new(), String::new());
            for &(p, roll) in &shape.scatter(15.0, 8.0, seed) {
                let w = 6.0 + roll * 6.0;
                let _ = write!(
                    lit,
                    "M{:.1} {:.1}q{:.1} {:.1} {:.1} 0",
                    p[0] - w,
                    p[1],
                    w,
                    -w * 0.6,
                    2.0 * w
                );
                let _ = write!(
                    dark,
                    "M{:.1} {:.1}q{:.1} {:.1} {:.1} 0",
                    p[0] - w * 0.4,
                    p[1] + 1.6,
                    w * 0.7,
                    -w * 0.35,
                    1.4 * w
                );
            }
            let _ = write!(
                svg,
                r#"<path d="{dark}" fill="none" stroke="oklch(58% 0.1 55)" stroke-width="1.4" stroke-linecap="round"/><path d="{lit}" fill="none" stroke="oklch(86% 0.07 85)" stroke-width="1.1" stroke-linecap="round"/>"#
            );
        }
        Ground::Peaks => {
            let points = shape.scatter(17.0, 12.0, seed);
            mountains(svg, &points, false);
        }
        Ground::Snow => {
            let mut pines = String::new();
            let points = shape.scatter(12.0, 7.0, seed);
            for &(p, roll) in points.iter().filter(|p| p.1 < 0.45) {
                let h = 5.0 + roll * 4.0;
                let _ = write!(
                    pines,
                    "M{:.1} {:.1}l{:.1} {:.1}l{:.1} 0Z",
                    p[0],
                    p[1] - h,
                    h * 0.45,
                    h,
                    -h * 0.9
                );
            }
            let _ = write!(svg, r#"<path d="{pines}" fill="oklch(42% 0.05 200)"/>"#);
            let peaks: Vec<_> = shape
                .scatter(26.0, 14.0, seed + 1)
                .into_iter()
                .filter(|p| p.1 > 0.6)
                .collect();
            mountains(svg, &peaks, true);
        }
        Ground::Cinder => {
            let (mut rocks, mut lava) = (String::new(), String::new());
            for &(p, roll) in &shape.scatter(14.0, 7.0, seed) {
                if roll < 0.5 {
                    let r = 2.5 + roll * 4.0;
                    let _ = write!(
                        rocks,
                        "M{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}Z",
                        p[0] - r,
                        p[1],
                        r * 0.8,
                        -r,
                        r * 1.4,
                        r * 0.3,
                        -r * 0.6,
                        r
                    );
                } else if roll > 0.75 {
                    let _ = write!(
                        lava,
                        "M{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}l{:.1} {:.1}",
                        p[0] - 6.0,
                        p[1],
                        4.0,
                        roll * 5.0 - 2.0,
                        4.0,
                        3.0 - roll * 4.0,
                        5.0,
                        roll * 3.0
                    );
                }
            }
            let _ = write!(
                svg,
                r#"<path d="{rocks}" fill="oklch(22% 0.02 30)"/><path d="{lava}" fill="none" stroke="oklch(62% 0.2 40 / 0.45)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/><path d="{lava}" fill="none" stroke="oklch(80% 0.17 65)" stroke-width="1" stroke-linecap="round" stroke-linejoin="round"/>"#
            );
            // The volcano the raid is under.
            svg.push_str(r#"<path d="M852 340L881 286L893 286L922 340Z" fill="oklch(30% 0.03 30)"/><path d="M887 286L893 286L922 340L897 340Z" fill="oklch(22% 0.02 25)"/><ellipse cx="887" cy="286" rx="7" ry="2.5" fill="oklch(78% 0.18 55)"/>"#);
        }
    }
}

/// Whether point `p` is clear of every place the player knows in zone `k`, for fog to cover.
pub fn unknown(k: usize, p: [f32; 2]) -> bool {
    let near = |q: [f32; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) < 34.0;
    let known = TOWNS.iter().any(|t| t.zone == k && near(t.at))
        || SPOTS.iter().any(|s| s.zone == k && near(s.at))
        || DUNGEONS.iter().any(|d| d.zone == k && near(d.at))
        || QUESTS.iter().any(|q| q.zone == k && near(q.at))
        || PARTY.iter().any(|m| near(m.2))
        || near(PLAYER);
    !known
}

/// The whole map, as the svg's content.
pub fn paint(shapes: &[Shape], uses: &BTreeMap<(usize, usize), u32>) -> String {
    let mut svg = String::with_capacity(400_000);
    svg.push_str(r#"<defs><radialGradient id="fog"><stop offset="0" stop-color="oklch(42% 0.02 250)" stop-opacity="0.9"/><stop offset="0.5" stop-color="oklch(36% 0.02 250)" stop-opacity="0.72"/><stop offset="1" stop-color="oklch(32% 0.02 250)" stop-opacity="0"/></radialGradient><radialGradient id="cloud"><stop offset="0" stop-color="oklch(48% 0.02 250)" stop-opacity="0.55"/><stop offset="1" stop-color="oklch(48% 0.02 250)" stop-opacity="0"/></radialGradient><radialGradient id="quest"><stop offset="0" stop-color="oklch(86% 0.15 90)" stop-opacity="0.45"/><stop offset="1" stop-color="oklch(86% 0.15 90)" stop-opacity="0.12"/></radialGradient>"#);
    for (k, zone) in ZONES.iter().enumerate() {
        let (a, b) = tones(zone.ground);
        let _ = write!(
            svg,
            r#"<linearGradient id="g-{k}" x1="0" y1="0" x2="0.6" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient><clipPath id="clip-{k}"><path d="{}"/></clipPath>"#,
            outline(&shapes[k])
        );
    }
    svg.push_str("</defs>");

    // The sea, out past the window's edges whatever the zoom; the lines of latitude and longitude, and waves
    // away from the coast.
    svg.push_str(r#"<rect x="-2000" y="-2000" width="5100" height="4640" fill="oklch(31% 0.055 240)"/><path d=""#);
    for x in (-1000..2100).step_by(110) {
        let _ = write!(svg, "M{x} -1000V1640");
    }
    for y in (-1000..1640).step_by(120) {
        let _ = write!(svg, "M-1000 {y}H2100");
    }
    svg.push_str(r#"" stroke="oklch(80% 0.04 230 / 0.1)" stroke-width="1"/><path d=""#);
    let sea = Shape {
        rings: vec![vec![[0.0, 0.0], [1100.0, 0.0], [1100.0, 640.0], [0.0, 640.0]]],
        bounds: [0.0, 0.0, 1100.0, 640.0],
    };
    for &(p, roll) in &sea.scatter(30.0, 10.0, 99) {
        let dry = shapes.iter().any(|s| s.contains(p) || s.edge_distance(p) < 24.0);
        if !dry && roll < 0.6 {
            let _ = write!(svg, "M{:.1} {:.1}q3 -3 6 0q3 3 6 0", p[0] - 6.0, p[1]);
        }
    }
    svg.push_str(r#"" fill="none" stroke="oklch(70% 0.06 225 / 0.3)" stroke-width="1" stroke-linecap="round"/>"#);

    // The shallows and the coast: strokes of every outline, under the land, so only their outer halves show.
    let all: String = shapes.iter().map(outline).collect();
    let _ = write!(
        svg,
        r#"<path d="{all}" fill="none" stroke="oklch(46% 0.07 220 / 0.6)" stroke-width="26" stroke-linejoin="round"/><path d="{all}" fill="none" stroke="oklch(56% 0.07 215 / 0.5)" stroke-width="12" stroke-linejoin="round"/><path class="coast" d="{all}" fill="none" stroke="oklch(26% 0.04 60)" stroke-width="4" stroke-linejoin="round"/>"#
    );

    // The land: each zone's ground, then what grows on it.
    for (k, shape) in shapes.iter().enumerate() {
        let _ = write!(
            svg,
            r#"<path class="land" id="land-{k}" d="{}" fill="url(#g-{k})"/>"#,
            outline(shape)
        );
    }
    for (k, shape) in shapes.iter().enumerate() {
        growth(&mut svg, k, shape);
    }

    // Water and roads.
    let _ = write!(
        svg,
        r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="oklch(58% 0.08 228)" stroke="oklch(40% 0.06 230)" stroke-width="1.5"/>"#,
        LAKE.0[0], LAKE.0[1], LAKE.1[0], LAKE.1[1]
    );
    svg.push_str(r#"<path class="river" d=""#);
    for (i, river) in RIVERS.iter().enumerate() {
        let mut line = vec![river[0]];
        for (j, pair) in river.windows(2).enumerate() {
            let mut piece = wiggle(pair[0], pair[1], 3, 0.3, 700 + (i * 16 + j) as u32);
            piece.remove(0);
            line.extend(piece);
        }
        svg.push_str(&path(&line, false));
    }
    svg.push_str(r#"" fill="none" stroke="oklch(60% 0.09 228)" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/><path class="road" d=""#);
    for (i, &(a, b)) in ROADS.iter().enumerate() {
        svg.push_str(&path(&wiggle(TOWNS[a].at, TOWNS[b].at, 3, 0.18, 900 + i as u32), false));
    }
    svg.push_str(r#"" fill="none" stroke="oklch(34% 0.05 55 / 0.85)" stroke-width="2" stroke-dasharray="6 4" stroke-linecap="round"/>"#);

    // Fog over what the player hasn't seen: all of a zone they haven't found, and patches of the rest.
    for (k, shape) in shapes.iter().enumerate() {
        let zone = &ZONES[k];
        if zone.explored >= 100 {
            continue;
        }
        let _ = write!(svg, r#"<g clip-path="url(#clip-{k})">"#);
        if zone.explored == 0 {
            let _ = write!(
                svg,
                r#"<path d="{}" fill="oklch(22% 0.03 250 / 0.8)"/>"#,
                outline(shape)
            );
            for &(p, roll) in shape.scatter(48.0, 0.0, 300 + k as u32).iter().filter(|p| p.1 < 0.6) {
                let _ = write!(
                    svg,
                    r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="url(#cloud)"/>"#,
                    p[0],
                    p[1],
                    30.0 + roll * 30.0
                );
            }
        } else {
            let share = (100 - zone.explored) as f32 / 100.0;
            for &(p, roll) in &shape.scatter(30.0, 0.0, 200 + k as u32) {
                if roll < share && unknown(k, p) {
                    let _ = write!(
                        svg,
                        r#"<circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="url(#fog)"/>"#,
                        p[0],
                        p[1],
                        30.0 + roll * 14.0
                    );
                }
            }
        }
        svg.push_str("</g>");
    }

    // The borders between zones, where two outlines share an edge.
    svg.push_str(r#"<path class="border" d=""#);
    for (&(a, b), &n) in uses {
        if n == 2 {
            svg.push_str(&path(&edge(a, b, false), false));
        }
    }
    svg.push_str(r#"" fill="none" stroke="oklch(22% 0.03 60 / 0.6)" stroke-width="1.6" stroke-dasharray="6 4" stroke-linecap="round"/>"#);

    // What the page switches on: the shade over zones the map isn't in, the light on the zone under the
    // pointer, each quest's area, and the flight paths.
    for (k, shape) in shapes.iter().enumerate() {
        let _ = write!(
            svg,
            r#"<path class="shade" id="shade-{k}" d="{}" fill="oklch(15% 0.03 250 / 0.66)"/>"#,
            outline(shape)
        );
    }
    for (k, shape) in shapes.iter().enumerate() {
        let (_, _, color) = difficulty(ZONES[k].levels.0, ZONES[k].levels.1);
        let _ = write!(
            svg,
            r#"<g class="hot" id="hot-{k}"><path d="{}" fill="oklch(100% 0 0 / 0.1)" stroke="{color}" stroke-width="2.6" stroke-linejoin="round"/></g>"#,
            outline(shape)
        );
    }
    for (k, q) in QUESTS.iter().enumerate() {
        let _ = write!(
            svg,
            r#"<g class="area" id="qa-{k}"><ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="url(#quest)" stroke="oklch(86% 0.15 90)" stroke-width="1.4" stroke-dasharray="4 3"/></g>"#,
            q.at[0], q.at[1], q.size[0], q.size[1]
        );
    }
    let (mut known, mut unknown) = (String::new(), String::new());
    for &(a, b) in &FLIGHTS {
        let (p, q) = (flight_at(a), flight_at(b));
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let mid = [(p[0] + q[0]) / 2.0 + dy * 0.12, (p[1] + q[1]) / 2.0 - dx * 0.12];
        let d = if TOWNS[a].flight == Some(true) && TOWNS[b].flight == Some(true) {
            &mut known
        } else {
            &mut unknown
        };
        let _ = write!(
            d,
            "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}",
            p[0], p[1], mid[0], mid[1], q[0], q[1]
        );
    }
    let _ = write!(
        svg,
        r#"<path class="route" d="{unknown}" fill="none" stroke="oklch(70% 0.02 250 / 0.6)" stroke-width="1.6" stroke-dasharray="3 5" stroke-linecap="round"/><path class="route" d="{known}" fill="none" stroke="oklch(82% 0.11 215)" stroke-width="1.8" stroke-dasharray="3 5" stroke-linecap="round"/>"#
    );
    svg
}

pub fn outline(shape: &Shape) -> String {
    shape.rings.iter().map(|r| path(r, true)).collect()
}

pub fn flight_at(town: usize) -> [f32; 2] {
    let at = TOWNS[town].at;
    [at[0] + FLIGHT_OFFSET[0], at[1] + FLIGHT_OFFSET[1]]
}
