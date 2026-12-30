//! `line-clamp`: `max-lines`, `block-ellipsis` and `continue`, and the legacy box that `-webkit-line-clamp` came with.

use super::{ComputedStyle, Display, FlexDirection};
use std::num::NonZeroU16;
use std::sync::Arc;

/// `continue`: what becomes of content past the point where a block is clamped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Continue {
    /// The block isn't clamped.
    #[default]
    Normal,
    /// It takes no room and isn't drawn.
    Collapse,
    /// As `collapse`, in a `display: -webkit-box` only where `-webkit-box-orient` is `vertical`.
    Legacy,
}

/// `block-ellipsis` (inherited): what the last line before the point of a clamp ends in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BlockEllipsis {
    #[default]
    No,
    /// `…`.
    Ellipsis,
    Text(Arc<str>),
}

impl BlockEllipsis {
    /// The text drawn, or `None` for none.
    pub fn text(&self) -> Option<&str> {
        match self {
            BlockEllipsis::No => None,
            BlockEllipsis::Ellipsis => Some("\u{2026}"),
            BlockEllipsis::Text(s) => Some(s).filter(|s| !s.is_empty()).map(|s| &**s),
        }
    }
}

/// What a block is clamped to: its first so many lines, those that fit its height, or whichever is fewer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClampTo {
    pub lines: Option<u16>,
    pub height: bool,
}

/// `max-lines`, `continue`, and whether the box is a legacy one (`display: -webkit-box`) and which way that goes
/// (`-webkit-box-orient`). Not inherited.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LineClamp {
    pub lines: Option<NonZeroU16>,
    pub after: Continue,
    /// `max-lines` with `auto` beside its lines; `auto` alone is no lines.
    pub(crate) height_too: bool,
    legacy: Legacy,
}

/// `display: -webkit-box`, and its orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Legacy(u8);

const BOXED: u8 = 1;
const VERTICAL: u8 = 2;

impl LineClamp {
    pub(crate) fn boxed(self) -> bool {
        self.legacy.0 & BOXED != 0
    }

    pub(crate) fn vertical(self) -> bool {
        self.legacy.0 & VERTICAL != 0
    }

    pub(crate) fn set_boxed(&mut self, on: bool) {
        self.legacy.0 = self.legacy.0 & !BOXED | if on { BOXED } else { 0 };
    }

    pub(crate) fn set_vertical(&mut self, on: bool) {
        self.legacy.0 = self.legacy.0 & !VERTICAL | if on { VERTICAL } else { 0 };
    }

    /// What it clamps the box to, or `None` when it doesn't.
    pub(crate) fn to(self) -> Option<ClampTo> {
        let clamps = match self.after {
            Continue::Normal => false,
            Continue::Collapse => true,
            // Without the legacy box it clamps too, where a browser's needs one.
            Continue::Legacy => !self.boxed() || self.vertical(),
        };
        clamps.then(|| ClampTo {
            lines: self.lines.map(NonZeroU16::get),
            height: self.lines.is_none() || self.height_too,
        })
    }
}

impl ComputedStyle {
    /// Computes the `display` a legacy box has: a block's where it's clamped, else a flex container's, its items
    /// in a row or, `vertical`, in a column.
    pub(crate) fn finish_legacy_box(&mut self) {
        let clamp = self.line_clamp;
        if !clamp.boxed() {
            return;
        }
        if clamp.vertical() && clamp.to().is_some() {
            match self.display {
                Display::Flex => self.display = Display::FlowRoot,
                Display::InlineFlex => self.display = Display::InlineBlock,
                _ => {}
            }
        } else if clamp.vertical() {
            self.flex_direction = match self.flex_direction {
                FlexDirection::RowReverse | FlexDirection::ColumnReverse => FlexDirection::ColumnReverse,
                _ => FlexDirection::Column,
            };
        }
    }

    /// What the box is clamped to, if anything: only a box of lines and blocks is, not one of columns, flex items or a grid.
    #[inline]
    pub fn clamped_to(&self) -> Option<ClampTo> {
        let to = self.line_clamp.to()?;
        let holds_blocks = !matches!(
            self.display,
            Display::Flex
                | Display::InlineFlex
                | Display::Grid
                | Display::InlineGrid
                | Display::GridLanes
                | Display::InlineGridLanes
        );
        (holds_blocks && !self.is_multicol()).then_some(to)
    }

    /// The text that its clamp ends in, if any.
    pub fn block_ellipsis(&self) -> Option<&str> {
        self.text_spacing().block_ellipsis.text()
    }
}
