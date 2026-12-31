//! Tables as assistive technology reads them: which row and column a cell is in, how many there are, and whether a
//! `th` names its row or its column. It goes by what's in the document, so a table made of `div`s with ARIA's roles
//! is one too, and a cell that's hidden from assistive technology still takes its place.

use super::own::Owned;
use super::{AccessTree, Role};
use crate::document::Document;
use crate::dom::{NodeId, NodeKind};
use crate::style::computed::Display;

/// The most columns a cell covers, and the most rows, as HTML has them.
const MOST_ACROSS: u32 = 1000;
const MOST_DOWN: u32 = 65534;

/// Where a table's part is, counting rows and columns from 1. See [`AccessNode::table`](super::AccessNode::table).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TablePlace {
    /// A table or a grid, and how many rows and columns it has: `None` when the page says it doesn't know
    /// (`aria-rowcount="-1"`).
    Table { rows: Option<u32>, columns: Option<u32> },
    /// A row.
    Row { row: u32 },
    /// A cell or a header: its first row and column, and how many of each it covers.
    Cell {
        row: u32,
        column: u32,
        rows: u32,
        columns: u32,
    },
}

struct Row {
    node: NodeId,
    /// What holds it: a cell covers no rows past the end of its group.
    group: NodeId,
    cells: Vec<NodeId>,
}

impl Document {
    /// Says of each table in `tree`, its rows and its cells where they are.
    pub(super) fn access_tables(&self, owned: &Owned, tree: &mut AccessTree) {
        for i in 0..tree.nodes.len() {
            let table = &tree.nodes[i];
            if is_table(table.role) {
                let node = table.node;
                self.access_table(owned, node, tree);
            }
        }
    }

