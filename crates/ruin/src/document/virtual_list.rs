//! Lists too long to keep a row for every item: a screenful of rows, reused as the list scrolls.

use crate::{Change, SetError};
use std::fmt::Write as _;

use crate::dom::NodeKind;

use crate::document::{Document, NodeId};

/// One of the rows a [`VirtualList`] keeps: an element made from the template, and its text nodes.
#[derive(Clone, Debug)]
pub struct Row {
    pub node: NodeId,
    /// Its text nodes that aren't only whitespace, in document order: the same in every row, as in the
    /// template.
    pub texts: Vec<NodeId>,
}

/// Why a [`VirtualList`] couldn't be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VirtualListError {
    /// The document has no live frame to measure from: call [`Document::update`] first.
    NoFrame,
    /// The element isn't a scroll container (`overflow: scroll` or `auto`) in the live frame.
    NotScrolling,
    /// The scroll container has no element child to make rows from, or more than one.
    NoTemplate,
    /// The template isn't laid out, or is no taller than nothing.
    EmptyTemplate,
}

impl std::fmt::Display for VirtualListError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            VirtualListError::NoFrame => "the document has no live frame yet: update it first",
            VirtualListError::NotScrolling => "the element isn't a scroll container",
            VirtualListError::NoTemplate => "the scroll container needs exactly one element child, the row template",
            VirtualListError::EmptyTemplate => "the row template isn't laid out, or has no height",
        })
    }
}

impl std::error::Error for VirtualListError {}

/// A list of any number of items in a scroll container, with only as many rows as fit in view, and one more.
/// Each row is a copy of the container's one element child, the template, placed with a transform at its item's
/// position. As the list scrolls, a row that leaves the view is moved to the other end and shows the item that
/// came into view, so a scroll that crosses a row rewrites one row, however long the list is.
///
/// Every row is as tall as the template's border box: give rows their spacing with padding, not margins. The
/// template's own inline style is kept; the list adds `position`, the insets, `box-sizing`, `height` and, for a
/// row with no item, `visibility` to it, and places it with [`Document::set_translate`], so moving a row
/// restyles nothing. The rows move into one more child of the
/// container, a block as wide as it and as tall as the whole list, which gives it its scroll range and is the
/// rows' containing block. A row of a set height is laid out on its own when what it shows changes, however
/// much else the page holds.
///
/// Call [`VirtualList::sync`] before each [`Document::update`]: it binds the rows that show a new item, through
/// a callback that fills them in (most often with [`Document::set_text`] on [`Row::texts`]).
#[derive(Debug)]
pub struct VirtualList {
    scroller: NodeId,
    spacer: NodeId,
    /// The template's own `style` attribute.
    template_style: String,
    rows: Vec<Row>,
    /// The item each row shows, parallel to `rows`; `None` when it shows none (hidden), and `Some(usize::MAX)`
    /// before it's first placed.
    shows: Vec<Option<usize>>,
    /// Rows to bind again even if they show the same item.
    stale: Vec<bool>,
    count: usize,
    /// How many items the spacer was last sized for.
    sized: usize,
    /// Which row shows item `i`: row `(i + base) % rows`. Items inserted or removed before the view turn it, so
    /// the rows in view keep the items they show.
    base: usize,
    row_height: f32,
    /// How many rows down to scroll once the list is laid out at its new row height.
    top: Option<f32>,
    /// A row's `style` attribute, written again for each row placed.
    style: String,
}

/// What a row shows once its item is removed: no item, though the row stays visible until it's bound again.
const GONE: usize = usize::MAX - 1;

impl VirtualList {
    /// Makes a list of `count` items in scroll container `scroller`, measuring its one element child, the row
    /// template, in the live frame. The rows are bound at the first [`VirtualList::sync`]; the next update runs
    /// the whole pipeline, since the list adds nodes.
    pub fn new(doc: &mut Document, scroller: NodeId, count: usize) -> Result<VirtualList, VirtualListError> {
        let frame = doc.current().ok_or(VirtualListError::NoFrame)?;
        doc.scroll_range(scroller).ok_or(VirtualListError::NotScrolling)?;
        let tree = doc.tree();
        let mut elements = tree.children(scroller).filter(|&n| tree.element(n).is_some());
        let template = match (elements.next(), elements.next()) {
            (Some(t), None) => t,
            _ => return Err(VirtualListError::NoTemplate),
        };
        let row_height = frame
            .layout
            .box_of(template)
            .map(|b| b.rect.h)
            .filter(|&h| h > 0.0)
            .ok_or(VirtualListError::EmptyTemplate)?;
        let template_style = doc.attr(template, "style").unwrap_or("").trim().to_owned();
        let texts = texts_of(doc, template);
        let spacer = doc.append_element(scroller, "div");
        doc.tree.detach(template);
        doc.tree.append(spacer, template);
        let mut list = VirtualList {
            scroller,
            spacer,
            template_style,
            rows: vec![Row { node: template, texts }],
            shows: vec![Some(usize::MAX)],
            stale: vec![false],
            count,
            sized: count,
            base: 0,
            row_height,
            top: None,
            style: String::new(),
        };
        list.size_spacer(doc);
        list.grow(doc);
        Ok(list)
    }

