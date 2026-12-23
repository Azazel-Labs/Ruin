//! Reading a multi-column box's content out into its columns (see `boxes::multicol`): the boxes and lines laid
//! out as one column are moved where the box's [`Plan`] puts them.

use super::*;

/// How much a box or line may start above a column's start and be taken as in it: what adding up positions
/// down the page in `f32` may be off by.
const SLACK: f32 = 0.05;

/// The multi-column box whose content is being read out (`root`): its plan, among [`Boxes::plans`], and where
/// its content box's top is on the page.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cols {
    pub(crate) plan: usize,
    pub(crate) root: crate::flow::NodeId,
    pub(crate) y: f32,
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

impl Walk<'_> {
    /// Where box `child` of `node`, at `rect` as laid out in one column, goes in the columns being read out.
    pub(crate) fn place_in_columns(&self, node: crate::flow::NodeId, child: crate::flow::NodeId, rect: Rect) -> Placed {
        let Some(c) = self.cols else {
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
            Kind::TextBox(..) => true,
            _ => !boxes.kids_of(child).is_empty(),
        };
        let broken = breaks && rect.bottom() - c.y > col.end + SLACK;
        if broken {
            Placed {
                rect: Rect::new(moved.x, moved.y, moved.w, (col.end - (rect.y - c.y)).max(0.0)),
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
    /// `rect` (its `index`) and its content box `top` below that, and records the rules between them. What's in
    /// it doesn't reach the page's bottom: the box is as tall as its columns.
    pub(crate) fn enter_columns(&mut self, n: crate::flow::NodeId, rect: Rect, top: f32, index: usize) {
        let boxes = self.boxes;
        let Some((dom, _)) = boxes.multicol(n) else { return };
        let Some(plan) = boxes.plans().iter().position(|p| p.dom == dom) else {
            return;
        };
        self.clipped = true;
        let from = self.out.rules.len() as u32;
        self.out.rules.extend(
            boxes.plans()[plan]
                .rules
                .iter()
                .map(|r| Rect::new(rect.x + r.x, rect.y + r.y, 0.0, r.h)),
        );
        if self.out.rules.len() as u32 > from {
            self.out.columns.push((index as u32, from..self.out.rules.len() as u32));
        }
        self.cols = Some(Cols {
            plan,
            root: n,
            y: rect.y + top,
        });
    }
}

impl LayoutResult {
    /// The rules between multi-column box `b`'s columns (`column-rule`), each a line down the middle of a gap: `x`
    /// across the page and from `y` down `h` (`w` is 0).
    pub fn column_rules(&self, b: usize) -> &[Rect] {
        let i = self.columns.partition_point(|(at, _)| (*at as usize) < b);
        match self.columns.get(i) {
            Some((at, r)) if *at as usize == b => &self.rules[r.start as usize..r.end as usize],
            _ => &[],
        }
    }
}
