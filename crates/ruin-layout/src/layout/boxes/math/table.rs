//! Tables: matrices and lines of formulas in rows and columns, centered on the axis.

use super::*;
use ruin_css::sort::Sort as _;

/// A cell, its content laid out: the box itself is made once its columns and rows are.
struct Cell {
    n: NodeId,
    /// What it is, or `None` when it isn't a formula's: its box is laid out as it is, and put in the middle.
    spec: Option<Arc<MathSpec>>,
    content: Content,
    sizing: Sizing,
    row: usize,
    column: usize,
    columns: usize,
    rows: usize,
}

impl Cell {
    /// How wide its margin box is, with its content as wide as it is.
    fn width(&self) -> f32 {
        let s = &self.sizing;
        let edges = (s.padding + s.border).horizontal_axis_sum();
        let own = s.size.width.unwrap_or(self.content.width + edges);
        own + s.margin.horizontal_axis_sum()
    }

    /// How far it reaches above its row's baseline.
    fn ascent(&self) -> f32 {
        let s = &self.sizing;
        self.content.ascent + s.padding.top + s.border.top + s.margin.top
    }

    /// And below it.
    fn descent(&self) -> f32 {
        let s = &self.sizing;
        let own = self.content.descent + s.padding.bottom + s.border.bottom + s.margin.bottom;
        s.size
            .height
            .map_or(own, |h| own.max(h + s.margin.vertical_axis_sum() - self.ascent()))
    }
}

