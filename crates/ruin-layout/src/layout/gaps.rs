//! Where a box's gaps are, for the lines CSS Gap Decorations draws in them: between a grid's tracks, a flex box's items
//! and lines, and a multi-column box's columns. A box is asked only when it has such lines
//! ([`ComputedStyle::has_gap_rules`]), as it's read out.
//!
//! Each gap is cut into segments where the gaps across it meet it (a [`Joint`]), and each segment says what's beside
//! it; which are drawn, and how far each line goes, is the style's to say as it's drawn.

mod fragments;

use super::*;
use crate::flow::{AbstractAxis, DetailedGridInfo, DetailedGridTracksInfo, DetailedStacks, FlexLines};
use crate::style::computed::RuleAxis;
use ruin_css::sort::Sort as _;

/// The most cells between gaps, in all of a page's boxes, that lines are drawn between. What's kept of a grid's gaps
/// grows with its cells, and those with nothing in them count too, so a page of few elements could ask for any number.
/// A box that would go past this has no lines, and the page a warning (see [`LayoutResult::without_lines`]).
#[doc(hidden)]
pub const MOST_CELLS: usize = 1 << 18;

/// A box's gaps, in the frame its content is laid out in: from its border box's top left, columns across and rows down.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct Gaps {
    pub kind: GapKind,
    /// The gaps between columns, which go down, and those between rows, which go across.
    columns: Vec<Gap>,
    rows: Vec<Gap>,
    pub joints: Vec<Joint>,
    /// How many cells there are between the gaps; none for a flex box, whose gaps are no more than its items.
    pub cells: usize,
    /// Whether the gaps are left out for how many cells the page has (see [`MOST_CELLS`]).
    pub left_out: bool,
    /// The frame, with the box's size in it, when it isn't the page's.
    turned: Option<(Frame, crate::flow::Size<f32>)>,
}

/// What the gaps are between.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapKind {
    Grid,
    Flex,
    Columns,
}

/// Where gaps of both axes meet: how far across it is, and how far down.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Joint {
    pub across: f32,
    pub down: f32,
}

#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    /// Which it is of those that share out a list of values, and of how many.
    pub at: [u32; 2],
    /// The middle of it, across, and how wide it is.
    pub middle: f32,
    pub size: f32,
    /// Whether it starts at the end further right.
    pub backwards: bool,
    /// Never empty.
    pub segments: Vec<GapSegment>,
}

/// A stretch of a gap between two joints, or a joint and an end of the gap.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GapSegment {
    pub start: f32,
    pub end: f32,
    /// The joints at its start and end; none at an end of the gap.
    pub joints: [Option<u32>; 2],
    /// Whether there's an item on each side of it.
    pub beside: [bool; 2],
    /// Whether there's an item on either side of it, or of the rest of the stretch between the same two joints: beside
    /// the items stacked in a grid's lanes a stretch is cut where one of them starts or ends.
    pub near: bool,
    /// Whether an item goes across it, from one side to the other.
    pub crossed: bool,
    /// Whether nothing ends at its end: the joint there has an item on each side that goes across the gap, or it's where
    /// a stretch is cut.
    pub flanked: bool,
}

impl Gaps {
    #[inline]
    pub fn axis(&self, axis: RuleAxis) -> &[Gap] {
        match axis {
            RuleAxis::Column => &self.columns,
            RuleAxis::Row => &self.rows,
        }
    }

    /// Where a line `width` thick down the middle of `gap`, one of `axis`, is on the page, from `a` to `b` along it, from
    /// its box's border box, and whether it goes down there.
    pub fn line(&self, axis: RuleAxis, gap: &Gap, width: f32, a: f32, b: f32) -> (Rect, bool) {
        let mut across = gap.middle - 0.5 * width;
        // A hairline is on a whole pixel, as browsers draw it: 1px in the middle of 10 would be two faint ones.
        if width <= 1.0 && width < gap.size {
            across = (across + 0.5).floor();
        }
        let (from, long) = (a.min(b), (a - b).abs());
        let down = axis == RuleAxis::Column;
        let r = match down {
            true => Rect::new(across, from, width, long),
            false => Rect::new(from, across, long, width),
        };
        let Some((frame, size)) = self.turned else {
            return (r, down);
        };
        let own = crate::flow::Size {
            width: r.w,
            height: r.h,
        };
        let (at, turned) = frame.place(crate::flow::Point { x: r.x, y: r.y }, own, size);
        (Rect::new(at.x, at.y, turned.width, turned.height), !down)
    }

