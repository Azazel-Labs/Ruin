//! Reading a multi-column box's content out into its columns (see `boxes::multicol`): the boxes and lines laid
//! out as one column are moved where the box's [`Plan`] puts them.

use super::*;

/// How much a box or line may start above a column's start and be taken as in it: what adding up positions
/// down the page in `f32` may be off by.
const SLACK: f32 = 0.05;

/// The most pieces a page's boxes have in columns after their first: each is drawn by itself, and a box could have as many as
/// there are columns. Past them, a box is drawn in the columns that there were pieces for, and the page's author is told.
pub(crate) const MOST_PIECES: usize = 1 << 14;

/// The multi-column box whose content is being read out (`root`): its plan, among [`Boxes::plans`], and where
/// its content box's top is on the page.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cols {
    pub(crate) plan: usize,
    pub(crate) root: crate::flow::NodeId,
    pub(crate) y: f32,
    /// The column containing the start of an absolutely positioned box's containing block.
    anchor: Option<usize>,
}

/// Where a box read out in a multi-column box goes.
pub(crate) struct Placed {
    /// Its border box on the page: in the column it starts in, as tall as what of it fits there when it's
    /// broken across columns.
    pub(crate) rect: Rect,
    /// Where its children are read from, and the columns they're moved into, if it's broken: they're placed
    /// one by one. Otherwise it's moved whole, and what's in it with it.
    pub(crate) origin: (f32, f32),
    pub(crate) cols: Option<Cols>,
}

impl Col {
    /// An auto-height grid or flex fragment consumes the remaining column
    /// space at a break. The final fragment keeps its content height.
    fn fragment_end(&self, bottom: f32, expand: bool) -> f32 {
        if expand && bottom > self.end + SLACK {
            self.end.max(self.start + self.height)
        } else {
            self.end.min(bottom)
        }
    }
}

impl LayoutResult {
    /// Whether any box continues into another column.
    #[doc(hidden)]
    pub fn has_continuations(&self) -> bool {
        !self.continuations.is_empty()
    }

    /// Whether box `i` is in as many pieces as box `j` in `new`, each in the same place from its first.
    #[doc(hidden)]
    #[inline]
    pub fn same_pieces(&self, i: usize, new: &LayoutResult, j: usize) -> bool {
        (self.continuations.is_empty() && new.continuations.is_empty())
            || self.continuations(i).eq(new.continuations(j))
    }

    /// The remaining pieces of a border box, relative to its first fragment.
    #[doc(hidden)]
    pub fn continuations(&self, i: usize) -> impl Iterator<Item = Rect> + Clone + '_ {
        let at = self.continuations.partition_point(|&(id, _)| (id as usize) < i);
        self.continuations[at..]
            .iter()
            .take_while(move |&&(id, _)| id as usize == i)
            .map(|&(_, rect)| rect)
    }

    /// The first box that isn't in all the columns it reaches, as the page has too many pieces (see [`MOST_PIECES`]).
    #[doc(hidden)]
    pub fn cut_short(&self) -> Option<NodeId> {
        self.cut_short
    }

    /// Adds the pieces of box `node`, the next one read out, in the `columns` after its first.
    #[allow(clippy::too_many_arguments)]
    fn continue_box(
        &mut self,
        node: NodeId,
        columns: &[Col],
        first: &Col,
        y: f32,
        bottom: f32,
        width: f32,
        expand: bool,
    ) {
        let index = self.boxes.len() as u32;
        let at = columns.partition_point(|c| c.start <= first.start);
        for c in &columns[at..] {
            if c.start + SLACK >= bottom {
                break;
            }
            if self.continuations.len() >= MOST_PIECES {
                self.cut_short.get_or_insert(node);
                break;
            }
            let h = c.fragment_end(bottom, expand) - c.start;
            if h > 0.0 {
                self.continuations
                    .push((index, Rect::new(c.dx - first.dx, c.start + c.dy - y, width, h)));
            }
        }
    }
}

