//! Looking at the island: where the camera is for a place and a zoom, how far the world has risen, and which models a
//! view of it needs. Those not made yet are made a few a frame, the coarser ground shown until they are.

use std::collections::HashMap;

use ruin::view3d::{Camera, Draw3d, Model3d, Vec3};

use super::built::Square;
use super::land::{HALF, P, lerp, step};
use super::tiles::{FINEST, Key, World, bounds, cell};
use super::town::SQUARE;

/// How much of the world the camera sees from its top edge to its bottom, in degrees.
pub const FOV: f32 = 30.0;
/// The nearest the camera goes.
pub const NEAREST: f32 = 24.0;
/// How big the ground's squares may look, in pixels, before finer ground is drawn.
const COARSE: f32 = 7.5;
/// How many pixels a scene unit has when buildings start to show, and when they're all there.
const BUILT: [f32; 2] = [2.6, 4.2];
/// The same for the buildings' windows.
const WINDOWS: [f32; 2] = [9.0, 15.0];
/// How many models it keeps that no view shows.
const SPARE: usize = 220;

/// Where the map looks: a place, how far off, and which way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub at: P,
    pub far: f32,
    pub yaw: f32,
    /// How far it's tilted down: 90 looks straight at the ground.
    pub pitch: f32,
    /// How far the world has risen: flat at 0, all the way at 1.
    pub rise: f32,
}

/// How far the world has risen when seen from `far` off: flat at 0, all the way at 1.
pub fn rise(far: f32) -> f32 {
    1.0 - step(120.0, 330.0, far)
}

/// How far the map tilts when it's `far` off, as a 3D map does.
pub fn tilt(far: f32) -> f32 {
    lerp(89.0, 48.0, 1.0 - step(70.0, 400.0, far))
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(v: Vec3) -> Vec3 {
    let l = dot(v, v).sqrt().max(1e-9);
    v.map(|c| c / l)
}

/// A camera in a view `size` big: what's in sight, and what's under a point of it.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub camera: Camera,
    eye: Vec3,
    ahead: Vec3,
    right: Vec3,
    up: Vec3,
    size: [f32; 2],
    /// Pixels a unit has, a unit away.
    pub focal: f32,
    /// How far the world has risen.
    pub rise: f32,
}

impl Sight {
    pub fn new(look: &Look, ground: f32, size: [f32; 2]) -> Sight {
        let rise = look.rise.max(0.02);
        let target = [look.at[0], ground * rise, look.at[1]];
        let camera = Camera::orbit(target, look.yaw, look.pitch, look.far)
            .fov_deg(FOV)
            .near((look.far * 0.05).max(0.4));
        let ahead = unit(sub(camera.target, camera.eye));
        let right = unit(cross(ahead, camera.up));
        Sight {
            camera,
            eye: camera.eye,
            ahead,
            right,
            up: cross(right, ahead),
            size,
            focal: size[1] / 2.0 / (FOV.to_radians() / 2.0).tan(),
            rise,
        }
    }

    /// The way through point `at` of the view, in pixels from its top left.
    fn ray(&self, at: [f32; 2]) -> Vec3 {
        let (x, y) = (
            (at[0] - self.size[0] / 2.0) / self.focal,
            (self.size[1] / 2.0 - at[1]) / self.focal,
        );
        std::array::from_fn(|i| self.ahead[i] + self.right[i] * x + self.up[i] * y)
    }

    /// Where the level `high` units up is under point `at` of the view.
    pub fn level(&self, at: [f32; 2], high: f32) -> Option<P> {
        let d = self.ray(at);
        if d[1] > -1e-4 {
            return None;
        }
        let t = (high - self.eye[1]) / d[1];
        (t > 0.0).then(|| [self.eye[0] + d[0] * t, self.eye[2] + d[2] * t])
    }

    /// The ground under point `at` of the view.
    pub fn ground(&self, world: &World, at: [f32; 2]) -> Option<P> {
        let mut p = self.level(at, 0.0)?;
        for _ in 0..4 {
            p = self.level(at, world.land.height(p).max(0.0) * self.rise)?;
        }
        Some(p)
    }

