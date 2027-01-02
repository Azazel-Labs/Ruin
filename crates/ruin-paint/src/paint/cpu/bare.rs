//! Bare pixels: where a box of one opaque color shows and nothing after it draws, a band stores the box's color
//! straight, without drawing the box (or what's under it) there. Most of a button, a card or a page's background
//! is such: what a band draws there it would only fill with one color and store back.

use ruin_css::sort::Sort as _;
use std::ops::Range;

use super::*;

/// The fewest columns worth leaving to a box: fewer cost more to pass over than to draw.
pub(super) const BARE: usize = 16;

/// The narrowest piece worth looking for pixels left to boxes in: a narrow one has few.
pub(super) const WIDE: usize = 8 * BARE;

/// The most boxes (besides the first command) a piece looks for bare pixels of, from the last back: those drawn
/// over least.
const MOST_BOXES: usize = 8;

/// The most rectangles drawn over a box that its bare pixels are found among row by row; with more, they're
/// found column by column, down the whole box.
const MOST_ROWS: usize = 32;

/// The most bare rectangles a piece keeps.
const MOST_BARE: usize = 64;

/// A rectangle of a piece where command `cmd`, a box of one opaque color, paints over whatever's under it and
/// nothing after it draws: it's stored as `made`, the box's color as [`super::raster::store_row`] stores it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bare {
    pub(super) cmd: u32,
    pub(super) at: Region,
    pub(super) made: [u8; 4],
}

/// The bare rectangles of a piece ([`Bares::find`]), and room to find them.
#[derive(Default)]
pub(super) struct Bares {
    pub(super) found: Vec<Bare>,
    /// What the commands after the one being looked at draw in the piece, and of that, what meets its box.
    drawn: Vec<Region>,
    meeting: Vec<Region>,
    cuts: Vec<usize>,
    columns: Vec<Range<usize>>,
    /// A row's bare runs, as [`Bares::row`] finds them.
    row: Vec<(usize, usize, [u8; 4])>,
}

impl Bares {
    /// Finds `piece`'s bare rectangles among the commands of `list` drawn there (`near`'s): `bounds` are where
    /// each command draws, `covers` what it paints over whole ([`Raster::cover`]) and `holes` what of its bounds
    /// it leaves alone. `first` is what the first command paints over whole ([`first_cover`]), and `space` how the piece blends. Each is found from
    /// what the commands after its box draw, by their bounds (a border's less its hole): rows alike in what they
    /// draw over are found together.
    pub(super) fn find(
        &mut self,
        list: &DisplayList,
        (bounds, covers, holes): (&[Option<Region>], &[Option<Region>], &Holes),
        near: &[u32],
        piece: Region,
        (first, space): (Option<Region>, Blend),
    ) {
        let Bares {
            found,
            drawn,
            meeting,
            cuts,
            columns,
            row: _,
        } = self;
        found.clear();
        drawn.clear();
        if piece.x1 - piece.x0 < WIDE {
            return;
        }
        let mut boxes = 0;
        for &i in near.iter().rev() {
            let i = i as usize;
            let cmd = &list.cmds[i];
            if !draws(cmd) {
                continue;
            }
            let cover = match i {
                0 => first.or(covers[0]),
                _ => covers[i],
            };
            if let Some(c) = cover.and_then(|c| c.meet(piece))
                && let Cmd::Fill {
                    paint: Paint::Solid(color),
                    ..
                } = cmd
                && c.x1 - c.x0 >= BARE
                && list.animated.binary_search_by_key(&(i as u32), |a| a.0).is_err()
                && (i == 0 || boxes < MOST_BOXES)
                && found.len() < MOST_BARE
            {
                boxes += 1;
                let made = straight8(&space.encoded(space.ink(premul(*color))));
                meeting.clear();
                meeting.extend(drawn.iter().filter_map(|d| d.meet(c)));
                let mut bare = |at: Region| {
                    if found.len() < MOST_BARE {
                        found.push(Bare {
                            cmd: i as u32,
                            at,
                            made,
                        });
                    }
                };
                if meeting.len() <= MOST_ROWS {
                    // Rows between where what's drawn over it starts and ends are drawn over alike.
                    cuts.clear();
                    cuts.extend([c.y0, c.y1]);
                    cuts.extend(meeting.iter().flat_map(|m| [m.y0, m.y1]));
                    cuts.sort_unstable();
                    cuts.dedup();
                    for w in cuts.windows(2) {
                        let (y0, y1) = (w[0], w[1]);
                        columns.clear();
                        columns.extend(meeting.iter().filter(|m| m.y0 <= y0 && y1 <= m.y1).map(|m| m.x0..m.x1));
                        runs((c.x0, c.x1), columns, |x0, x1| bare(Region { x0, y0, x1, y1 }));
                    }
                } else {
                    columns.clear();
                    columns.extend(meeting.iter().map(|m| m.x0..m.x1));
                    runs((c.x0, c.x1), columns, |x0, x1| bare(Region { x0, x1, ..c }));
                }
            }
            // What it draws, for the boxes under it: a border draws around its hole, not in it.
            let Some(b) = bounds[i].and_then(|b| b.meet(piece)) else {
                continue;
            };
            match holes.get(i).and_then(|h| h.meet(b)) {
                Some(h) => drawn.extend(
                    [
                        Region { y1: h.y0, ..b },
                        Region { y0: h.y1, ..b },
                        Region {
                            x0: b.x0,
                            x1: h.x0,
                            ..h
                        },
                        Region {
                            x0: h.x1,
                            x1: b.x1,
                            ..h
                        },
                    ]
                    .into_iter()
                    .filter(|r| r.x0 < r.x1 && r.y0 < r.y1),
                ),
                None => drawn.push(b),
            }
        }
    }

