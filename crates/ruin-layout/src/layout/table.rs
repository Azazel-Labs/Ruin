//! The box tree's side of tables: the anonymous cells and tables CSS puts around what needs them, and what a layout's
//! result says of tables to what draws them.

use super::boxes::TableBox;
use super::*;
use crate::style::computed::BorderStyle;

/// What drawing a table's box, or one of its parts', goes by besides its style and size.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub enum TableMark {
    /// A table: how much of its box its captions take at each side (top first) of what its background and border are
    /// drawn around, and whether its cells share borders, with those it draws for them all.
    Table {
        captions: [f32; 4],
        collapsed: bool,
        lines: Option<TableLines>,
    },
    /// A row, a column or a group of either: where its cells are, from its box's top left, which is all its background
    /// is drawn behind. `None` when they fill it.
    Part { cells: Option<Arc<[Rect]>> },
    /// A cell that doesn't draw its background and border as other boxes do: none at all (`empty-cells: hide`) unless
    /// `drawn`, and no border of its own unless `bordered`. One that covers a collapsed row or column too is `clipped`:
    /// what's in it stops at its edges, as part of its room is gone.
    Cell { drawn: bool, bordered: bool, clipped: bool },
    /// A cell that isn't there: its column is collapsed.
    Unseen,
    /// Not of a table: the box of the blocks in an inline element, which the element draws nothing around (see
    /// `Builder::split`), and whether a clamp cut it, so that it isn't there.
    Split { cut: bool },
}

/// The borders a table whose cells share them draws, in the order they're drawn.
#[doc(hidden)]
#[derive(Clone, Debug, PartialEq)]
pub struct TableLines(pub Arc<[TableLine]>);

/// A stretch of one border between cells.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TableLine {
    /// Where it is, from the table's border box's top left.
    pub rect: Rect,
    /// The element whose border it is, and which side of it: its color is that side's.
    pub owner: NodeId,
    pub side: u8,
    pub style: BorderStyle,
    /// Whether it goes down, between columns, and not across.
    pub down: bool,
}

impl TableMark {
    /// The mark of a box `size` big in the frame `frame` its table's rows are laid out in, on the page.
    pub(crate) fn on_page(&self, frame: Frame, size: crate::flow::Size<f32>) -> TableMark {
        if frame == Frame::Page {
            return self.clone();
        }
        let turn = |r: &Rect| {
            let at = crate::flow::Point { x: r.x, y: r.y };
            let own = crate::flow::Size {
                width: r.w,
                height: r.h,
            };
            let (at, turned) = frame.place(at, own, size);
            Rect::new(at.x, at.y, turned.width, turned.height)
        };
        match self {
            TableMark::Table {
                captions: [top, right, bottom, left],
                collapsed,
                lines,
            } => {
                let page = frame.sides_out(crate::flow::Rect {
                    top: *top,
                    right: *right,
                    bottom: *bottom,
                    left: *left,
                });
                TableMark::Table {
                    captions: [page.top, page.right, page.bottom, page.left],
                    collapsed: *collapsed,
                    lines: lines.as_ref().map(|l| {
                        let turned = l.0.iter().map(|l| TableLine {
                            rect: turn(&l.rect),
                            down: !l.down,
                            ..*l
                        });
                        TableLines(turned.collect())
                    }),
                }
            }
            TableMark::Part { cells: Some(cells) } => TableMark::Part {
                cells: Some(cells.iter().map(turn).collect()),
            },
            mark => mark.clone(),
        }
    }
}

impl LayoutResult {
    /// What drawing box `b` goes by if it's a table or part of one.
    #[doc(hidden)]
    #[inline]
    pub fn table_mark(&self, b: usize) -> Option<&TableMark> {
        if self.tables.is_empty() {
            return None;
        }
        let at = self.tables.binary_search_by_key(&b, |(at, _)| *at as usize).ok()?;
        Some(&self.tables[at].1)
    }