    /// Whether any of the box from `lo` to `hi` may be in sight.
    fn sees(&self, lo: Vec3, hi: Vec3) -> bool {
        let half = [self.size[0] / 2.0 / self.focal, self.size[1] / 2.0 / self.focal];
        // Which sides of the view every corner is past.
        let mut past = 0b11111;
        for k in 0..8 {
            let c = [
                if k & 1 == 0 { lo[0] } else { hi[0] },
                if k & 2 == 0 { lo[1] } else { hi[1] },
                if k & 4 == 0 { lo[2] } else { hi[2] },
            ];
            let d = sub(c, self.eye);
            let (x, y, z) = (dot(d, self.right), dot(d, self.up), dot(d, self.ahead));
            let out = [
                x > z * half[0],
                -x > z * half[0],
                y > z * half[1],
                -y > z * half[1],
                z < self.camera.near,
            ];
            past &= out.iter().enumerate().fold(0, |m, (i, &o)| m | (u32::from(o) << i));
        }
        past == 0
    }

    /// How many pixels a unit at the nearest of the box from `lo` to `hi` has.
    fn scale(&self, lo: Vec3, hi: Vec3) -> f32 {
        let d: Vec3 = std::array::from_fn(|i| (lo[i] - self.eye[i]).max(self.eye[i] - hi[i]).max(0.0));
        self.focal / dot(d, d).sqrt().max(0.1)
    }
}

/// The models made so far.
pub struct Models {
    ocean: Model3d,
    ground: HashMap<Key, (Model3d, u64)>,
    built: HashMap<(i32, i32), (Option<Square>, u64)>,
    /// What's wanted and not made, with how much.
    wanted: Vec<(f32, Want)>,
    turn: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Want {
    Ground(Key),
    Built((i32, i32)),
}

/// What a view draws.
#[derive(Default)]
pub struct Shown {
    ground: Vec<Key>,
    /// Each with how far it's faded in, and how far its windows are.
    built: Vec<((i32, i32), f32, f32)>,
}

impl Models {
    pub fn new() -> Models {
        Models {
            ocean: World::ocean(),
            ground: HashMap::new(),
            built: HashMap::new(),
            wanted: Vec::new(),
            turn: 0,
        }
    }

    /// Starts a frame: views ask what they need after it.
    pub fn begin(&mut self) {
        self.turn += 1;
        self.wanted.clear();
    }

    /// What `sight` shows of what's made, and asks for the rest.
    pub fn sighted(&mut self, sight: &Sight) -> Shown {
        let mut shown = Shown::default();
        self.visit(sight, (0, 0, 0), &mut shown.ground);
        if BUILT[0] < sight.focal / (sight.camera.near / 0.05).max(1.0) * 3.0 {
            // The squares in sight, from the box of what the view's edges reach.
            let [w, h] = sight.size;
            let reach: Vec<P> = [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]]
                .into_iter()
                .filter_map(|c| sight.level(c, 0.0))
                .collect();
            let whole = reach.len() < 4;
            let span = |k: usize| {
                let lo = reach.iter().map(|p| p[k]).fold(f32::INFINITY, f32::min);
                let hi = reach.iter().map(|p| p[k]).fold(f32::NEG_INFINITY, f32::max);
                let of = |v: f32| (v.clamp(-HALF, HALF) / SQUARE).floor() as i32;
                if whole {
                    of(-HALF)..=of(HALF)
                } else {
                    of(lo) - 1..=of(hi) + 1
                }
            };
            for key in span(0).flat_map(|i| span(1).map(move |j| (i, j))) {
                let lo = [key.0 as f32 * SQUARE, 0.0, key.1 as f32 * SQUARE];
                let hi = [lo[0] + SQUARE, 30.0 * sight.rise, lo[2] + SQUARE];
                let scale = sight.scale(lo, hi);
                let fade = step(BUILT[0], BUILT[1], scale);
                if fade <= 0.0 || !sight.sees(lo, hi) {
                    continue;
                }
                match self.built.get_mut(&key) {
                    Some((_, used)) => {
                        *used = self.turn;
                        shown.built.push((key, fade, step(WINDOWS[0], WINDOWS[1], scale)));
                    }
                    None => self.wanted.push((scale * 0.5, Want::Built(key))),
                }
            }
        }
        shown
    }

