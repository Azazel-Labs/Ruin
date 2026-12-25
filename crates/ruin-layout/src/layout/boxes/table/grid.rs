//! A table's rows and columns from its boxes: which cell is where, how much it spans, and in what order its row groups
//! go.

use super::*;

/// A row group, or the rows right in the table between others.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    /// Its box; `None` for rows with no group around them.
    pub(super) node: Option<NodeId>,
    pub(super) rows: (usize, usize),
    /// Whether it's a row group and not a header or a footer: these take the height a table has over its rows'.
    pub(super) body: bool,
}

/// A row: its box, or `None` for the cells with no row around them.
#[derive(Clone, Copy, Debug)]
pub(super) struct Row {
    pub(super) node: Option<NodeId>,
    pub(super) section: usize,
}

/// A cell: its box, and the rows and columns it covers.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cell {
    pub(super) node: NodeId,
    pub(super) row: usize,
    pub(super) col: usize,
    pub(super) down: usize,
    pub(super) across: usize,
}

/// A column or column group's box, and the columns it stands for.
#[derive(Clone, Copy, Debug)]
pub(super) struct ColumnBox {
    pub(super) node: NodeId,
    pub(super) col: usize,
    pub(super) across: usize,
    /// The column group it's in, if it's a column in one.
    pub(super) group: Option<NodeId>,
    pub(super) is_group: bool,
}

/// A table's structure.
#[derive(Clone, Debug, Default)]
pub(super) struct Grid {
    pub(super) captions: Vec<NodeId>,
    pub(super) column_boxes: Vec<ColumnBox>,
    pub(super) sections: Vec<Section>,
    pub(super) rows: Vec<Row>,
    pub(super) cells: Vec<Cell>,
    pub(super) columns: usize,
}

/// Which columns the cells of rows above still cover, and for how many rows more.
#[derive(Default)]
struct Busy(Vec<usize>);

impl Busy {
    fn covers(&self, col: usize) -> bool {
        self.0.get(col).is_some_and(|&rows| rows > 0)
    }

    fn cover(&mut self, col: usize, across: usize, rows: usize) {
        if self.0.len() < col + across {
            self.0.resize(col + across, 0);
        }
        for left in &mut self.0[col..col + across] {
            *left = (*left).max(rows);
        }
    }

    fn next_row(&mut self) {
        for left in &mut self.0 {
            *left = left.saturating_sub(1);
        }
    }
}

impl Grid {
    /// Table `n`'s. Boxes out of flow, and what has no place in a table, aren't in it.
    pub(super) fn of(boxes: &Boxes, n: NodeId) -> Grid {
        let mut grid = Grid::default();
        let in_flow = |&k: &NodeId| !boxes.out_of_flow(k);
        // The first header group goes first and the first footer group last, wherever they are.
        let (mut header, mut footer) = (None, None);
        let mut kids: Vec<NodeId> = Vec::with_capacity(boxes.kids_of(n).len());
        for k in boxes.kids_of(n).iter().copied().filter(in_flow) {
            match boxes.part(k) {
                Some(Part::Caption) => grid.captions.push(k),
                Some(Part::Column | Part::ColumnGroup) => grid.column_box(boxes, k),
                Some(Part::HeaderGroup) if header.is_none() => header = Some(k),
                Some(Part::FooterGroup) if footer.is_none() => footer = Some(k),
                Some(Part::RowGroup | Part::HeaderGroup | Part::FooterGroup | Part::Row | Part::Cell) => kids.push(k),
                Some(Part::Table) | None => {}
            }
        }
        if let Some(h) = header {
            kids.insert(0, h);
        }
        kids.extend(footer);
        let mut i = 0;
        while i < kids.len() {
            match boxes.part(kids[i]) {
                Some(Part::Row | Part::Cell) => {
                    let loose = |k: &NodeId| matches!(boxes.part(*k), Some(Part::Row | Part::Cell));
                    let end = i + kids[i..].iter().take_while(|k| loose(k)).count();
                    grid.section(boxes, None, true, &kids[i..end]);
                    i = end;
                }
                part => {
                    let body = part == Some(Part::RowGroup);
                    let rows: Vec<NodeId> = boxes.kids_of(kids[i]).iter().copied().filter(in_flow).collect();
                    grid.section(boxes, Some(kids[i]), body, &rows);
                    i += 1;
                }
            }
        }
        grid
    }

    fn column_box(&mut self, boxes: &Boxes, k: NodeId) {
        let span = |k: NodeId| boxes.table(k).map_or(1, |t| t.across as usize).max(1);
        let col = self.columns;
        if boxes.part(k) == Some(Part::Column) {
            self.columns += span(k);
            self.column_boxes.push(ColumnBox {
                node: k,
                col,
                across: span(k),
                group: None,
                is_group: false,
            });
            return;
        }
        let at = self.column_boxes.len();
        self.column_boxes.push(ColumnBox {
            node: k,
            col,
            across: 0,
            group: None,
            is_group: true,
        });
        let mut columns = boxes
            .kids_of(k)
            .iter()
            .copied()
            .filter(|&c| boxes.part(c) == Some(Part::Column))
            .peekable();
        // A group's own span counts only when it has no columns in it.
        if columns.peek().is_none() {
            self.columns += span(k);
        }
        for c in columns {
            self.column_boxes.push(ColumnBox {
                node: c,
                col: self.columns,
                across: span(c),
                group: Some(k),
                is_group: false,
            });
            self.columns += span(c);
        }
        self.column_boxes[at].across = self.columns - col;
    }

    /// Adds a row group's rows: `kids` are rows, and cells with no row around them, which make one of each run.
    fn section(&mut self, boxes: &Boxes, node: Option<NodeId>, body: bool, kids: &[NodeId]) {
        let (first, first_cell) = (self.rows.len(), self.cells.len());
        let section = self.sections.len();
        let mut busy = Busy::default();
        let mut i = 0;
        while i < kids.len() {
            match boxes.part(kids[i]) {
                Some(Part::Row) => {
                    let cells = boxes.kids_of(kids[i]);
                    self.row(boxes, Some(kids[i]), section, cells, &mut busy);
                    i += 1;
                }
                Some(Part::Cell) => {
                    let end = i + kids[i..]
                        .iter()
                        .take_while(|&&k| boxes.part(k) == Some(Part::Cell))
                        .count();
                    self.row(boxes, None, section, &kids[i..end], &mut busy);
                    i = end;
                }
                _ => i += 1,
            }
        }
        // A cell spans no further than its group's rows.
        let end = self.rows.len();
        for c in &mut self.cells[first_cell..] {
            c.down = if c.down == 0 {
                end - c.row
            } else {
                c.down.min(end - c.row)
            };
        }
        self.sections.push(Section {
            node,
            rows: (first, end),
            body,
        });
    }

    fn row(&mut self, boxes: &Boxes, node: Option<NodeId>, section: usize, cells: &[NodeId], busy: &mut Busy) {
        let row = self.rows.len();
        self.rows.push(Row { node, section });
        let mut col = 0;
        for &k in cells {
            if boxes.out_of_flow(k) || boxes.part(k) != Some(Part::Cell) {
                continue;
            }
            while busy.covers(col) {
                col += 1;
            }
            let (across, down) = boxes.table(k).map_or((1, 1), |t| (t.across as usize, t.down as usize));
            let across = across.max(1);
            self.cells.push(Cell {
                node: k,
                row,
                col,
                down,
                across,
            });
            busy.cover(col, across, if down == 0 { usize::MAX } else { down });
            col += across;
            self.columns = self.columns.max(col);
        }
        busy.next_row();
    }
}
