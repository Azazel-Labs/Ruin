//! CSS Ruby's properties: where annotations go (`ruby-position`), how a base and its annotation share the width of
//! their column (`ruby-align`), and whether a ruby's annotations are laid out apart or as one (`ruby-merge`).

/// The ruby properties an element has, all inherited, together in three bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ruby {
    pub position: RubyPosition,
    pub align: RubyAlign,
    pub merge: RubyMerge,
}

/// `ruby-position`: which side of its base an annotation goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RubyPosition {
    /// `alternate` (and `alternate over`), the initial value: over the base. Levels of annotation would alternate
    /// sides, but Sprig's rubies have one level (no `rtc`), which goes over.
    #[default]
    AlternateOver,
    /// `alternate under`: under the base, for the one level Sprig's rubies have.
    AlternateUnder,
    Over,
    Under,
}

impl RubyPosition {
    /// Whether the annotation goes under its base, not over it.
    pub fn under(self) -> bool {
        matches!(self, RubyPosition::Under | RubyPosition::AlternateUnder)
    }
}

/// `ruby-align`: where a base or an annotation goes in its column when the other is wider.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RubyAlign {
    Start,
    Center,
    /// Spread out to the column's edges at its justification opportunities (between CJK characters, after
    /// spaces); centered when it has none.
    SpaceBetween,
    /// Spread out as `space-between` does, with half a share of the space before its first character and after
    /// its last, the initial value.
    #[default]
    SpaceAround,
}

/// `ruby-merge`: whether a ruby's annotations are laid out each over its own base, or as one over all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RubyMerge {
    /// Each annotation over its own base, the initial value.
    #[default]
    Separate,
    /// The annotations side by side, as one, over the bases side by side.
    Merge,
    /// Separate where every annotation fits over its base, merged where one is wider than its base.
    Auto,
}
