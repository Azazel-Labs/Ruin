//! `border-collapse: collapse`: which border is drawn on each edge between cells, out of all those that meet there
//! (CSS 2.2, 17.6.2.1), how much of it each cell keeps room for, and where the lines go.

use ruin_css::sort::Sort as _;
use std::sync::Arc;

use super::grid::Grid;
use super::*;
use crate::layout::{Rect, TableLine, TableLines};
use crate::style::computed::BorderStyle;

/// A border as an element declares it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Edge {
    pub(crate) width: f32,
    pub(crate) style: BorderStyle,
    pub(crate) hidden: bool,
}

impl Edge {
    pub(crate) const NONE: Edge = Edge {
        width: 0.0,
        style: BorderStyle::None,
        hidden: false,
    };

    /// Which wins where borders meet: a hidden one, which draws nothing, then the widest, then by how it's drawn.
    fn over(&self, other: &Edge) -> bool {
        let rank = |e: &Edge| match e.style {
            BorderStyle::None | BorderStyle::Hidden => 0,
            BorderStyle::Inset => 1,
            BorderStyle::Groove => 2,
            BorderStyle::Outset => 3,
            BorderStyle::Ridge => 4,
            BorderStyle::Dotted => 5,
            BorderStyle::Dashed => 6,
            BorderStyle::Solid => 7,
            BorderStyle::Double => 8,
        };
        if self.hidden || other.hidden {
            return self.hidden && !other.hidden;
        }
        if rank(self) == 0 || rank(other) == 0 {
            return rank(self) > rank(other);
        }
        (self.width, rank(self)) > (other.width, rank(other))
    }
}

/// The border that won an edge: whose it is, and which side of it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Winner {
    edge: Edge,
    owner: Option<(crate::dom::NodeId, u8)>,
}

impl Winner {
    const NONE: Winner = Winner {
        edge: Edge::NONE,
        owner: None,
    };

    fn width(&self) -> f32 {
        if self.edge.hidden { 0.0 } else { self.edge.width }
    }

    /// Whether it draws anything.
    fn drawn(&self) -> bool {
        self.width() > 0.0 && self.owner.is_some()
    }
}

/// A collapsed table's borders, by edge.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Collapsed {
    columns: usize,
    rows: usize,
    /// Along the rows: over row `r`'s cell in column `c` at `r * columns + c`, one row's more at the end.
    across: Vec<Winner>,
    /// Along the columns: before column `c` in row `r` at `r * (columns + 1) + c`.
    down: Vec<Winner>,
}

const TOP: u8 = 0;
const RIGHT: u8 = 1;
const BOTTOM: u8 = 2;
const LEFT: u8 = 3;

/// The sides a row starts and ends at.
fn ends(rtl: bool) -> (u8, u8) {
    if rtl { (RIGHT, LEFT) } else { (LEFT, RIGHT) }
}

