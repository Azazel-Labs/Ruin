//! Tables (`display: table` and its parts), laid out by CSS Tables 3 and, where it leaves a choice, as browsers do.
//!
//! A table's box holds its captions, column boxes, row groups, rows and cells as its document does: a row group is its
//! table's child, a cell its row's. The table alone is laid out here, down to its cells, which are laid out inside as
//! any block that holds a formatting context of its own; it places the row groups, rows and columns itself, and
//! `ruin::flow` never sees them as anything but boxes that have a layout. Its box is the wrapper CSS has around a table
//! and its captions: what's over and under the rows in it is in its [`TableMark`], for what draws it.
//!
//! What's in a table and has no place there gets an anonymous cell ([`Kind::Anon`]), and rows and cells outside a table
//! an anonymous table: the builder makes them. Cells right in a row group or a table make a row without a box, and
//! rows right in a table a row group without one.
//!
//! - [`grid`]: which cell is in which row and column.
//! - [`columns`]: how wide the columns are.
//! - [`rows`]: how tall the rows are.
//! - [`collapse`]: borders shared between cells.

mod collapse;
mod columns;
mod grid;
mod rows;

pub(crate) use collapse::{Collapsed, Edge};
use grid::{Cell, Grid};
use ruin_css::sort::Sort as _;

use crate::dom::{Atom, Tree};
use crate::flow::{Line, MaybeMath, MaybeResolve, OofCandidates, RequestedAxis, ResolveOrZero, SizingMode};
use crate::layout::{Rect, TableMark};
use crate::style::computed::{CaptionSide, ComputedStyle, Display, Float, VerticalAlign, Visibility};

use super::inline::LaidCell;
use super::view::{Measure, View};
use super::*;

/// What a box is in a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Table,
    Caption,
    ColumnGroup,
    Column,
    HeaderGroup,
    RowGroup,
    FooterGroup,
    Row,
    Cell,
}

/// Where a cell's content goes in it when its row is taller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CellAlign {
    #[default]
    Baseline,
    Top,
    Middle,
    Bottom,
}

/// A table's box, or one of its parts': what its layout reads besides its `ruin::flow` style.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TableBox {
    pub(crate) part: Part,
    /// The columns a cell or a column covers, and the rows a cell does (0 for all its row group has left).
    pub(crate) across: u32,
    pub(crate) down: u32,
    pub(crate) align: CellAlign,
    /// `visibility: collapse`, on a row, a column or a group of either.
    pub(crate) gone: bool,
    /// Its borders as declared, from the top around: what collapsed ones are worked out from.
    pub(crate) edges: [Edge; 4],
    /// A table's `border-collapse: collapse`, `border-spacing` across and down, and `table-layout: fixed`.
    pub(crate) collapse: bool,
    pub(crate) spacing: [f32; 2],
    pub(crate) fixed: bool,
    /// A caption's `caption-side: bottom`.
    pub(crate) under: bool,
    /// A cell's `empty-cells: hide`.
    pub(crate) hide_empty: bool,
}

/// The most columns a cell or a column covers, and rows, as HTML has it.
const MOST_ACROSS: u32 = 1000;
const MOST_DOWN: u32 = 65534;

/// The names of the attributes that make a cell or a column cover others.
#[derive(Clone, Copy, Default)]
pub(crate) struct SpanNames {
    colspan: Option<Atom>,
    rowspan: Option<Atom>,
    span: Option<Atom>,
}

impl SpanNames {
    pub(crate) fn new(atoms: &crate::dom::Atoms) -> SpanNames {
        SpanNames {
            colspan: atoms.get("colspan"),
            rowspan: atoms.get("rowspan"),
            span: atoms.get("span"),
        }
    }
}

/// What part of a table element `node`, styled `style`, is. None when what holds it lays its children out some other
/// way, or it's floated or out of flow: a block then, as CSS has it. A replaced element is never a part of one.
pub(crate) fn part_of(tree: &Tree, styles: &crate::style::Styles, node: crate::dom::NodeId) -> Option<Part> {
    let style = styles.get(node)?;
    let part = match style.display {
        Display::Table | Display::InlineTable => return Some(Part::Table),
        Display::TableCaption => Part::Caption,
        Display::TableColumnGroup => Part::ColumnGroup,
        Display::TableColumn => Part::Column,
        Display::TableHeaderGroup => Part::HeaderGroup,
        Display::TableRowGroup => Part::RowGroup,
        Display::TableFooterGroup => Part::FooterGroup,
        Display::TableRow => Part::Row,
        Display::TableCell => Part::Cell,
        _ => return None,
    };
    if style.float != Float::None || style.position.out_of_flow() {
        return None;
    }
    let holder = styles.get(styles.box_parent(tree, tree.get(node).map(|_| node)?)?)?;
    let items = matches!(
        holder.display.inner(),
        Display::Flex | Display::Grid | Display::GridLanes | Display::Layout | Display::Math | Display::Ruby
    );
    (!items).then_some(part)
}

