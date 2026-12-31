//! What makes a [`Solid`](super::Solid) quick, and keeps it so: finding the few lines and points that are near another, and
//! a limit on the work one outline may ask for.

use std::collections::HashMap;

use super::{P, length, sub};

/// What an outline may still cost. Every loop that can grow faster than the outline does spends from it, a step for each
/// thing looked at, so an outline can take long only up to here.
pub(crate) struct Work {
    left: usize,
}

impl Work {
    /// Many times what the letters and icons of a page take.
    pub(crate) const MOST: usize = 30_000_000;

    pub(crate) fn new() -> Self {
        Self { left: Self::MOST }
    }

    /// Takes `steps` of it, or nothing where that many aren't left: the outline is then too much.
    pub(crate) fn spend(&mut self, steps: usize) -> Option<()> {
        self.left = self.left.checked_sub(steps)?;
        Some(())
    }

    /// Only so many steps.
    #[cfg(test)]
    pub(crate) fn of(steps: usize) -> Self {
        Self { left: steps }
    }

    /// How many steps were spent.
    #[cfg(test)]
    pub(crate) fn spent(&self) -> usize {
        Self::MOST - self.left
    }
}

/// Things that each reach from one height to another, by the bands of height they're in.
pub(super) struct Bands {
    top: f64,
    /// Bands to a unit of height.
    per: f64,
    count: usize,
    /// Where each band's things begin in `things`, and past the last, where they end.
    starts: Vec<usize>,
    things: Vec<u32>,
    /// The first band each thing is in.
    first: Vec<u32>,
}

impl Bands {
    pub(super) fn new(reach: &[[f64; 2]], work: &mut Work) -> Option<Self> {
        work.spend(reach.len())?;
        let top = reach.iter().fold(f64::MAX, |m, r| m.min(r[0]));
        let bottom = reach.iter().fold(f64::MIN, |m, r| m.max(r[1]));
        // As many as leave each thing in a few of them: one for each where all are low, and few where most are high.
        let most = reach.len().max(1);
        let high: f64 = reach.iter().map(|r| r[1] - r[0]).sum();
        let count = ((3.0 * most as f64 * (bottom - top) / high.max(1e-300)) as usize).clamp(1, most);
        let mut bands = Self {
            top,
            per: if bottom > top {
                count as f64 / (bottom - top)
            } else {
                0.0
            },
            count,
            starts: vec![0; count + 1],
            things: Vec::new(),
            first: Vec::with_capacity(reach.len()),
        };
        for r in reach {
            let (from, to) = (bands.band(r[0]), bands.band(r[1]));
            work.spend(to - from + 1)?;
            bands.first.push(from as u32);
            for band in from..=to {
                bands.starts[band + 1] += 1;
            }
        }
        for band in 0..count {
            bands.starts[band + 1] += bands.starts[band];
        }
        let mut next = bands.starts.clone();
        bands.things = vec![0; next[count]];
        for (i, r) in reach.iter().enumerate() {
            for band in bands.band(r[0])..=bands.band(r[1]) {
                bands.things[next[band]] = i as u32;
                next[band] += 1;
            }
        }
        Some(bands)
    }

    fn band(&self, y: f64) -> usize {
        (((y - self.top) * self.per).max(0.0) as usize).min(self.count - 1)
    }

    fn of(&self, band: usize) -> &[u32] {
        &self.things[self.starts[band]..self.starts[band + 1]]
    }

    /// Everything that may reach the height `y`.
    pub(super) fn at(&self, y: f64, work: &mut Work) -> Option<&[u32]> {
        let things = self.of(self.band(y));
        work.spend(things.len() + 1)?;
        Some(things)
    }

    /// Everything that may reach a height between two, once each.
    pub(super) fn between(&self, [from, to]: [f64; 2], work: &mut Work) -> Option<impl Iterator<Item = usize>> {
        let (from, to) = (self.band(from), self.band(to));
        work.spend(self.starts[to + 1] - self.starts[from] + to - from + 1)?;
        let own = move |band: usize| {
            let new = move |&&i: &&u32| (self.first[i as usize] as usize).max(from) == band;
            self.of(band).iter().filter(new).map(|&i| i as usize)
        };
        Some((from..=to).flat_map(own))
    }
}

/// Points, of which those as near each other as `snap` are one.
pub(super) struct Points {
    pub(super) all: Vec<P>,
    snap: f64,
    /// The newest point in each square of a grid, and for each point the one before it in its square.
    newest: HashMap<[i64; 2], usize>,
    before: Vec<Option<usize>>,
}

impl Points {
    pub(super) fn new(snap: f64) -> Self {
        Self {
            all: Vec::new(),
            snap,
            newest: HashMap::new(),
            before: Vec::new(),
        }
    }

    /// The number of the point at `p`: the first that's near enough, or a new one.
    pub(super) fn at(&mut self, p: P, work: &mut Work) -> Option<usize> {
        // About what looking a square up costs.
        work.spend(30)?;
        let square = |by: f64| p.map(|v| ((v + by) / (4.0 * self.snap)).floor() as i64);
        let ([left, top], [right, bottom]) = (square(-self.snap), square(self.snap));
        let mut has: Option<usize> = None;
        for x in left..=right {
            for y in top..=bottom {
                let mut next = self.newest.get(&[x, y]).copied();
                while let Some(k) = next {
                    work.spend(1)?;
                    if length(sub(self.all[k], p)) <= self.snap {
                        has = Some(has.map_or(k, |h| h.min(k)));
                    }
                    next = self.before[k];
                }
            }
        }
        if has.is_some() {
            return has;
        }
        self.all.push(p);
        let own = self.all.len() - 1;
        self.before.push(self.newest.insert(square(0.0), own));
        Some(own)
    }
}