impl Collapsed {
    /// Table `n`'s, whose structure is `grid`.
    fn of(boxes: &Boxes, n: NodeId, grid: &Grid) -> Collapsed {
        let (columns, rows) = (grid.columns, grid.rows.len());
        let (start, end) = ends(boxes.rtl(n));
        const NO_CELL: u32 = u32::MAX;
        let mut at = vec![NO_CELL; columns * rows];
        for (i, c) in grid.cells.iter().enumerate() {
            for r in c.row..c.row + c.down {
                for slot in &mut at[r * columns + c.col..r * columns + c.col + c.across] {
                    if *slot == NO_CELL {
                        *slot = i as u32;
                    }
                }
            }
        }
        let cell = |r: usize, c: usize| match at[r * columns + c] {
            NO_CELL => None,
            i => Some(i),
        };
        let mut column_of: Vec<[Option<NodeId>; 2]> = vec![[None; 2]; columns];
        for b in &grid.column_boxes {
            for c in &mut column_of[b.col..b.col + b.across] {
                c[usize::from(b.is_group)] = Some(b.node);
            }
        }
        // The edges within a cell, whatever else covers what's there: none is drawn over it.
        let (mut within_across, mut within_down) =
            (vec![false; columns * (rows + 1)], vec![false; (columns + 1) * rows]);
        for c in grid.cells.iter().filter(|c| c.down > 1 || c.across > 1) {
            for r in c.row..c.row + c.down {
                if r > c.row {
                    within_across[r * columns + c.col..r * columns + c.col + c.across].fill(true);
                }
                let at = r * (columns + 1) + c.col;
                within_down[at + 1..at + c.across].fill(true);
            }
        }
        // What's asked in turn: the first asked wins what's alike.
        let sides = boxes.frame(n).sides().map(|s| s as u8);
        let ask = |won: &mut Winner, node: Option<NodeId>, side: u8| {
            let Some(node) = node else { return };
            let Some(t) = boxes.table(node) else { return };
            // A style's sides are the page's.
            let side = sides[side as usize];
            let edge = t.edges[side as usize];
            if edge.over(&won.edge) {
                let owner = match boxes.kind(node) {
                    Kind::Element(dom) | Kind::TextBox(dom, _) => Some((dom, side)),
                    _ => None,
                };
                *won = Winner { edge, owner };
            }
        };
        let cell_node = |i: Option<u32>| i.map(|i| grid.cells[i as usize].node);
        let section = |r: usize| grid.sections[grid.rows[r].section].node;
        let mut across = Vec::with_capacity(columns * (rows + 1));
        for r in 0..=rows {
            for c in 0..columns {
                let mut won = Winner::NONE;
                let above = r.checked_sub(1);
                let below = (r < rows).then_some(r);
                let (over, under) = (above.and_then(|r| cell(r, c)), below.and_then(|r| cell(r, c)));
                // Inside a cell there's none.
                if within_across[r * columns + c] {
                    across.push(won);
                    continue;
                }
                ask(&mut won, cell_node(over), BOTTOM);
                ask(&mut won, cell_node(under), TOP);
                ask(&mut won, above.and_then(|r| grid.rows[r].node), BOTTOM);
                ask(&mut won, below.and_then(|r| grid.rows[r].node), TOP);
                let apart = match (above, below) {
                    (Some(a), Some(b)) => grid.rows[a].section != grid.rows[b].section,
                    _ => true,
                };
                if apart {
                    ask(&mut won, above.and_then(section), BOTTOM);
                    ask(&mut won, below.and_then(section), TOP);
                }
                for (outer, side) in [(r == 0, TOP), (r == rows, BOTTOM)] {
                    if outer {
                        ask(&mut won, column_of[c][0], side);
                        ask(&mut won, column_of[c][1], side);
                        ask(&mut won, Some(n), side);
                    }
                }
                across.push(won);
            }
        }
        let mut down = Vec::with_capacity((columns + 1) * rows);
        for r in 0..rows {
            for c in 0..=columns {
                let mut won = Winner::NONE;
                let before = c.checked_sub(1);
                let after = (c < columns).then_some(c);
                let (b, a) = (before.and_then(|c| cell(r, c)), after.and_then(|c| cell(r, c)));
                if within_down[r * (columns + 1) + c] {
                    down.push(won);
                    continue;
                }
                ask(&mut won, cell_node(b), end);
                ask(&mut won, cell_node(a), start);
                for (outer, side) in [(c == 0, start), (c == columns, end)] {
                    if outer {
                        ask(&mut won, grid.rows[r].node, side);
                        ask(&mut won, section(r), side);
                    }
                }
                let of = |c: Option<usize>, group: usize| c.and_then(|c| column_of[c][group]);
                ask(&mut won, of(before, 0).filter(|&x| of(after, 0) != Some(x)), end);
                ask(&mut won, of(after, 0).filter(|&x| of(before, 0) != Some(x)), start);
                ask(&mut won, of(before, 1).filter(|&x| of(after, 1) != Some(x)), end);
                ask(&mut won, of(after, 1).filter(|&x| of(before, 1) != Some(x)), start);
                for (outer, side) in [(c == 0, start), (c == columns, end)] {
                    if outer {
                        ask(&mut won, Some(n), side);
                    }
                }
                down.push(won);
            }
        }
        Collapsed {
            columns,
            rows,
            across,
            down,
        }
    }

    /// The widest border over cells `cols` of the line above row `r`.
    fn widest_across(&self, r: usize, cols: std::ops::Range<usize>) -> f32 {
        let at = r * self.columns;
        self.across
            .get(at + cols.start..at + cols.end)
            .map_or(0.0, |w| w.iter().map(Winner::width).fold(0.0, f32::max))
    }