    fn is_empty(&self) -> bool {
        self.columns.is_empty() && self.rows.is_empty() && !self.left_out
    }

    fn new(kind: GapKind, cells: usize) -> Gaps {
        Gaps {
            kind,
            columns: Vec::new(),
            rows: Vec::new(),
            joints: Vec::new(),
            cells,
            left_out: false,
            turned: None,
        }
    }
}

/// The edges of a box's content box in its own frame, left, top, right and bottom.
type Content = [f32; 4];

impl Boxes {
    /// Where box `n`'s gaps are, if it has lines in them; left out if there are more than `room` cells between them.
    pub(crate) fn gaps(&self, n: crate::flow::NodeId, room: usize) -> Option<Gaps> {
        let Kind::Element(dom) = self.kind(n) else { return None };
        let style = self.style(n);
        let has_tracks = style.display == crate::flow::Display::GridLanes || style.is_subgrid();
        if !self.frag_of(dom).rules || (self.kids_of(n).is_empty() && !has_tracks) {
            return None;
        }
        let l = self.own_layout(n);
        let rtl = self.style(n).direction == crate::flow::Direction::Rtl;
        // Bars are at the end of a line, or have half their room at each (see `CoreStyle::scrollbar_gutter`).
        let bars = l.scrollbar_size.width;
        let (before, after) = match self.style(n).contain.intersects(crate::flow::Contain::BOTH_GUTTERS) {
            true => (bars / 2.0, bars / 2.0),
            false if rtl => (bars, 0.0),
            false => (0.0, bars),
        };
        let content = [
            l.border.left + l.padding.left + before,
            l.border.top + l.padding.top,
            l.size.width - l.border.right - l.padding.right - after,
            l.size.height - l.border.bottom - l.padding.bottom - l.scrollbar_size.height,
        ];
        let mut gaps = if self.multicol(n).is_some() {
            let plan = self.plans().iter().find(|p| p.dom == dom)?;
            plan.gaps.laid_out(room)
        } else {
            match self.style(n).display {
                crate::flow::Display::Flex => flex(self.flex_lines(n)?, content, rtl),
                crate::flow::Display::Grid | crate::flow::Display::GridLanes => match self.detailed(n) {
                    crate::flow::DetailedLayoutInfo::Grid(info) => match &info.stacks {
                        Some(stacks) => lanes(info, stacks, rtl, room),
                        None => grid(info, rtl, room),
                    },
                    _ => return None,
                },
                _ => return None,
            }
        };
        let frame = self.frame(n);
        gaps.turned = frame.vertical().then_some((frame, l.size));
        (!gaps.is_empty()).then_some(gaps)
    }
}

/// The gaps between a multi-column box's columns, each with a segment for every set of columns, one over and one under
/// each box that spans them all.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct ColumnGaps {
    /// The middle of the first gap, how far on each next one is, and how wide they are.
    pub(crate) first: f32,
    pub(crate) step: f32,
    pub(crate) size: f32,
    pub(crate) sets: Vec<ColumnSet>,
}

/// A set of columns from `top` to `bottom`, with `gaps` between them and something in the first `filled`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ColumnSet {
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) gaps: usize,
    pub(crate) filled: usize,
}

impl ColumnGaps {
    fn laid_out(&self, room: usize) -> Gaps {
        let cells = self.sets.iter().map(|s| s.gaps).sum();
        let mut gaps = Gaps::new(GapKind::Columns, cells);
        if cells > room {
            gaps.left_out = true;
            return gaps;
        }
        let all = self.sets.iter().map(|s| s.gaps).max().unwrap_or(0);
        gaps.columns.extend((0..all).map(|j| {
            Gap {
                at: [j as u32, all as u32],
                middle: self.first + j as f32 * self.step,
                size: self.size,
                backwards: false,
                segments: (self.sets.iter())
                    .filter(|s| j < s.gaps)
                    .map(|s| GapSegment {
                        start: s.top,
                        end: s.bottom,
                        joints: [None; 2],
                        beside: [j < s.filled, j + 1 < s.filled],
                        near: j < s.filled,
                        crossed: false,
                        flanked: false,
                    })
                    .collect(),
            }
        }));
        gaps
    }
}

