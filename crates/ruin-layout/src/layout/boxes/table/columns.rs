//! How wide a table's columns are: what their cells need, and how a width is shared out among them, as CSS Tables 3
//! says and, where it leaves a choice, browsers do.

/// A column as it's sized.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Track {
    /// The width its content can't be narrower than, and the one it's widest at.
    pub(super) min: f32,
    pub(super) max: f32,
    /// The share of the table it's to be, if a cell or a column says one (1 for all of it).
    pub(super) percent: Option<f32>,
    /// The padding and borders beside that share, in a table laid out by its first row alone.
    pub(super) beside: f32,
    /// Whether a cell or a column gives it a width in pixels, which `max` then is.
    pub(super) fixed: bool,
    /// Whether no cell starts in it, only cells further left reach over it: it takes no room of its own.
    pub(super) merged: bool,
    /// `visibility: collapse`: it takes no room once the rest is worked out.
    pub(super) gone: bool,
}

/// What a cell, or a column's box, asks of the columns it covers.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Need {
    pub(super) min: f32,
    pub(super) max: f32,
    pub(super) percent: Option<f32>,
    pub(super) beside: f32,
    pub(super) fixed: bool,
}

impl Track {
    /// Takes in what a cell in this column alone asks: a width in pixels wins over how wide other cells' content is.
    pub(super) fn take(&mut self, n: Need) {
        self.min = self.min.max(n.min);
        self.max = match (self.fixed, n.fixed) {
            (true, true) | (false, false) => self.max.max(n.max),
            (true, false) => self.max,
            (false, true) => n.max,
        }
        .max(self.min);
        self.fixed |= n.fixed;
        if let Some(p) = n.percent {
            self.percent = Some(self.percent.unwrap_or(0.0).max(p));
        }
    }

    fn auto(&self) -> bool {
        !self.fixed && self.percent.is_none() && !self.merged
    }
}

/// Shares `total` out by `weights`, or evenly when they come to nothing, adding to the widths `to` gives.
fn share(widths: &mut [f32], total: f32, weights: impl Fn(usize) -> Option<f32>) {
    let mut sum = 0.0;
    let mut count = 0;
    for i in 0..widths.len() {
        if let Some(w) = weights(i) {
            sum += w;
            count += 1;
        }
    }
    for (i, width) in widths.iter_mut().enumerate() {
        if let Some(w) = weights(i) {
            *width += if sum > 0.0 {
                total * w / sum
            } else {
                total / count as f32
            };
        }
    }
}

/// The columns' widths with `target` to fill, their gaps not in it: no column is narrower than its least, then those
/// with a percentage grow to it, then those with a width in pixels to that, then the rest to their content's; and
/// what's left over goes to the last kind there is of auto, fixed and percentage columns.
pub(super) fn distribute(tracks: &[Track], target: f32) -> Vec<f32> {
    let percent = |t: &Track| t.percent.map(|p| (p * target).max(t.min));
    let mut widths: Vec<f32> = tracks.iter().map(|t| t.min).collect();
    let mut left = target - widths.iter().sum::<f32>();
    if left <= 0.0 {
        return widths;
    }
    type Goal<'a> = &'a dyn Fn(&Track) -> Option<f32>;
    let steps: [Goal<'_>; 3] = [
        &|t| percent(t),
        &|t| (t.percent.is_none() && t.fixed).then_some(t.max),
        &|t| (t.percent.is_none() && !t.fixed).then_some(t.max),
    ];
    for goal in steps {
        let wants: Vec<Option<f32>> = tracks.iter().map(|t| goal(t).map(|g| (g - t.min).max(0.0))).collect();
        let sum: f32 = wants.iter().flatten().sum();
        if sum <= 0.0 {
            continue;
        }
        if sum >= left {
            share(&mut widths, left, |i| wants[i]);
            return widths;
        }
        for (w, want) in widths.iter_mut().zip(&wants) {
            *w += want.unwrap_or(0.0);
        }
        left -= sum;
    }
    if tracks.iter().any(Track::auto) {
        share(&mut widths, left, |i| tracks[i].auto().then_some(tracks[i].max));
    } else if tracks.iter().any(|t| t.fixed && t.percent.is_none()) {
        share(&mut widths, left, |i| {
            (tracks[i].fixed && tracks[i].percent.is_none()).then_some(tracks[i].max)
        });
    } else if tracks.iter().any(|t| t.percent.is_some()) {
        share(&mut widths, left, |i| tracks[i].percent);
    } else {
        share(&mut widths, left, |_| Some(1.0));
    }
    widths
}

