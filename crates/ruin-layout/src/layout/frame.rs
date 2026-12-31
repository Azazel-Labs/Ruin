//! Writing modes in layout: each box is laid out by `ruin::flow`'s horizontal algorithms in the frame of the box
//! holding it, where its inline axis runs across and its blocks stack down, and its place is turned back onto
//! the page as it's read out (see [`Frame::place`]).

use crate::flow::{Point, Rect, Size, Style};
use crate::style::computed::WritingMode;

/// How a box's flow-relative axes lie on the page: which way its lines run and its blocks stack. A box is laid
/// out as if horizontal, its inline axis across and its blocks down, and read out by its frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Frame {
    /// Lines across, blocks down (`horizontal-tb`).
    #[default]
    Page,
    /// Lines down, blocks rightwards (`vertical-lr`): the page's axes swapped.
    Lr,
    /// Lines down, blocks leftwards (`vertical-rl`, `sideways-rl`): turned a quarter clockwise.
    Rl,
    /// Lines up, blocks rightwards (`sideways-lr`): turned a quarter counterclockwise.
    Up,
}

impl Frame {
    /// The frame of writing mode `m`.
    pub fn of(m: WritingMode) -> Frame {
        match m {
            WritingMode::HorizontalTb => Frame::Page,
            WritingMode::VerticalLr => Frame::Lr,
            WritingMode::VerticalRl | WritingMode::SidewaysRl => Frame::Rl,
            WritingMode::SidewaysLr => Frame::Up,
        }
    }

    /// Whether its lines run up or down the page.
    pub fn vertical(self) -> bool {
        self != Frame::Page
    }

    /// The page side each of its own sides is, top, right, bottom and left (block-start, inline-end, block-end and
    /// inline-start, left to right), as `[top, right, bottom, left]` counts them.
    pub fn sides(self) -> [usize; 4] {
        match self {
            Frame::Page => [0, 1, 2, 3],
            Frame::Lr => [3, 2, 1, 0],
            Frame::Rl => [1, 2, 3, 0],
            Frame::Up => [3, 0, 1, 2],
        }
    }

    /// What a step along `outer`'s blocks is along this frame's lines, and along its blocks: 1, -1 or 0.
    pub fn along_blocks_of(self, outer: Frame) -> (f32, f32) {
        let (_, step) = outer.axes();
        let (lines, blocks) = self.axes();
        (dot(step, lines), dot(step, blocks))
    }

    /// Which way on the page its lines run and its blocks stack.
    fn axes(self) -> ((f32, f32), (f32, f32)) {
        match self {
            Frame::Page => ((1.0, 0.0), (0.0, 1.0)),
            Frame::Lr => ((0.0, 1.0), (1.0, 0.0)),
            Frame::Rl => ((0.0, 1.0), (-1.0, 0.0)),
            Frame::Up => ((0.0, -1.0), (1.0, 0.0)),
        }
    }

    /// Whether its lines, and its blocks, go the other way than what they lie along in `outer`.
    pub fn flipped_in(self, outer: Frame) -> Size<bool> {
        let ((lines, blocks), (outer_lines, outer_blocks)) = (self.axes(), outer.axes());
        let against = |a| dot(a, outer_lines) + dot(a, outer_blocks) < 0.0;
        Size {
            width: against(lines),
            height: against(blocks),
        }
    }

    /// Sides on the page, as this frame has them.
    pub fn sides_in<T: Copy>(self, r: Rect<T>) -> Rect<T> {
        let page = [r.top, r.right, r.bottom, r.left];
        let s = self.sides();
        Rect {
            top: page[s[0]],
            right: page[s[1]],
            bottom: page[s[2]],
            left: page[s[3]],
        }
    }

