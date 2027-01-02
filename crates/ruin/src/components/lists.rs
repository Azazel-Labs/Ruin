//! What list boxes and tables do with input, shared by every front end: where the arrow keys go, what a click
//! with Ctrl or Shift selects, how a click on a heading sorts and how far a column's edge drags.

use std::cmp::Ordering;
use std::fmt::Write as _;

use crate::document::{Key, Modifiers};

/// Where `key` moves a list's selection from row `at` of `len`: Up and Down to the row before and after, Home and
/// End to the first and last. `None` when it doesn't move it.
pub fn list_key(key: Key, at: Option<usize>, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    let to = match (key, at) {
        (Key::Up, Some(i)) => i.saturating_sub(1),
        (Key::Down, Some(i)) => (i + 1).min(last),
        (Key::Up | Key::Down | Key::Home, None) | (Key::Home, _) => 0,
        (Key::End, _) => last,
        _ => return None,
    };
    (Some(to) != at).then_some(to)
}

/// What a click on row `i` does to a list's selection `selected` (a flag for each row): alone it selects only
/// `i`; with Ctrl (or Command) held it turns `i` over; with Shift it selects from `anchor` (the row last clicked
/// without Shift) to `i`, and only those. Returns whether the selection changed.
pub fn select_click(selected: &mut [bool], anchor: &mut Option<usize>, i: usize, mods: Modifiers) -> bool {
    let (ctrl, shift) = (mods.ctrl || mods.meta, mods.shift);
    if i >= selected.len() {
        return false;
    }
    let before_ctrl = selected[i];
    if ctrl && !shift {
        selected[i] = !before_ctrl;
        *anchor = Some(i);
        return true;
    }
    let from = if shift {
        anchor.unwrap_or(i).min(selected.len() - 1)
    } else {
        i
    };
    let (lo, hi) = (from.min(i), from.max(i));
    if !shift {
        *anchor = Some(i);
    }
    let mut changed = false;
    for (j, s) in selected.iter_mut().enumerate() {
        let want = (lo..=hi).contains(&j) || (ctrl && *s);
        changed |= *s != want;
        *s = want;
    }
    changed
}

/// The narrowest a table's column drags to, in pixels.
pub const MIN_COLUMN: f32 = 24.0;

/// A table's column: its heading, its width in pixels, and whether a click on its heading sorts by it.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub name: String,
    pub width: f32,
    pub sortable: bool,
}

impl Column {
    /// A sortable column `width` pixels wide.
    pub fn new(name: impl Into<String>, width: f32) -> Column {
        Column {
            name: name.into(),
            width,
            sortable: true,
        }
    }

    /// This column, not sorted by a click on its heading.
    pub fn unsorted(self) -> Column {
        Column {
            sortable: false,
            ..self
        }
    }
}

/// How a table's rows are sorted: by which column, and which way. A click on a sortable column's heading sorts
/// by it, rising, and a second click turns it the other way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sort {
    /// The column sorted by, or none (the rows in their own order).
    pub column: Option<usize>,
    pub descending: bool,
}

impl Sort {
    /// The sort after a click on `column`'s heading.
    pub fn clicked(self, column: usize) -> Sort {
        if self.column == Some(column) {
            Sort {
                descending: !self.descending,
                ..self
            }
        } else {
            Sort {
                column: Some(column),
                descending: false,
            }
        }
    }

    /// `ord`, the order of two rows by the sorted column, turned for a descending sort.
    pub fn order(self, ord: Ordering) -> Ordering {
        if self.descending { ord.reverse() } else { ord }
    }

    /// The class on a column's heading: `asc` or `desc` for the column sorted by, and none for the rest.
    pub fn class(self, column: usize) -> Option<&'static str> {
        (self.column == Some(column)).then_some(if self.descending { "desc" } else { "asc" })
    }
}

/// A column's width once its edge is dragged `dx` pixels from where it was when the drag began, `start` wide.
pub fn column_width(start: f32, dx: f32) -> f32 {
    (start + dx).max(MIN_COLUMN).round()
}

/// Writes the custom properties a table's cells take their widths from to `buf`: `--ru-c0` for the first
/// column and on, and `--ru-cols` for all of them together.
pub fn write_column_widths(columns: &[Column], buf: &mut String) {
    let mut total = 0.0;
    for (i, c) in columns.iter().enumerate() {
        let w = c.width.max(MIN_COLUMN).round();
        total += w;
        _ = write!(buf, "--ru-c{i}: {w}px; ");
    }
    _ = write!(buf, "--ru-cols: {total}px");
}

/// Writes the style of the cells in column `i` to `buf`: the width its custom property gives.
pub fn write_cell_style(i: usize, buf: &mut String) {
    _ = write!(buf, "width: var(--ru-c{i})");
}

#[cfg(test)]
mod tests;