    /// The widest border beside cells in `rows` on the line before column `c`.
    fn widest_down(&self, c: usize, rows: std::ops::Range<usize>) -> f32 {
        rows.filter_map(|r| self.down.get(r * (self.columns + 1) + c))
            .map(Winner::width)
            .fold(0.0, f32::max)
    }

    /// The borders as they're drawn, with column lines at `xs` and row lines at `ys`, in columns' and rows' order.
    ///
    /// Where lines cross, the one whose border wins there covers the crossing, and the rest stop at it.
    pub(super) fn lines(&self, xs: &[f32], ys: &[f32]) -> TableLines {
        let mut lines = Vec::new();
        let none = Winner::NONE;
        let across = |r: usize, c: Option<usize>| match c {
            Some(c) if c < self.columns => self.across[r * self.columns + c],
            _ => none,
        };
        let down = |r: Option<usize>, c: usize| match r {
            Some(r) if r < self.rows => self.down[r * (self.columns + 1) + c],
            _ => none,
        };
        // Which of the borders meeting where row line `r` crosses column line `c` covers the crossing (those along the
        // rows are 0 and 1, along the columns 2 and 3), and how wide the crossing is, and tall.
        let crossing = |r: usize, c: usize| {
            let four = [
                across(r, c.checked_sub(1)),
                across(r, Some(c)),
                down(r.checked_sub(1), c),
                down(Some(r), c),
            ];
            let mut best = None;
            for (i, w) in four.iter().enumerate() {
                if w.drawn() && best.is_none_or(|b: usize| w.edge.over(&four[b].edge)) {
                    best = Some(i);
                }
            }
            let wide = four[2].width().max(four[3].width());
            let tall = four[0].width().max(four[1].width());
            (best, wide, tall)
        };
        // One line's runs, along rows or columns: the border of each step, and the crossing at each step's ends.
        let mut runs = |count: usize,
                        border: &dyn Fn(usize) -> Winner,
                        at: &dyn Fn(usize) -> (Option<usize>, f32),
                        first: usize,
                        rect: &dyn Fn(usize, usize, f32, f32, f32) -> Rect,
                        down: bool| {
            let mut i = 0;
            while i < count {
                let w = border(i);
                if !w.drawn() {
                    i += 1;
                    continue;
                }
                let mut end = i + 1;
                // It goes on through a crossing another line doesn't cover.
                while end < count && border(end) == w && at(end).0.is_none_or(|b| b / 2 == first / 2) {
                    end += 1;
                }
                // `first` is this kind's side of a crossing it ends at; `first + 1` one it starts at.
                let (best, room) = at(i);
                let before = if best == Some(first + 1) {
                    -room / 2.0
                } else {
                    room / 2.0
                };
                let (best, room) = at(end);
                let after = if best == Some(first) { room / 2.0 } else { -room / 2.0 };
                let width = w.width();
                let r = rect(i, end, before, after, width);
                if r.w > 0.0 && r.h > 0.0 {
                    let (owner, side) = w.owner.expect("a drawn border has an owner");
                    lines.push(TableLine {
                        rect: r,
                        owner,
                        side,
                        style: w.edge.style,
                        down,
                    });
                }
                i = end;
            }
        };
        let span = |a: f32, b: f32, before: f32, after: f32| {
            // Columns go leftward right to left.
            let (lo, hi, low, high) = if a <= b {
                (a, b, before, after)
            } else {
                (b, a, -after, -before)
            };
            (lo + low, (hi + high) - (lo + low))
        };
        for (r, &y) in ys.iter().enumerate().take(self.rows + 1) {
            runs(
                self.columns,
                &|c| across(r, Some(c)),
                &|c| {
                    let (best, wide, _) = crossing(r, c);
                    (best, wide)
                },
                0,
                &|a, b, before, after, width| {
                    let (x, w) = span(xs[a], xs[b], before, after);
                    Rect::new(x, y - width / 2.0, w, width)
                },
                false,
            );
        }
        for (c, &x) in xs.iter().enumerate().take(self.columns + 1) {
            runs(
                self.rows,
                &|r| down(Some(r), c),
                &|r| {
                    let (best, _, tall) = crossing(r, c);
                    (best, tall)
                },
                2,
                &|a, b, before, after, width| {
                    let (y, h) = span(ys[a], ys[b], before, after);
                    Rect::new(x - width / 2.0, y, width, h)
                },
                true,
            );
        }
        TableLines(lines.into())
    }
}