    /// Its own sides, on the page.
    pub fn sides_out<T: Copy>(self, r: Rect<T>) -> Rect<T> {
        let mut page = [r.top, r.right, r.bottom, r.left];
        let own = page;
        for (k, &s) in self.sides().iter().enumerate() {
            page[s] = own[k];
        }
        Rect {
            top: page[0],
            right: page[1],
            bottom: page[2],
            left: page[3],
        }
    }

    /// A size on the page, as this frame has it, or the other way: the same either way.
    pub fn size<T>(self, s: Size<T>) -> Size<T> {
        if self.vertical() { s.transpose() } else { s }
    }

    /// Style `s`, whose sides and sizes are the page's, with this frame's.
    pub fn style(self, s: &Style) -> Style {
        let mut t = s.clone();
        if self == Frame::Page {
            return t;
        }
        t.contain_intrinsic = s.contain_intrinsic.transpose();
        t.margin = self.sides_in(s.margin);
        t.padding = self.sides_in(s.padding);
        t.border = self.sides_in(s.border);
        t.inset = self.sides_in(s.inset);
        t.size = s.size.transpose();
        t.min_size = s.min_size.transpose();
        t.max_size = s.max_size.transpose();
        t.overflow = s.overflow.transpose();
        t.scrollbars = s.scrollbars.transpose();
        t.aspect_ratio = s.aspect_ratio.map(|r| 1.0 / r);
        t
    }

    /// Where a box at `at`, `size` big in this frame, is on the page, from the border box it's in, `outer` big in
    /// this frame: its top left and size there.
    pub fn place(self, at: Point<f32>, size: Size<f32>, outer: Size<f32>) -> (Point<f32>, Size<f32>) {
        let turned = size.transpose();
        match self {
            Frame::Page => (at, size),
            Frame::Lr => (Point { x: at.y, y: at.x }, turned),
            Frame::Rl => (
                Point {
                    x: outer.height - at.y - size.height,
                    y: at.x,
                },
                turned,
            ),
            Frame::Up => (
                Point {
                    x: at.y,
                    y: outer.width - at.x - size.width,
                },
                turned,
            ),
        }
    }
}

/// How far `a` goes along `b`.
fn dot(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_their_writing_modes_sides() {
        for m in [
            WritingMode::HorizontalTb,
            WritingMode::VerticalRl,
            WritingMode::VerticalLr,
            WritingMode::SidewaysRl,
            WritingMode::SidewaysLr,
        ] {
            assert_eq!(Frame::of(m).sides(), m.sides(false), "{m:?}");
        }
    }

    #[test]
    fn sides_go_in_and_back_out() {
        let r = Rect {
            top: 1.0,
            right: 2.0,
            bottom: 3.0,
            left: 4.0,
        };
        for f in [Frame::Page, Frame::Lr, Frame::Rl, Frame::Up] {
            assert_eq!(f.sides_out(f.sides_in(r)), r, "{f:?}");
        }
        // Vertical-rl: block-start (its top) is the page's right, inline-start (its left) the page's top.
        let rl = Frame::Rl.sides_in(r);
        assert_eq!((rl.top, rl.left, rl.bottom, rl.right), (2.0, 1.0, 4.0, 3.0));
    }

    #[test]
    fn places_turn_onto_the_page() {
        let (at, size) = (
            Point { x: 10.0, y: 20.0 },
            Size {
                width: 30.0,
                height: 40.0,
            },
        );
        let outer = Size {
            width: 200.0,
            height: 100.0,
        };
        let turned = Size {
            width: 40.0,
            height: 30.0,
        };
        assert_eq!(Frame::Lr.place(at, size, outer), (Point { x: 20.0, y: 10.0 }, turned));
        // Blocks from the right: 100 across on the page, the box's block-start 20 in from it.
        assert_eq!(Frame::Rl.place(at, size, outer), (Point { x: 40.0, y: 10.0 }, turned));
        // Lines from the bottom: 200 down on the page.
        assert_eq!(Frame::Up.place(at, size, outer), (Point { x: 20.0, y: 160.0 }, turned));
    }
}