impl<M: Measure> View<'_, M> {
    /// Table `n`: each column as wide as its widest cell, each row's cells on one baseline, the whole centered on the
    /// axis.
    pub(super) fn table(&mut self, n: NodeId, spec: &MathSpec) -> Content {
        let rows = self.math_kids(n);
        let mut cells: Vec<Cell> = Vec::new();
        // How many more rows each column is covered for, by a cell of a row above.
        let mut covered: Vec<usize> = Vec::new();
        for (r, &row) in rows.iter().enumerate() {
            covered.iter_mut().for_each(|c| *c = c.saturating_sub(1));
            let mut column = 0;
            for k in self.cells_of(row) {
                while covered.get(column).is_some_and(|&c| c > 0) {
                    column += 1;
                }
                let mut cell = self.cell(k);
                (cell.row, cell.column) = (r, column);
                cell.rows = cell.rows.min(rows.len() - r);
                column += cell.columns;
                if covered.len() < column {
                    covered.resize(column, 0);
                }
                covered[cell.column..column]
                    .iter_mut()
                    .for_each(|c| *c = (*c).max(cell.rows));
                cells.push(cell);
            }
        }
        let xs = starts(tracks(covered.len(), &cells).into_iter());
        // Each row's reach above its baseline and below. The last row that a taller cell covers takes what the rows
        // before it leave over.
        let mut reach = vec![(0.0f32, 0.0f32); rows.len()];
        for c in &cells {
            let (a, d) = &mut reach[c.row];
            *a = a.max(c.ascent());
            if c.rows == 1 {
                *d = d.max(c.descent());
            }
        }
        for c in cells.iter().filter(|c| c.rows > 1) {
            let last = c.row + c.rows - 1;
            let below: f32 = reach[c.row].1 + reach[c.row + 1..=last].iter().map(|r| r.0 + r.1).sum::<f32>();
            reach[last].1 += (c.descent() - below).max(0.0);
        }
        let ys = starts(reach.iter().map(|r| r.0 + r.1));
        let (width, height) = (xs[covered.len()], ys[rows.len()]);
        let mut c = Content {
            width,
            ascent: 0.5 * height + spec.axis(),
            descent: 0.5 * height - spec.axis(),
            ..Content::default()
        };
        let mut cells = cells.into_iter().peekable();
        for (r, &row) in rows.iter().enumerate() {
            let (ascent, descent) = reach[r];
            let mut line = Content {
                width,
                ascent,
                descent,
                ..Content::default()
            };
            while let Some(cell) = cells.next_if(|c| c.row == r) {
                let size = Size {
                    width: xs[cell.column + cell.columns] - xs[cell.column],
                    height: ys[r + cell.rows] - ys[r],
                };
                let (n, x) = (cell.n, xs[cell.column]);
                let out = self.place_cell(cell, size, ascent);
                line.put(n, x, 0.0, out);
            }
            let up = c.ascent - ys[r] - ascent;
            if let Some(row_spec) = self.row(row) {
                let out = self.math_place(row, &row_spec, &line, &Sizing::NONE, true);
                c.put(row, 0.0, up, out);
            } else {
                // Not an `mtr`: a row of the one cell it is.
                c.kids
                    .extend(line.kids.into_iter().map(|p| Placed { up: p.up + up, ..p }));
            }
        }
        c
    }

    /// The box of `cell`, `size` with its margins, its baseline `ascent` below the top of that.
    fn place_cell(&mut self, mut cell: Cell, size: Size<f32>, ascent: f32) -> Out {
        let Some(spec) = cell.spec else {
            let mut out = self.math_box(cell.n, Ask::default());
            let spare = 0.5 * (size.width - out.width());
            out.margin.left += spare;
            out.margin.right += spare;
            return out;
        };
        let s = &mut cell.sizing;
        s.size = Size {
            width: Some(size.width - s.margin.horizontal_axis_sum()),
            height: Some(size.height - s.margin.vertical_axis_sum()),
        };
        (s.min, s.max) = (Size::NONE, Size::NONE);
        cell.content.ascent = ascent - s.padding.top - s.border.top - s.margin.top;
        self.math_place(cell.n, &spec, &cell.content, s, true)
    }

    /// What `n` is, when it's an `mtr`.
    fn row(&self, n: NodeId) -> Option<Arc<MathSpec>> {
        self.boxes.math(n).filter(|m| m.role == Role::TableRow)
    }

    /// The cells of a table's child `row`: its children, or itself when it isn't a row.
    fn cells_of(&self, row: NodeId) -> Vec<NodeId> {
        if self.row(row).is_some() {
            self.math_kids(row)
        } else {
            vec![row]
        }
    }

    /// Cell `n`, in no row or column yet.
    fn cell(&mut self, n: NodeId) -> Cell {
        let own = self.boxes.math(n).filter(|_| self.boxes.lays_out_math(n));
        let Some(spec) = own else {
            // Text, or HTML: its box as it is, margins and all.
            let out = self.math_box(n, Ask::default());
            return Cell {
                n,
                spec: None,
                content: Content {
                    width: out.width(),
                    ascent: out.ascent(),
                    descent: out.descent(),
                    ..Content::default()
                },
                sizing: Sizing::NONE,
                row: 0,
                column: 0,
                columns: 1,
                rows: 1,
            };
        };
        let mut content = self.math_content(n, &spec, Ask::default());
        content.align = Some(spec.align);
        let [columns, rows] = spec.spans;
        Cell {
            n,
            sizing: self.math_sizing(n, Size::NONE),
            spec: Some(spec),
            content,
            row: 0,
            column: 0,
            columns,
            rows,
        }
    }
}

/// Where each of tracks this big starts, and where the last ends.
fn starts(sizes: impl Iterator<Item = f32>) -> Vec<f32> {
    let mut at = 0.0;
    std::iter::once(0.0)
        .chain(sizes.map(|s| {
            at += s;
            at
        }))
        .collect()
}

/// How wide each of `count` columns is: as its widest cell, one that covers several widening them alike when they
/// fall short of it.
fn tracks(count: usize, cells: &[Cell]) -> Vec<f32> {
    let mut out = vec![0.0f32; count];
    let mut widest_last: Vec<&Cell> = cells.iter().collect();
    widest_last.order_by_key(|c| c.columns);
    for c in widest_last {
        let covered = &mut out[c.column..c.column + c.columns];
        let short = c.width() - covered.iter().sum::<f32>();
        if short > 0.0 {
            covered.iter_mut().for_each(|w| *w += short / c.columns as f32);
        }
    }
    out
}