    /// How many items the list has.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The height of every row.
    pub fn row_height(&self) -> f32 {
        self.row_height
    }

    /// Changes the height of every row, as when the window turns narrow and a style sheet gives the rows two lines.
    /// The rows keep the items they show, and the item at the top of the view stays there.
    pub fn set_row_height(&mut self, doc: &mut Document, height: f32) -> Change {
        if !height.is_finite() || height <= 0.0 {
            return Change::Failed(SetError::Invalid);
        }
        if height == self.row_height {
            return Change::Unchanged;
        }
        let (x, y) = doc.scroll_offset(self.scroller);
        let top = self.top.unwrap_or(y / self.row_height);
        self.row_height = height;
        self.size_spacer(doc);
        for r in 0..self.rows.len() {
            if let Some(i) = self.shows[r].filter(|&i| i < self.count) {
                doc.set_translate(self.rows[r].node, Some((0.0, i as f32 * height)));
                self.style_row(doc, r, true);
            }
        }
        // The list can't scroll past its old end till it's laid out again: `sync` finishes the job.
        doc.scroll_to(self.scroller, (x, top * height));
        self.top = Some(top);
        Change::Changed
    }

    /// The scroll container.
    pub fn scroller(&self) -> NodeId {
        self.scroller
    }

    /// The rows it keeps, in no particular order.
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Changes how many items the list has. Rows past the new end are hidden at the next sync; rows that still
    /// show an item keep it (see [`VirtualList::refresh`] for items whose data changed).
    pub fn set_count(&mut self, doc: &mut Document, count: usize) -> Change {
        let change = Change::set(&mut self.count, count);
        if count != self.sized {
            self.size_spacer(doc);
        }
        change
    }

    /// Inserts `n` items before item `at` (or at the end, past it): the rows showing items from `at` on keep them,
    /// moved down, and items inserted above the view move the view's rows with them, so the next sync binds only
    /// the rows that show an item they didn't. A feed that takes a new item at the top rebinds one row.
    pub fn insert(&mut self, doc: &mut Document, at: usize, n: usize) {
        let at = at.min(self.count);
        if n == 0 {
            return;
        }
        let first = self.first(doc);
        for r in 0..self.rows.len() {
            if let Some(i) = self.shows[r].filter(|&i| i >= at && i < self.count) {
                self.place(doc, r, Some(i + n));
            }
        }
        self.count += n;
        if at <= first {
            let rows = self.rows.len();
            self.base = (self.base + rows - n % rows) % rows;
        }
    }

    /// Removes `n` items from item `at` on (as many as there are): the rows showing items past them keep them,
    /// moved up, and items removed above the view move the view's rows with them, as [`VirtualList::insert`]
    /// does.
    pub fn remove(&mut self, doc: &mut Document, at: usize, n: usize) {
        let end = at.saturating_add(n).min(self.count);
        if at >= end {
            return;
        }
        let gone = end - at;
        let first = self.first(doc);
        for r in 0..self.rows.len() {
            match self.shows[r] {
                Some(i) if i >= at && i < end => self.shows[r] = Some(GONE),
                Some(i) if i >= end && i < self.count => self.place(doc, r, Some(i - gone)),
                _ => {}
            }
        }
        self.count -= gone;
        if end <= first {
            self.base = (self.base + gone) % self.rows.len();
        }
    }

    /// The first item in view, as the next sync places it.
    fn first(&self, doc: &Document) -> usize {
        self.first_for(doc, self.rows.len())
    }

    fn first_for(&self, doc: &Document, rows: usize) -> usize {
        let offset = doc.scroll_offset(self.scroller).1.max(0.0);
        ((offset / self.row_height) as usize).min(self.count.saturating_sub(rows))
    }

    /// The range to fetch for the current scroll offset, including the extra row and any rows kept
    /// from a taller view. Pass it to [`crate::pages::Pages::request`] before [`Self::sync`].
    /// Check again after layout when the row height or scroll limits change.
    pub fn window(&self, doc: &Document) -> std::ops::Range<usize> {
        let rows = self.rows.len().max(self.needed(doc)).min(self.count);
        let start = self.first_for(doc, rows);
        start..start + rows
    }

    /// Binds every row again at the next sync: the items' data changed.
    pub fn refresh(&mut self) {
        self.stale.fill(true);
    }

    /// Binds the row showing `item` again at the next sync, if one does.
    pub fn refresh_item(&mut self, item: usize) {
        if let Some(r) = self.shows.iter().position(|&s| s == Some(item)) {
            self.stale[r] = true;
        }
    }

    /// The row showing `item`, if one does.
    pub fn row_of(&self, item: usize) -> Option<&Row> {
        let r = self.shows.iter().position(|&s| s == Some(item))?;
        Some(&self.rows[r])
    }

