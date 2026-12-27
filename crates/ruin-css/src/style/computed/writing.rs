//! `writing-mode`, `text-orientation` and `text-combine-upright`: which way lines run and stack, and how
//! characters stand in them.

use super::{ComputedStyle, TextDirection};

/// `writing-mode` (inherited): whether lines run across (horizontal) or down (vertical), and which way they stack.
///
/// The inline axis is the one text runs along; the block axis the one lines and blocks stack along. In the
/// vertical modes the inline axis is the page's vertical: lines are columns, stacked right to left (`*-rl`) or
/// left to right (`*-lr`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WritingMode {
    /// Lines run left to right (or right to left in `direction: rtl`), stacked top to bottom.
    #[default]
    HorizontalTb,
    /// Lines run top to bottom, stacked right to left; horizontal script is turned a quarter clockwise and
    /// upright scripts (Han, kana, Hangul) stand upright, as `text-orientation` says.
    VerticalRl,
    /// Lines run top to bottom, stacked left to right, characters set as in `vertical-rl`.
    VerticalLr,
    /// As `vertical-rl`, but every character is turned a quarter clockwise, as horizontal text turned whole.
    SidewaysRl,
    /// Lines run bottom to top, stacked left to right; every character is turned a quarter counterclockwise.
    SidewaysLr,
}

impl WritingMode {
    /// Whether the inline axis is the page's vertical one.
    #[inline]
    pub fn is_vertical(self) -> bool {
        self != WritingMode::HorizontalTb
    }

    /// Whether the block axis runs right to left: lines stack from the right.
    #[inline]
    pub fn blocks_from_right(self) -> bool {
        matches!(self, WritingMode::VerticalRl | WritingMode::SidewaysRl)
    }

    /// Whether every character is set sideways whatever `text-orientation` says.
    #[inline]
    pub fn is_sideways(self) -> bool {
        matches!(self, WritingMode::SidewaysRl | WritingMode::SidewaysLr)
    }

    /// The physical sides (0 top, 1 right, 2 bottom, 3 left) of a box of this writing mode and direction that its
    /// flow-relative sides stand for: `[block-start, inline-end, block-end, inline-start]`. That's the order of
    /// the physical sides of a horizontal left-to-right box, which this maps them from.
    pub fn sides(self, rtl: bool) -> [usize; 4] {
        let (block_start, inline_start) = match self {
            WritingMode::HorizontalTb => (0, if rtl { 1 } else { 3 }),
            WritingMode::VerticalRl | WritingMode::SidewaysRl => (1, if rtl { 2 } else { 0 }),
            WritingMode::VerticalLr => (3, if rtl { 2 } else { 0 }),
            WritingMode::SidewaysLr => (3, if rtl { 0 } else { 2 }),
        };
        [block_start, (inline_start + 2) % 4, (block_start + 2) % 4, inline_start]
    }
}

impl ComputedStyle {
    /// The direction the box and its text go by: `direction`, but always `ltr` in vertical lines whose characters all
    /// stand upright (CSS Writing Modes 5.1).
    pub fn used_direction(&self) -> TextDirection {
        let upright = self.text_orientation == TextOrientation::Upright
            && self.writing_mode.is_vertical()
            && !self.writing_mode.is_sideways();
        if upright { TextDirection::Ltr } else { self.direction }
    }
}

/// `text-orientation` (inherited): how characters stand in vertical lines. It has no effect in horizontal ones,
/// nor in the `sideways-*` writing modes, which set every character sideways.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextOrientation {
    /// Upright scripts (Han, kana, Hangul and the like) upright, the rest turned a quarter clockwise.
    #[default]
    Mixed,
    /// Every character upright, horizontal script too (one below the next).
    Upright,
    /// Every character turned a quarter clockwise, as horizontal text turned whole. `sideways-right` is its old
    /// name.
    Sideways,
}

/// `text-combine-upright` (inherited): whether a run of characters in a vertical line is set upright across it,
/// in the space of one character, as a date's digits are in vertical Japanese.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextCombine {
    #[default]
    None,
    /// The element's text, all of it, set horizontally in one character's space (squeezed to fit if wider).
    All,
}
