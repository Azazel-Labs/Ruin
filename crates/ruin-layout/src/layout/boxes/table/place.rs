//! Where a table's captions, columns, row groups, rows and cells go, once their sizes are known.

use super::grid::Section;
use super::*;

/// What placing the parts of a table goes by: what its cells' percentages are of, and
/// whether its height is one it was given.
pub(super) struct Place {
    pub(super) percents: Size<Option<f32>>,
    /// How wide its columns are with the gaps between them, before any collapsed: what percentages of padding are of.
    pub(super) columns: f32,
    pub(super) definite: bool,
}

/// A caption laid out: its box, margins and size, and all the height it takes.
pub(super) struct Captioned {
    k: NodeId,
    pub(super) under: bool,
    margin: crate::flow::Rect<f32>,
    size: Size<f32>,
    pub(super) outer: f32,
    output: LayoutOutput,
}

/// Rects in turn, those that carry on from the one before joined to it: along a row, and then one row under another.
struct Joined(Vec<Rect>);

impl Joined {
    const NEAR: f32 = 1e-3;

    fn add(&mut self, r: Rect) {
        if r.w <= 0.0 || r.h <= 0.0 {
            return;
        }
        let near = |a: f32, b: f32| (a - b).abs() < Self::NEAR;
        if let Some(l) = self.0.last_mut()
            && near(l.y, r.y)
            && near(l.h, r.h)
        {
            if near(l.right(), r.x) {
                l.w = r.right() - l.x;
                return;
            }
            // Right to left.
            if near(r.right(), l.x) {
                l.w = l.right() - r.x;
                l.x = r.x;
                return;
            }
        }
        self.0.push(r);
        self.fold();
    }

    /// Joins the last but one to the one before when it's right under it: the last may still grow.
    fn fold(&mut self) {
        while let [.., a, b, _] = &mut self.0[..] {
            if !under(a, b) {
                break;
            }
            a.h = b.bottom() - a.y;
            let at = self.0.len() - 2;
            self.0.remove(at);
        }
    }

    fn done(mut self, whole: Size<f32>) -> TableMark {
        if let [.., a, b] = &mut self.0[..]
            && under(a, b)
        {
            a.h = b.bottom() - a.y;
            self.0.pop();
        }
        let all = |r: &Rect| {
            r.x.abs() < Self::NEAR
                && r.y.abs() < Self::NEAR
                && (r.w - whole.width).abs() < Self::NEAR
                && (r.h - whole.height).abs() < Self::NEAR
        };
        TableMark::Part {
            cells: match &self.0[..] {
                [r] if all(r) => None,
                rects => Some(rects.into()),
            },
        }
    }
}

fn under(a: &Rect, b: &Rect) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() < Joined::NEAR;
    near(a.x, b.x) && near(a.w, b.w) && near(a.bottom(), b.y)
}