    pub(crate) fn table_mark_mut(&mut self, b: usize) -> Option<&mut TableMark> {
        if self.tables.is_empty() {
            return None;
        }
        let at = self.tables.binary_search_by_key(&b, |(at, _)| *at as usize).ok()?;
        Some(&mut self.tables[at].1)
    }

    /// Whether box `i` is drawn as a part of its table as box `j` in `new` is.
    #[doc(hidden)]
    pub fn same_table_mark(&self, i: usize, new: &LayoutResult, j: usize) -> bool {
        (self.tables.is_empty() && new.tables.is_empty()) || self.table_mark(i) == new.table_mark(j)
    }

    /// Whether the page has a table.
    #[doc(hidden)]
    #[inline]
    pub fn has_tables(&self) -> bool {
        !self.tables.is_empty()
    }
}

impl Part {
    /// Whether it holds other parts and nothing else: what isn't one goes in an anonymous cell.
    pub(crate) fn holds_parts(self) -> bool {
        !matches!(self, Part::Caption | Part::Cell)
    }

    /// Whether `writing-mode` doesn't apply to it: a row, a column or a group of either.
    pub(crate) fn goes_as_its_table(self) -> bool {
        !matches!(self, Part::Table | Part::Caption | Part::Cell)
    }

    /// Whether `inner` may be right in it.
    fn takes(self, inner: Part) -> bool {
        match self {
            Part::Table => inner != Part::Table,
            Part::HeaderGroup | Part::RowGroup | Part::FooterGroup => matches!(inner, Part::Row | Part::Cell),
            Part::Row => inner == Part::Cell,
            Part::ColumnGroup => inner == Part::Column,
            Part::Column | Part::Caption | Part::Cell => false,
        }
    }
}

impl Boxes {
    /// Whether `kids` can be box `n`'s children as they are, and those it has are: none needs an anonymous cell or table
    /// around it, or is one.
    pub(crate) fn proper_kids(&self, n: crate::flow::NodeId, kids: &[crate::flow::NodeId]) -> bool {
        let part = self.part(n).filter(|p| p.holds_parts());
        !self.kids_of(n).iter().any(|&k| matches!(self.kind(k), Kind::Anon))
            && kids.iter().all(|&k| match (part, self.part(k)) {
                _ if self.out_of_flow(k) => true,
                (Some(p), Some(inner)) => p.takes(inner),
                (Some(_), None) => false,
                (None, inner) => inner.is_none_or(|i| i == Part::Table),
            })
    }

    /// Takes in element `node`'s new style, whose `ruin::flow` style is `ts`, if its box `n` is part of a table.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn restyle_table(
        &mut self,
        tree: &Tree,
        names: SpanNames,
        node: NodeId,
        n: crate::flow::NodeId,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        ts: &mut crate::flow::Style,
    ) {
        if let Some(part) = self.part(n) {
            let t = TableBox::of(tree, names, node, part, style, ctx);
            t.fit(ts);
            self.set_table(n, Some(t));
            // Laid out without being asked, a row is its table's to lay out again.
            self.mark_dirty(n);
        }
        self.restyle_anonymous(n, style);
    }

    /// Gives the anonymous cells and tables in box `n` what they inherit from `style`, its element's.
    fn restyle_anonymous(&mut self, n: crate::flow::NodeId, style: &ComputedStyle) {
        // Those in its text are an inline element's in it.
        if matches!(self.kind(n), Kind::TextBox(..)) {
            return;
        }
        for i in 0..self.kids_of(n).len() {
            let k = self.kids_of(n)[i];
            if matches!(self.kind(k), Kind::Anon)
                && let Some(part) = self.part(k)
            {
                self.set_table(k, Some(TableBox::anonymous(part, style)));
                self.set_style(k, anonymous_style(part, style));
                self.restyle_anonymous(k, style);
            }
        }
    }

    /// Whether box `n` has an anonymous cell or table right in it.
    pub(crate) fn holds_anonymous(&self, n: crate::flow::NodeId) -> bool {
        !self.tables_empty() && self.kids_of(n).iter().any(|&k| matches!(self.kind(k), Kind::Anon))
    }
}

