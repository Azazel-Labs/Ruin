//! Where the names of dropped items go, so that none covers another and none moves without a reason: plain
//! rectangles, with nothing of the page in it, for a game to copy.
//!
//! Each label has a home, the spot right over its item, and an offset from it. The camera moves the homes; the
//! labels keep their offsets, so they ride along with their items as if painted on the world. The rest is four
//! rules:
//!
//! - **The older label stays.** Labels are placed in the order they came. A new one takes the free spot nearest its
//!   home, among all those there; it never pushes one aside.
//! - **Only a label that would cover another moves.** Zooming out brings items together on the screen, and the
//!   younger of two labels that meet gives way ([`Labels::settle`]), by as little as it can: where it is counts
//!   for more than where it would be best.
//! - **A gap stays a gap.** Picking an item up moves nothing, so the next click lands where it was aimed.
//! - **Going home waits.** Labels pushed far from their items come back one at a time, when the app says nobody is
//!   aiming at them ([`Labels::relax`]), and only for a spot that's worth the move.

/// Pixels between two labels.
pub const GAP: f32 = 3.0;
/// How far into the gap a label may drift before it's moved. The camera's perspective brings items a little nearer
/// each other as it goes by, and this takes that up: the labels in a pile give a pixel each, rather than one of them
/// hopping out of it.
const SLACK: f32 = 2.0;
/// What a pixel sideways, and one below the home rather than above it, count for. Labels are far wider than tall,
/// so they stack; below, one starts to cover its item.
const SIDEWAYS: f32 = 0.8;
const BELOW: f32 = 1.25;
/// What a pixel away from where the label is counts for, beside one away from its home.
const STAY: f32 = 2.0;
/// The least a label must gain, in pixels nearer its home, to be moved back toward it.
const WORTH: f32 = 18.0;
/// How fast a label glides to a new offset: the share left after a second is e to the minus this.
const GLIDE: f32 = 16.0;

type Point = [f32; 2];

/// A label's place: positions are of its top left corner, in pixels.
#[derive(Clone, Debug)]
pub struct Label {
    pub key: u32,
    pub size: Point,
    /// Where it would be if it were alone.
    pub home: Point,
    /// How far from there it's been put, and how far it's drawn, gliding to it.
    pub offset: Point,
    shown: Point,
    placed: bool,
    /// Its place in the order labels came.
    age: u32,
}

impl Label {
    /// Where it's drawn.
    pub fn at(&self) -> Point {
        add(self.home, self.shown)
    }

    /// Where it's been put: where it's drawn once it's done gliding.
    fn put(&self) -> Point {
        add(self.home, self.offset)
    }

    /// How far it is from its home, sideways and below weighed in.
    fn away(&self) -> f32 {
        away(self.offset)
    }

    /// Whether it's drawn over `other`.
    pub fn covers(&self, other: &Label) -> bool {
        meet(self.at(), self.size, other.at(), other.size, 0.0)
    }
}

fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1]]
}

fn away(offset: Point) -> f32 {
    let down = if offset[1] > 0.0 { BELOW } else { 1.0 };
    (offset[0] * SIDEWAYS).hypot(offset[1] * down)
}

/// Whether two rectangles come nearer than `gap`.
fn meet(a: Point, a_size: Point, b: Point, b_size: Point, gap: f32) -> bool {
    a[0] < b[0] + b_size[0] + gap
        && b[0] < a[0] + a_size[0] + gap
        && a[1] < b[1] + b_size[1] + gap
        && b[1] < a[1] + a_size[1] + gap
}

/// The labels on the screen, the oldest first.
#[derive(Default)]
pub struct Labels {
    list: Vec<Label>,
    ages: u32,
}

impl Labels {
    pub fn iter(&self) -> impl Iterator<Item = &Label> {
        self.list.iter()
    }

    pub fn get(&self, key: u32) -> Option<&Label> {
        self.list.iter().find(|l| l.key == key)
    }

    /// Adds label `key`, the youngest: the next [`Labels::settle`] places it.
    pub fn add(&mut self, key: u32, size: Point, home: Point) {
        self.list.push(Label {
            key,
            size,
            home,
            offset: [0.0; 2],
            shown: [0.0; 2],
            placed: false,
            age: self.ages,
        });
        self.ages += 1;
    }

    /// Takes label `key` away. The rest stay where they are.
    pub fn remove(&mut self, key: u32) {
        self.list.retain(|l| l.key != key);
    }

    /// The camera or the item moved: label `key`'s home is now `home`.
    pub fn set_home(&mut self, key: u32, home: Point) {
        if let Some(l) = self.list.iter_mut().find(|l| l.key == key) {
            l.home = home;
        }
    }