    /// The bare runs of row `y`, in order: each `(x0, x1, made)`.
    pub(super) fn row(&mut self, y: usize) -> &[(usize, usize, [u8; 4])] {
        let Bares { found, row, .. } = self;
        row.clear();
        row.extend(
            found
                .iter()
                .filter(|b| b.at.y0 <= y && y < b.at.y1)
                .map(|b| (b.at.x0, b.at.x1, b.made)),
        );
        row.order_by_key(|r| r.0);
        row
    }

    /// The bare rectangles of command `i`.
    pub(super) fn of(&self, i: usize) -> impl Iterator<Item = Region> + '_ {
        self.found.iter().filter(move |b| b.cmd as usize == i).map(|b| b.at)
    }
}

/// Calls `f` with the runs of `x0..x1` at least [`BARE`] long that none of `columns` has, in order.
fn runs((x0, x1): (usize, usize), columns: &mut [Range<usize>], mut f: impl FnMut(usize, usize)) {
    columns.order_by_key(|r| r.start);
    let mut x = x0;
    for r in columns.iter() {
        if r.start >= x + BARE {
            f(x, r.start.min(x1));
        }
        x = x.max(r.end);
    }
    if x1 >= x + BARE {
        f(x, x1);
    }
}

/// What of each border's bounds it leaves alone ([`Raster::hole`]), by command, for the few commands that have
/// one: kept apart from the bounds, as most commands have none.
#[derive(Default)]
pub(crate) struct Holes(Vec<(u32, Region)>);

impl Holes {
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Command `i`'s hole.
    pub(crate) fn get(&self, i: usize) -> Option<Region> {
        let at = self.0.binary_search_by_key(&(i as u32), |h| h.0).ok()?;
        Some(self.0[at].1)
    }

    /// Makes command `i`'s hole `hole`.
    pub(super) fn set(&mut self, i: usize, hole: Option<Region>) {
        let i = i as u32;
        match (self.0.binary_search_by_key(&i, |h| h.0), hole) {
            (Ok(at), Some(h)) => self.0[at].1 = h,
            (Ok(at), None) => {
                self.0.remove(at);
            }
            (Err(at), Some(h)) => self.0.insert(at, (i, h)),
            (Err(_), None) => {}
        }
    }

    /// Follows the commands to where `edit` moved them, without the holes of those it cut.
    pub(super) fn splice(&mut self, edit: &crate::paint::Splice) {
        self.0.retain_mut(|(i, _)| match edit.moved(*i as usize) {
            Some(to) => {
                *i = to as u32;
                true
            }
            None => false,
        });
    }
}