impl<M: Measure> View<'_, M> {
    /// Lays out the captions of a table `width` wide.
    pub(super) fn captions(&mut self, grid: &Grid, width: f32, perform: bool) -> Vec<Captioned> {
        let mut out = Vec::with_capacity(grid.captions.len());
        for &k in &grid.captions {
            let under = self.boxes.table(k).is_some_and(|t| t.under);
            let style = self.boxes.style_at(k);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let margin: crate::flow::Rect<f32> = style.margin.resolve_or_zero(Some(width), calc);
            let auto = |m: crate::flow::LengthPercentageAuto| m.is_auto();
            let autos = (auto(style.margin.left), auto(style.margin.right));
            let edges = if style.box_sizing == crate::flow::BoxSizing::ContentBox {
                (style.padding.resolve_or_zero(Some(width), calc) + style.border.resolve_or_zero(Some(width), calc))
                    .horizontal_axis_sum()
            } else {
                0.0
            };
            let basis = Some(width);
            let styled = style.size.width.maybe_resolve(basis, calc).map(|w| w + edges);
            let (min, max) = (
                style.min_size.width.maybe_resolve(basis, calc).map(|w| w + edges),
                style.max_size.width.maybe_resolve(basis, calc).map(|w| w + edges),
            );
            let room = (width - margin.horizontal_axis_sum()).max(0.0);
            let own = styled.unwrap_or(room).maybe_clamp(min, max);
            let input = LayoutInput {
                run_mode: if perform {
                    RunMode::PerformLayout
                } else {
                    RunMode::ComputeSize
                },
                sizing_mode: SizingMode::InherentSize,
                axis: RequestedAxis::Both,
                known_dimensions: Size {
                    width: Some(own),
                    height: None,
                },
                known_dimensions_are_definite: Size {
                    width: true,
                    height: true,
                },
                parent_size: Size {
                    width: basis,
                    height: None,
                },
                available_space: Size {
                    width: AvailableSpace::Definite(own),
                    height: AvailableSpace::MaxContent,
                },
                vertical_margins_are_collapsible: Line::FALSE,
            };
            let output = self.compute_child_layout(k, input);
            let mut margin = margin;
            // Auto margins share the room it leaves.
            let over = (room - own).max(0.0);
            match autos {
                (true, true) => (margin.left, margin.right) = (over / 2.0, over / 2.0),
                (true, false) => margin.left = over,
                (false, true) => margin.right = over,
                _ => {}
            }
            out.push(Captioned {
                k,
                under,
                margin,
                size: output.size,
                outer: (output.size.height + margin.vertical_axis_sum()).max(0.0),
                output,
            });
        }
        out
    }

    /// How far `position: relative` moves box `k`, whose percentages are of `of`.
    fn moved(&self, k: NodeId, of: Size<Option<f32>>) -> Point<f32> {
        let style = self.boxes.style_at(k);
        if style.position != crate::flow::Position::Relative {
            return Point { x: 0.0, y: 0.0 };
        }
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let inset = style.inset.zip_size(of, |p, s| p.maybe_resolve(s, calc));
        let x = if style.direction == crate::flow::Direction::Rtl {
            inset.right.map(|x| -x).or(inset.left)
        } else {
            inset.left.or(inset.right.map(|x| -x))
        };
        Point {
            x: x.unwrap_or(0.0),
            y: inset.top.or(inset.bottom.map(|y| -y)).unwrap_or(0.0),
        }
    }

    /// Puts the captions over the table's rows, and those under from `below` down.
    pub(super) fn place_captions(
        &mut self,
        captions: Vec<Captioned>,
        width: f32,
        below: f32,
        candidates: &mut OofCandidates,
    ) {
        let (mut over, mut under) = (0.0, below);
        for (order, c) in captions.into_iter().enumerate() {
            let y = if c.under { &mut under } else { &mut over };
            let top = *y + c.margin.top;
            *y += c.outer;
            let of = Size {
                width: Some(width),
                height: None,
            };
            let shift = self.moved(c.k, of);
            let style = self.boxes.style_at(c.k);
            let calc = |v, b| self.boxes.resolve_calc(v, b);
            let layout = Layout {
                order: order as u32,
                location: Point {
                    x: c.margin.left + shift.x,
                    y: top + shift.y,
                },
                size: c.size,
                scrollbar_size: Size::ZERO,
                border: style.border.resolve_or_zero(of, calc),
                padding: style.padding.resolve_or_zero(of, calc),
                margin: c.margin,
            };
            self.set_unrounded_layout(c.k, &layout);
            bubble(c.output, layout.location, candidates);
        }
    }

    /// Gives the columns and column groups their boxes: nothing is laid out in one, but what's drawn behind its cells
    /// is placed by it.
    pub(super) fn place_columns(&mut self, grid: &Grid, xs: &Tracks, ys: &Tracks, mirror: &dyn Fn(f32, f32) -> f32) {
        let (top, height) = ys.span(0, ys.at.len());
        let mut groups: Vec<(NodeId, f32)> = Vec::new();
        for (order, b) in grid.column_boxes.iter().enumerate() {
            let (x, w) = xs.span(b.col, b.across);
            let x = mirror(x, w);
            if b.is_group {
                groups.push((b.node, x));
            }
            let within = b.group.and_then(|g| groups.iter().find(|(n, _)| *n == g));
            let location = match within {
                Some(&(_, gx)) => Point { x: x - gx, y: 0.0 },
                None => Point { x, y: top },
            };
            self.set_part(b.node, order, location, Size { width: w, height });
            let mut behind = Joined(Vec::new());
            for c in &grid.cells {
                if (b.col..b.col + b.across).contains(&c.col) && !self.boxes.hides_empty(c.node) {
                    let (cx, cw) = xs.span(c.col, c.across);
                    let (cy, ch) = ys.span(c.row, c.down);
                    behind.add(Rect::new(mirror(cx, cw) - x, cy - top, cw, ch));
                }
            }
            let mark = behind.done(Size { width: w, height });
            self.boxes.mark_table(b.node, Some(mark));
        }
    }

    fn set_part(&mut self, k: NodeId, order: usize, location: Point<f32>, size: Size<f32>) {
        let mut layout = Layout::with_order(order as u32);
        layout.location = location;
        layout.size = size;
        self.set_unrounded_layout(k, &layout);
    }

    /// Lays out and places the row groups, rows and cells.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn place_rows(
        &mut self,
        grid: &Grid,
        collapse: bool,
        placed: &mut [Placed],
        rows: &[rows::Track],
        (xs, ys): (&Tracks, &Tracks),
        columns: &[columns::Track],
        place: &Place,
        mirror: &dyn Fn(f32, f32) -> f32,
        candidates: &mut OofCandidates,
    ) {
        let (x, width) = xs.span(0, xs.at.len());
        let x = mirror(x, width);
        let mut next = 0;
        for (order, &Section { node, rows: of, .. }) in grid.sections.iter().enumerate() {
            let (top, height) = ys.span(of.0, of.1 - of.0);
            // Where the box holding the rows is, moved by its own `position: relative`.
            let mut at = Point { x: 0.0, y: 0.0 };
            let mut group = OofCandidates::new();
            let mut group_behind = Joined(Vec::new());
            let group_at = Point { x, y: top };
            if node.is_some() {
                at = group_at;
            }
            for (i, row) in grid.rows[of.0..of.1].iter().enumerate() {
                let r = of.0 + i;
                let (y, h) = ys.span(r, 1);
                let mut held = OofCandidates::new();
                let mut behind = Joined(Vec::new());
                let row_at = Point { x, y };
                // The cells' own holder: the row if it has a box, or what holds the row.
                let from = if row.node.is_some() { row_at } else { at };
                let mut order = 0;
                while next < placed.len() && placed[next].cell.row == r {
                    let p = &mut placed[next];
                    next += 1;
                    let c = p.cell;
                    let (cx, cw) = xs.span(c.col, c.across);
                    let (cy, ch) = ys.span(c.row, c.down);
                    let rect = Rect::new(mirror(cx, cw), cy, cw, ch);
                    let gone = columns[c.col..c.col + c.across].iter().all(|t| t.gone)
                        || rows[c.row..c.row + c.down].iter().all(|t| t.gone);
                    let clipped = columns[c.col..c.col + c.across].iter().any(|t| t.gone)
                        || rows[c.row..c.row + c.down].iter().any(|t| t.gone);
                    let mut own =
                        self.place_table_cell(p, order, rect, from, &rows[r], (gone, clipped), place, collapse);
                    order += 1;
                    if gone {
                        continue;
                    }
                    if !self.boxes.hides_empty(c.node) {
                        behind.add(Rect::new(rect.x - row_at.x, rect.y - row_at.y, rect.w, rect.h));
                        group_behind.add(Rect::new(rect.x - group_at.x, rect.y - group_at.y, rect.w, rect.h));
                    }
                    held.append(&mut own);
                }
                if let Some(k) = row.node {
                    let size = Size { width, height: h };
                    let shift = self.moved(k, place.percents);
                    let location = Point {
                        x: row_at.x - at.x + shift.x,
                        y: row_at.y - at.y + shift.y,
                    };
                    self.set_part(k, i, location, size);
                    self.boxes.mark_table(k, Some(behind.done(size)));
                    self.positioned_kids(k, (0.0, 0.0), &mut held);
                    let out = self.hold(k, size, held);
                    bubble(out, location, &mut group);
                } else {
                    group.append(&mut held);
                }
            }
            if let Some(k) = node {
                let size = Size { width, height };
                let shift = self.moved(k, place.percents);
                let location = Point {
                    x: group_at.x + shift.x,
                    y: group_at.y + shift.y,
                };
                self.set_part(k, order, location, size);
                self.boxes.mark_table(k, Some(group_behind.done(size)));
                self.positioned_kids(k, (0.0, 0.0), &mut group);
                let out = self.hold(k, size, group);
                bubble(out, location, candidates);
            } else {
                candidates.append(&mut group);
            }
        }
    }

    /// Lays out the boxes in `held` that row or row group `k`, `size` big, is the containing block of: the rest are in
    /// what it returns.
    fn hold(&mut self, k: NodeId, size: Size<f32>, held: OofCandidates) -> LayoutOutput {
        let mut out = LayoutOutput::from_outer_size(size);
        out.oof_candidates = held;
        out.oof_positioning_area = Some(crate::flow::OofPositioningArea {
            size,
            offset: Point { x: 0.0, y: 0.0 },
        });
        crate::flow::compute_oof_layout(self, k, &mut out);
        out
    }

    /// Lays cell `p` out in `rect`, its content where its alignment puts it, and returns what's positioned in it that
    /// it doesn't hold. The box it's a child of starts at `from`.
    #[allow(clippy::too_many_arguments)]
    fn place_table_cell(
        &mut self,
        p: &mut Placed,
        order: u32,
        rect: Rect,
        from: Point<f32>,
        row: &rows::Track,
        (gone, clipped): (bool, bool),
        place: &Place,
        collapse: bool,
    ) -> OofCandidates {
        let k = p.cell.node;
        let hidden = self.boxes.hides_empty(k);
        let mark = if gone {
            Some(TableMark::Unseen)
        } else {
            (hidden || collapse || clipped).then_some(TableMark::Cell {
                drawn: !hidden,
                bordered: !collapse,
                clipped,
            })
        };
        self.boxes.mark_table(k, mark);
        let table = place.columns;
        // A share of what isn't known is no height.
        let definite = place.definite
            || match asked(self.boxes.style_at(k).size.height) {
                Asked::Px(_) => true,
                Asked::Share(_) => false,
                Asked::Auto => row.fixed || p.scrolls,
            };
        let leaf = self.node(k).len == 0;
        let mut out = p.output.take().unwrap_or(LayoutOutput::HIDDEN);
        // Laid out already to find its height, it's as it was in a taller row, unless what's in it goes by that.
        let alike = leaf
            || (!p.scrolls
                && self.boxes.hoisted_of(k).is_empty()
                && (self.alike_unstretched(k) || ((rect.h - p.natural).abs() < 1e-3 && !definite)));
        let mut natural = p.natural;
        let mut known = p.known;
        if !alike {
            let reach;
            // Percentages of its height made its content taller, perhaps.
            LaidCell { out, reach, known } = self.lay_out_cell(k, p.width, Some(rect.h), table, definite);
            natural = natural.max(reach.min(rect.h));
        } else if p.rough {
            LaidCell { out, known, .. } = self.lay_out_cell(k, p.width, None, table, false);
        }
        if let Some(lines) = known {
            self.boxes.known_lines.insert(index(k), lines);
        } else if !self.boxes.known_lines.is_empty() {
            self.boxes.known_lines.remove(&index(k));
        }
        let room = rect.h - natural;
        let shift = match p.align {
            CellAlign::Top => 0.0,
            CellAlign::Middle => room / 2.0,
            CellAlign::Bottom => room,
            CellAlign::Baseline => (p.baseline.zip(row.baseline)).map_or(0.0, |(own, all)| all - own),
        }
        .max(0.0);
        self.shift_content(k, shift);
        let style = self.boxes.style_at(k);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let of = Some(table);
        let border = style.border.resolve_or_zero(of, calc);
        let mut padding = style.padding.resolve_or_zero(of, calc);
        if matches!(self.boxes.kind(k), Kind::TextBox(..)) {
            // Its text is its own, not a child's.
            padding.top += shift;
            if self.boxes.turned(k) {
                // And its lines are as long as they need to be, not as the cell is tall.
                padding.bottom += (room - shift).max(0.0);
            }
        }
        let moved = self.moved(k, place.percents);
        let location = Point {
            x: rect.x - from.x + moved.x,
            y: rect.y - from.y + moved.y,
        };
        let layout = Layout {
            order,
            location,
            size: Size {
                width: rect.w,
                height: rect.h,
            },
            scrollbar_size: Size::ZERO,
            border,
            padding,
            margin: crate::flow::Rect::ZERO,
        };
        self.set_unrounded_layout(k, &layout);
        let mut candidates = OofCandidates::new();
        bubble(
            out,
            Point {
                x: location.x,
                // What's out of flow isn't moved to the row's baseline, as nothing in it is on a line of the row's.
                y: location.y + if p.align == CellAlign::Baseline { 0.0 } else { shift },
            },
            &mut candidates,
        );
        candidates
    }

    /// How far down cell `k`'s content in flow reaches, with the cell's own edge under it.
    pub(super) fn content_bottom(&self, k: NodeId) -> f32 {
        let style = self.boxes.style_at(k);
        let calc = |v, b| self.boxes.resolve_calc(v, b);
        let edges = style.padding.resolve_or_zero(None, calc) + style.border.resolve_or_zero(None, calc);
        let content = self.boxes.kids_of(k).iter().filter(|&&c| !self.boxes.out_of_flow(c));
        // As it was laid out: kept from the last time, it's still where its alignment moved it then.
        let moved = self.boxes.shifted_down(k);
        content
            .map(|&c| {
                let l = self.boxes.layout(c);
                l.location.y - moved + l.size.height + l.margin.bottom
            })
            .fold(0.0, f32::max)
            + edges.bottom
    }

    /// Moves cell `k`'s content in flow `shift` down from where the cell laid it out.
    fn shift_content(&mut self, k: NodeId, shift: f32) {
        let by = shift - self.boxes.shifts.get(&k).copied().unwrap_or(0.0);
        if by == 0.0 {
            return;
        }
        if shift == 0.0 {
            self.boxes.shifts.remove(&k);
        } else {
            self.boxes.shifts.insert(k, shift);
        }
        // What's in it is placed in its own writing mode's frame.
        let (across, down) = self.boxes.down_in(k);
        for i in 0..self.boxes.kids_of(k).len() {
            let c = self.boxes.kids_of(k)[i];
            if !self.boxes.out_of_flow(c) {
                let mut layout = *self.boxes.layout(c);
                layout.location.x += by * across;
                layout.location.y += by * down;
                self.set_unrounded_layout(c, &layout);
            }
        }
    }
}

/// Passes on the boxes `out` left to be placed by one further out, `at` being where the box that left them is.
fn bubble(mut out: LayoutOutput, at: Point<f32>, candidates: &mut OofCandidates) {
    if !out.oof_candidates.is_empty() {
        out.oof_candidates.translate(at);
        candidates.append(&mut out.oof_candidates);
    }
}

impl Boxes {
    /// Whether cell `n` is empty and says not to be drawn then.
    fn hides_empty(&self, n: NodeId) -> bool {
        self.table(n).is_some_and(|t| t.hide_empty) && self.empty_cell(n)
    }
}
