//! `text-fit`: lines scaled to fill their width.

/// `text-fit`: whether a block's lines grow or shrink to fill their width once broken, which, and how far.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextFit {
    pub mode: FitMode,
    pub lines: FitLines,
    /// The most a line grows (`grow`), or the least it shrinks to (`shrink`), as a factor: `None` for no limit.
    pub limit: Option<f32>,
}

/// `text-fit`'s first keyword.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitMode {
    #[default]
    None,
    Grow,
    Shrink,
}

/// `text-fit`'s second keyword: which lines are scaled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FitLines {
    /// Every line by one factor, the smallest any takes.
    #[default]
    Consistent,
    /// Each line by its own, but the last and those ending in a forced break.
    PerLine,
    /// Each line by its own.
    PerLineAll,
    /// The whole text by one factor, wrapped again at each size, the largest that fits the box's width and
    /// height: Ruin's own `box`, not CSS's.
    Box,
}