    /// Places the new labels, and moves each label that would cover an older one to the nearest free spot.
    /// Returns how many that were there before had to move.
    pub fn settle(&mut self) -> usize {
        let mut moved = 0;
        for i in 0..self.list.len() {
            let l = &self.list[i];
            let fits = |o: &Label| !meet(l.put(), l.size, o.put(), o.size, GAP - SLACK);
            if l.placed && self.list[..i].iter().all(fits) {
                continue;
            }
            let spot = self.nearest(i, l.placed.then(|| l.put()));
            let l = &mut self.list[i];
            l.offset = sub(spot, l.home);
            if l.placed {
                moved += 1;
            } else {
                // A new label shows up in its place.
                l.shown = l.offset;
                l.placed = true;
            }
        }
        moved
    }

    /// Moves the label with the most to gain nearer its home, if any gains enough to be worth it. Returns whether
    /// one moved. Each move brings the labels nearer their homes, so it ends.
    pub fn relax(&mut self) -> bool {
        let mut best: Option<(usize, Point, f32)> = None;
        for (i, l) in self.list.iter().enumerate() {
            let now = l.away();
            if !l.placed || now <= best.as_ref().map_or(WORTH, |b| b.2) {
                continue;
            }
            let offset = sub(self.nearest(i, None), l.home);
            let gain = now - away(offset);
            if gain > best.as_ref().map_or(WORTH, |b| b.2) {
                best = Some((i, offset, gain));
            }
        }
        if let Some((i, offset, _)) = best {
            self.list[i].offset = offset;
        }
        best.is_some()
    }

    /// Lays every label out afresh, those with homes nearest `middle` first, as if none had been there before:
    /// what to compare with. Returns how many ended up somewhere else.
    pub fn sort_again(&mut self, middle: Point) -> usize {
        let before: Vec<(u32, Point, bool)> = self.list.iter().map(|l| (l.key, l.offset, l.placed)).collect();
        for l in &mut self.list {
            l.placed = false;
        }
        let far = |l: &Label| {
            let c = add(l.home, [l.size[0] / 2.0, l.size[1] / 2.0]);
            (c[0] - middle[0]).hypot(c[1] - middle[1])
        };
        self.list.sort_by(|a, b| far(a).total_cmp(&far(b)));
        self.settle();
        self.list.sort_by_key(|l| l.age);
        self.list
            .iter()
            .zip(&before)
            .filter(|(l, (_, was, placed))| *placed && (l.offset[0] - was[0]).hypot(l.offset[1] - was[1]) > GAP)
            .count()
    }

    /// Puts every label at its home, over whatever is there.
    pub fn stack(&mut self) {
        for l in &mut self.list {
            (l.offset, l.shown, l.placed) = ([0.0; 2], [0.0; 2], true);
        }
    }

    /// Glides the labels toward where they've been put, over `dt` seconds.
    pub fn glide(&mut self, dt: f32) {
        let k = 1.0 - (-dt * GLIDE).exp();
        for l in &mut self.list {
            let left = sub(l.offset, l.shown);
            l.shown = if left[0].hypot(left[1]) < 0.25 {
                l.offset
            } else {
                [l.shown[0] + left[0] * k, l.shown[1] + left[1] * k]
            };
        }
    }

    /// How many pairs of labels are drawn over each other.
    pub fn overlaps(&self) -> usize {
        let pairs = |(i, l): (usize, &Label)| self.list[i + 1..].iter().filter(|o| l.covers(o)).count();
        self.list.iter().enumerate().map(pairs).sum()
    }

    /// The free spot for label `i` that's nearest its home, and nearest `from` where it already is somewhere.
    ///
    /// The best spot is either the one it wants or one where it touches its neighbors: its left or right edge
    /// against one, its top or bottom against another. So those are all the spots there are to try.
    fn nearest(&self, i: usize, from: Option<Point>) -> Point {
        let l = &self.list[i];
        let others: Vec<&Label> = self
            .list
            .iter()
            .enumerate()
            .filter(|(k, o)| *k != i && o.placed)
            .map(|(_, o)| o)
            .collect();
        let starts = std::iter::once(l.home).chain(from);
        let (mut xs, mut ys): (Vec<f32>, Vec<f32>) = starts.map(|p| (p[0], p[1])).unzip();
        for o in &others {
            let at = o.put();
            xs.extend([at[0] - l.size[0] - GAP, at[0] + o.size[0] + GAP]);
            ys.extend([at[1] - l.size[1] - GAP, at[1] + o.size[1] + GAP]);
        }
        let cost = |p: Point| {
            let stay = from.map_or(0.0, |f| STAY * (p[0] - f[0]).hypot(p[1] - f[1]));
            away(sub(p, l.home)) + stay
        };
        let free = |p: Point| !others.iter().any(|o| meet(p, l.size, o.put(), o.size, GAP - SLACK));
        let (mut best, mut least) = (l.home, f32::INFINITY);
        for &x in &xs {
            // No spot on this line costs less than going straight to it.
            let across = (x - l.home[0]).abs() * SIDEWAYS + from.map_or(0.0, |f| STAY * (x - f[0]).abs());
            if across >= least {
                continue;
            }
            for &y in &ys {
                let c = cost([x, y]);
                if c < least && free([x, y]) {
                    (best, least) = ([x, y], c);
                }
            }
        }
        best
    }
}