impl TableBox {
    /// Element `node`'s, which is a `part` of a table, with its style's lengths resolved with `ctx`.
    pub(crate) fn of(
        tree: &Tree,
        names: SpanNames,
        node: crate::dom::NodeId,
        part: Part,
        style: &ComputedStyle,
        ctx: &LengthCtx,
    ) -> TableBox {
        let number = |name: Option<Atom>| {
            let value = &tree.element(node)?.attr(name?)?.value;
            let digits = value.trim_start().trim_start_matches('+');
            let end = digits.find(|c: char| !c.is_ascii_digit()).unwrap_or(digits.len());
            // One too long to read is over the most there may be.
            (end > 0).then(|| digits[..end].parse::<u32>().unwrap_or(u32::MAX))
        };
        let across = match part {
            Part::Cell => number(names.colspan),
            Part::Column | Part::ColumnGroup => number(names.span),
            _ => None,
        };
        let down = if part == Part::Cell {
            number(names.rowspan)
        } else {
            None
        };
        let t = style.table();
        TableBox {
            part,
            across: across.filter(|&n| n > 0).unwrap_or(1).min(MOST_ACROSS),
            down: down.unwrap_or(1).min(MOST_DOWN),
            align: match style.vertical_align {
                VerticalAlign::Top => CellAlign::Top,
                VerticalAlign::Middle => CellAlign::Middle,
                VerticalAlign::Bottom => CellAlign::Bottom,
                _ => CellAlign::Baseline,
            },
            gone: style.visibility == Visibility::Collapse && !matches!(part, Part::Table | Part::Caption | Part::Cell),
            edges: std::array::from_fn(|side| Edge {
                width: style.border_px(side, ctx),
                style: style.border_style[side],
                hidden: t.hidden_borders & (1 << side) != 0,
            }),
            collapse: t.collapse,
            spacing: if t.collapse { [0.0; 2] } else { t.spacing },
            fixed: t.fixed,
            under: t.caption_side == CaptionSide::Bottom,
            hide_empty: t.hide_empty && !t.collapse,
        }
    }

    /// An anonymous cell's or table's, in an element styled `style`, whose inherited properties it has.
    pub(crate) fn anonymous(part: Part, style: &ComputedStyle) -> TableBox {
        let t = style.table();
        TableBox {
            part,
            across: 1,
            down: 1,
            align: CellAlign::Baseline,
            gone: false,
            edges: [Edge::NONE; 4],
            // Without a box, an anonymous table can't draw the borders its cells would share: they draw their own.
            collapse: false,
            spacing: if t.collapse { [0.0; 2] } else { t.spacing },
            fixed: false,
            under: false,
            hide_empty: false,
        }
    }

    /// Takes out of `style` what doesn't apply to such a box: a table's part has no margin, a row, a column or a group
    /// of either no padding or border, and a table whose borders collapse no padding.
    pub(crate) fn fit(&self, style: &mut Style) {
        let zero = crate::flow::LengthPercentage::length(0.0);
        let none = crate::flow::Rect {
            left: zero,
            right: zero,
            top: zero,
            bottom: zero,
        };
        match self.part {
            Part::Table => {
                if self.collapse {
                    (style.padding, style.border) = (none, none);
                }
            }
            Part::Caption => {}
            Part::Cell => {
                style.margin = none.map(Into::into);
                if self.collapse {
                    style.border = none;
                }
            }
            _ => {
                style.margin = none.map(Into::into);
                (style.padding, style.border) = (none, none);
            }
        }
    }
}

impl Boxes {
    /// Sets what box `n` is in a table, or that it's no part of one.
    pub(crate) fn set_table(&mut self, n: NodeId, t: Option<TableBox>) {
        let old = match &t {
            Some(t) => self.tables.insert(n, t.clone()),
            None if self.tables.is_empty() => None,
            None => self.tables.remove(&n),
        };
        self.tables_stale |= !self.collapsed.is_empty() || [&t, &old].into_iter().flatten().any(|t| t.collapse);
        if old.is_some() && old != t {
            self.mark_dirty(n);
        }
    }

    /// Drops what the tables in box `n` were measured as, where taking `style` may change how wide those with columns
    /// in percentages can be: it goes by what they're in (see [`Boxes::in_flex_or_grid`]). Called before it's set.
    pub(super) fn regrow_tables(&mut self, n: NodeId, style: &Style) {
        if self.tables.is_empty() {
            return;
        }
        let holds = |s: &Style| {
            matches!(
                s.display,
                crate::flow::Display::Flex | crate::flow::Display::Grid | crate::flow::Display::GridLanes
            )
        };
        let px = |d: crate::flow::Dimension| d.into_raw().tag() == CompactLength::LENGTH_TAG;
        // Either side may be the width where the text runs down the page.
        let tells = |s: &Style| {
            (
                holds(s),
                px(s.size.width),
                px(s.size.height),
                s.position.is_out_of_flow(),
            )
        };
        if tells(self.style(n)) == tells(style) {
            return;
        }
        let mut boxes = self.kids_of(n).to_vec();
        while let Some(k) = boxes.pop() {
            if self.out_of_flow(k) {
                continue;
            }
            if !holds(self.style(k)) {
                boxes.extend_from_slice(self.kids_of(k));
            }
            if self.is_table(k) {
                self.mark_dirty(k);
            }
        }
    }

    /// What box `n` is in a table, if it's in one or is one.
    #[inline]
    pub(crate) fn table(&self, n: NodeId) -> Option<&TableBox> {
        if self.tables.is_empty() {
            return None;
        }
        self.tables.get(&n)
    }

    /// Whether there are no tables.
    pub(crate) fn tables_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Whether no box has a mark of its table's.
    pub(crate) fn no_table_marks(&self) -> bool {
        self.table_marks.is_empty()
    }

    pub(crate) fn part(&self, n: NodeId) -> Option<Part> {
        self.table(n).map(|t| t.part)
    }

    /// Whether box `n` is a table.
    pub(crate) fn is_table(&self, n: NodeId) -> bool {
        self.part(n) == Some(Part::Table)
    }

