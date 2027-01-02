//! The notebook's plots. A curve is one SVG path ([`Flat`]), rewritten as a slider moves; its grid, ticks and the
//! readout under the pointer are the page's too, styled by its CSS. A surface is a 3D view ([`Solid`]): a sheet of
//! shaded four-sided pieces that a drag turns.

use ruin::view3d::{Camera, Color, Draw3d, Fit, Px, Stroke, Vec3};
use ruin::{Document, NodeId};

use super::math::{Expr, written};

/// A curve's points across the plot, a surface's pieces along each side (odd, so none of its corners is at 0,
/// where so many formulas divide by it), and the most work one drawing may be.
const POINTS: usize = 600;
const PIECES: usize = 33;
const WORK: f64 = 4e6;

/// Whether `e` is quick enough to draw while a slider moves.
pub fn quick(e: &Expr, surface: bool) -> bool {
    let points = if surface { (PIECES + 1) * (PIECES + 1) } else { POINTS };
    e.cost() * points as f64 <= WORK
}

/// What part of the plane a plot shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub x: [f64; 2],
    pub y: [f64; 2],
    /// Whether `y` has been worked out from the curve yet.
    pub fitted: bool,
    /// Whether it was dragged or zoomed: then it stays put.
    pub held: bool,
}

impl View {
    pub fn new(x: [f64; 2]) -> View {
        View {
            x,
            y: [-1.0, 1.0],
            fitted: false,
            held: false,
        }
    }

    /// Shows `by` times as much, round the middle.
    pub fn zoom(&mut self, by: f64) {
        for side in [&mut self.x, &mut self.y] {
            let (middle, half) = ((side[0] + side[1]) / 2.0, (side[1] - side[0]) / 2.0 * by);
            // Past these an `f64` or the ticks have nothing left to say.
            if (1e-6..1e9).contains(&half) {
                *side = [middle - half, middle + half];
            }
        }
        self.held = true;
    }

    /// Moves by a share of its width and height.
    pub fn pan(&mut self, dx: f64, dy: f64) {
        for (side, by) in [(&mut self.x, dx), (&mut self.y, dy)] {
            let by = by * (side[1] - side[0]);
            *side = [side[0] + by, side[1] + by];
        }
        self.held = true;
    }
}

