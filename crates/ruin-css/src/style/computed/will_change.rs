//! `will-change`: what a box is made in advance, as a property is about to change.

/// What the properties a `will-change` names would make of the box once they have a value other than their initial
/// one, which CSS has it be at once. Everything else a browser may do about it is up to the browser, and Ruin does
/// nothing: its boxes are drawn the same way whether or not they're about to change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WillChange(u8);

crate::cook::wire::wire! { struct WillChange(a) }

impl WillChange {
    const STACKS: u8 = 1;
    const HOLDS_FIXED: u8 = 1 << 1;
    const POSITION: u8 = 1 << 2;
    const Z_INDEX: u8 = 1 << 3;

    /// Counts property `name`, in lowercase.
    pub fn add(&mut self, name: &str) {
        self.0 |= match name.strip_prefix("-webkit-").unwrap_or(name) {
            "transform" | "translate" | "rotate" | "scale" | "offset" | "offset-path" | "perspective"
            | "transform-style" | "filter" | "backdrop-filter" | "effect" | "contain" | "content-visibility" => {
                Self::STACKS | Self::HOLDS_FIXED
            }
            "opacity"
            | "isolation"
            | "mix-blend-mode"
            | "clip-path"
            | "mask"
            | "mask-image"
            | "mask-border"
            | "mask-border-source"
            | "view-transition-name" => Self::STACKS,
            "position" => Self::STACKS | Self::POSITION,
            "z-index" => Self::Z_INDEX,
            _ => 0,
        };
    }

    /// A stacking context.
    pub fn stacks(self) -> bool {
        self.0 & Self::STACKS != 0
    }

    /// The containing block of every absolute and fixed box in it.
    pub fn holds_fixed(self) -> bool {
        self.0 & Self::HOLDS_FIXED != 0
    }

    /// The containing block of the absolute boxes in it, by `position`.
    pub fn position(self) -> bool {
        self.0 & Self::POSITION != 0
    }

    /// A stacking context where a `z-index` applies: a positioned box, or an item of a flex or grid container.
    pub fn z_index(self) -> bool {
        self.0 & Self::Z_INDEX != 0
    }
}