/// A grid axis' tracks but for those that collapsed, whose gutters are one with their neighbors'.
struct Tracks {
    /// Each one's index among all of them.
    kept: Vec<usize>,
    edges: Vec<crate::flow::Line<f32>>,
}

impl Tracks {
    fn of(info: &DetailedGridTracksInfo) -> Tracks {
        let collapsed = |i: usize| info.collapsed_tracks.iter().any(|r| r.contains(&i));
        let kept: Vec<usize> = (0..info.positions.len()).filter(|&i| !collapsed(i)).collect();
        let edges = kept.iter().map(|&i| info.positions[i]).collect();
        Tracks { kept, edges }
    }

    fn len(&self) -> usize {
        self.kept.len()
    }

    /// Which of them the item between lines `start` and `end` (counted from 1) is in.
    fn range(&self, start: u16, end: u16) -> Range<usize> {
        let at = |line: u16| self.kept.partition_point(|&i| i + 1 < usize::from(line));
        at(start)..at(end)
    }

    /// The edges of the gap after track `i`, the one further left or up first.
    fn gap(&self, i: usize) -> [f32; 2] {
        let (a, b) = (self.edges[i], self.edges[i + 1]);
        if b.start >= a.start {
            [a.end, b.start]
        } else {
            [b.end, a.start]
        }
    }
}

/// A table of flags, a row after another.
struct Flags {
    wide: usize,
    set: Vec<bool>,
}

impl Flags {
    fn new(wide: usize, high: usize) -> Flags {
        Flags {
            wide,
            set: vec![false; wide * high],
        }
    }

    fn fill(&mut self, across: Range<usize>, down: Range<usize>) {
        for y in down {
            self.set[y * self.wide + across.start..y * self.wide + across.end].fill(true);
        }
    }

    fn at(&self, x: usize, y: usize) -> bool {
        self.set[y * self.wide + x]
    }
}

/// A grid's gaps, each as long as the tracks across it reach; left out if it has more than `room` cells.
fn grid(info: &DetailedGridInfo, rtl: bool, room: usize) -> Gaps {
    let (cols, rows) = (Tracks::of(&info.columns), Tracks::of(&info.rows));
    let (w, h) = (cols.len(), rows.len());
    let mut gaps = Gaps::new(GapKind::Grid, w.saturating_mul(h));
    let is_subgrid = info.columns.subgrid || info.rows.subgrid;
    if gaps.cells <= 1 || (info.items.is_empty() && !is_subgrid) {
        return gaps;
    }
    if gaps.cells > room {
        gaps.left_out = true;
        return gaps;
    }
    let (across, down) = (w - 1, h - 1);
    // The cells with an item, and those that an item goes on from: into the next column, and into the next row.
    let mut held = Flags::new(w, h);
    let mut over_columns = Flags::new(across, h);
    let mut over_rows = Flags::new(w, down);
    for item in &info.items {
        let c = cols.range(item.column_start, item.column_end);
        let r = rows.range(item.row_start, item.row_end);
        if c.is_empty() || r.is_empty() {
            continue;
        }
        held.fill(c.clone(), r.clone());
        over_columns.fill(c.start..c.end - 1, r.clone());
        over_rows.fill(c, r.start..r.end - 1);
    }
    for r in 0..down {
        let [y0, y1] = rows.gap(r);
        gaps.joints.extend((0..across).map(|c| {
            let [x0, x1] = cols.gap(c);
            Joint {
                across: x1 - x0,
                down: y1 - y0,
            }
        }));
    }
    let joint = |c: usize, r: usize| Some((r * across + c) as u32);
    let middle = |[a, b]: [f32; 2]| 0.5 * (a + b);
    let size = |[a, b]: [f32; 2]| b - a;
    let last = |i: usize, len: usize| i + 1 == len;
    gaps.columns.extend((0..across).map(|c| {
        Gap {
            at: [c as u32, across as u32],
            middle: middle(cols.gap(c)),
            size: size(cols.gap(c)),
            backwards: false,
            segments: (0..h)
                .map(|r| GapSegment {
                    start: rows.edges[r].start,
                    end: rows.edges[r].end,
                    joints: [
                        r.checked_sub(1).and_then(|r| joint(c, r)),
                        if last(r, h) { None } else { joint(c, r) },
                    ],
                    beside: [held.at(c, r), held.at(c + 1, r)],
                    near: held.at(c, r) || held.at(c + 1, r),
                    crossed: over_columns.at(c, r),
                    flanked: !last(r, h) && over_rows.at(c, r) && over_rows.at(c + 1, r),
                })
                .collect(),
        }
    }));
    // Right to left, the first column is the one furthest right.
    let ends = |i: usize| match rtl {
        false => (cols.edges[i].start, cols.edges[i].end),
        true => (cols.edges[i].end, cols.edges[i].start),
    };
    gaps.rows.extend((0..down).map(|r| {
        Gap {
            at: [r as u32, down as u32],
            middle: middle(rows.gap(r)),
            size: size(rows.gap(r)),
            backwards: rtl,
            segments: (0..w)
                .map(|c| GapSegment {
                    start: ends(c).0,
                    end: ends(c).1,
                    joints: [
                        c.checked_sub(1).and_then(|c| joint(c, r)),
                        if last(c, w) { None } else { joint(c, r) },
                    ],
                    beside: [held.at(c, r), held.at(c, r + 1)],
                    near: held.at(c, r) || held.at(c, r + 1),
                    crossed: over_rows.at(c, r),
                    flanked: !last(c, w) && over_columns.at(c, r) && over_columns.at(c, r + 1),
                })
                .collect(),
        }
    }));
    gaps
}

