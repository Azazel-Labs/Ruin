//! What forms and overlays ask of a box: whether it's over the page (`overlay`), and `field-sizing`, `resize` and
//! `scrollbar-gutter`.

/// `overlay`: whether an element is drawn over the page, in CSS's top layer, and where among what's there: the
/// document says, as it opens dialogs and popovers ([`crate::dom::Tree::top_layer`]). Its containing block is the
/// viewport's, and nothing it's in clips, moves or fades it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Overlay(u32);

impl Overlay {
    /// In the page, as anything is.
    pub const NONE: Overlay = Overlay(0);
    /// Over the page and all that's over it: Ruin's own menus, pickers and keyboards.
    pub const TOP: Overlay = Overlay(1 << 30);

    /// Over the page at place `at` of the document's top layer (1 or more).
    pub fn at(at: u32) -> Overlay {
        Overlay(at.clamp(1, (1 << 29) - 1) * 2)
    }

    /// Just under this one, for its `::backdrop`.
    pub fn backdrop(self) -> Overlay {
        Overlay(self.0.saturating_sub(1))
    }

    pub fn is_on(self) -> bool {
        self != Overlay::NONE
    }

    /// Where it's drawn among boxes with a `z-index`: over every one that's in the page. Its own orders it only among
    /// others at the same place, as Ruin's own are.
    pub fn z(self, z_index: Option<i32>) -> Option<i64> {
        let z = z_index.map(i64::from);
        if self.is_on() {
            Some((i64::from(self.0) << 32) + z.unwrap_or(0))
        } else {
            z
        }
    }
}

/// `field-sizing`: whether a text field or select is as big as its own rules say (`fixed`), or as what's in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldSizing {
    #[default]
    Fixed,
    Content,
}

/// `resize`: which ways a user can resize a scroll container or text area, by the grip in its corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Resize {
    #[default]
    None,
    Both,
    Horizontal,
    Vertical,
    /// The way lines go on, or along them, by the box's writing mode.
    Block,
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

/// `scrollbar-gutter`: whether a scroll container keeps room for its scrollbar when it shows none (`stable`), and
/// as much on its other side (`both-edges`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScrollbarGutter {
    #[default]
    Auto,
    Stable,
    BothEdges,
}

impl super::ComputedStyle {
    /// Gives an element that's over the page its place there, `at` in the document's top layer if it has one, and
    /// takes it out of flow, as CSS does whatever its `position` says.
    pub(crate) fn finish_overlay(&mut self, at: Option<u32>) {
        if !self.overlay.is_on() {
            return;
        }
        if let Some(at) = at {
            self.overlay = Overlay::at(at);
        }
        if !matches!(self.position, super::Position::Absolute | super::Position::Fixed) {
            self.position = super::Position::Absolute;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A later one is over an earlier one and its backdrop, and Ruin's own over both, and all over any `z-index`.
    #[test]
    fn the_top_layer_is_in_order() {
        let order = [
            Overlay::at(1).backdrop(),
            Overlay::at(1),
            Overlay::at(2).backdrop(),
            Overlay::at(2),
            Overlay::TOP,
        ];
        assert!(order.is_sorted() && Overlay::NONE.z(Some(i32::MAX)) < order[0].z(Some(i32::MIN)));
        assert_eq!(Overlay::NONE.z(None), None);
    }
}
