//! Flashing that can give people seizures: the page is played and drawn small, and each spot's flashes are counted as
//! WCAG 2.2 says (success criterion 2.3.1, and its general and red flash thresholds).

use std::collections::BTreeMap;

use crate::document::{Document, Viewport};
use crate::dom::NodeId;
use crate::dom::diag::Diagnostic;
use crate::paint::cpu;
use crate::paint::vision::lights;
use crate::style::values::Color;

/// How many times a second the page is looked at: as often as most screens show it.
const RATE: f64 = 60.0;
/// The CSS pixels to a spot, each way. One is 0.09 degrees of what someone sees, and WCAG leaves out balanced patterns finer
/// than 0.1.
const SPOT: u32 = 4;
/// The part of the page someone sees at a glance, in CSS pixels: 10 degrees. Flashing over a quarter of it is dangerous.
const GLANCE: (u32, u32) = (341, 256);
/// The spots that make a quarter of a glance.
const QUARTER: u32 = GLANCE.0 * GLANCE.1 / 4 / (SPOT * SPOT);
/// The changes in a second that make more than three flashes: each is a change and one back.
const CHANGES: usize = 8;
/// How many looks apart changes may be and still be one flash of the whole area: a fade gets to a color that's closer sooner.
/// Text that scrolls by changes its spots one after another instead, which doesn't flash.
const TOGETHER: u32 = 3;
/// The most spots of a flash whose elements are looked up.
const ASKED: usize = 64;

/// The last changes of a spot, one way and back.
#[derive(Clone, Copy, Default)]
struct Changes {
    /// The looks they were at, the newest at `count - 1`, going round.
    at: [u32; CHANGES],
    count: u32,
    /// Which way the newest one went.
    up: bool,
}

impl Changes {
    fn add(&mut self, look: u32, up: bool) {
        self.at[self.count as usize % CHANGES] = look;
        self.count += 1;
        self.up = up;
    }

    /// Whether the spot flashed more than three times in the second up to `look`, and changed last just now, `up` or down.
    fn flashes(&self, look: u32, up: bool) -> bool {
        if self.count < CHANGES as u32 || self.up != up {
            return false;
        }
        let newest = self.at[(self.count as usize - 1) % CHANGES];
        let oldest = self.at[self.count as usize % CHANGES];
        look - newest < TOGETHER && f64::from(newest - oldest) < RATE
    }
}

/// How bright a spot gets and gets back: its changes of a tenth of the way from black to white or more, with the darker
/// side under 0.8.
#[derive(Clone, Copy)]
struct Light {
    low: f32,
    high: f32,
    /// Whether it got brighter last, once it changed.
    up: Option<bool>,
}

impl Light {
    fn new(l: f32) -> Light {
        Light {
            low: l,
            high: l,
            up: None,
        }
    }

    /// Takes in how bright it is now: whether that's a change, and which way.
    fn now(&mut self, l: f32) -> Option<bool> {
        self.low = self.low.min(l);
        self.high = self.high.max(l);
        // A tenth, but for rounding.
        let rose = l - self.low >= 0.0999 && self.low < 0.8 && self.up != Some(true);
        let fell = self.high - l >= 0.0999 && l < 0.8 && self.up != Some(false);
        if !rose && !fell {
            return None;
        }
        // It's as bright, or as dark, as it has been since: what comes next is measured from here.
        (self.low, self.high, self.up) = (l, l, Some(rose));
        self.up
    }
}

/// A spot's changes to and from saturated red.
#[derive(Clone, Copy)]
struct Red {
    /// The reddest it was since it turned red, or else the least red since it stopped.
    furthest: [f32; 2],
    red: bool,
}

impl Red {
    fn new(rgb: [f32; 3]) -> Red {
        Red {
            furthest: hue(rgb),
            red: is_red(rgb),
        }
    }

    /// Takes in its color now: whether it turned red (true), or back.
    fn now(&mut self, rgb: [f32; 3]) -> Option<bool> {
        let hue = hue(rgb);
        // More than 0.2 apart in CIE 1976's diagram.
        if apart(self.furthest, hue) > 0.2 && (self.red || is_red(rgb)) {
            (self.furthest, self.red) = (hue, !self.red);
            return Some(self.red);
        }
        let redder = apart(hue, REDDEST) < apart(self.furthest, REDDEST);
        if redder == self.red {
            self.furthest = hue;
        }
        None
    }
}

/// Where sRGB's red is in that diagram.
const REDDEST: [f32; 2] = [0.4507, 0.5229];

