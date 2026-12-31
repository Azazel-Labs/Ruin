//! Where a flex container's lines and items went, for what's drawn in the gaps between them.

use super::*;

/// Where a flex container's lines are, and the items on each, from its border box's top left (see
/// [`LayoutFlexboxContainer::set_flex_lines`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlexLines {
    /// Whether the items of a line go down and not across.
    pub is_column: bool,
    /// The lines in the order they're filled, whichever way they stack.
    pub lines: Vec<FlexLineItems>,
}

/// One flex line, and its items.
#[derive(Debug, Clone, PartialEq)]
pub struct FlexLineItems {
    /// The line's edges in the cross axis.
    pub cross: Line<f32>,
    /// Each item's margin edges in the main axis, in the order they're placed, whichever way they go. An edge that's
    /// further left or up is the start.
    pub items: Vec<Line<f32>>,
}

impl FlexLines {
    /// Notes the next line laid out.
    pub(super) fn start(&mut self, cross: Line<f32>, len: usize) {
        self.lines.push(FlexLineItems {
            cross,
            items: Vec::with_capacity(len),
        });
    }

    /// Notes an item of the last line, between two margin edges.
    pub(super) fn item(&mut self, a: f32, b: f32) {
        if let Some(line) = self.lines.last_mut() {
            line.items.push(Line {
                start: f32_min(a, b),
                end: f32_max(a, b),
            });
        }
    }

    /// Puts what was noted from the start of each axis on in the order it's filled.
    pub(super) fn finish(&mut self, constants: &AlgoConstants<impl LayoutPartialTree>) {
        if constants.wraps_backwards() {
            self.lines.reverse();
        }
        if constants.is_reversed() {
            for line in &mut self.lines {
                line.items.reverse();
            }
        }
    }
}