/// The `ruin::flow` style of an anonymous `part` of a table in an element styled `style`.
fn anonymous_style(part: Part, style: &ComputedStyle) -> crate::flow::Style {
    crate::flow::Style {
        display: crate::flow::Display::FlowRoot,
        direction: match style.used_direction() {
            TextDirection::Ltr => crate::flow::Direction::Ltr,
            TextDirection::Rtl => crate::flow::Direction::Rtl,
        },
        item: match part {
            Part::Table => crate::flow::ItemKind::Table,
            _ => crate::flow::ItemKind::Plain,
        },
        ..crate::flow::Style::DEFAULT
    }
}

impl Builder<'_> {
    /// Takes what doesn't apply to a `part` of a table out of its `ruin::flow` style.
    pub(crate) fn fit_part(
        &self,
        node: NodeId,
        part: Option<Part>,
        style: &ComputedStyle,
        ctx: &LengthCtx,
        ts: &mut crate::flow::Style,
    ) {
        if let Some(part) = part {
            TableBox::of(self.tree, self.replaced.spans, node, part, style, ctx).fit(ts);
        }
    }

    /// Notes that element `node`'s box `n` is a `part` of a table, if it is.
    pub(crate) fn set_part(
        &mut self,
        n: crate::flow::NodeId,
        node: NodeId,
        part: Option<Part>,
        style: &ComputedStyle,
        ctx: &LengthCtx,
    ) {
        if let Some(part) = part {
            let t = TableBox::of(self.tree, self.replaced.spans, node, part, style, ctx);
            self.built.boxes.set_table(n, Some(t));
        }
    }

    /// Whether the nodes from `run`'s first to its last are white space alone.
    pub(crate) fn only_space(&self, run: &Run) -> bool {
        let mut next = Some(run.start());
        while let Some(step) = next {
            next = self.step(run, step);
            let (At::Whole, n) = step else { continue };
            match &self.tree.node(n).kind {
                NodeKind::Text(t) if t.chars().all(|c| c.is_ascii_whitespace()) => {}
                NodeKind::Element(_) if self.styles.get(n).is_none_or(|s| s.display == Display::None) => {}
                _ => return false,
            }
        }
        true
    }

    /// Puts anonymous cells and tables around those of the children just built (from `base` on) of an element styled
    /// `style`, which is a `part` of a table or none, that need them (CSS 2.2, 17.2.1): each run of what isn't a part in
    /// one that holds parts gets a cell, and each run of parts outside where they go a table.
    pub(crate) fn table_kids(&mut self, style: &ComputedStyle, part: Option<Part>, base: usize) {
        let holder = part.filter(|p| p.holds_parts());
        let boxes = &self.built.boxes;
        let stray = |k: crate::flow::NodeId| boxes.part(k).is_some_and(|p| p != Part::Table);
        if holder.is_none() && !self.kids[base..].iter().any(|&k| stray(k)) {
            return;
        }
        let kids = self.kids.split_off(base);
        // A column group's children are its columns.
        if holder == Some(Part::ColumnGroup) {
            let boxes = &self.built.boxes;
            self.kids
                .extend(kids.into_iter().filter(|&k| boxes.part(k) == Some(Part::Column)));
            return;
        }
        let kids = match holder {
            Some(p) => {
                let takes = |b: &Self, k| b.built.boxes.part(k).is_some_and(|inner| p.takes(inner));
                self.around(kids, &|b, k| !takes(b, k), &|b, run| {
                    let inside = b.strays(style, run);
                    b.anonymous_part(style, Part::Cell, &inside)
                })
            }
            None => self.strays(style, kids),
        };
        self.kids.extend(kids);
    }

    /// Whether `node` is part of a table and not one, in flow: outside a table, there's an anonymous one around it.
    pub(crate) fn stray_part(&self, node: NodeId) -> bool {
        self.styles
            .get(node)
            .is_some_and(|s| s.display.is_table_part() && s.float == Float::None && !s.position.out_of_flow())
            && self
                .replaced
                .table_part(self.tree, self.styles, node)
                .is_some_and(|p| p != Part::Table)
    }

    /// The last of the parts in the anonymous table that `first`, in an inline element, is in: with nothing but white
    /// space between them.
    pub(crate) fn strays_after(&self, first: NodeId) -> NodeId {
        let (mut last, mut next) = (first, self.styles.next_laid(self.tree, first));
        while let Some(n) = next {
            if self.stray_part(n) {
                last = n;
            } else if !self.only_space(&Run::of(n)) {
                break;
            }
            next = self.styles.next_laid(self.tree, n);
        }
        last
    }

    /// The anonymous table around `first`, in an inline element, and the parts after it.
    pub(crate) fn inline_table(&mut self, first: NodeId) -> Option<crate::flow::NodeId> {
        let last = self.strays_after(first);
        self.tree.get(first)?;
        let style = self.styles.get(self.styles.box_parent(self.tree, first)?)?;
        let base = self.kids.len();
        let mut next = Some(first);
        while let Some(n) = next {
            if self.stray_part(n) {
                let k = self.element(n);
                self.kids.extend(k);
            }
            next = (n != last).then(|| self.styles.next_laid(self.tree, n)).flatten();
        }
        let kids = self.kids.split_off(base);
        Some(self.anonymous_part(style, Part::Table, &kids))
    }

    /// `kids` of a box that isn't part of a table, with tables around the parts among them.
    fn strays(&mut self, style: &ComputedStyle, kids: Vec<crate::flow::NodeId>) -> Vec<crate::flow::NodeId> {
        let stray = |b: &Self, k| b.built.boxes.part(k).is_some_and(|p| p != Part::Table);
        self.around(kids, &stray, &|b, run| b.anonymous_part(style, Part::Table, &run))
    }

    /// `kids` with `wrap` put around each run of those that `needs` picks. Boxes out of flow go in with what's on both
    /// sides of them, and make no run by themselves.
    #[allow(clippy::type_complexity)]
    fn around(
        &mut self,
        kids: Vec<crate::flow::NodeId>,
        needs: &dyn Fn(&Self, crate::flow::NodeId) -> bool,
        wrap: &dyn Fn(&mut Self, Vec<crate::flow::NodeId>) -> crate::flow::NodeId,
    ) -> Vec<crate::flow::NodeId> {
        let mut out = Vec::with_capacity(kids.len());
        let mut run = Vec::new();
        // How much of the run goes up to the last box in flow.
        let mut held = 0;
        let end = |b: &mut Self, run: &mut Vec<crate::flow::NodeId>, held: &mut usize, out: &mut Vec<_>| {
            let after = run.split_off(*held);
            if !run.is_empty() {
                let n = wrap(b, std::mem::take(run));
                out.push(n);
            }
            out.extend(after);
            *held = 0;
        };
        for k in kids {
            if self.built.boxes.out_of_flow(k) {
                // One before a run stays before it.
                if held == 0 { &mut out } else { &mut run }.push(k);
            } else if needs(self, k) {
                run.push(k);
                held = run.len();
            } else {
                end(self, &mut run, &mut held, &mut out);
                out.push(k);
            }
        }
        end(self, &mut run, &mut held, &mut out);
        out
    }

    /// An anonymous cell or table around `kids`, in an element styled `style`.
    fn anonymous_part(
        &mut self,
        style: &ComputedStyle,
        part: Part,
        kids: &[crate::flow::NodeId],
    ) -> crate::flow::NodeId {
        let n = self.built.boxes.node(anonymous_style(part, style), Kind::Anon, kids);
        self.built.boxes.set_table(n, Some(TableBox::anonymous(part, style)));
        n
    }
}