/// The range that shows `values` well: all of them, or what most are in when a few run off (a tangent's).
fn range(values: impl Iterator<Item = f64>) -> [f64; 2] {
    let mut v: Vec<f64> = values.filter(|v| v.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    let (Some(&low), Some(&high)) = (v.first(), v.last()) else {
        return [-1.0, 1.0];
    };
    let at = |share: f64| v[((v.len() - 1) as f64 * share).round() as usize];
    let most = [at(0.04), at(0.96)];
    let [low, high] = if high - low > 6.0 * (most[1] - most[0]) && most[1] > most[0] {
        most
    } else {
        [low, high]
    };
    let pad = match (high - low) * 0.08 {
        // A flat line, in the middle.
        p if p < 1e-9 => low.abs().max(1.0),
        p => p,
    };
    [low - pad, high + pad]
}

/// Round numbers across `side`, about `apart` pixels from each other on `length` of them.
fn ticks([from, to]: [f64; 2], length: f64, apart: f64) -> Vec<f64> {
    let rough = (to - from) * apart / length.max(1.0);
    let ten = 10f64.powf(rough.log10().floor());
    let step = [1.0, 2.0, 5.0, 10.0].map(|s| s * ten).into_iter().find(|s| *s >= rough);
    let step = step.unwrap_or(10.0 * ten);
    let (first, last) = ((from / step).ceil() as i64, (to / step).floor() as i64);
    // From whole steps, so a tick at 0 is 0.
    (first..=last).map(|i| i as f64 * step).collect()
}

/// A curve's plot: an `<svg>` the size of its box, so its units are the page's pixels.
pub struct Flat {
    pub node: NodeId,
    grid: NodeId,
    axes: NodeId,
    line: NodeId,
    ticks: NodeId,
    dot: NodeId,
    tip: NodeId,
    /// The size it was drawn at, and what it showed.
    size: (f32, f32),
    shown: View,
    /// The points drawn, in pixels, with where they are on the plane, for the readout.
    points: Vec<([f64; 2], [f64; 2])>,
    /// Whether the points go round (`r = …`) rather than from left to right.
    round: bool,
}

pub const FLAT: &str = r#"<div class="plot flat">
<svg role="img"><path class="grid" d=""/><path class="axes" d=""/><path class="line" d=""/><g class="ticks"></g><circle class="dot" cx="0" cy="0" r="4"/></svg>
<div class="tip"></div>
<div class="zoom"><button class="out" aria-label="Zoom out">−</button><button class="in" aria-label="Zoom in">+</button><button class="home">Reset</button></div>
</div>"#;

/// What to draw: a curve of `x`, or one round a circle by its angle.
pub enum Line<'e> {
    Along(usize, &'e Expr),
    Round(usize, &'e Expr),
}

impl Flat {
    /// The plot whose markup ([`FLAT`]) is `node`.
    pub fn new(doc: &Document, node: NodeId) -> Option<Flat> {
        let part = |class| super::part(doc, node, class);
        Some(Flat {
            node,
            grid: part("grid")?,
            axes: part("axes")?,
            line: part("line")?,
            ticks: part("ticks")?,
            dot: part("dot")?,
            tip: part("tip")?,
            size: (0.0, 0.0),
            shown: View::new([0.0, 0.0]),
            points: Vec::new(),
            round: false,
        })
    }

    /// Whether its box is another size than it was drawn at.
    pub fn resized(&self, doc: &Document) -> bool {
        doc.element_rect(self.node).is_some_and(|r| (r.w, r.h) != self.size)
    }

    /// Draws `line` with `values` for its names, showing `view`, which it fits to the curve unless it's held.
    pub fn draw(&mut self, doc: &mut Document, line: &Line<'_>, values: &mut [f64], view: &mut View) {
        // Before the first layout, a size near enough: the next frame draws it again at its own.
        let size = doc.element_rect(self.node).map_or((640.0, 260.0), |r| (r.w, r.h));
        let (w, h) = (f64::from(size.0), f64::from(size.1));
        if w < 1.0 || h < 1.0 {
            return;
        }
        let on_plane: Vec<[f64; 2]> = match line {
            Line::Along(x, y) => (0..=POINTS)
                .map(|i| {
                    let at = view.x[0] + (view.x[1] - view.x[0]) * i as f64 / POINTS as f64;
                    values[*x] = at;
                    [at, y.value(values)]
                })
                .collect(),
            Line::Round(angle, r) => (0..=POINTS)
                .map(|i| {
                    let at = std::f64::consts::TAU * i as f64 / POINTS as f64;
                    values[*angle] = at;
                    let r = r.value(values);
                    [r * at.cos(), r * at.sin()]
                })
                .collect(),
        };
        self.round = matches!(line, Line::Round(..));
        if !view.held {
            let mut y = range(on_plane.iter().map(|p| p[1]));
            if self.round {
                // As wide as high on the page, with the middle of the circle in the middle.
                let reach = on_plane.iter().flatten().filter(|v| v.is_finite());
                let reach = reach.fold(1e-3, |a: f64, v| a.max(v.abs())) * 1.12;
                y = [-reach, reach];
            }
            // While a slider moves the scale only grows, so the curve is seen to move and not the axes.
            view.y = match view.fitted {
                true => [y[0].min(view.y[0]), y[1].max(view.y[1])],
                false => y,
            };
            if self.round {
                view.x = view.y.map(|v| v * w / h);
            }
            view.fitted = true;
        }
        let (vx, vy) = (view.x, view.y);
        let to_px = |[x, y]: [f64; 2]| [(x - vx[0]) / (vx[1] - vx[0]) * w, (vy[1] - y) / (vy[1] - vy[0]) * h];
        self.points = on_plane.into_iter().map(|p| (to_px(p), p)).collect();
        let d = path(self.points.iter().map(|(px, _)| *px), h);
        doc.set_attr(self.line, "d", Some(&d));
        if *view != self.shown || size != self.size {
            self.frame(doc, view, w, h);
        }
        (self.shown, self.size) = (*view, size);
    }

    /// The grid, the axes and the numbers along them.
    fn frame(&self, doc: &mut Document, view: &View, w: f64, h: f64) {
        let x_px = |x: f64| (x - view.x[0]) / (view.x[1] - view.x[0]) * w;
        let y_px = |y: f64| (view.y[1] - y) / (view.y[1] - view.y[0]) * h;
        let (mut grid, mut axes, mut labels) = (String::new(), String::new(), String::new());
        for x in ticks(view.x, w, 80.0) {
            // On whole pixels, where a hairline is sharp.
            let px = x_px(x).floor() + 0.5;
            let on = if x == 0.0 { &mut axes } else { &mut grid };
            on.push_str(&format!("M{px} 0V{h}"));
            if px > 14.0 && px < w - 14.0 {
                labels.push_str(&format!(
                    r#"<text class="across" x="{px}" y="{:.1}">{}</text>"#,
                    h - 7.0,
                    written(x)
                ));
            }
        }
        for y in ticks(view.y, h, 48.0) {
            let px = y_px(y).floor() + 0.5;
            let on = if y == 0.0 { &mut axes } else { &mut grid };
            on.push_str(&format!("M0 {px}H{w}"));
            if px > 14.0 && px < h - 26.0 {
                labels.push_str(&format!(r#"<text x="8" y="{:.1}">{}</text>"#, px - 4.0, written(y)));
            }
        }
        doc.set_attr(self.grid, "d", Some(&grid));
        doc.set_attr(self.axes, "d", Some(&axes));
        super::fill(doc, self.ticks, &labels);
    }

    /// Reads the curve out where the pointer is, at `x` and `y` from the plot's corner, or puts the readout away.
    pub fn read(&self, doc: &mut Document, at: Option<(f32, f32)>) {
        let (w, h) = (f64::from(self.size.0), f64::from(self.size.1));
        let near = at.and_then(|(x, y)| {
            let off = |p: &[f64; 2]| match self.round {
                true => (p[0] - f64::from(x)).hypot(p[1] - f64::from(y)),
                false => (p[0] - f64::from(x)).abs(),
            };
            let there = self.points.iter().filter(|(px, _)| (0.0..=h).contains(&px[1]));
            let near = there.min_by(|(a, _), (b, _)| off(a).total_cmp(&off(b)))?;
            (off(&near.0) < 24.0).then_some(near)
        });
        doc.set_class(self.node, "reading", near.is_some());
        let Some(&([x, y], [on_x, on_y])) = near else { return };
        doc.set_attr(self.dot, "cx", Some(&format!("{x:.1}")));
        doc.set_attr(self.dot, "cy", Some(&format!("{y:.1}")));
        let short = |v: f64| written((v * 1e3).round() / 1e3);
        super::say(doc, self.tip, &format!("{}, {}", short(on_x), short(on_y)));
        // Beside the dot, on the side with room.
        let side = if x < w / 2.0 {
            format!("left: {:.0}px", x + 12.0)
        } else {
            format!("right: {:.0}px", w - x + 12.0)
        };
        let top = (y - 30.0).clamp(4.0, (h - 30.0).max(4.0));
        doc.set_attr(self.tip, "style", Some(&format!("{side}; top: {top:.0}px")));
    }
}

/// The SVG path through `points`, in pixels on a plot `h` high: broken where the curve has no value, and where it
/// jumps from past one edge to past the other (a tangent's asymptote), which isn't a line to draw.
fn path(points: impl Iterator<Item = [f64; 2]>, h: f64) -> String {
    let mut d = String::new();
    let mut before: Option<f64> = None;
    for [x, y] in points {
        if !x.is_finite() || !y.is_finite() {
            before = None;
            continue;
        }
        let jumps = before.is_some_and(|b| (b < 0.0 && y > h) || (b > h && y < 0.0));
        let pen = if before.is_none() || jumps { 'M' } else { 'L' };
        d.push_str(&format!("{pen}{x:.2} {:.2}", y.clamp(-4.0 * h, 5.0 * h)));
        before = Some(y);
    }
    d
}

/// A surface's plot: a 3D view, its sheet fitted into a box 2 across, 2 deep and [`HIGH`] high.
pub struct Solid {
    pub node: NodeId,
    pub yaw: f32,
    pub pitch: f32,
    /// The sheet's corners, row after row, `None` where the formula has no value.
    corners: Vec<Option<Vec3>>,
    shown: View,
}

pub const SOLID: &str = r#"<div class="plot solid" role="img">
<div class="zoom"><button class="out" aria-label="Zoom out">−</button><button class="in" aria-label="Zoom in">+</button><button class="home">Reset</button></div>
</div>"#;

const HIGH: f32 = 1.1;
/// The turn a surface opens at.
pub const TURN: (f32, f32) = (-34.0, 28.0);
/// One hue from its lowest place to its highest.
const RAMP: [[f32; 3]; 3] = [[0.055, 0.2, 0.42], [0.145, 0.49, 0.878], [0.72, 0.87, 1.0]];
const INK: u32 = 0x5b6472;

impl Solid {
    pub fn new(node: NodeId) -> Solid {
        Solid {
            node,
            yaw: TURN.0,
            pitch: TURN.1,
            corners: Vec::new(),
            shown: View::new([0.0, 0.0]),
        }
    }

    /// Works the sheet out again: `z` over `view.x` both ways, with `values` for its other names.
    pub fn measure(&mut self, [x, y]: [usize; 2], z: &Expr, values: &mut [f64], view: &mut View) {
        let n = PIECES + 1;
        let at = |i: usize| view.x[0] + (view.x[1] - view.x[0]) * i as f64 / PIECES as f64;
        let mut heights = Vec::with_capacity(n * n);
        for j in 0..n {
            for i in 0..n {
                values[x] = at(i);
                // Away from the eye is up the page, as y is on a flat plot.
                values[y] = at(PIECES - j);
                heights.push(z.value(values));
            }
        }
        // `y` holds the range of heights: zooming shows more of the floor, and the heights follow it.
        let seen = range(heights.iter().copied());
        view.y = match view.fitted {
            true => [seen[0].min(view.y[0]), seen[1].max(view.y[1])],
            false => seen,
        };
        view.fitted = true;
        let across = |i: usize| i as f32 / PIECES as f32 * 2.0 - 1.0;
        let (low, high) = (view.y[0], view.y[1]);
        let corner = |(k, h): (usize, &f64)| {
            let up = ((h - low) / (high - low)).clamp(0.0, 1.0) as f32;
            h.is_finite()
                .then_some([across(k % n), (up - 0.5) * HIGH, across(k / n)])
        };
        self.corners = heights.iter().enumerate().map(corner).collect();
        self.shown = *view;
    }

    pub fn draw(&self, doc: &mut Document) {
        let camera = Camera::orbit([0.0; 3], self.yaw, self.pitch, 6.0).fov_deg(32.0);
        doc.set_camera3d(self.node, camera);
        // The whole box, whichever way it's turned, so turning it doesn't move it nearer or farther.
        let half = HIGH / 2.0;
        let ends = [
            [-1.0, -half, -1.0],
            [1.0, half, 1.0],
            [1.0, -half, -1.0],
            [-1.0, half, 1.0],
        ];
        doc.fit_camera3d(self.node, Fit::points(&ends).steady().margin(Px(10.0)));
        let eye = doc.view3d(self.node).map_or(camera.eye, |v| v.camera.eye);
        doc.draw3d(self.node, |d| {
            self.floor(d, eye);
            self.sheet(d, eye);
        });
    }

    /// The floor's grid, and what its edges and the heights run between.
    fn floor(&self, d: &mut Draw3d<'_>, eye: Vec3) {
        let half = HIGH / 2.0;
        let ink = Color::from_hex(INK);
        d.no_fill().stroke(Stroke::px(1.0).color(ink.with_alpha(0.28)));
        d.grid([-1.0, -half, -1.0], [0.5, 0.0, 0.0], [0.0, 0.0, 0.5], [4, 4]);
        // The numbers go along the sides toward the eye, where the sheet doesn't cover them.
        let (sx, sz) = (eye[0].signum(), eye[2].signum());
        d.segment([sx, -half, -sz], [sx, half, -sz]);
        d.no_stroke().fill(ink);
        let [from, to] = self.shown.x;
        let out = 1.16;
        // Up the floor is away from the viewer of an unturned camera: y grows as z falls.
        for (at, text) in [
            ([-1.0, -half, sz * out], written(from)),
            ([0.0, -half, sz * out], "x".to_string()),
            ([1.0, -half, sz * out], written(to)),
            ([sx * out, -half, 1.0], written(from)),
            ([sx * out, -half, 0.0], "y".to_string()),
            ([sx * out, -half, -1.0], written(to)),
            ([sx * 1.1, 0.24 - half, -sz * 1.1], short(self.shown.y[0])),
            ([sx * 1.1, half, -sz * 1.1], short(self.shown.y[1])),
        ] {
            d.text(at, &text, Px(12.0));
        }
    }

    /// The sheet's pieces, the farthest first: along each side of the grid, from the side away from the eye.
    fn sheet(&self, d: &mut Draw3d<'_>, eye: Vec3) {
        let n = PIECES + 1;
        let middle = |k: usize| (k as f32 + 0.5) / PIECES as f32 * 2.0 - 1.0;
        let far_first = |from: f32| {
            let mut order: Vec<usize> = (0..PIECES).collect();
            order.sort_by(|a, b| (middle(*b) - from).abs().total_cmp(&(middle(*a) - from).abs()));
            order
        };
        let (rows, columns) = (far_first(eye[2]), far_first(eye[0]));
        for &j in &rows {
            for &i in &columns {
                let k = j * n + i;
                let four = [k, k + 1, k + n + 1, k + n].map(|c| self.corners.get(c).copied().flatten());
                let [Some(a), Some(b), Some(c), Some(e)] = four else {
                    continue;
                };
                let up = (a[1] + b[1] + c[1] + e[1]) / 4.0 / HIGH + 0.5;
                let lit = facing(a, b, c, e);
                let color = shade(up, lit);
                // Its edges are opaque, or what's behind the sheet shows in the seams between its pieces.
                d.fill(color).stroke(Stroke::px(1.0).color(shade(up, lit * 0.6)));
                d.polygon(&[a, b, c, e]);
            }
        }
    }
}

fn short(v: f64) -> String {
    written((v * 100.0).round() / 100.0)
}

/// How squarely a piece faces the light, above and to the left: 0 edge on, 1 full. Its two sides look alike.
fn facing(a: Vec3, b: Vec3, c: Vec3, e: Vec3) -> f32 {
    let (u, v) = (
        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        [e[0] - b[0], e[1] - b[1], e[2] - b[2]],
    );
    let normal = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let light = [-0.45, 0.8, 0.4];
    let dot = |a: Vec3, b: Vec3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let long = (dot(normal, normal) * dot(light, light)).sqrt();
    if long > 0.0 {
        (dot(normal, light) / long).abs()
    } else {
        1.0
    }
}

/// The ramp's color `up` it (0 to 1), as `lit` as it is.
fn shade(up: f32, lit: f32) -> Color {
    let at = up.clamp(0.0, 1.0) * 2.0;
    let i = (at as usize).min(1);
    let mix = |k: usize| RAMP[i][k] + (RAMP[i + 1][k] - RAMP[i][k]) * (at - i as f32);
    let lit = 0.62 + 0.38 * lit;
    Color::rgba(mix(0) * lit, mix(1) * lit, mix(2) * lit, 1.0)
}