    /// Whether table `n` lays its cells out as it's measured, to find their baselines.
    pub(crate) fn lays_out_measured(&self, n: NodeId) -> bool {
        self.is_table(n) && self.baselines.contains_key(&n)
    }

    /// Box `n`'s mark, from its table's last layout.
    pub(crate) fn table_mark(&self, n: NodeId) -> Option<&TableMark> {
        if self.table_marks.is_empty() {
            return None;
        }
        self.table_marks.get(&n)
    }

    /// Whether box `n` isn't there to be drawn: a cell of a collapsed column, or what a clamp cut.
    pub(crate) fn unseen(&self, n: NodeId) -> bool {
        matches!(
            self.table_mark(n),
            Some(TableMark::Unseen | TableMark::Split { cut: true })
        )
    }

    /// Marks box `n`, just made, as that of the blocks in an inline element.
    pub(crate) fn mark_split(&mut self, n: NodeId) {
        self.table_marks.insert(n, TableMark::Split { cut: false });
    }

    /// Whether box `n` is that of the blocks in an inline element, which is split around them.
    #[inline]
    pub(crate) fn split(&self, n: NodeId) -> bool {
        matches!(self.table_mark(n), Some(TableMark::Split { .. }))
    }

    /// Has box `n` not there to be drawn, as a clamp cut it, or there again.
    pub(crate) fn suppress(&mut self, n: NodeId, suppressed: bool) {
        if self.unseen(n) == suppressed {
            return;
        }
        let mark = match self.split(n) {
            true => Some(TableMark::Split { cut: suppressed }),
            false => suppressed.then_some(TableMark::Unseen),
        };
        self.mark_table(n, mark);
        // A table marks itself as it's laid out.
        if !suppressed {
            self.clear_cache(index(n));
        }
    }

    /// Keeps box `n`'s mark, or that it has none. One that's new is a change, as another place is.
    fn mark_table(&mut self, n: NodeId, mark: Option<TableMark>) {
        if self.table_mark(n) == mark.as_ref() {
            return;
        }
        if self.track {
            self.changed.push(n);
        }
        match mark {
            Some(m) => {
                self.table_marks.insert(n, m);
            }
            None if self.table_marks.is_empty() => {}
            None => {
                self.table_marks.remove(&n);
            }
        }
    }

    /// Forgets what a layout moved of cell `n`'s content: it's being laid out again.
    pub(crate) fn forget_shift(&mut self, n: NodeId) {
        if !self.shifts.is_empty() {
            self.shifts.remove(&n);
        }
    }

    /// How far down its table moved cell `n`'s content, as it's aligned.
    pub(super) fn shifted_down(&self, n: NodeId) -> f32 {
        self.shifts.get(&n).map_or(0.0, |by| by * self.down_in(n).1)
    }

    /// Whether cell `n` has nothing in it.
    fn empty_cell(&self, n: NodeId) -> bool {
        matches!(self.kind(n), Kind::Element(_) | Kind::Anon) && self.kids_of(n).iter().all(|&k| self.out_of_flow(k))
    }
}

/// A size as a table's parts give it: percentages are the table's to share out, and a mix of a percentage and a length
/// counts for nothing, as in browsers.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Asked {
    Auto,
    Px(f32),
    Share(f32),
}

fn asked(d: crate::flow::Dimension) -> Asked {
    let raw = d.into_raw();
    match raw.tag() {
        CompactLength::LENGTH_TAG => Asked::Px(raw.value()),
        CompactLength::PERCENT_TAG => Asked::Share(raw.value()),
        _ => Asked::Auto,
    }
}

/// A cell as its table lays it out.
struct Placed {
    cell: Cell,
    width: f32,
    /// How tall its content makes it, with its padding and border.
    natural: f32,
    /// How tall it says it is at least.
    least: f32,
    baseline: Option<f32>,
    /// Whether that's a line's in it, and how much padding and border is under its content otherwise.
    lined: bool,
    under: f32,
    align: CellAlign,
    /// Whether it has a scroller as tall as it: that's nothing till the cell's height is known, and scrolls in it then.
    scrolls: bool,
    /// What it was laid out as, when it was to find its height.
    output: Option<LayoutOutput>,
    /// Whether not all in it was laid out then (see [`Boxes::skipped`]): it's laid out again as it's placed.
    rough: bool,
    /// Where its lines are, when it was known what it comes out as and it wasn't laid out (see [`LaidCell::known`]).
    known: Option<[Option<f32>; 2]>,
}

/// Where the rows' or columns' tracks are: each one's near edge, and its size.
struct Tracks {
    at: Vec<f32>,
    size: Vec<f32>,
}

impl Tracks {
    /// Lays out tracks `size` big from `from` on, with `gap` around each that takes room.
    fn of(size: Vec<f32>, takes: impl Fn(usize) -> bool, from: f32, gap: f32) -> Tracks {
        let mut at = Vec::with_capacity(size.len());
        let mut next = from + gap;
        for (i, s) in size.iter().enumerate() {
            if takes(i) {
                at.push(next);
                next += s + gap;
            } else {
                // One that takes none is at the far edge of the one before.
                at.push(if next > from + gap { next - gap } else { next });
            }
        }
        Tracks { at, size }
    }

    /// Where tracks `first` to `first + count` start, and how far they reach.
    fn span(&self, first: usize, count: usize) -> (f32, f32) {
        if count == 0 || first >= self.at.len() {
            let end = self.at.last().zip(self.size.last()).map_or(0.0, |(a, s)| a + s);
            return (self.at.get(first).copied().unwrap_or(end), 0.0);
        }
        let last = (first + count - 1).min(self.at.len() - 1);
        let start = self.at[first];
        (start, (self.at[last] + self.size[last] - start).max(0.0))
    }
}