    fn access_table(&self, owned: &Owned, table: NodeId, tree: &mut AccessTree) {
        let mut rows = Vec::new();
        self.table_rows(owned, table, &mut rows);
        let mut place = |node: NodeId, at: TablePlace| {
            if let Some(&i) = tree.index.get(&node) {
                tree.nodes[i as usize].table = Some(at);
            }
        };
        let number = |node: NodeId, name: &str| self.attr(node, name).and_then(|v| v.trim().parse::<u32>().ok());
        // A place the page gives (`aria-rowindex`) moves what follows along with it.
        let (mut most_rows, mut most_columns) = (0, 0);
        let mut next_row = 1;
        // How many rows from this one on each column is covered for, by cells of the rows above.
        let mut covered: Vec<u32> = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            if r > 0 && rows[r - 1].group != row.group {
                covered.clear();
            }
            let left = rows[r..].iter().take_while(|x| x.group == row.group).count() as u32;
            let at = number(row.node, "aria-rowindex").filter(|&n| n > 0).unwrap_or(next_row);
            next_row = at.saturating_add(1);
            most_rows = most_rows.max(at);
            place(row.node, TablePlace::Row { row: at });
            let mut column = 0;
            let mut shift = number(row.node, "aria-colindex").map_or(0, |n| i64::from(n) - 1);
            for &cell in &row.cells {
                while covered.get(column).is_some_and(|&c| c > 0) {
                    column += 1;
                }
                let across = number(cell, "colspan")
                    .or_else(|| number(cell, "aria-colspan"))
                    .filter(|&n| n > 0)
                    .unwrap_or(1)
                    .min(MOST_ACROSS);
                let down = match number(cell, "rowspan").or_else(|| number(cell, "aria-rowspan")) {
                    Some(0) => left,
                    down => down.unwrap_or(1).min(MOST_DOWN).min(left),
                };
                let natural = column as i64 + 1;
                if let Some(n) = number(cell, "aria-colindex").filter(|&n| n > 0) {
                    shift = i64::from(n) - natural;
                }
                let first = u32::try_from(natural + shift).unwrap_or(1).max(1);
                let end = column + across as usize;
                if covered.len() < end {
                    covered.resize(end, 0);
                }
                for c in &mut covered[column..end] {
                    *c = (*c).max(down);
                }
                column = end;
                most_columns = most_columns.max(first.saturating_add(across - 1));
                place(
                    cell,
                    TablePlace::Cell {
                        row: number(cell, "aria-rowindex").filter(|&n| n > 0).unwrap_or(at),
                        column: first,
                        rows: down,
                        columns: across,
                    },
                );
            }
            for c in &mut covered {
                *c = c.saturating_sub(1);
            }
        }
        let count = |name: &str, found: u32| match self.attr(table, name).map(str::trim) {
            Some("-1") => None,
            Some(n) => Some(n.parse().unwrap_or(found)),
            None => Some(found),
        };
        place(
            table,
            TablePlace::Table {
                rows: count("aria-rowcount", most_rows),
                columns: count("aria-colcount", most_columns),
            },
        );
    }

    /// Adds the rows in `node`, a table or what holds rows in one, to `rows`; not those of a table in a cell.
    fn table_rows(&self, owned: &Owned, node: NodeId, rows: &mut Vec<Row>) {
        for c in owned.children(self, node) {
            match self.table_role(c) {
                Some(Some(Role::Row)) => {
                    let mut cells = Vec::new();
                    self.row_cells(owned, c, &mut cells);
                    rows.push(Row {
                        node: c,
                        group: node,
                        cells,
                    });
                }
                Some(Some(role)) if is_table(role) || is_cell(role) => {}
                Some(_) => self.table_rows(owned, c, rows),
                None => {}
            }
        }
    }

    fn row_cells(&self, owned: &Owned, node: NodeId, cells: &mut Vec<NodeId>) {
        for c in owned.children(self, node) {
            match self.table_role(c) {
                Some(Some(role)) if is_cell(role) => cells.push(c),
                // What only holds cells, which ARIA lets be between a row and them.
                Some(None | Some(Role::Generic)) => self.row_cells(owned, c, cells),
                _ => {}
            }
        }
    }

    /// An element's role, whether it's seen or not; `None` for text, and what has no box.
    fn table_role(&self, node: NodeId) -> Option<Option<Role>> {
        if matches!(self.tree.node(node).kind, NodeKind::Text(_)) {
            return None;
        }
        let tag = self.tag_name(node)?;
        let laid_out = self
            .current
            .as_ref()
            .is_none_or(|(f, _)| f.styles.get(node).is_some_and(|s| s.display != Display::None));
        laid_out.then(|| self.element_role(node, tag))
    }

    /// Whether a `th` names its row or its column: as its `scope` says, or else by where it is. HTML leaves a header
    /// beside data to name nothing when there's data under it as well; browsers have it name the row, as here.
    pub(super) fn header_role(&self, th: NodeId) -> Role {
        let is = |v: &str, name: &str| v.trim().eq_ignore_ascii_case(name);
        match self.attr(th, "scope") {
            Some(v) if is(v, "row") || is(v, "rowgroup") => return Role::RowHeader,
            Some(v) if is(v, "col") || is(v, "colgroup") => return Role::ColumnHeader,
            _ => {}
        }
        let Some(row) = self.tree.node(th).parent() else {
            return Role::ColumnHeader;
        };
        let head = self.tree.node(row).parent().and_then(|g| self.tag_name(g)) == Some("thead");
        // An empty `td` is the corner between a row of headers and a column of them.
        let data = |c: NodeId| self.tag_name(c) == Some("td") && self.tree.node(c).first_child().is_some();
        if !head && self.tree.children(row).any(data) {
            Role::RowHeader
        } else {
            Role::ColumnHeader
        }
    }

    /// Whether `node` is part of a `table` that's only there for its layout, by its `role="none"`.
    pub(super) fn in_layout_table(&self, node: NodeId, tag: &str) -> bool {
        matches!(tag, "tr" | "td" | "th")
            && self
                .tree
                .ancestors(node)
                .find(|&a| self.tag_name(a) == Some("table"))
                .is_some_and(|t| self.attr(t, "role").is_some() && self.element_role(t, "table").is_none())
    }
}

fn is_table(role: Role) -> bool {
    matches!(role, Role::Table | Role::Grid | Role::TreeGrid)
}

fn is_cell(role: Role) -> bool {
    matches!(role, Role::Cell | Role::GridCell | Role::ColumnHeader | Role::RowHeader)
}