/// What's closer than this is in the same place.
const NEAR: f32 = 0.001;

/// The gaps of a grid whose items are stacked in its tracks: those between tracks, as long as the longest stack, and in
/// each track one before every item but one at its start. Left out if there are more than `room` items in all of the tracks, one
/// that spans several counting in each.
fn lanes(info: &DetailedGridInfo, stacks: &DetailedStacks, rtl: bool, room: usize) -> Gaps {
    let down = stacks.axis == AbstractAxis::Block;
    let tracks = Tracks::of(if down { &info.columns } else { &info.rows });
    let spans: Vec<Range<usize>> = (info.items.iter())
        .map(|item| match down {
            true => tracks.range(item.column_start, item.column_end),
            false => tracks.range(item.row_start, item.row_end),
        })
        .collect();
    let mut gaps = Gaps::new(
        GapKind::Grid,
        spans.iter().fold(tracks.len(), |sum, r| sum.saturating_add(r.len())),
    );
    if tracks.len() == 0 {
        return gaps;
    }
    if gaps.cells > room {
        gaps.left_out = true;
        return gaps;
    }
    // Along the stacks, from where they start: right to left that's the end further right, as it is, or the lowest, where
    // they're filled from the far end.
    let turned = (rtl && !down) ^ stacks.fill_reverse;
    let extent = stacks.extent;
    let long = extent.end - extent.start;
    let along = |l: crate::flow::Line<f32>| match turned {
        false => [l.start - extent.start, l.end - extent.start],
        true => [extent.end - l.end, extent.end - l.start],
    };
    let back = |at: f32| if turned { extent.end - at } else { extent.start + at };
    let placed: Vec<f32> = stacks.items.iter().map(|i| along(i.placed)[0]).collect();
    let mut stacked: Vec<Vec<usize>> = vec![Vec::new(); tracks.len()];
    for (i, span) in spans.iter().enumerate() {
        stacked[span.clone()].iter_mut().for_each(|s| s.push(i));
    }
    for s in &mut stacked {
        s.order_by(|&a, &b| placed[a].total_cmp(&placed[b]));
    }
    // Those in a track with a gap before them.
    let after = |t: usize| {
        let items = &stacked[t];
        let first = usize::from(items.first().is_some_and(|&i| placed[i] <= NEAR));
        &items[first..]
    };
    // The gap before an item.
    let before = |i: &usize| [placed[*i] - stacks.gap, placed[*i]];
    let along_and_across = |r: crate::flow::Rect<f32>| {
        let (x, y) = (r.horizontal_components(), r.vertical_components());
        if down { (along(y), x) } else { (along(x), y) }
    };

    // The gaps between tracks, and where those of the tracks beside each meet it.
    let between = tracks.len() - 1;
    let mut met: Vec<(Vec<[f32; 2]>, u32)> = Vec::with_capacity(between);
    let mut across = Vec::with_capacity(between);
    for c in 0..between {
        let [near, far] = tracks.gap(c);
        let sides = [c, c + 1];
        let turn = if stacks.track_reverse { between - 1 - c } else { c };
        let meets = merged(sides.iter().flat_map(|&t| after(t).iter().map(before)).collect());
        let first = gaps.joints.len() as u32;
        gaps.joints.extend(meets.iter().map(|m| match down {
            true => Joint {
                across: far - near,
                down: m[1] - m[0],
            },
            false => Joint {
                across: m[1] - m[0],
                down: far - near,
            },
        }));
        // Where an item starts to be beside it on each side, or across it with the room around that, and where it stops.
        let mut changes: Vec<(f32, usize, i32)> = Vec::new();
        for (side, t) in sides.into_iter().enumerate() {
            for &i in &stacked[t] {
                let ([start, end], reach) = along_and_across(stacks.items[i].aligned);
                // One that spans several tracks may be aligned so that it's in some alone.
                let edges = tracks.edges[t];
                if spans[i].len() == 1 || (reach.start < edges.end - NEAR && reach.end > edges.start + NEAR) {
                    changes.extend([(start, side, 1), (end, side, -1)]);
                }
                if side == 0 && spans[i].contains(&(c + 1)) {
                    changes.extend([(start - stacks.gap, 2, 1), (end + stacks.gap, 2, -1)]);
                }
            }
        }
        changes.order_by(|a, b| a.0.total_cmp(&b.0));
        let segments = stretches(&meets, first, long, &changes);
        let mut segments: Vec<GapSegment> = (segments.into_iter())
            .map(|s| GapSegment {
                start: back(s.start),
                end: back(s.end),
                ..s
            })
            .collect();
        // Filled from the far end, a line still goes from the near one.
        if stacks.fill_reverse {
            let mut flanked = false;
            for s in &mut segments {
                core::mem::swap(&mut s.start, &mut s.end);
                s.joints.reverse();
                core::mem::swap(&mut s.flanked, &mut flanked);
            }
            segments.reverse();
        }
        across.push(Gap {
            at: [turn as u32, between as u32],
            middle: 0.5 * (near + far),
            size: far - near,
            backwards: rtl && !down,
            segments,
        });
        met.push((meets, first));
    }

    // The gaps in the tracks, counted anew in each.
    let joint = |c: Option<usize>, g: [f32; 2]| {
        let (meets, first) = met.get(c?)?;
        let j = meets.partition_point(|m| m[1] < g[0]);
        (j < meets.len()).then(|| first + j as u32)
    };
    let mut inside = Vec::new();
    for (t, edges) in tracks.edges.iter().enumerate() {
        let items = after(t);
        let (start, end) = match rtl && down {
            false => (edges.start, edges.end),
            true => (edges.end, edges.start),
        };
        let count = items.len() as u32;
        inside.extend(items.iter().enumerate().map(|(k, i)| {
            let g = before(i);
            Gap {
                at: [k as u32, count],
                middle: back(0.5 * (g[0] + g[1])),
                size: stacks.gap,
                backwards: rtl && down,
                segments: vec![GapSegment {
                    start,
                    end,
                    joints: [joint(t.checked_sub(1), g), joint(Some(t), g)],
                    beside: [true; 2],
                    near: true,
                    crossed: false,
                    flanked: false,
                }],
            }
        }));
    }
    (gaps.columns, gaps.rows) = if down { (across, inside) } else { (inside, across) };
    gaps
}