impl<M: Measure> View<'_, M> {
    /// Lays out table `n`.
    pub(crate) fn table_layout(&mut self, n: NodeId, inputs: LayoutInput) -> LayoutOutput {
        let perform = inputs.run_mode == RunMode::PerformLayout;
        let t = self.boxes.table(n).expect("a table").clone();
        let grid = Grid::of(self.boxes, n);
        let parent = inputs.parent_size;
        let [gap_x, gap_y] = t.spacing;
        let style = self.boxes.style_at(n);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let padding = style.padding.resolve_or_zero(parent.width, calc);
        let border = style.border.resolve_or_zero(parent.width, calc);
        let pb = (padding + border).sum_axes();
        let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
            pb
        } else {
            Size::ZERO
        };
        let rtl = style.direction == crate::flow::Direction::Rtl;
        let own_sizes = inputs.sizing_mode == SizingMode::InherentSize;
        let resolved = |size: Size<crate::flow::Dimension>| {
            if own_sizes {
                size.maybe_resolve(parent, calc).maybe_add(adjust)
            } else {
                Size::NONE
            }
        };
        let (styled, min, max) = (
            resolved(style.size),
            style.min_size.maybe_resolve(parent, calc).maybe_add(adjust),
            style.max_size.maybe_resolve(parent, calc).maybe_add(adjust),
        );
        let (min, max) = if own_sizes {
            (min, max)
        } else {
            (Size::NONE, Size::NONE)
        };
        let fixed = t.fixed && !style.size.width.is_auto();

        // How wide.
        let captions_least = self.captions_least(&grid);
        let mut columns = self.column_tracks(&grid, fixed, gap_x);
        let taking = columns.iter().filter(|c| !c.merged).count();
        let gaps_x = if taking == 0 { 0.0 } else { gap_x * (taking + 1) as f32 };
        let grows = columns.iter().any(|c| c.percent.is_some()) && !self.boxes.in_flex_or_grid(n);
        let (least, most) = columns::extent(&mut columns, grows);
        let least = (least + gaps_x + pb.width).max(captions_least);
        let most = (most + gaps_x + pb.width).max(least);
        let given = inputs
            .known_dimensions
            .width
            .or(styled.width.maybe_clamp(min.width, max.width));
        let mut width = match given {
            Some(w) => w,
            None => {
                let room = match inputs.available_space.width {
                    AvailableSpace::Definite(w) => w,
                    AvailableSpace::MinContent => 0.0,
                    AvailableSpace::MaxContent => f32::INFINITY,
                };
                room.min(most).maybe_clamp(min.width, max.width)
            }
        }
        .max(least)
        .max(pb.width);
        if inputs.run_mode == RunMode::ComputeSize && inputs.axis == RequestedAxis::Horizontal && !any_gone(&columns) {
            return LayoutOutput::from_outer_size(Size { width, height: 0.0 });
        }
        let target = (width - pb.width - gaps_x).max(0.0);
        let mut widths = if fixed {
            columns::fixed(&columns, target)
        } else {
            columns::distribute(&columns, target)
        };
        if fixed {
            // Widths in pixels aren't cut to fit the table: it grows to them.
            width = width.max(widths.iter().sum::<f32>() + gaps_x + pb.width);
        }
        let left = padding.left + border.left;
        // Cells are as tall as they'd be with every column there: collapsed ones, worked out with the rest, take
        // their room away with them.
        // What percentages of the cells' padding are of: the columns and the gaps between them.
        let table = (width - pb.width - if taking == 0 { 0.0 } else { 2.0 * gap_x }).max(0.0);
        let full = Tracks::of(widths.clone(), |i| !columns[i].merged, left, gap_x);
        for (w, c) in widths.iter_mut().zip(&columns) {
            if c.gone {
                width -= *w + if c.merged { 0.0 } else { gap_x };
                *w = 0.0;
            }
        }
        let width = width.max(pb.width);
        let xs = Tracks::of(widths, |i| !columns[i].merged && !columns[i].gone, left, gap_x);

        // How tall.
        let known_height = inputs.known_dimensions.height;
        let captions = self.captions(&grid, width, perform);
        let (over, under) = (
            captions.iter().filter(|c| !c.under).map(|c| c.outer).sum::<f32>(),
            captions.iter().filter(|c| c.under).map(|c| c.outer).sum::<f32>(),
        );
        let height_asked = known_height
            .map(|h| (h - over - under).max(0.0))
            .or(styled.height.maybe_clamp(min.height, max.height));
        let height_least = height_asked.maybe_max(min.height).or(min.height);
        let definite =
            height_asked.is_some() && (known_height.is_none() || inputs.known_dimensions_are_definite.height);
        let mut placed = self.cell_heights(n, &grid, &full, table, perform);
        let mut rows = self.row_tracks(&grid, &placed, gap_y);
        let gaps_y = if rows.is_empty() {
            0.0
        } else {
            gap_y * (rows.len() + 1) as f32
        };
        self.stretch_rows(&grid, &mut rows, height_least.map(|h| h - pb.height - gaps_y), gap_y);
        // Collapsed rows take their room away, and the gap after each.
        let gone: f32 = rows.iter().filter(|r| r.gone).map(|r| r.height + gap_y).sum();
        let natural = rows.iter().map(|r| r.height).sum::<f32>() + gaps_y;
        let mut grid_height = natural + pb.height;
        if let Some(h) = height_least {
            grid_height = grid_height.max(h);
        }
        let grid_height = (grid_height - gone).max(pb.height);
        let ys = Tracks::of(
            rows.iter().map(|r| if r.gone { 0.0 } else { r.height }).collect(),
            |i| !rows[i].gone,
            over + padding.top + border.top,
            gap_y,
        );
        let size = Size {
            width,
            height: over + grid_height + under,
        };
        let baselines = if self.boxes.style_at(n).contain.suppresses_baseline() {
            Baselines::NONE
        } else {
            row_baselines(&placed, &rows, &ys)
        };
        if !perform {
            let mut output = LayoutOutput::from_outer_size(size);
            output.baselines = baselines;
            return output;
        }

        // Where everything goes.
        let mirror = |x: f32, w: f32| {
            if rtl {
                left + (width - padding.right - border.right) - x - w
            } else {
                x
            }
        };
        let percents = Size {
            width: Some(width),
            height: definite.then_some(grid_height),
        };
        let mut candidates = OofCandidates::new();
        let place = Place {
            percents,
            columns: table,
            definite,
        };
        self.place_captions(captions, width, over + grid_height, &mut candidates);
        self.place_columns(&grid, &xs, &ys, &mirror);
        self.place_rows(
            &grid,
            t.collapse,
            &mut placed,
            &rows,
            (&xs, &ys),
            &columns,
            &place,
            &mirror,
            &mut candidates,
        );
        self.positioned_kids(n, (left, over + padding.top + border.top), &mut candidates);
        let lines = match self.boxes.collapsed.get(&n).cloned() {
            Some(c) if !grid.rows.is_empty() && grid.columns > 0 => {
                let line = |t: &Tracks, at: f32| {
                    let mut lines = t.at.clone();
                    lines.push(t.at.last().zip(t.size.last()).map_or(at, |(a, s)| a + s));
                    lines
                };
                let mut along = line(&xs, left);
                if rtl {
                    for x in &mut along {
                        *x = mirror(*x, 0.0);
                    }
                }
                Some(c.lines(&along, &line(&ys, over)))
            }
            _ => None,
        };
        let collapsed = self.boxes.collapsed.contains_key(&n);
        self.boxes.mark_table(
            n,
            (over > 0.0 || under > 0.0 || collapsed).then_some(TableMark::Table {
                captions: [over, 0.0, under, 0.0],
                lines,
                collapsed,
            }),
        );
        let mut output = LayoutOutput::from_sizes_and_baselines(size, Baselines::NONE);
        output.baselines = baselines;
        output.oof_candidates = candidates;
        output.oof_positioning_area = Some(crate::flow::OofPositioningArea {
            size: Size {
                width: (size.width - border.horizontal_axis_sum()).max(0.0),
                height: (size.height - border.vertical_axis_sum()).max(0.0),
            },
            offset: Point {
                x: border.left,
                y: border.top,
            },
        });
        output
    }

    /// A question to box `k`, of its content alone: its own width and height are its table's to give.
    fn ask(
        &mut self,
        k: NodeId,
        width: Option<f32>,
        space: AvailableSpace,
        axis: RequestedAxis,
        of: Option<f32>,
    ) -> LayoutOutput {
        let room = self.line_room(k);
        let input = LayoutInput {
            run_mode: RunMode::ComputeSize,
            sizing_mode: SizingMode::ContentSize,
            axis,
            known_dimensions: Size { width, height: None },
            known_dimensions_are_definite: Size {
                width: true,
                height: true,
            },
            parent_size: Size {
                width: of,
                height: None,
            },
            available_space: Size {
                width: space,
                height: room,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        self.compute_child_layout(k, input)
    }

    /// The narrowest the captions can be, their margins included.
    fn captions_least(&mut self, grid: &Grid) -> f32 {
        let mut least = 0.0f32;
        for &k in &grid.captions {
            let input = LayoutInput {
                run_mode: RunMode::ComputeSize,
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Horizontal,
                known_dimensions: Size::NONE,
                known_dimensions_are_definite: Size {
                    width: true,
                    height: true,
                },
                parent_size: Size::NONE,
                available_space: Size {
                    width: AvailableSpace::MinContent,
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let style = self.boxes.style_at(k);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let margin: crate::flow::Rect<f32> = style.margin.resolve_or_zero(Some(0.0), calc);
            let width = style.size.width.maybe_resolve(None, calc);
            let edges = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                (style.padding.resolve_or_zero(Some(0.0), calc) + style.border.resolve_or_zero(Some(0.0), calc))
                    .horizontal_axis_sum()
            } else {
                0.0
            };
            let width = match width {
                Some(w) => w + edges,
                None => self.compute_child_layout(k, input).size.width,
            };
            least = least.max(width + margin.horizontal_axis_sum());
        }
        least
    }

    /// What cell or column `k` asks of the columns it covers.
    fn need(&mut self, k: NodeId, fixed: bool, cell: bool) -> columns::Need {
        // Percentages of the padding come to nothing here: they're of the width this is to find.
        let none = Some(0.0);
        let (mut least, mut most) = (0.0f32, 0.0f32);
        if cell && !fixed {
            least = self
                .ask(k, None, AvailableSpace::MinContent, RequestedAxis::Horizontal, none)
                .size
                .width;
            most = self
                .ask(k, None, AvailableSpace::MaxContent, RequestedAxis::Horizontal, none)
                .size
                .width
                .max(least);
        }
        let style = self.boxes.style_at(k);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let edges = (style.padding.resolve_or_zero(none, calc) + style.border.resolve_or_zero(none, calc))
            .horizontal_axis_sum();
        let adjust = if cell && style.box_sizing == crate::flow::BoxSizing::ContentBox {
            edges
        } else {
            0.0
        };
        let px = |d: crate::flow::LengthPercentageAuto| {
            let raw = d.into_raw();
            (raw.tag() == CompactLength::LENGTH_TAG).then(|| raw.value() + adjust)
        };
        let (min_width, max_width) = (px(style.min_size.width), px(style.max_size.width));
        let mut need = columns::Need {
            min: least
                .min(max_width.unwrap_or(f32::INFINITY))
                .max(min_width.unwrap_or(0.0)),
            max: most,
            ..Default::default()
        };
        match asked(style.size.width) {
            Asked::Px(w) => {
                need.max = (w + adjust).max(edges * f32::from(u8::from(cell)));
                need.fixed = true;
            }
            Asked::Share(p) => (need.percent, need.beside) = (Some(p.max(0.0)), adjust),
            Asked::Auto => {}
        }
        if let Some(m) = max_width {
            need.max = need.max.min(m);
        }
        need.max = need.max.max(need.min);
        need
    }

    /// The columns, each with what its boxes and cells ask of it.
    fn column_tracks(&mut self, grid: &Grid, fixed: bool, gap: f32) -> Vec<columns::Track> {
        let mut tracks = vec![columns::Track::default(); grid.columns];
        if !fixed {
            for t in &mut tracks {
                t.merged = true;
            }
            for c in &grid.cells {
                tracks[c.col].merged = false;
            }
        }
        for b in &grid.column_boxes {
            let gone = self.boxes.table(b.node).is_some_and(|t| t.gone);
            let need = self.need(b.node, fixed, false);
            for t in &mut tracks[b.col..b.col + b.across] {
                t.gone |= gone;
                if !b.is_group || grid.column_boxes.iter().all(|c| c.group != Some(b.node)) {
                    t.take(need);
                    // One that asks for no room, and has no cell of its own, has none, nor a gap beside it.
                    t.merged &= !fixed && need.max <= 0.0;
                }
            }
        }
        if fixed {
            // The first row's cells, where no column says.
            for c in grid.cells.iter().filter(|c| c.row == 0) {
                let need = self.need(c.node, true, true);
                if !need.fixed && need.percent.is_none() {
                    continue;
                }
                let covered = &mut tracks[c.col..c.col + c.across];
                let unsaid = covered.iter().filter(|t| !t.fixed && t.percent.is_none()).count() as f32;
                if unsaid == 0.0 {
                    continue;
                }
                let mut width = (need.max - gap * (c.across - 1) as f32).max(0.0);
                let mut share = need.percent.unwrap_or(0.0);
                for t in covered.iter() {
                    if t.fixed {
                        width = (width - t.max).max(0.0);
                    }
                    share = (share - t.percent.unwrap_or(0.0)).max(0.0);
                }
                for t in covered.iter_mut().filter(|t| !t.fixed && t.percent.is_none()) {
                    if need.fixed {
                        (t.fixed, t.max) = (true, width / unsaid);
                    } else {
                        (t.percent, t.beside) = (Some(share / unsaid), need.beside / unsaid);
                    }
                }
            }
            // A column with a width is never narrower than that.
            for t in &mut tracks {
                t.min = if t.fixed && t.percent.is_none() { t.max } else { 0.0 };
            }
            return tracks;
        }
        for c in &grid.cells {
            if c.across == 1 {
                let need = self.need(c.node, false, true);
                tracks[c.col].take(need);
            }
        }
        let mut wide: Vec<Cell> = grid.cells.iter().copied().filter(|c| c.across > 1).collect();
        wide.order_by_key(|c| c.across);
        for c in wide {
            let need = self.need(c.node, false, true);
            let covered = &mut tracks[c.col..c.col + c.across];
            let gaps = gap * covered.iter().filter(|t| !t.merged).count().saturating_sub(1) as f32;
            columns::spread(covered, need, gaps);
        }
        tracks
    }

    /// The cells at their columns' widths, and how tall each is. Laid out for real, or for its baseline, a cell's
    /// layout is kept: most need no other.
    fn cell_heights(&mut self, n: NodeId, grid: &Grid, xs: &Tracks, table: f32, perform: bool) -> Vec<Placed> {
        self.boxes.tables_sized += 1;
        let mut any = false;
        let mut placed = Vec::with_capacity(grid.cells.len());
        for &cell in &grid.cells {
            let width = xs.span(cell.col, cell.across).1;
            let align = self.boxes.table(cell.node).map(|t| t.align).unwrap_or_default();
            // Baselines are found by laying out.
            let by_baseline = align == CellAlign::Baseline;
            // With no height said anywhere, a share of it is none, and the scroller is as tall as its content.
            let auto = |k: NodeId| self.boxes.style_at(k).size.height == crate::flow::Dimension::auto();
            let scrolls = !(auto(n) && auto(cell.node)) && self.scrolls_tall(cell.node);
            any |= by_baseline || scrolls;
            let mut rough = false;
            let (mut reach, mut known) = (0.0, None);
            let (output, kept) = if perform || by_baseline || scrolls {
                // How tall it is counts here, and most in rows as tall as they say are laid out once more: a cell or an
                // inline box in it that's known to come out as big is left as it is, or tables in each other would each
                // double how often the next is laid out.
                let outer = std::mem::replace(&mut self.boxes.measuring, true);
                let skipped = self.boxes.skipped;
                let out;
                LaidCell { out, reach, known } = self.lay_out_cell(cell.node, width, None, table, false);
                self.boxes.measuring = outer;
                if !outer && self.boxes.skipped != skipped {
                    self.boxes.skipped = skipped;
                    rough = true;
                }
                (out.clone(), Some(out))
            } else {
                let space = AvailableSpace::Definite(width);
                (
                    self.ask(cell.node, Some(width), space, RequestedAxis::Both, Some(table)),
                    None,
                )
            };
            let style = self.boxes.style_at(cell.node);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let edges =
                style.padding.resolve_or_zero(Some(table), calc) + style.border.resolve_or_zero(Some(table), calc);
            let adjust = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                edges.vertical_axis_sum()
            } else {
                0.0
            };
            let px = |raw: CompactLength| (raw.tag() == CompactLength::LENGTH_TAG).then(|| raw.value() + adjust);
            let least = px(style.size.height.into_raw())
                .unwrap_or(0.0)
                .max(px(style.min_size.height.into_raw()).unwrap_or(0.0));
            let mut natural = output.size.height;
            if scrolls {
                natural = (natural - reach).max(0.0);
            }
            let end = (natural - edges.bottom).max(0.0);
            let first = output
                .baselines
                .first
                .map_or(end, |b| if scrolls { b.min(end) } else { b });
            let baseline = by_baseline.then_some(first);
            placed.push(Placed {
                cell,
                width,
                natural,
                least,
                baseline,
                lined: output.baselines.first.is_some(),
                under: edges.bottom,
                align,
                scrolls,
                output: kept,
                rough,
                known,
            });
        }
        if any {
            self.boxes.baselines.insert(n, ());
        } else {
            self.boxes.baselines.remove(&n);
        }
        placed
    }

    /// The scrollers right in cell `k` that are a share of its height.
    fn tall_scrollers(&self, k: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.boxes.kids_of(k).iter().copied().filter(|&c| {
            let s = self.boxes.style_at(c);
            s.overflow.y.is_scroll_container()
                && matches!(asked(s.size.height), Asked::Share(_))
                && !self.boxes.out_of_flow(c)
        })
    }

    fn scrolls_tall(&self, k: NodeId) -> bool {
        matches!(self.boxes.kind(k), Kind::Element(_) | Kind::Anon) && self.tall_scrollers(k).next().is_some()
    }

    /// How much of the height cell `k` was laid out with is its scrollers' content's.
    fn scrolled(&self, k: NodeId) -> f32 {
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        self.tall_scrollers(k)
            .map(|c| {
                let s = self.boxes.style_at(c);
                let edges =
                    (s.padding.resolve_or_zero(None, calc) + s.border.resolve_or_zero(None, calc)).vertical_axis_sum();
                let least = match least_of(s) {
                    Asked::Px(h) if s.box_sizing == crate::flow::BoxSizing::ContentBox => h + edges,
                    Asked::Px(h) => h.max(edges),
                    _ => edges,
                };
                (self.boxes.layout(c).size.height - least).max(0.0)
            })
            .sum()
    }

    /// How much room there is down cell `k`. Its lines run down when it's vertical in a horizontal table, or across in a
    /// vertical one, and are as long as the height it says it has.
    fn line_room(&self, k: NodeId) -> AvailableSpace {
        let style = self.boxes.style_at(k);
        match asked(style.size.height) {
            Asked::Px(h) if self.boxes.turned(k) => {
                let calc = |v, b| self.boxes.resolve_calc(v, b);
                let edges = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                    (style.padding.resolve_or_zero(None, calc) + style.border.resolve_or_zero(None, calc))
                        .vertical_axis_sum()
                } else {
                    0.0
                };
                AvailableSpace::Definite(h + edges)
            }
            _ => AvailableSpace::MaxContent,
        }
    }

    /// Lays cell `k` out `width` wide, and `height` tall if it's known.
    ///
    /// While only that counts, one with a table in it that was laid out so before is left as it is.
    fn lay_out_cell(&mut self, k: NodeId, width: f32, height: Option<f32>, table: f32, definite: bool) -> LaidCell {
        let room = self.line_room(k);
        let input = LayoutInput {
            run_mode: RunMode::PerformLayout,
            sizing_mode: SizingMode::ContentSize,
            axis: RequestedAxis::Both,
            known_dimensions: Size {
                width: Some(width),
                height,
            },
            known_dimensions_are_definite: Size {
                width: true,
                height: definite,
            },
            parent_size: Size {
                width: Some(table),
                height: None,
            },
            available_space: Size {
                width: AvailableSpace::Definite(width),
                height: room,
            },
            vertical_margins_are_collapsible: Line::FALSE,
        };
        let measuring = self.boxes.measuring;
        if measuring && let Some(m) = self.boxes.known(k, &input) {
            let known = m.of_cell();
            self.boxes.skipped += 1;
            return known;
        }
        let before = self.boxes.tables_sized;
        let out = self.compute_child_layout(k, input);
        let reach = match height {
            Some(_) => self.content_bottom(k),
            None => self.scrolled(k),
        };
        if measuring && self.boxes.tables_sized != before {
            let lines = self.cell_lines(k, input.parent_size, &out);
            self.boxes.keep_measured(k, Measured::cell(input, &out, reach, lines));
        }
        LaidCell {
            out,
            reach,
            known: None,
        }
    }

    /// The rows, as tall as their cells and styles make them.
    fn row_tracks(&mut self, grid: &Grid, placed: &[Placed], gap: f32) -> Vec<rows::Track> {
        let mut rows = vec![rows::Track::default(); grid.rows.len()];
        for (r, row) in rows.iter_mut().zip(&grid.rows) {
            let Some(k) = row.node else { continue };
            r.gone = self.boxes.table(k).is_some_and(|t| t.gone);
            match asked(self.boxes.style_at(k).size.height) {
                Asked::Px(h) => (r.height, r.fixed) = (h, true),
                Asked::Share(p) => r.percent = Some(p),
                Asked::Auto => {}
            }
            if let Asked::Px(h) = least_of(self.boxes.style_at(k)) {
                r.height = r.height.max(h);
            }
        }
        for s in &grid.sections {
            if s.node.and_then(|k| self.boxes.table(k)).is_some_and(|t| t.gone) {
                for r in &mut rows[s.rows.0..s.rows.1] {
                    r.gone = true;
                }
            }
        }
        for p in placed {
            let r = &mut rows[p.cell.row];
            let height = p.natural.max(p.least);
            if let Some(b) = p.baseline {
                r.baseline = Some(r.baseline.unwrap_or(0.0).max(b));
            }
            match asked(self.boxes.style_at(p.cell.node).size.height) {
                Asked::Px(_) if p.cell.down == 1 => r.fixed = true,
                Asked::Share(s) if p.cell.down == 1 => r.percent = Some(r.percent.unwrap_or(0.0).max(s)),
                _ => {}
            }
            if p.cell.down == 1 {
                r.height = r.height.max(height);
                if let Some(b) = p.baseline {
                    // A height of its own holds it moved down to the baseline.
                    r.below = r.below.max(p.natural - b);
                }
            } else {
                r.starts_span = true;
            }
        }
        for r in &mut rows {
            if let Some(b) = r.baseline {
                r.height = r.height.max(b + r.below);
            }
        }
        // Then cells over several, the fewest first: each as tall as it needs, moved down to its row's baseline.
        let mut tall: Vec<&Placed> = placed.iter().filter(|p| p.cell.down > 1).collect();
        tall.order_by_key(|p| p.cell.down);
        for p in tall {
            let covered = &mut rows[p.cell.row..p.cell.row + p.cell.down];
            let down = p.baseline.map_or(0.0, |b| covered[0].baseline.unwrap_or(b) - b);
            let has: f32 = covered.iter().map(|r| r.height).sum::<f32>() + gap * (p.cell.down - 1) as f32;
            rows::grow(covered, p.natural.max(p.least).max(p.natural + down) - has, None, true);
        }
        rows
    }

    /// Grows the rows to their row groups' heights, and then to the table's (`target`, without the gaps).
    fn stretch_rows(&mut self, grid: &Grid, rows: &mut [rows::Track], target: Option<f32>, gap: f32) {
        for s in &grid.sections {
            let Some(k) = s.node else { continue };
            if let Asked::Px(h) = asked(self.boxes.style_at(k).size.height) {
                let covered = &mut rows[s.rows.0..s.rows.1];
                let gaps = gap * covered.len().saturating_sub(1) as f32;
                let has: f32 = covered.iter().map(|r| r.height).sum();
                rows::grow(covered, h - gaps - has, Some(h - gaps), false);
            }
        }
        let Some(target) = target else { return };
        let has: f32 = rows.iter().map(|r| r.height).sum();
        let extra = target - has;
        if extra <= 0.0 || rows.is_empty() {
            return;
        }
        // The table's bodies take it, and its headers and footers only when there are none.
        let bodies = grid.sections.iter().any(|s| s.body && s.rows.0 < s.rows.1);
        let of: Vec<usize> = (0..rows.len())
            .filter(|&r| !bodies || grid.sections[grid.rows[r].section].body)
            .collect();
        let mut taking: Vec<rows::Track> = of.iter().map(|&r| rows[r]).collect();
        rows::grow(&mut taking, extra, Some(target), false);
        for (r, t) in of.into_iter().zip(taking) {
            rows[r] = t;
        }
    }
}