/// Shares what a cell over the columns `tracks`, with `gaps` between them in all, asks out among them.
pub(super) fn spread(tracks: &mut [Track], n: Need, gaps: f32) {
    if let Some(p) = n.percent {
        let has: f32 = tracks.iter().filter_map(|t| t.percent).sum();
        let over = p - has;
        if over > 0.0 && tracks.iter().any(|t| t.percent.is_none() && !t.merged) {
            let mut extra = vec![0.0; tracks.len()];
            share(&mut extra, over, |i| {
                (tracks[i].percent.is_none() && !tracks[i].merged).then_some(tracks[i].max)
            });
            for (t, e) in tracks.iter_mut().zip(extra) {
                if t.percent.is_none() && !t.merged {
                    t.percent = Some(e);
                }
            }
        }
    }
    let (min, max) = ((n.min - gaps).max(0.0), (n.max - gaps).max(0.0));
    let widths = distribute(tracks, min);
    for (t, w) in tracks.iter_mut().zip(widths) {
        t.min = t.min.max(w);
        t.max = t.max.max(t.min);
    }
    let widths = distribute(tracks, max);
    for (t, w) in tracks.iter_mut().zip(widths) {
        t.max = t.max.max(w);
    }
}

/// The widest a table grows for its percentages: a column of 1% beside a long one asks for a hundred times that one.
const WIDEST: f32 = 1_000_000.0;

/// The least and the most the columns come to: with `grows`, the most is of a table that grows until each percentage
/// holds.
pub(super) fn extent(tracks: &mut [Track], grows: bool) -> (f32, f32) {
    // Percentages past the whole are cut, from the last on.
    let mut left = 1.0f32;
    for t in tracks.iter_mut() {
        if let Some(p) = &mut t.percent {
            *p = p.min(left);
            left -= *p;
        }
    }
    let min = tracks.iter().map(|t| t.min).sum();
    let mut max: f32 = tracks.iter().map(|t| t.max).sum();
    if !grows {
        return (min, max);
    }
    let mut rest = 0.0;
    for t in tracks.iter() {
        match t.percent {
            Some(p) if p > 0.0 => max = max.max((t.max / p).min(WIDEST)),
            Some(_) => {}
            None => rest += t.max,
        }
    }
    if left < 1.0 && rest > 0.0 {
        max = max.max(if left > 1e-6 { (rest / left).min(WIDEST) } else { WIDEST });
    }
    (min, max)
}

/// The columns' widths in a `table-layout: fixed` table with `target` to fill: those given one have it, percentages
/// next, and the rest go even among the others.
pub(super) fn fixed(tracks: &[Track], target: f32) -> Vec<f32> {
    let given: f32 = tracks
        .iter()
        .filter(|t| t.fixed && t.percent.is_none())
        .map(|t| t.max)
        .sum();
    let asked = |t: &Track| t.percent.map(|p| p * target + t.beside);
    let shares: f32 = tracks.iter().filter_map(asked).sum();
    // Percentages give way to widths in pixels.
    let scale = if shares > 0.0 {
        ((target - given).max(0.0) / shares).min(1.0)
    } else {
        1.0
    };
    let mut widths: Vec<f32> = tracks
        .iter()
        .map(|t| match asked(t) {
            Some(w) => w * scale,
            None if t.fixed => t.max,
            None => 0.0,
        })
        .collect();
    let left = target - widths.iter().sum::<f32>();
    if left <= 0.0 {
        return widths;
    }
    let auto = |t: &Track| t.percent.is_none() && !t.fixed;
    if tracks.iter().any(auto) {
        share(&mut widths, left, |i| auto(&tracks[i]).then_some(1.0));
    } else if given > 0.0 {
        share(&mut widths, left, |i| {
            (tracks[i].percent.is_none()).then_some(tracks[i].max)
        });
    } else {
        share(&mut widths, left, |i| tracks[i].percent);
    }
    widths
}