/// A gap between two tracks of stacked items, `long` in all, cut where the gaps in them meet it (`meets`, the joints from
/// `first` on) and wherever what's beside it changes: `changes` says where items start and stop to be on its one side,
/// its other, and across it.
fn stretches(meets: &[[f32; 2]], first: u32, long: f32, changes: &[(f32, usize, i32)]) -> Vec<GapSegment> {
    let mut out: Vec<GapSegment> = Vec::with_capacity(meets.len() + 1);
    let mut next = 0;
    let mut held = [0; 3];
    for j in 0..=meets.len() {
        let joint = |j: Option<usize>| j.filter(|&j| j < meets.len()).map(|j| first + j as u32);
        let from = j.checked_sub(1).map_or(0.0, |j| meets[j][1]);
        let to = meets.get(j).map_or(long, |m| m[0]);
        let mut at = from;
        // The first piece of what's between two joints, or a joint and an item across the gap.
        let mut open = out.len();
        while at < to - NEAR {
            while let Some(&(_, what, by)) = changes.get(next).filter(|c| c.0 <= at + NEAR) {
                held[what] += by;
                next += 1;
            }
            let end = changes.get(next).map_or(to, |c| c.0.min(to));
            let end = if end >= to - NEAR { to } else { end };
            let crossed = held[2] > 0;
            let beside = [crossed || held[0] > 0, crossed || held[1] > 0];
            match out.last_mut().filter(|_| at > from) {
                Some(s) if s.crossed == crossed && s.beside == beside => s.end = end,
                last => {
                    if let Some(s) = last {
                        s.flanked = true;
                        if s.crossed != crossed {
                            open = out.len();
                        }
                    }
                    out.push(GapSegment {
                        start: at,
                        end,
                        joints: [if at > from { None } else { joint(j.checked_sub(1)) }, None],
                        beside,
                        near: false,
                        crossed,
                        flanked: false,
                    });
                }
            }
            let near = beside[0] || beside[1] || out[open].near;
            out[open..].iter_mut().for_each(|s| s.near = near);
            at = end;
        }
        if let Some(s) = out.last_mut().filter(|_| at > from) {
            s.joints[1] = joint(Some(j));
        }
    }
    if out.is_empty() {
        out.push(GapSegment {
            start: 0.0,
            end: 0.0,
            joints: [None; 2],
            beside: [false; 2],
            near: false,
            crossed: false,
            flanked: false,
        });
    }
    out
}