impl Walk<'_> {
    /// Where box `child` of `node`, at `rect` as laid out in one column, goes in the columns being read out.
    pub(crate) fn place_in_columns(
        &mut self,
        node: crate::flow::NodeId,
        child: crate::flow::NodeId,
        rect: Rect,
    ) -> Placed {
        let Some(mut c) = self.cols else {
            return Placed {
                rect,
                origin: (rect.x, rect.y),
                cols: None,
            };
        };
        let boxes = self.boxes;
        let plan = &boxes.plans()[c.plan];
        // The boxes the multi-column box holds out of flow are placed against it, and its spanners where they go.
        let placed = node == c.root
            && (boxes.out_of_flow(child)
                || match boxes.kind(child) {
                    Kind::Element(dom) | Kind::TextBox(dom, _) => plan.spanners.contains(&dom),
                    _ => false,
                });
        // CSS Break §2.1: an absolutely positioned box has an independent flow. Start at its
        // containing block's column, even if earlier breaks left part of that column empty.
        if !placed && let Some((height, pitch)) = plan.parallel {
            let y = rect.y - c.y;
            if c.anchor.is_none()
                && boxes.style(child).position == crate::flow::Position::Absolute
                && boxes.can_slice(child, height)
            {
                let parent = y - boxes.layout(child).location.y;
                c.anchor = Some(
                    plan.columns
                        .partition_point(|col| col.start <= parent + SLACK)
                        .saturating_sub(1),
                );
            }
            if let Some(i) = c.anchor {
                return self.place_parallel(child, rect, c, plan.columns[i], height, pitch);
            }
        }
        let col = plan.column_at(rect.y - c.y + SLACK);
        let (Some(col), false) = (col, placed) else {
            return Placed {
                rect,
                origin: (rect.x, rect.y),
                cols: None,
            };
        };
        let moved = Rect::new(rect.x + col.dx, rect.y + col.dy, rect.w, rect.h);
        // Text alone in a box is the box's own, not a child's: its lines are what's broken.
        let breaks = match boxes.kind(child) {
            Kind::Text(_) => false,
            Kind::TextBox(..) | Kind::Element(_) => boxes.style(child).position != crate::flow::Position::Fixed,
            _ => !boxes.kids_of(child).is_empty(),
        };
        let broken = breaks && rect.bottom() - c.y > col.end + SLACK;
        if broken {
            use crate::flow::Display;
            let container = |n| {
                matches!(
                    boxes.style(n).display,
                    Display::Flex | Display::Grid | Display::GridLanes
                )
            };
            let expand = boxes.style(child).size.height.is_auto() && (container(child) || container(node));
            let bottom = rect.bottom() - c.y;
            if let Kind::Element(dom) | Kind::TextBox(dom, _) = boxes.kind(child) {
                self.out
                    .continue_box(dom, &plan.columns, col, moved.y - c.y, bottom, rect.w, expand);
            }
            Placed {
                rect: Rect::new(
                    moved.x,
                    moved.y,
                    moved.w,
                    (col.fragment_end(bottom, expand) - (rect.y - c.y)).max(0.0),
                ),
                origin: (rect.x, rect.y),
                cols: Some(c),
            }
        } else if breaks
            && (col.end.is_finite() || plan.parallel.is_some_and(|(height, _)| rect.h <= height + SLACK))
            && !boxes.kids_of(child).is_empty()
            && match boxes.style(child).display {
                crate::flow::Display::Block | crate::flow::Display::FlowRoot => true,
                crate::flow::Display::Grid | crate::flow::Display::GridLanes | crate::flow::Display::Flex => plan
                    .parallel
                    .is_some_and(|(height, _)| rect.h <= height + SLACK && boxes.can_slice(child, height)),
                _ => false,
            }
            && boxes.style(child).overflow.y == crate::flow::Overflow::Visible
            && boxes.multicol(child).is_none()
            && !boxes.style(child).contain.contains(crate::flow::Contain::BLOCK_SIZE)
        {
            // Floats and overflowing children may reach a later column even if
            // their parent has no height at all. Keep their flow coordinates.
            // An oversized box kept whole by the plan moves with all its descendants.
            Placed {
                rect: moved,
                origin: (rect.x, rect.y),
                cols: Some(c),
            }
        } else {
            Placed {
                rect: moved,
                origin: (moved.x, moved.y),
                cols: None,
            }
        }
    }

    /// Break plain boxes at the column edges without contributing breaks to their in-flow siblings.
    fn place_parallel(
        &mut self,
        child: crate::flow::NodeId,
        rect: Rect,
        c: Cols,
        first: Col,
        height: f32,
        pitch: f32,
    ) -> Placed {
        let y = rect.y - c.y - first.start;
        // A negative inset can reach earlier columns, but never a column before the first one.
        let earliest = -(c.anchor.unwrap_or(0) as f32);
        let column = ((y + SLACK) / height).floor().max(earliest);
        let start = column * height;
        let moved = Rect::new(
            rect.x + first.dx + column * pitch,
            rect.y + first.dy - start,
            rect.w,
            rect.h,
        );
        let left = height - (y - start);
        let cuts = ((rect.h - left - SLACK) / height).ceil() as u32;
        let room = MOST_PIECES.saturating_sub(self.out.continuations.len());
        if cuts as usize > room
            && let Kind::Element(dom) | Kind::TextBox(dom, _) = self.boxes.kind(child)
        {
            self.out.cut_short.get_or_insert(dom);
        }
        if cuts > boxes::MOST_COLUMNS || cuts as usize > room {
            return Placed {
                rect: moved,
                origin: (moved.x, moved.y),
                cols: None,
            };
        }
        let index = self.out.boxes.len() as u32;
        for part in 0..cuts {
            let h = (rect.h - left - part as f32 * height).min(height);
            let piece = Rect::new((part + 1) as f32 * pitch, start - y, rect.w, h);
            self.out.continuations.push((index, piece));
        }
        Placed {
            rect: Rect::new(moved.x, moved.y, rect.w, left.min(rect.h)),
            origin: (rect.x, rect.y),
            cols: Some(c),
        }
    }

    /// Read out gap decorations in the same columns as the box and its children. Keep the
    /// original flow coordinates for each fragment, including any gaps lost at a break.
    pub(crate) fn box_gaps(&mut self, node: crate::flow::NodeId, index: usize, flow: Rect, first: Rect) {
        let room = MOST_CELLS - self.out.cells;
        let Some(mut gaps) = self.boxes.gaps(node, room) else {
            return;
        };
        if let Some(c) = self.cols
            && first.h + SLACK < flow.h
            && !gaps.left_out
        {
            let top = flow.y - c.y;
            let plan = &self.boxes.plans()[c.plan];
            let next = plan.columns.partition_point(|col| col.start <= top + SLACK);
            let mut cols = vec![Col {
                start: 0.0,
                end: first.h,
                height: first.h,
                dx: 0.0,
                dy: 0.0,
            }];
            let mut start = first.h;
            for (i, rect) in self.out.continuations(index).enumerate() {
                if c.anchor.is_none()
                    && let Some(col) = plan.columns.get(next + i)
                {
                    start = col.start - top;
                }
                cols.push(Col {
                    start,
                    end: start + rect.h,
                    height: rect.h,
                    dx: rect.x,
                    dy: rect.y - start,
                });
                start += rect.h;
            }
            gaps.in_columns(&cols, room, self.boxes.style(node).display);
        }
        self.out.push_gaps(index as u32, gaps);
    }

    /// Moves text `t`, read out at `rect` as laid out in one column, into the columns being read out: whole, when
    /// its lines are in one, else each line into its own, the text's rect then holding them all.
    pub(crate) fn text_in_columns(&mut self, t: usize) {
        let Some(c) = self.cols else { return };
        let boxes = self.boxes;
        let plan = &boxes.plans()[c.plan];
        let text = &mut self.out.texts[t];
        let Some(p) = text.paragraph.get() else { return };
        let rect = text.rect;
        let col_of = |line: &Line| {
            plan.column_at(rect.y - c.y + line.top + 0.5 * line.height)
                .copied()
                .unwrap_or(Col {
                    start: 0.0,
                    end: f32::INFINITY,
                    height: f32::INFINITY,
                    dx: 0.0,
                    dy: 0.0,
                })
        };
        let first = match p.lines.first() {
            Some(l) => col_of(l),
            None => match plan.column_at(rect.y - c.y + SLACK) {
                Some(col) => *col,
                None => return,
            },
        };
        if p.lines.iter().all(|l| col_of(l) == first) {
            text.rect.x += first.dx;
            text.rect.y += first.dy;
            return;
        }
        // The lines go where their columns are from the first's, each aligned as it was.
        let left = p.lines.iter().map(|l| col_of(l).dx).fold(first.dx, f32::min);
        let right = p.lines.iter().map(|l| col_of(l).dx).fold(first.dx, f32::max);
        let height = p
            .lines
            .iter()
            .map(|l| l.top + l.height + col_of(l).dy - first.dy)
            .fold(0.0, f32::max);
        let (width, align) = (text.align_width, text.align);
        let moved = p.move_lines(height, |l| {
            let col = col_of(l);
            (col.dx - left + l.shift(width, align), col.dy - first.dy)
        });
        text.paragraph = Held::Own(Box::new(moved));
        text.align = crate::text::TextAlign::Left;
        text.rect = Rect::new(rect.x + left, rect.y + first.dy, rect.w + right - left, height);
    }

    /// Starts reading out multi-column box `n`'s content into its columns, if it is one, its border box at
    /// `rect` and its content box `top` below that. What's in it doesn't reach the page's bottom: the box is as
    /// tall as its columns.
    pub(crate) fn enter_columns(&mut self, n: crate::flow::NodeId, rect: Rect, top: f32) {
        let boxes = self.boxes;
        let Some((dom, _)) = boxes.multicol(n) else { return };
        let Some(plan) = boxes.plans().iter().position(|p| p.dom == dom) else {
            return;
        };
        self.clipped = true;
        self.cols = Some(Cols {
            plan,
            root: n,
            anchor: None,
            y: rect.y + top,
        });
    }
}