impl Boxes {
    fn rtl(&self, n: NodeId) -> bool {
        self.style(n).direction == crate::flow::Direction::Rtl
    }

    /// Works out which borders the collapsed tables draw, once a table or a part of one was made or restyled, and
    /// gives each cell half of those around it for its own, and the table half of those at its edges.
    pub(crate) fn collapse_tables(&mut self) {
        if !std::mem::take(&mut self.tables_stale) {
            return;
        }
        let mut tables: Vec<NodeId> = self
            .tables
            .iter()
            .filter(|(_, t)| t.part == Part::Table && t.collapse)
            .map(|(&n, _)| n)
            .collect();
        tables.order_by_key(|&n| u64::from(n));
        // A cell that says its borders collapse, in a table whose don't, has its own all the same: the table's say.
        let separate: Vec<NodeId> = (self.tables.iter())
            .filter(|&(_, t)| t.part == Part::Table && !t.collapse)
            .map(|(&n, _)| n)
            .filter(|n| !self.collapsed.contains_key(n))
            .collect();
        for n in separate {
            for cell in Grid::of(self, n).cells {
                if let Some(t) = self.table(cell.node).filter(|t| t.collapse) {
                    let widths = t.edges.map(|e| e.width);
                    self.set_border(cell.node, widths);
                }
            }
        }
        // Those whose borders did and don't now give their cells the borders they have of their own.
        let before: Vec<NodeId> = self.collapsed.keys().copied().filter(|n| !tables.contains(n)).collect();
        for n in before {
            self.collapsed.remove(&n);
            if self.is_table(n) {
                for cell in Grid::of(self, n).cells {
                    if let Some(t) = self.table(cell.node) {
                        let widths = t.edges.map(|e| e.width);
                        self.set_border(cell.node, widths);
                    }
                }
            }
        }
        for n in tables {
            let grid = Grid::of(self, n);
            let c = Collapsed::of(self, n, &grid);
            let (start, end) = ends(self.rtl(n));
            let sides = |top: f32, bottom: f32, before: f32, after: f32| {
                let mut half = [0.0; 4];
                half[TOP as usize] = top / 2.0;
                half[BOTTOM as usize] = bottom / 2.0;
                half[start as usize] = before / 2.0;
                half[end as usize] = after / 2.0;
                half
            };
            let frame = self.frame(n);
            let page = |own: [f32; 4]| {
                let mut page = own;
                for (k, &s) in frame.sides().iter().enumerate() {
                    page[s] = own[k];
                }
                page
            };
            for cell in &grid.cells {
                let (cols, rows) = (cell.col..cell.col + cell.across, cell.row..cell.row + cell.down);
                let half = sides(
                    c.widest_across(rows.start, cols.clone()),
                    c.widest_across(rows.end, cols.clone()),
                    c.widest_down(cols.start, rows.clone()),
                    c.widest_down(cols.end, rows),
                );
                self.set_border(cell.node, page(half));
            }
            // The table's own: the widest at each side of it.
            let half = sides(
                c.widest_across(0, 0..c.columns),
                c.widest_across(c.rows, 0..c.columns),
                c.widest_down(0, 0..c.rows),
                c.widest_down(c.columns, 0..c.rows),
            );
            self.set_border(n, page(half));
            if self.collapsed.get(&n).is_none_or(|old| **old != c) {
                self.collapsed.insert(n, Arc::new(c));
                self.mark_dirty(n);
            }
        }
    }

    /// Sets box `n`'s border widths on the page, in pixels from the top around, if they aren't those already.
    fn set_border(&mut self, n: NodeId, width: [f32; 4]) {
        let [top, right, bottom, left] = width.map(crate::flow::LengthPercentage::length);
        let border = crate::flow::Rect {
            left,
            right,
            top,
            bottom,
        };
        if self.page_style(n).border != border {
            let mut style = self.page_style(n).clone();
            style.border = border;
            self.set_style(n, style);
        }
    }
}