/// The gaps between the items of a flex line, or of two lines beside each other, as their edges along the lines, from
/// the start of the axis; those that touch or overlap are one.
fn merged(mut gaps: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    gaps.order_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(gaps.len());
    for g in gaps {
        match out.last_mut() {
            Some(last) if g[0] <= last[1] => last[1] = last[1].max(g[1]),
            _ => out.push(g),
        }
    }
    out
}

fn flex(flex: &FlexLines, [left, top, right, bottom]: Content, rtl: bool) -> Gaps {
    let column = flex.is_column;
    let mut gaps = Gaps::new(GapKind::Flex, 0);
    // Gaps between items as `[near, far]` edges, near the one further left or up; items may overlap.
    let between = |a: crate::flow::Line<f32>, b: crate::flow::Line<f32>| {
        let (p, q) = if a.start <= b.start {
            (a.end, b.start)
        } else {
            (b.end, a.start)
        };
        [p.min(q), p.max(q)]
    };
    let line_gaps: Vec<Vec<[f32; 2]>> = (flex.lines.iter())
        .map(|l| l.items.windows(2).map(|w| between(w[0], w[1])).collect())
        .collect();
    let joint = |along: f32, thick: f32| match column {
        false => Joint {
            across: along,
            down: thick,
        },
        true => Joint {
            across: thick,
            down: along,
        },
    };
    // The gaps between lines, and which joint of each every gap beside it is in.
    let (from, to) = if column { (top, bottom) } else { (left, right) };
    // Whether each axis starts at its far end: only the one that goes across can.
    let (main_back, cross_back) = (rtl && !column, rtl && column);
    let lines_between = flex.lines.len().saturating_sub(1);
    let mut across_lines = Vec::with_capacity(lines_between);
    let mut met: Vec<(Vec<[f32; 2]>, u32)> = Vec::with_capacity(lines_between);
    for k in 0..lines_between {
        let edges = between(flex.lines[k].cross, flex.lines[k + 1].cross);
        let meets = merged([&line_gaps[k][..], &line_gaps[k + 1][..]].concat());
        let first = gaps.joints.len() as u32;
        gaps.joints
            .extend(meets.iter().map(|m| joint(m[1] - m[0], edges[1] - edges[0])));
        let mut segments = Vec::with_capacity(meets.len() + 1);
        let mut start = (from.min(meets.first().map_or(from, |m| m[0])), None);
        for (j, m) in meets.iter().enumerate() {
            let id = Some(first + j as u32);
            segments.push((start, (m[0], id)));
            start = (m[1], id);
        }
        segments.push((start, (to.max(start.0), None)));
        if main_back {
            segments.reverse();
        }
        let segments = segments.into_iter().map(|(a, b)| {
            let (a, b) = if main_back { (b, a) } else { (a, b) };
            GapSegment {
                start: a.0,
                end: b.0,
                joints: [a.1, b.1],
                beside: [true; 2],
                near: true,
                crossed: false,
                flanked: false,
            }
        });
        across_lines.push(Gap {
            at: [k as u32, lines_between as u32],
            middle: 0.5 * (edges[0] + edges[1]),
            size: edges[1] - edges[0],
            backwards: main_back,
            segments: segments.collect(),
        });
        met.push((meets, first));
    }
    // The gaps between items, counted on from line to line.
    let count = line_gaps.iter().map(Vec::len).sum::<usize>() as u32;
    let mut in_lines = Vec::with_capacity(count as usize);
    // The joint of the gap between lines `k` and `k + 1` that `g` is in.
    let joint_of = |k: Option<usize>, g: [f32; 2]| {
        let (meets, first) = met.get(k?)?;
        let j = meets.partition_point(|m| m[1] < g[0]);
        (j < meets.len()).then(|| first + j as u32)
    };
    for (k, line) in flex.lines.iter().enumerate() {
        // Which side the line before is on: the lines may stack from the far side.
        let (before, after) = (k.checked_sub(1), Some(k));
        let near_is_before = match (before, flex.lines.get(k + 1)) {
            (Some(b), _) => flex.lines[b].cross.start <= line.cross.start,
            (None, Some(a)) => a.cross.start >= line.cross.start,
            (None, None) => true,
        };
        for &g in &line_gaps[k] {
            let (b, a) = (joint_of(before, g), joint_of(after, g));
            let (near, far) = if near_is_before { (b, a) } else { (a, b) };
            let (start, end) = match cross_back {
                false => ((line.cross.start, near), (line.cross.end, far)),
                true => ((line.cross.end, far), (line.cross.start, near)),
            };
            in_lines.push(Gap {
                at: [in_lines.len() as u32, count],
                middle: 0.5 * (g[0] + g[1]),
                size: g[1] - g[0],
                backwards: cross_back,
                segments: vec![GapSegment {
                    start: start.0,
                    end: end.0,
                    joints: [start.1, end.1],
                    beside: [true; 2],
                    near: true,
                    crossed: false,
                    flanked: false,
                }],
            });
        }
    }
    (gaps.columns, gaps.rows) = if column {
        (across_lines, in_lines)
    } else {
        (in_lines, across_lines)
    };
    gaps
}

