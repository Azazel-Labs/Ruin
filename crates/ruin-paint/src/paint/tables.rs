//! What a table and its parts draw that other boxes don't: a table's background and border go around its rows and not
//! its captions, a row's or a column's background shows behind its cells alone, `empty-cells: hide` leaves a cell
//! undrawn, and a table whose cells share borders (`border-collapse: collapse`) draws them all itself, over its cells'
//! backgrounds. What's where comes with the layout, as each box's [`TableMark`].

use super::*;
use crate::layout::TableMark;
use crate::style::computed::Display;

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

    /// Whether box `b`, whose style has an outline, may draw it: a table's column shows its background and its borders and
    /// nothing else (CSS 2.2, 17.3), and an inline element's text has what goes around the blocks in it.
    pub(crate) fn outlined(&self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        match self.table_mark(b.node) {
            Some(TableMark::Split { .. }) => false,
            Some(TableMark::Part { .. }) => !matches!(style.display, Display::TableColumn | Display::TableColumnGroup),
            _ => true,
        }
    }

    /// Whether box `b` clips what overflows it: by its style, as a cell of a table with some of its room collapsed, or as
    /// a part of a table that clips what's in it but not its captions ([`Builder::clipping_table`]).
    pub(crate) fn clips(&self, b: &BoxLayout, style: &ComputedStyle) -> bool {
        if !self.layout.has_tables() {
            return style.clips();
        }
        match self.table_mark(b.node) {
            Some(TableMark::Split { .. }) => false,
            Some(TableMark::Cell { clipped: true, .. }) => true,
            // The parts in it do, and its captions stay out of that, unless what's in the whole of it is contained.
            Some(TableMark::Table { captions, .. }) if *captions != [0.0; 4] => style.contains_paint(),
            _ => style.clips() || self.clipping_table(b, style).is_some(),
        }
    }

    /// The table with captions whose `overflow` clips `b`, a part of it that isn't one, with its style: `overflow` on a
    /// table is its grid's (CSS 2.2, 17.4), so each part in it is cut at the grid's edge.
    fn clipping_table(&self, b: &BoxLayout, style: &ComputedStyle) -> Option<(&'a BoxLayout, &'a ComputedStyle)> {
        if !style.display.is_table_part() || style.display == Display::TableCaption {
            return None;
        }
        let table = (self.tree.ancestors(b.node)).find_map(|n| self.layout.box_of(n))?;
        let styled = self.styles.get(table.node).filter(|s| s.clips())?;
        match self.table_mark(table.node)? {
            TableMark::Table { captions, .. } if *captions != [0.0; 4] => Some((table, styled)),
            _ => None,
        }
    }

    /// What clips what's in box `b`, which [clips](Builder::clips): the inside of its border, or of its table's. Around a
    /// table with captions it's the edge of them all, as the border is the grid's.
    pub(crate) fn overflow_clip(&self, b: &BoxLayout, style: &ComputedStyle) -> Cmd {
        if let Some(TableMark::Table { captions, .. }) = self.table_mark(b.node)
            && *captions != [0.0; 4]
        {
            return Cmd::PushClip(RRect::new(b.rect, [0.0; 4]));
        }
        if self.layout.has_tables()
            && !style.clips()
            && let Some((table, style)) = self.clipping_table(b, style)
        {
            let table = self.local(table);
            let ctx = self.ctx(style);
            return Self::clip_inside(self.decor_shape(&table, style, &ctx), table.border, style);
        }
        let ctx = self.ctx(style);
        Self::clip_inside(RRect::new(b.rect, radii(style, b.rect, &ctx)), b.border, style)
    }

    /// The inside of `border` along `shape`, cut the ways `style` says.
    fn clip_inside(shape: RRect, border: [f32; 4], style: &ComputedStyle) -> Cmd {
        let inner = shape.inset(border);
        let axes = style.clip_axes();
        if axes == [false; 2] {
            // A cell of a table that's cut (see [`Builder::clips`]).
            return Cmd::PushClip(RRect::new(inner.rect, [0.0; 4]));
        }
        if axes != [true; 2] {
            // Cut one way alone, the other goes on past anything drawn, and the corners aren't rounded.
            return Cmd::PushClip(RRect::new(clip_window(inner.rect, axes), [0.0; 4]));
        }
        match Shaped::of(style, shape) {
            Some(s) if inner.rect.w > 0.0 && inner.rect.h > 0.0 => s.clip(inner.rect),
            _ => Cmd::PushClip(inner),
        }
    }

    /// The shape the outline and the decor of box `b` go around: its border box, but a table's without its captions,
    /// and square where rounded corners don't apply.
    pub(crate) fn decor_shape(&self, b: &BoxLayout, style: &ComputedStyle, ctx: &LengthCtx) -> RRect {
        match self.table_mark(b.node) {
            None => RRect::new(b.rect, radii(style, b.rect, ctx)),
            Some(&TableMark::Table {
                captions, collapsed, ..
            }) => {
                let rect = b.rect.inset(captions);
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
            // The text of an inline element has what it draws.
            TableMark::Unseen | TableMark::Split { .. } | TableMark::Cell { drawn: false, .. } => return 0,
            &TableMark::Cell { bordered, .. } => {
                self.decorate_shaped(b.node, style, &ctx, shape, b.border, &edges(bordered));
            }
            &TableMark::Table { collapsed, .. } => {
                let (end, _) = self.decorate_shaped(b.node, style, &ctx, shape, b.border, &edges(!collapsed));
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
        let mut run: Option<Run> = None;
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
            // Cells side by side with the same border make one line: apart, their ends would show between pixels.
            let next = Run {
                rect,
                down: line.down,
                color,
                style,
            };
            match run.as_ref().map(|r| r.and(&next)) {
                Some(Some(both)) => run = Some(both),
                _ => {
                    if let Some(r) = run.replace(next) {
                        self.table_line(r);
                    }
                }
            }
        }
        if let Some(r) = run {
            self.table_line(r);
        }
    }

    fn table_line(
        &mut self,
        Run {
            rect,
            down,
            color,
            style,
        }: Run,
    ) {
        let widths = if down {
            [0.0, 0.0, 0.0, rect.w]
        } else {
            [rect.h, 0.0, 0.0, 0.0]
        };
        self.border(RRect::new(rect, [0.0; 4]), widths, [color; 4], [style; 4], false);
    }
}

/// A line of a table's shared borders, of one or more cells'.
#[derive(Clone, Copy)]
struct Run {
    rect: Rect,
    /// Between columns, and not across.
    down: bool,
    color: Color,
    style: BorderStyle,
}

impl Run {
    /// Both as one line, if `next` goes on where this one ends (or starts, right to left) and looks the same.
    fn and(&self, next: &Run) -> Option<Run> {
        let along = |r: &Rect| if self.down { (r.y, r.y + r.h) } else { (r.x, r.x + r.w) };
        let aside = |r: &Rect| if self.down { (r.x, r.w) } else { (r.y, r.h) };
        let ((a, b), (c, d)) = (along(&self.rect), along(&next.rect));
        let near = |x: f32, y: f32| (x - y).abs() < 1e-3;
        if (self.down, self.color, self.style) != (next.down, next.color, next.style)
            || aside(&self.rect) != aside(&next.rect)
            || !(near(b, c) || near(d, a))
        {
            return None;
        }
        let (from, to) = (a.min(c), b.max(d));
        let rect = if self.down {
            Rect::new(self.rect.x, from, self.rect.w, to - from)
        } else {
            Rect::new(from, self.rect.y, to - from, self.rect.h)
        };
        Some(Run { rect, ..*self })
    }
}

/// Whether box `i` is a table with captions whose parts clip what's in them for it ([`Builder::clips`]), or did when
/// they were last drawn.
pub(crate) fn clips_by_parts(layout: &LayoutResult, styles: &Styles, index: &PaintIndex, i: usize) -> bool {
    let b = &layout.boxes[i];
    let captioned = matches!(layout.table_mark(i), Some(TableMark::Table { captions, .. }) if *captions != [0.0; 4]);
    captioned
        && (styles.get(b.node).is_some_and(ComputedStyle::clips)
            || (layout.children(b).iter()).any(|c| matches!(*c, Item::Box(c) if index.boxes[c].clip().is_some())))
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
