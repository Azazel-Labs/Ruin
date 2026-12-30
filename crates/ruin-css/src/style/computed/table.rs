//! CSS Tables' properties, in one group made only for styles that set one: whether a table's cells share their borders
//! (`border-collapse`) or sit apart (`border-spacing`), where its caption goes (`caption-side`) and whether empty
//! cells are drawn (`empty-cells`), all inherited; and `table-layout` and the borders that are `hidden`, which aren't.

use std::sync::{Arc, LazyLock};

use super::{ComputedStyle, ContentVisibility, Display, Float, Overflow};

/// The table properties, together.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableStyle {
    /// `border-collapse: collapse`: cells share the borders between them.
    pub collapse: bool,
    /// `border-spacing`: the room between cells, across and down, in pixels.
    pub spacing: [f32; 2],
    pub caption_side: CaptionSide,
    /// `empty-cells: hide`: a cell with nothing in it draws no background or border.
    pub hide_empty: bool,
    /// `table-layout: fixed`: a table with a width sizes its columns by its first row alone. Not inherited.
    pub fixed: bool,
    /// The sides whose `border-style` is `hidden`, a bit for each (top first). They draw nothing, as `none` does, and
    /// where cells share borders, neither does anything else there. Not inherited.
    pub hidden_borders: u8,
}

/// `caption-side`: which side of its table a caption goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CaptionSide {
    #[default]
    Top,
    Bottom,
}

impl ComputedStyle {
    /// The table properties.
    pub fn table(&self) -> &TableStyle {
        static INITIAL: LazyLock<TableStyle> = LazyLock::new(TableStyle::default);
        self.table_style.as_deref().unwrap_or(&INITIAL)
    }

    /// Changes them, dropping the group when all are initial again.
    pub(crate) fn set_table(&mut self, change: impl FnOnce(&mut TableStyle)) {
        let mut t = self.table().clone();
        change(&mut t);
        if self.table() != &t {
            self.table_style = (t != TableStyle::default()).then(|| Arc::new(t));
        }
    }

    /// Puts back what doesn't apply to a table or a part of one: size containment on any of them but a caption
    /// (css-contain), and on rows, columns and groups of them the rest of `contain`, and `overflow` (CSS 2.2, 11.1.1).
    pub(crate) fn leave_out_of_tables(&mut self) {
        let table = self.display.inner() == Display::Table;
        let part = self.display.is_table_part() && self.float == Float::None && !self.position.out_of_flow();
        if !(table || part) || self.display == Display::TableCaption {
            return;
        }
        // What's in one is laid out, too: leaving it out takes size containment (css-contain-2).
        if self.content_visibility() != ContentVisibility::Visible {
            self.set_skipping(|k| k.content = ContentVisibility::Visible);
        }
        self.contain.inline_size = false;
        self.contain.block_size = false;
        if part && self.display != Display::TableCell {
            self.contain.layout = false;
            self.contain.paint = false;
            self.overflow_x = Overflow::Visible;
            self.overflow_y = Overflow::Visible;
        }
    }

    /// Whether the border on `side` was declared `hidden`.
    pub(crate) fn set_border_hidden(&mut self, side: usize, hidden: bool) {
        if hidden || self.table_style.is_some() {
            self.set_table(|t| t.hidden_borders = (t.hidden_borders & !(1 << side)) | (u8::from(hidden) << side));
        }
    }
}

/// What a child has of its parent's table properties: those that are inherited.
pub(super) fn inherited(parent: &Option<Arc<TableStyle>>) -> Option<Arc<TableStyle>> {
    let t = parent.as_ref()?;
    if !t.fixed && t.hidden_borders == 0 {
        return Some(t.clone());
    }
    let t = TableStyle {
        fixed: false,
        hidden_borders: 0,
        ..(**t).clone()
    };
    (t != TableStyle::default()).then(|| Arc::new(t))
}