/// Whether linear color `rgb` is a saturated red, and not too dark to look like one.
fn is_red([r, g, b]: [f32; 3]) -> bool {
    r >= DIM && r >= 0.8 * (r + g + b)
}

/// The least light that still has a color to someone looking.
const DIM: f32 = 1.0 / 16.0;

/// Where linear color `rgb` is in CIE 1976's diagram, u′ and v′. What's too dark to have a color is where gray is.
fn hue([r, g, b]: [f32; 3]) -> [f32; 2] {
    let (r, g, b) = if r.max(g).max(b) < DIM {
        (1.0, 1.0, 1.0)
    } else {
        (r, g, b)
    };
    let x = 0.412_456 * r + 0.357_576 * g + 0.180_438 * b;
    let y = 0.212_673 * r + 0.715_152 * g + 0.072_175 * b;
    let z = 0.019_334 * r + 0.119_192 * g + 0.950_304 * b;
    let sum = x + 15.0 * y + 3.0 * z;
    [4.0 * x / sum, 9.0 * y / sum]
}

fn apart(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// What's known of a spot.
#[derive(Clone, Copy)]
struct Spot {
    rgba: [u8; 4],
    light: Light,
    lights: Changes,
    red: Red,
    reds: Changes,
}

/// The spots of the page as it plays.
struct Watch {
    size: (u32, u32),
    spots: Vec<Spot>,
    light: [f32; 256],
}

impl Watch {
    fn rgb(&self, p: [u8; 4]) -> [f32; 3] {
        [p[0], p[1], p[2]].map(|c| self.light[usize::from(c)])
    }

    /// Takes in how the page looks at `look`.
    fn see(&mut self, image: &cpu::Image, look: u32) {
        let pixels = image.pixels.as_chunks::<4>().0;
        let size = (image.width, image.height);
        if self.size != size {
            self.size = size;
            self.spots = pixels
                .iter()
                .map(|&rgba| {
                    let rgb = self.rgb(rgba);
                    Spot {
                        rgba,
                        light: Light::new(luminance(rgb)),
                        lights: Changes::default(),
                        red: Red::new(rgb),
                        reds: Changes::default(),
                    }
                })
                .collect();
            return;
        }
        for (i, &rgba) in pixels.iter().enumerate() {
            if self.spots[i].rgba == rgba {
                continue;
            }
            let rgb = self.rgb(rgba);
            let spot = &mut self.spots[i];
            spot.rgba = rgba;
            if let Some(up) = spot.light.now(luminance(rgb)) {
                spot.lights.add(look, up);
            }
            if let Some(up) = spot.red.now(rgb) {
                spot.reds.add(look, up);
            }
        }
    }

    /// The spots that flash too often at `look`, over too much of what someone sees at a glance: each once. `red` for those
    /// that turn red and back.
    fn flashing(&self, look: u32, red: bool) -> Vec<(u32, u32)> {
        let (w, h) = self.size;
        let mut found = Vec::new();
        for up in [true, false] {
            let flashes = |i: usize| {
                let spot = &self.spots[i];
                if red { &spot.reds } else { &spot.lights }.flashes(look, up)
            };
            let all: Vec<bool> = (0..self.spots.len()).map(flashes).collect();
            if (all.iter().filter(|f| **f).count() as u32) <= QUARTER {
                continue;
            }
            // How many flash above and left of each corner between spots.
            let row = w as usize + 1;
            let mut sums = vec![0u32; row * (h as usize + 1)];
            for y in 0..h as usize {
                for x in 0..w as usize {
                    let own = u32::from(all[y * w as usize + x]);
                    sums[(y + 1) * row + x + 1] =
                        own + sums[y * row + x + 1] + sums[(y + 1) * row + x] - sums[y * row + x];
                }
            }
            let glance = (GLANCE.0.div_ceil(SPOT).min(w), GLANCE.1.div_ceil(SPOT).min(h));
            let mut worst = (QUARTER, None);
            for y in 0..=h - glance.1 {
                for x in 0..=w - glance.0 {
                    let at = |x: u32, y: u32| sums[y as usize * row + x as usize];
                    let (x1, y1) = (x + glance.0, y + glance.1);
                    let n = at(x1, y1) + at(x, y) - at(x, y1) - at(x1, y);
                    if n > worst.0 {
                        worst = (n, Some((x, y)));
                    }
                }
            }
            if let Some((x0, y0)) = worst.1 {
                let inside = (y0..y0 + glance.1).flat_map(|y| (x0..x0 + glance.0).map(move |x| (x, y)));
                found.extend(inside.filter(|&(x, y)| all[(y * w + x) as usize]));
            }
        }
        found
    }
}

/// How bright linear color `rgb` is, from 0 to 1.
fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// What was found of an element that flashes.
#[derive(Default)]
struct Found {
    spots: usize,
    /// Whether it, or what Ruin adds to it, moves by itself.
    moves: bool,
    red: bool,
}

impl Document {
    /// Warnings (`access-flashes`) for what flashes more than three times in a second over more than a quarter of what someone sees at a
    /// glance (87,296 CSS pixels), which can give people with photosensitive epilepsy a seizure: light and dark, or red and
    /// another color, as WCAG 2.2 measures them (2.3.1). It plays the page from the clock's time for `seconds` more, at
    /// `viewport`, drawing it small on the CPU 60 times a second, and leaves the clock there. A page where nothing moves costs
    /// one update.
    ///
    /// It sees what plays by itself: put the page in the state to check first, such as with a class that a hit adds. Pictures that move
    /// (GIF, WebP) and Lottie animations count. A canvas's drawing doesn't: Ruin has only its place.
    pub fn flash_lints(&mut self, viewport: Viewport, seconds: f64) -> Vec<Diagnostic> {
        let start = self.time();
        let mut watch = Watch {
            size: (0, 0),
            spots: Vec::new(),
            light: lights(),
        };
        let mut renderer = cpu::Renderer::new();
        renderer.set_backdrop(Color::WHITE);
        let mut found: BTreeMap<NodeId, Found> = BTreeMap::new();
        let looks = (seconds * RATE).round().max(0.0) as u32;
        let mut wait = 0;
        for look in 0..=looks {
            let time = start + f64::from(look) / RATE;
            if look > 0 {
                self.set_time(time);
            }
            if look < wait {
                continue;
            }
            self.update(viewport);
            let Some((frame, _)) = self.current.as_ref() else {
                return Vec::new();
            };
            let list = frame.display_list.scaled(1.0 / SPOT as f32);
            watch.see(renderer.render(&list, &mut self.engine, None), look);
            for red in [false, true] {
                let spots = watch.flashing(look, red);
                let step = spots.len().div_ceil(ASKED).max(1);
                for &(x, y) in spots.iter().step_by(step) {
                    let middle = |v: u32| (v as f32 + 0.5) * SPOT as f32;
                    if let Some(node) = self.painted_at(middle(x), middle(y)) {
                        let (node, moves) = self.moving_around(node);
                        let found = found.entry(node).or_default();
                        found.spots += 1;
                        found.moves |= moves;
                        found.red |= red;
                    }
                }
            }
            // Nothing changes until then, such as a picture's next frame.
            let Some(next) = self.next_frame_at() else { break };
            wait = ((next - start) * RATE).ceil().max(0.0) as u32;
        }
        // What's behind something that comes and goes is hit while it's gone: it only counts if nothing that moves was.
        let moves = found.values().any(|f| f.moves);
        let mut order: Vec<(NodeId, Found)> = found.into_iter().filter(|(_, f)| !moves || f.moves).collect();
        let most = order.iter().map(|(_, f)| f.spots).max().unwrap_or(0);
        // And not a few spots at another's edge.
        order.retain(|(_, f)| f.spots * 8 >= most);
        let mut out = Vec::new();
        for (node, Found { red, .. }) in order {
            let what = if red { "turns red and back" } else { "flashes" };
            self.lint(
                &mut out,
                node,
                "access-flashes",
                format!("this {what} more than three times in a second, which can give people seizures"),
                "flash three times a second or less, fade gently instead (under a tenth of the way from black to white), or keep it under 21,824 CSS pixels, such as 147 by 147",
            );
        }
        out
    }

    /// Whether something plays on `node` itself: an animation, a transition, or a picture or Lottie animation that moves.
    fn moves_itself(&self, node: NodeId) -> bool {
        let media = &self.media;
        media.tracks.iter().any(|t| t.node == node)
            || media.properties.iter().any(|t| t.node == node)
            || self.animating.has_custom(node)
            || media.playing.contains_key(&node)
            || media.images.get(&node).is_some_and(|s| s.image.is_animated())
    }

    /// The nearest of `node` and what it's in that moves, and whether one does: with a place in the page's source, so it's the
    /// element for a pseudo-element.
    fn moving_around(&self, node: NodeId) -> (NodeId, bool) {
        let up = |from: NodeId| std::iter::successors(Some(from), |&n| self.tree.node(n).parent());
        let moving = up(node).find(|&n| self.moves_itself(n));
        let from = moving.unwrap_or(node);
        let written = up(from).find(|&n| self.tree.node(n).source.is_some());
        (written.unwrap_or(from), moving.is_some())
    }
}

#[cfg(test)]
mod tests;