impl LayoutResult {
    /// Where box `b`'s gaps are, when its style has lines in them.
    #[doc(hidden)]
    #[inline]
    pub fn gaps(&self, b: usize) -> Option<&Gaps> {
        if self.gaps.is_empty() {
            return None;
        }
        let at = self.gaps.binary_search_by_key(&b, |(at, _)| *at as usize).ok()?;
        Some(&self.gaps[at].1)
    }

    /// The boxes whose lines are left out, as the page has too many cells between its gaps (see [`MOST_CELLS`]), with how
    /// many each has.
    #[doc(hidden)]
    pub fn without_lines(&self) -> impl Iterator<Item = (NodeId, usize)> + '_ {
        let boxes = self.gaps.iter().filter(|(_, g)| g.left_out);
        boxes.map(|(b, g)| (self.boxes[*b as usize].node, g.cells))
    }

    /// Adds box `b`'s gaps, after those of the boxes before it.
    pub(crate) fn push_gaps(&mut self, b: u32, gaps: Gaps) {
        match gaps.left_out {
            true => self.lines_left_out = true,
            false => self.cells += gaps.cells,
        }
        self.gaps.push((b, gaps));
    }

    /// Whether a page whose box with the gaps `old` has `cells` between them now, others having `grown` by as many as
    /// that, still has every line it would have if it were laid out anew.
    pub(crate) fn same_lines(&self, old: &Gaps, cells: usize, grown: &mut usize) -> bool {
        if cells == old.cells {
            return true;
        }
        *grown += cells.saturating_sub(old.cells);
        !self.lines_left_out && self.cells + *grown <= MOST_CELLS
    }

    pub(crate) fn gaps_mut(&mut self, b: usize) -> Option<&mut Gaps> {
        if self.gaps.is_empty() {
            return None;
        }
        let at = self.gaps.binary_search_by_key(&b, |(at, _)| *at as usize).ok()?;
        Some(&mut self.gaps[at].1)
    }

    /// Whether box `i`'s gaps are where box `j`'s in `new` are.
    #[doc(hidden)]
    #[inline]
    pub fn same_gaps(&self, i: usize, new: &LayoutResult, j: usize) -> bool {
        (self.gaps.is_empty() && new.gaps.is_empty()) || self.gaps(i) == new.gaps(j)
    }
}
