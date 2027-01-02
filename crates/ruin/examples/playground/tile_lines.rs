// Where everything in a grouped tile view goes. A line is a heading or one row of tiles, and an `Axis`
// over the lines finds those in view, however tall each is.
use ruin::collections::{Axis, TreeRow};
use std::ops::Range;

/// What the keyboard can be on: a group's heading, or a tile.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub(crate) enum Stop<G> {
    Head(G),
    Tile(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Back,
    On,
}

impl Way {
    fn back(self) -> Self {
        match self {
            Way::Back => Way::On,
            Way::On => Way::Back,
        }
    }
}

/// What a move stops at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Over {
    All,
    Tiles,
}

/// A group as it's shown: its heading's height, its tiles' size, and the items in it, in order.
pub(crate) struct Shelf {
    pub head: f32,
    pub tile: (f32, f32),
    pub items: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Place<G> {
    pub stop: Stop<G>,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
enum LineKey<G> {
    Head(G),
    Tiles(G, usize),
}

struct Line<G> {
    group: G,
    /// The items on it, as places in the order. Empty for a heading.
    items: Range<usize>,
    columns: usize,
    size: (f32, f32),
}

pub(crate) const GAP: f32 = 10.;
const NOWHERE: u32 = u32::MAX;

pub(crate) struct Lines<G: Copy + Eq + std::hash::Hash> {
    lines: Vec<Line<G>>,
    axis: Axis<LineKey<G>>,
    /// Every tile shown, in order, and where each item is in that.
    order: Vec<usize>,
    at: Vec<u32>,
    heads: Vec<usize>,
}

impl<G: Copy + Eq + std::hash::Hash> Lines<G> {
    /// Lays out the groups of a tree, top to bottom. `items` is how many there are in the model.
    pub fn new(groups: &[TreeRow<G>], items: usize, width: f32, mut shelf: impl FnMut(G) -> Shelf) -> Self {
        let (mut lines, mut sizes, mut heads) = (Vec::new(), Vec::new(), Vec::new());
        let (mut order, mut at) = (Vec::new(), vec![NOWHERE; items]);
        for &TreeRow { key: group, .. } in groups {
            let Shelf { head, tile, items } = shelf(group);
            heads.push(lines.len());
            sizes.push((LineKey::Head(group), head));
            lines.push(Line {
                group,
                items: order.len()..order.len(),
                columns: 1,
                size: (width, head),
            });
            // As many as fit, widened to fill the line.
            let columns = (((width - GAP) / (tile.0 + GAP)) as usize).max(1);
            let wide = ((width - GAP) / columns as f32 - GAP).floor().max(1.);
            for (n, row) in items.chunks(columns).enumerate() {
                let start = order.len();
                for &item in row {
                    at[item] = order.len() as u32;
                    order.push(item);
                }
                sizes.push((LineKey::Tiles(group, n), tile.1 + GAP));
                lines.push(Line {
                    group,
                    items: start..order.len(),
                    columns,
                    size: (wide, tile.1),
                });
            }
        }
        let axis = Axis::new(sizes).unwrap_or_else(|_| panic!("a group is shown twice"));
        Self {
            lines,
            axis,
            order,
            at,
            heads,
        }
    }

    pub fn height(&self) -> f32 {
        self.axis.total()
    }

    pub fn order(&self) -> &[usize] {
        &self.order
    }

    /// The line `stop` is on, if it's shown.
    fn line(&self, stop: Stop<G>) -> Option<usize> {
        match stop {
            Stop::Head(group) => self.axis.index(&LineKey::Head(group)),
            Stop::Tile(item) => {
                let at = *self.at.get(item).filter(|&&at| at != NOWHERE)? as usize;
                // A heading's empty range sorts before the tiles that start where it is.
                Some(self.lines.partition_point(|l| l.items.end <= at))
            }
        }
    }

    pub fn has(&self, stop: Stop<G>) -> bool {
        self.line(stop).is_some()
    }

    fn stop(&self, line: usize, column: usize) -> Stop<G> {
        let l = &self.lines[line];
        match l.items.clone().last() {
            Some(last) => Stop::Tile(self.order[(l.items.start + column).min(last)]),
            None => Stop::Head(l.group),
        }
    }

    fn left(&self, line: usize, column: usize) -> f32 {
        if self.lines[line].items.is_empty() {
            0.
        } else {
            GAP + column as f32 * (self.lines[line].size.0 + GAP)
        }
    }

    pub fn place(&self, stop: Stop<G>) -> Option<Place<G>> {
        let line = self.line(stop)?;
        let column = match stop {
            Stop::Head(_) => 0,
            Stop::Tile(item) => self.at[item] as usize - self.lines[line].items.start,
        };
        Some(self.put(stop, line, column))
    }

    fn put(&self, stop: Stop<G>, line: usize, column: usize) -> Place<G> {
        let (w, h) = self.lines[line].size;
        Place {
            stop,
            x: self.left(line, column),
            y: self.axis.offset(line),
            w,
            h,
        }
    }

    /// Everything in view, and what's in `also` wherever it is, in display order so Tab goes through it in that order.
    pub fn view(&self, top: f32, height: f32, also: &[Stop<G>]) -> Vec<Place<G>> {
        let window = self.axis.window(top, height);
        let (mut before, mut after) = (Vec::new(), Vec::new());
        for &stop in also {
            match self.line(stop) {
                Some(l) if l < window.start => before.push(stop),
                Some(l) if l >= window.end => after.push(stop),
                _ => {}
            }
        }
        for side in [&mut before, &mut after] {
            side.sort_by_key(|&s| self.rank(s));
            side.dedup();
        }
        let mut out: Vec<_> = before.into_iter().filter_map(|s| self.place(s)).collect();
        for line in window {
            let count = self.lines[line].items.len().max(1);
            out.extend((0..count).map(|c| self.put(self.stop(line, c), line, c)));
        }
        out.extend(after.into_iter().filter_map(|s| self.place(s)));
        out
    }

    fn rank(&self, stop: Stop<G>) -> Option<(usize, u32)> {
        let line = self.line(stop)?;
        Some((line, if let Stop::Tile(i) = stop { self.at[i] } else { 0 }))
    }

    /// What's first on the line at `y`.
    pub fn first_at(&self, y: f32) -> Option<Stop<G>> {
        let line = self.axis.window(y.max(0.), 1.).next()?;
        Some(self.stop(line, 0))
    }

    /// The heading whose tiles are at `y`, and where the next one is.
    pub fn heading_at(&self, y: f32) -> Option<(G, f32)> {
        let line = self.axis.window(y.max(0.), 1.).next()?;
        let next = self.heads.partition_point(|&h| h <= line);
        let below = self.heads.get(next).map_or(f32::MAX, |&h| self.axis.offset(h));
        Some((self.lines[self.heads[next - 1]].group, below))
    }

    /// The one before or after in order, going from group to group.
    pub fn beside(&self, item: usize, way: Way) -> Option<Stop<G>> {
        let at = self.at[item] as usize;
        let to = if way == Way::On { at + 1 } else { at.checked_sub(1)? };
        self.order.get(to).map(|&i| Stop::Tile(i))
    }

    /// The tile of a group's that comes first.
    pub fn first_in(&self, group: G) -> Option<Stop<G>> {
        let line = self.axis.index(&LineKey::Tiles(group, 0))?;
        Some(self.stop(line, 0))
    }

    /// The very first, or the very last.
    pub fn end(&self, way: Way, over: Over) -> Option<Stop<G>> {
        if over == Over::Tiles {
            let item = if way == Way::On {
                self.order.last()
            } else {
                self.order.first()
            };
            return item.map(|&i| Stop::Tile(i));
        }
        let line = if way == Way::On {
            self.lines.len().checked_sub(1)?
        } else {
            0
        };
        (line < self.lines.len()).then(|| self.stop(line, usize::MAX / 2))
    }

    /// Ends of the line `stop` is on.
    pub fn line_end(&self, stop: Stop<G>, way: Way) -> Option<Stop<G>> {
        let line = self.line(stop)?;
        Some(self.stop(line, if way == Way::On { usize::MAX / 2 } else { 0 }))
    }

    /// The line above or below, at the tile nearest `x`, so that going through a short row or a group with tiles of
    /// another size comes back to the column it started in.
    pub fn across(&self, stop: Stop<G>, x: f32, way: Way, over: Over) -> Option<Stop<G>> {
        let line = self.next(self.line(stop)?, way, over)?;
        Some(self.nearest(line, x))
    }

    fn next(&self, mut line: usize, way: Way, over: Over) -> Option<usize> {
        loop {
            line = if way == Way::On { line + 1 } else { line.checked_sub(1)? };
            if line >= self.lines.len() {
                return None;
            }
            if over == Over::All || !self.lines[line].items.is_empty() {
                return Some(line);
            }
        }
    }

    fn nearest(&self, line: usize, x: f32) -> Stop<G> {
        let column = (x - GAP / 2.) / (self.lines[line].size.0 + GAP);
        self.stop(line, (column.max(0.) as usize).min(self.lines[line].columns - 1))
    }

    /// A screen of `height` up or down from `stop`, always at least a line, to a tile wherever there's one that way.
    pub fn page(&self, stop: Stop<G>, x: f32, height: f32, way: Way) -> Option<Stop<G>> {
        let from = self.line(stop)?;
        let (top, end) = (self.axis.offset(from), self.height());
        let size = |line| self.axis.size(line).unwrap_or(0.);
        let under = top + size(from);
        // The furthest line that still fits in a screen with the one it goes from.
        let mut line = if way == Way::On {
            let line = self.axis.window((top + height).min(end - 1.), 1.).next()?;
            let whole = self.axis.offset(line) + size(line) <= top + height;
            if whole { line } else { line.saturating_sub(1) }
        } else {
            let line = self.axis.window((under - height).max(0.), 1.).next()?;
            let whole = self.axis.offset(line) >= under - height;
            if whole { line } else { line + 1 }
        };
        if (line > from) != (way == Way::On) {
            line = from;
        }
        if line == from {
            line = self.next(from, way, Over::Tiles)?;
        }
        if self.lines[line].items.is_empty() {
            line = self
                .next(line, way, Over::Tiles)
                .or_else(|| {
                    self.next(line, way.back(), Over::Tiles)
                        .filter(|&l| (l > from) == (way == Way::On) && l != from)
                })
                .unwrap_or(line);
        }
        Some(self.nearest(line, x))
    }

    /// `stop`, or what's nearest it in this layout that's in `now` too: what comes after it first.
    pub fn nearest_in(&self, stop: Stop<G>, now: &Self) -> Option<Stop<G>> {
        if now.has(stop) {
            return Some(stop);
        }
        match stop {
            Stop::Tile(item) => {
                let at = *self.at.get(item).filter(|&&at| at != NOWHERE)? as usize;
                let (before, after) = self.order.split_at(at);
                let near = after.iter().chain(before.iter().rev());
                near.map(|&i| Stop::Tile(i)).find(|&s| now.has(s))
            }
            Stop::Head(group) => {
                let at = self.heads.iter().position(|&h| self.lines[h].group == group)?;
                let (before, after) = self.heads.split_at(at);
                let near = after.iter().chain(before.iter().rev());
                near.map(|&h| Stop::Head(self.lines[h].group)).find(|&s| now.has(s))
            }
        }
    }

    /// The group a tile is in, which of its items it is, and how many it has.
    pub fn within(&self, item: usize) -> Option<(G, usize, usize)> {
        let line = self.line(Stop::Tile(item))?;
        let next = self.heads.partition_point(|&h| h <= line);
        let start = self.lines[self.heads[next - 1]].items.start;
        let end = self
            .heads
            .get(next)
            .map_or(self.order.len(), |&h| self.lines[h].items.start);
        Some((self.lines[line].group, self.at[item] as usize - start, end - start))
    }
}