    /// The item shown by the row that holds `node` (or is it): what a hit test in the list landed on.
    pub fn item_at(&self, doc: &Document, node: NodeId) -> Option<usize> {
        let tree = doc.tree();
        tree.get(node)?;
        std::iter::once(node)
            .chain(tree.ancestors(node))
            .take_while(|&n| n != self.scroller)
            .find_map(|n| self.rows.iter().position(|r| r.node == n))
            .and_then(|r| self.shows[r])
            .filter(|&i| i < self.count)
    }

    /// Scrolls so that `item` is at the top of the view, as far as the list can scroll.
    pub fn scroll_to_item(&self, doc: &mut Document, item: usize) -> Change {
        let x = doc.scroll_offset(self.scroller).0;
        doc.scroll_to(self.scroller, (x, item.min(self.count) as f32 * self.row_height))
    }

    /// Places the rows for the scroll container's offset, adding rows when its view grew taller, and calls
    /// `bind` for each row that shows a different item (or one refreshed). Returns whether any row changed.
    pub fn sync(&mut self, doc: &mut Document, mut bind: impl FnMut(&mut Document, &Row, usize)) -> bool {
        if self.sized != self.count {
            self.size_spacer(doc);
        }
        if let Some(top) = self.top
            && let Some(frame) = doc.current()
            && let Some(b) = frame.layout.box_of(self.spacer)
            && (b.rect.h - self.count as f32 * self.row_height).abs() < 1.0
        {
            self.top = None;
            let x = doc.scroll_offset(self.scroller).0;
            doc.scroll_to(self.scroller, (x, top * self.row_height));
        }
        self.grow(doc);
        let n = self.rows.len();
        let first = self.first(doc);
        let mut changed = false;
        for r in 0..n {
            // Row `r` shows the item in view that's `r - base` modulo the number of rows, so a row that scrolls
            // out of view at one end comes back at the other, and the rest stay put.
            let slot = (r + n - self.base % n) % n;
            let item = first + (slot + n - first % n) % n;
            let shows = (item < self.count).then_some(item);
            if self.shows[r] != shows {
                self.place(doc, r, shows);
                changed = true;
            } else if !self.stale[r] {
                continue;
            }
            self.stale[r] = false;
            if let Some(item) = shows {
                bind(doc, &self.rows[r], item);
                changed = true;
            }
        }
        changed
    }

    fn needed(&self, doc: &Document) -> usize {
        let Some(view) = doc
            .current()
            .and_then(|f| f.layout.box_of(self.scroller))
            .map(|b| b.padding_box().h)
        else {
            return 0;
        };
        ((view / self.row_height).ceil() as usize)
            .saturating_add(1)
            .min(self.count)
            .max(1)
    }

    /// Adds rows until there are enough to fill the scroll container's view with one to spare, or one for
    /// every item.
    fn grow(&mut self, doc: &mut Document) {
        let want = self.needed(doc);
        let template = self.rows[0].node;
        while self.rows.len() < want {
            let node = doc.append_clone(self.spacer, template);
            let texts = texts_of(doc, node);
            self.rows.push(Row { node, texts });
            self.shows.push(Some(usize::MAX));
            self.stale.push(false);
        }
    }

    /// Moves row `r` to `item`'s place, or hides it.
    fn place(&mut self, doc: &mut Document, r: usize, item: Option<usize>) {
        let node = self.rows[r].node;
        doc.set_translate(node, Some((0.0, item.unwrap_or(0) as f32 * self.row_height)));
        // Its style changes only when it's first placed, or shown or hidden.
        let was = self.shows[r];
        self.shows[r] = item;
        if was.is_some_and(|w| w != usize::MAX) == item.is_some() {
            return;
        }
        self.style_row(doc, r, item.is_some());
    }

    /// Writes row `r`'s style: its place, its height, and whether it shows.
    fn style_row(&mut self, doc: &mut Document, r: usize, shown: bool) {
        self.style.clear();
        if !self.template_style.is_empty() {
            self.style.push_str(&self.template_style);
            if !self.template_style.ends_with(';') {
                self.style.push(';');
            }
        }
        let h = self.row_height;
        let _ = write!(
            self.style,
            "position:absolute;top:0;left:0;right:0;box-sizing:border-box;height:{h}px"
        );
        if !shown {
            self.style.push_str(";visibility:hidden");
        }
        doc.set_attr(self.rows[r].node, "style", Some(&self.style));
    }

    /// Makes the spacer, which holds the rows, as tall as every row together. Where a row is in view is the list's to
    /// say, so none is looked for in it to stay there.
    fn size_spacer(&mut self, doc: &mut Document) {
        self.style.clear();
        self.sized = self.count;
        let h = self.count as f32 * self.row_height;
        let _ = write!(
            self.style,
            "display:block;position:relative;width:100%;height:{h}px;flex-shrink:0;overflow-anchor:none"
        );
        doc.set_attr(self.spacer, "style", Some(&self.style));
    }
}

/// A row's text nodes that aren't only whitespace, in document order.
fn texts_of(doc: &Document, row: NodeId) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.descendants(row)
        .filter(|&n| matches!(&tree.node(n).kind, NodeKind::Text(t) if !t.trim().is_empty()))
        .collect()
}

#[cfg(test)]
mod tests;
