//! CSS Inline Layout's `text-box-trim` and `text-box-edge`: trimming a block's first and last lines to the edges of
//! its text instead of their half-leading, so text sits in its box by what it looks like.

/// `text-box-trim` (not inherited): which of a block's lines, the first's block-start side or the last's block-end
/// side, are trimmed to the edges `text-box-edge` names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextBoxTrim {
    #[default]
    None,
    TrimStart,
    TrimEnd,
    TrimBoth,
}

impl TextBoxTrim {
    /// Whether the first line's block-start side is trimmed.
    pub fn start(self) -> bool {
        matches!(self, TextBoxTrim::TrimStart | TextBoxTrim::TrimBoth)
    }

    /// Whether the last line's block-end side is trimmed.
    pub fn end(self) -> bool {
        matches!(self, TextBoxTrim::TrimEnd | TextBoxTrim::TrimBoth)
    }
}

/// `text-box-trim` (not inherited) and `text-box-edge` (inherited).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextBox {
    pub trim: TextBoxTrim,
    pub edge: TextBoxEdge,
}

impl TextBox {
    /// What a child takes from it: its edges, not its trim.
    pub fn inherited(self) -> TextBox {
        TextBox {
            edge: self.edge,
            ..TextBox::default()
        }
    }
}

/// One edge `text-box-edge` names.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextEdge {
    /// The font's ascent (over) or descent (under).
    #[default]
    Text,
    /// The top of its capital letters (over only).
    Cap,
    /// The top of its lowercase letters (over only).
    Ex,
    /// The baseline (under only).
    Alphabetic,
    /// The ideographic em box's over or under side.
    Ideographic,
    /// The ideographic character face's over or under side: where CJK characters' ink goes.
    IdeographicInk,
    /// Ruin's own: the ink of the glyphs on the line itself, the top of the first line's tallest glyph (over) or the
    /// bottom of the last line's deepest (under), so text sits in its box by what's drawn, whatever its font says.
    Ink,
}

/// `text-box-edge` (inherited): the over edge a trimmed first line's block-start side goes to, and the under edge
/// a trimmed last line's block-end side goes to. `auto` is `text text`: Ruin has no `line-fit-edge`, whose initial
/// `leading` `auto` would otherwise follow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextBoxEdge {
    pub over: TextEdge,
    pub under: TextEdge,
}
