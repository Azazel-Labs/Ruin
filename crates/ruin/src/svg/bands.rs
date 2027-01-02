//! Colors around a point. SVG has no gradient for that, so a turn is cut into solid wedges, each as wide as the
//! color takes to change by one of its 256 levels: as smooth as the gradient, and still sharp at any size.

use super::*;
use paint::Stop;

/// The radius a turn is drawn with, for whoever places it to scale: its points are whole and hundredths of these.
pub(super) const DISC: f32 = 1000.;
/// How far a wedge goes on under the next, in turns, so that no light shows between the two.
const UNDER: f32 = 0.125;
/// The most wedges in a turn, and the most places its colors turn at that are looked at one by one.
const MOST: usize = 2048;

/// The colors around a point, clockwise from up.
pub(super) struct Turn<'a> {
    /// Where the color stops going straight to the next, in turns from 0 to 1, in order.
    pub breaks: Vec<f32>,
    /// The premultiplied color at a part of the turn.
    pub color: &'a dyn Fn(f32) -> [f32; 4],
}

struct Band {
    from: f32,
    to: f32,
    /// Premultiplied.
    color: [f32; 4],
}

/// Where the colors of a CSS gradient's `stops` change course within a whole turn.
pub(super) fn breaks(stops: &[Stop], repeat: bool) -> Vec<f32> {
    let (first, last) = (stops[0].offset, stops[stops.len() - 1].offset);
    let span = last - first;
    let mut at = vec![0., 1.];
    if !repeat || span <= 0. {
        at.extend(stops.iter().map(|s| s.offset));
    } else if stops.len() as f32 / span > MOST as f32 {
        at.extend((1..MOST).map(|i| i as f32 / MOST as f32));
    } else {
        for k in (-last / span).floor() as i32..=((1. - first) / span).ceil() as i32 {
            at.extend(stops.iter().map(|s| s.offset + k as f32 * span));
        }
    }
    at.retain(|t| (0. ..=1.).contains(t));
    at.sort_by(f32::total_cmp);
    at
}

/// Cuts `turn` in bands of one color each, none narrower than `least` of it.
fn cut(turn: &Turn<'_>, least: f32) -> Vec<Band> {
    let least = least.max(1. / MOST as f32);
    let mut bands: Vec<Band> = Vec::new();
    for pair in turn.breaks.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let wide = b - a;
        if wide < 1e-6 {
            continue;
        }
        // At the ends themselves there may be two colors.
        let (c, d) = ((turn.color)(a + wide * 1e-3), (turn.color)(b - wide * 1e-3));
        let levels = (0..4).map(|k| (c[k] - d[k]).abs() * 255.).fold(0., f32::max);
        let n = levels.min(wide / least).ceil().max(1.) as usize;
        let at = |i: usize| a + wide * i as f32 / n as f32;
        for i in 0..n {
            let color = (turn.color)((at(i) + at(i + 1)) / 2.);
            match bands.last_mut() {
                Some(before) if before.color == color => before.to = at(i + 1),
                _ => bands.push(Band {
                    from: at(i),
                    to: at(i + 1),
                    color,
                }),
            }
        }
    }
    tint(&mut bands);
    bands
}

/// Gives what's as good as clear the color of what's next to it that shows more, or the edge between the two would have
/// a line of its own color, which a gradient that mixes premultiplied colors doesn't.
fn tint(bands: &mut [Band]) {
    let clear = |b: &Band| b.color[3] < 0.01;
    let n = bands.len();
    let mut i = 0;
    while i < n {
        let end = (i..n).find(|&k| !clear(&bands[k])).unwrap_or(n);
        if end > i && end - i < n {
            // The turn's end is next to its start.
            let (before, after) = (bands[(i + n - 1) % n].color, bands[end % n].color);
            let like = if before[3] > after[3] { before } else { after };
            for b in &mut bands[i..end] {
                b.color = std::array::from_fn(|k| like[k] / like[3].max(1e-6) * b.color[3].max(1e-6));
            }
        }
        i = end + 1;
    }
}

fn wedge(from: f32, to: f32) -> String {
    let n = ((to - from) * 4.).ceil().max(1.);
    let step = (to - from) / n;
    // Its outer side is straight, and the disc inside it.
    let r = DISC / (step * std::f32::consts::PI).cos();
    let mut d = String::from("M0 0");
    for i in 0..=n as usize {
        let (sin, cos) = ((from + step * i as f32) * std::f32::consts::TAU).sin_cos();
        write!(d, " {} {}", short(r * sin), short(-r * cos)).unwrap();
    }
    d.push('Z');
    d
}

/// `bands` in order, each on top of the end of the one before. The last reaches under the first ones, which are
/// drawn once more, so the turn's start is one clean edge too.
fn wedges(bands: &[Band], color: impl Fn(&Band) -> Color) -> String {
    let mut s = String::new();
    if let [all] = bands {
        write!(
            s,
            r#"<rect x="-{DISC}" y="-{DISC}" width="{}" height="{}" {}/>"#,
            2. * DISC,
            2. * DISC,
            ink("fill", color(all), 1.)
        )
        .unwrap();
        return s;
    }
    let mut draw =
        |b: &Band, to: f32| write!(s, r#"<path d="{}" {}/>"#, wedge(b.from, to), ink("fill", color(b), 1.)).unwrap();
    for b in bands {
        draw(b, b.to + UNDER);
    }
    let again = &bands[..bands.partition_point(|b| b.from < UNDER)];
    let end = again.last().map_or(0., |b| b.to);
    for b in again {
        draw(b, (b.to + UNDER).min(end));
    }
    s
}

impl Writer {
    /// Writes `turn` around the origin, [`DISC`] in radius, for a `<use>` to scale and clip: its id, and the
    /// opacity to use it with. No band is narrower than `least` of the turn.
    pub(super) fn turn(&mut self, turn: &Turn<'_>, least: f32) -> (usize, f32) {
        let bands = cut(turn, least);
        let Some(first) = bands.first() else {
            return (self.shared(String::new()), 0.);
        };
        let straight = |b: &Band| Color {
            a: 1.,
            ..brushes::unpremultiplied(b.color)
        };
        let alpha = first.color[3];
        let mut drawn = wedges(&bands, straight);
        if bands.iter().all(|b| (b.color[3] - alpha).abs() < 1e-4) {
            return (self.shared(drawn), alpha);
        }
        // Wedges that overlap can't be see-through themselves: how much they are is a mask of wedges in gray.
        let gray = wedges(&bands, |b| {
            let v = b.color[3];
            Color {
                r: v,
                g: v,
                b: v,
                a: 1.,
            }
        });
        let (at, size) = (-DISC, 2. * DISC);
        let id = self.shared_as(gray, |id, gray| {
            format!(r#"<mask id="r{id}" maskUnits="userSpaceOnUse" x="{at}" y="{at}" width="{size}" height="{size}">{gray}</mask>"#)
        });
        drawn = format!(r#"<g mask="url(#r{id})">{drawn}</g>"#);
        (self.shared(drawn), 1.)
    }
}