fn row_baselines(placed: &[Placed], rows: &[rows::Track], ys: &Tracks) -> Baselines {
    let Some(last) = rows.len().checked_sub(1) else {
        return Baselines::NONE;
    };
    let first = row_baseline(0, placed, rows, ys);
    let last = if last == 0 {
        first
    } else {
        row_baseline(last, placed, rows, ys)
    };
    Baselines {
        first: Some(first),
        last: Some(last),
    }
}

/// The baseline of row `row` of a table: its cells', or their lowest content edge when none is aligned by a line.
fn row_baseline(row: usize, placed: &[Placed], rows: &[rows::Track], ys: &Tracks) -> f32 {
    let at = ys.at[row];
    let cells = placed.iter().filter(|p| p.cell.row == row);
    if cells.clone().any(|p| p.lined && p.baseline.is_some())
        && let Some(b) = rows[row].baseline
    {
        return at + b;
    }
    let lowest = cells.map(|p| ys.span(row, p.cell.down).1 - p.under).reduce(f32::max);
    at + lowest.unwrap_or(0.0)
}

/// The least height `style` gives its box, if it's in pixels.
fn least_of(style: &Style) -> Asked {
    let raw = style.min_size.height.into_raw();
    if raw.tag() == CompactLength::LENGTH_TAG {
        Asked::Px(raw.value())
    } else {
        Asked::Auto
    }
}

fn any_gone(columns: &[columns::Track]) -> bool {
    columns.iter().any(|c| c.gone)
}

mod place;
use place::Place;
