//! `resize`: which ways a user can resize a box by the grip in its corner.

/// `resize`: which ways a user can resize a scroll container or text area, by the grip in its corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Resize {
    #[default]
    None,
    Both,
    Horizontal,
    Vertical,
    /// Across its lines.
    Block,
    /// Along its lines.
    Inline,
}

impl Resize {
    /// Whether it can be resized across and down, in a box whose lines are `vertical` or not.
    pub fn axes(self, vertical: bool) -> [bool; 2] {
        match self {
            Resize::None => [false, false],
            Resize::Both => [true, true],
            Resize::Horizontal => [true, false],
            Resize::Vertical => [false, true],
            Resize::Block => [vertical, !vertical],
            Resize::Inline => [!vertical, vertical],
        }
    }
}
