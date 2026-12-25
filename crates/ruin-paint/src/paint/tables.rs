//! What a table and its parts draw that other boxes don't: a table's background and border go around its rows and not
//! its captions, a row's or a column's background shows behind its cells alone, `empty-cells: hide` leaves a cell
//! undrawn, and a table whose cells share borders (`border-collapse: collapse`) draws them all itself, over its cells'
//! backgrounds. What's where comes with the layout, as each box's [`TableMark`].

use super::*;
use crate::layout::TableMark;

impl<'a> Builder<'a> {
    /// What drawing `node`'s box goes by if it's a table or a part of one, drawn otherwise than other boxes are.
    #[inline]
    pub(crate) fn table_mark(&self, node: NodeId) -> Option<&'a TableMark> {
        let layout = self.layout;
        if !layout.has_tables() {
            return None;
        }
        layout.table_mark(layout.box_index(node)?)
    }

    /// The shape the outline and the decor of box `b` go around: its border box, but a table's without its captions,
    /// and square where rounded corners don't apply.
    pub(crate) fn decor_shape(&self, b: &BoxLayout, style: &ComputedStyle, ctx: &LengthCtx) -> RRect {
        match self.table_mark(b.node) {
            None => RRect::new(b.rect, radii(style, b.rect, ctx)),
            Some(&TableMark::Table {
                over, under, collapsed, ..
            }) => {
                let rect = b.rect.inset([over, 0.0, under, 0.0]);
                let corners = if collapsed { [0.0; 4] } else { radii(style, rect, ctx) };
                RRect::new(rect, corners)
            }
            Some(TableMark::Cell { bordered: true, .. }) => RRect::new(b.rect, radii(style, b.rect, ctx)),
            Some(_) => RRect::new(b.rect, [0.0; 4]),
        }
    }

    /// Draws the decor of a table or a part of one, `b`, as `mark` has it: see [`Builder::box_decor`], which this
    /// answers as.
    pub(crate) fn table_decor(&mut self, b: &BoxLayout, style: &ComputedStyle, mark: &TableMark) -> usize {
        let ctx = self.ctx(style);
        let shape = self.decor_shape(b, style, &ctx);
        let start = self.cmds.len();
        let edges = |bordered: bool| BgEdges {
            bordered,
            ..BgEdges::of(b)
        };
        match mark {
            TableMark::Unseen | TableMark::Cell { drawn: false, .. } => return 0,
            &TableMark::Cell { bordered, .. } => {
                self.decorate(b.node, style, &ctx, shape, b.border, &edges(bordered));
            }
            &TableMark::Table { collapsed, .. } => {
                let end = self.decorate(b.node, style, &ctx, shape, b.border, &edges(!collapsed));
                return end - start;
            }
            TableMark::Part { cells: None } => {
                self.decorate(b.node, style, &ctx, shape, b.border, &edges(false));
            }
            TableMark::Part { cells: Some(cells) } => {
                let (color, image) = (self.bg_fill(b.node, style), style.background_image.is_some());
                for c in cells.iter().filter(|c| c.w > 0.0 && c.h > 0.0) {
                    let at = RRect::new(
                        Rect {
                            x: b.rect.x + c.x,
                            y: b.rect.y + c.y,
                            ..*c
                        },
                        [0.0; 4],
                    );
                    if image {
                        let placed = BgEdges {
                            placed: Some(shape.rect),
                            ..edges(false)
                        };
                        self.decorate(b.node, style, &ctx, at, [0.0; 4], &placed);
                    } else if let Some(color) = color {
                        self.cmds.push(Cmd::Fill {
                            joins: [false; 4],
                            shape: at,
                            paint: Paint::Solid(color),
                        });
                    }
                }
            }
        }
        0
    }

    /// The borders the cells of table `b` share, each in the color of the element it's from.
    pub(crate) fn table_lines(&mut self, b: &BoxLayout) {
        let Some(TableMark::Table { lines: Some(lines), .. }) = self.table_mark(b.node) else {
            return;
        };
        for line in lines.0.iter() {
            let Some(owner) = self.styles.get(line.owner) else {
                continue;
            };
            // A row that's collapsed still has the borders its edges come to. A table isn't collapsed but hidden, with
            // what it holds.
            let shown = match owner.visibility {
                Visibility::Visible => true,
                Visibility::Hidden => false,
                Visibility::Collapse => self
                    .styles
                    .get(b.node)
                    .is_some_and(|t| t.visibility == Visibility::Visible),
            };
            if !shown {
                continue;
            }
            let color = owner.border_color[usize::from(line.side)].resolve(owner.color);
            // Shared, a border has no inside to sink: it's a ridge or a groove.
            let style = match line.style {
                BorderStyle::Inset => BorderStyle::Ridge,
                BorderStyle::Outset => BorderStyle::Groove,
                s => s,
            };
            let rect = Rect {
                x: b.rect.x + line.rect.x,
                y: b.rect.y + line.rect.y,
                ..line.rect
            };
            let widths = if line.down {
                [0.0, 0.0, 0.0, rect.w]
            } else {
                [rect.h, 0.0, 0.0, 0.0]
            };
            self.border(RRect::new(rect, [0.0; 4]), widths, [color; 4], [style; 4], false);
        }
    }
}

/// Whether box `b` clips what overflows it, by its style or as a cell of a table with some of its room collapsed.
pub(crate) fn clips(layout: &LayoutResult, b: &BoxLayout, style: &ComputedStyle) -> bool {
    style.clips()
        || layout.has_tables()
            && layout
                .box_index(b.node)
                .is_some_and(|i| matches!(layout.table_mark(i), Some(TableMark::Cell { clipped: true, .. })))
}

/// `nodes` with the tables that draw the borders of the parts among them, in order, or `None` when there are none.
pub(crate) fn bordered_tables(tree: &Tree, layout: &LayoutResult, nodes: &[NodeId]) -> Option<Vec<NodeId>> {
    if !layout.has_tables() {
        return None;
    }
    let mark = |n: NodeId| layout.box_index(n).and_then(|i| layout.table_mark(i));
    let mut more: Vec<NodeId> = nodes
        .iter()
        .filter(|&&n| match mark(n) {
            Some(TableMark::Part { .. } | TableMark::Cell { bordered: false, .. }) => true,
            Some(_) => false,
            // A cell in a collapsed row has no box, and its border may show all the same.
            None => tree.ancestors(n).next().is_some_and(|p| mark(p).is_some()),
        })
        .filter_map(|&n| {
            let table = tree
                .ancestors(n)
                .find(|&a| matches!(mark(a), Some(TableMark::Table { .. })))?;
            matches!(mark(table), Some(TableMark::Table { lines: Some(_), .. })).then_some(table)
        })
        .collect();
    if more.is_empty() {
        return None;
    }
    more.extend_from_slice(nodes);
    more.sort_unstable();
    more.dedup();
    Some(more)
}