    /// Adds the tiles that show `key`'s square, itself or finer. Whether they cover it.
    fn visit(&mut self, sight: &Sight, key: Key, out: &mut Vec<Key>) -> bool {
        let [lo, hi] = bounds(key);
        let hi = [hi[0], 72.0 * sight.rise, hi[2]];
        if !sight.sees(lo, hi) {
            return true;
        }
        let scale = sight.scale(lo, hi);
        let (level, i, j) = key;
        if level < FINEST && cell(level) * scale > COARSE {
            let start = out.len();
            let mut all = true;
            for (di, dj) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                all &= self.visit(sight, (level + 1, 2 * i + di, 2 * j + dj), out);
            }
            if all {
                return true;
            }
            // Some of the finer ground isn't made: this square stays whole till it is.
            if let Some((_, used)) = self.ground.get_mut(&key) {
                *used = self.turn;
                out.truncate(start);
                out.push(key);
                return true;
            }
        }
        match self.ground.get_mut(&key) {
            Some((_, used)) => {
                *used = self.turn;
                out.push(key);
                true
            }
            None => {
                self.wanted.push((scale + 1e4 / (1 << level) as f32, Want::Ground(key)));
                false
            }
        }
    }

    /// Makes up to `count` of the models asked for, the most wanted first. Whether it made any.
    pub fn make(&mut self, world: &World, count: usize) -> bool {
        self.wanted.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut done: Vec<Want> = Vec::new();
        for (_, want) in std::mem::take(&mut self.wanted) {
            if done.len() == count {
                break;
            }
            if done.contains(&want) {
                continue;
            }
            match want {
                Want::Ground(key) => {
                    self.ground.insert(key, (world.ground(key), self.turn));
                }
                Want::Built(key) => {
                    self.built.insert(key, (world.square(key), self.turn));
                }
            }
            done.push(want);
        }
        if self.ground.len() + self.built.len() > 2 * SPARE {
            self.forget();
        }
        !done.is_empty()
    }

    /// Lets go of the models longest out of sight.
    fn forget(&mut self) {
        let mut turns: Vec<u64> = (self.ground.values().map(|m| m.1))
            .chain(self.built.values().map(|m| m.1))
            .collect();
        turns.sort_unstable_by(|a, b| b.cmp(a));
        let keep = turns[SPARE].min(self.turn);
        // The coarse ground stays: it's what shows first wherever the map goes.
        self.ground.retain(|k, m| m.1 >= keep || k.0 < 2);
        self.built.retain(|_, m| m.1 >= keep);
    }

    /// Draws the ground.
    pub fn draw_ground(&self, d: &mut Draw3d<'_>, shown: &Shown, sight: &Sight) {
        d.no_pick();
        d.model(&self.ocean);
        for key in &shown.ground {
            if let Some((m, _)) = self.ground.get(key) {
                d.model(m).stretch([1.0, sight.rise, 1.0]);
            }
        }
    }

    /// Draws what's built, over the ground and what lies on it.
    pub fn draw_built(&self, d: &mut Draw3d<'_>, shown: &Shown, sight: &Sight) {
        let squares =
            || (shown.built.iter()).filter_map(|(k, fade, near)| Some((self.built.get(k)?.0.as_ref()?, *fade, *near)));
        let up = [1.0, sight.rise, 1.0];
        for (s, fade, _) in squares() {
            d.model(&s.shadows)
                .stretch(up)
                .fade(0.36 * fade * lerp(0.5, 1.0, sight.rise));
        }
        for (s, fade, near) in squares() {
            d.model(&s.solid).stretch(up).fade(fade);
            if let Some(w) = s.windows.as_ref().filter(|_| near > 0.0) {
                d.model(w).stretch(up).fade(near);
            }
        }
    }

    /// The tiles that are made, for tests.
    #[cfg(test)]
    pub fn made(&self) -> (usize, usize) {
        (self.ground.len(), self.built.len())
    }
}
