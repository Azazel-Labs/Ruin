//! What the `::-webkit-scrollbar` rules of a page of the web's make of a scroll container's scroll bars.

use super::{ComputedStyle, Display};
use crate::style::WEB;
use crate::style::values::{LengthCtx, Root, Size};
use std::sync::Arc;

/// How thick a bar is that its rules give no size, in CSS pixels.
const AUTO: f32 = 12.0;

/// A box of one scroll bar, from the lowest to the topmost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarBox {
    /// All of it.
    Lane,
    /// What the thumb goes along.
    Track,
    /// The track before the thumb, and after it.
    Before,
    After,
    /// The button at the start of the lane, and at its end.
    StartButton,
    EndButton,
    Thumb,
}

impl BarBox {
    pub const ALL: [BarBox; 7] = [
        BarBox::Lane,
        BarBox::Track,
        BarBox::Before,
        BarBox::After,
        BarBox::StartButton,
        BarBox::EndButton,
        BarBox::Thumb,
    ];
}

/// What the mouse does to a box of a scroll bar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarState {
    #[default]
    Rest,
    /// It's over it.
    Hover,
    /// It presses it.
    Active,
}

impl BarState {
    pub const ALL: [BarState; 3] = [BarState::Rest, BarState::Hover, BarState::Active];
}

/// The styles of the boxes of a scroll container's bars, each `None` where no rule is for it.
#[derive(Clone, Debug, PartialEq)]
pub struct WebBars {
    /// The vertical bar's and the horizontal one's: by [`BarBox`], then by [`BarState`].
    pub(crate) boxes: [[[Option<Arc<ComputedStyle>>; 3]; 7]; 2],
    /// Where the two meet.
    pub(crate) corner: Option<Arc<ComputedStyle>>,
    /// What their lengths are of.
    pub(crate) root: Root,
    pub(crate) viewport: (f32, f32),
}

impl WebBars {
    fn style(&self, vertical: bool, of: BarBox, state: BarState) -> Option<&ComputedStyle> {
        self.boxes[usize::from(!vertical)][of as usize][state as usize].as_deref()
    }

    /// The style `of` one bar is drawn in: `None` for nothing to draw.
    pub fn of(&self, vertical: bool, of: BarBox, state: BarState) -> Option<&ComputedStyle> {
        self.style(vertical, of, state).filter(|s| s.display != Display::None)
    }

    /// What's drawn where the two bars meet.
    pub fn corner(&self) -> Option<&ComputedStyle> {
        self.corner.as_deref().filter(|s| s.display != Display::None)
    }

    /// What lengths in `style`, one of these, are of.
    pub fn length_ctx(&self, style: &ComputedStyle) -> LengthCtx {
        style.length_ctx(self.root, self.viewport)
    }

    /// How thick a bar is: 0 for one that isn't there.
    pub fn thickness(&self, vertical: bool) -> f32 {
        let Some(style) = self.style(vertical, BarBox::Lane, BarState::Rest) else {
            return AUTO;
        };
        if style.display == Display::None {
            return 0.0;
        }
        self.size(style, vertical).unwrap_or(AUTO).max(0.0)
    }

    /// `style`'s width, or its height, in pixels, with the least and the most it may be: `None` when it says none.
    pub fn size(&self, style: &ComputedStyle, width: bool) -> Option<f32> {
        let ctx = self.length_ctx(style);
        let px = |size: &Size| match size {
            Size::Length(l) => l.to_px(&ctx),
            _ => None,
        };
        let [size, min, max] = match width {
            true => [&style.width, &style.min_width, &style.max_width],
            false => [&style.height, &style.min_height, &style.max_height],
        }
        .map(px);
        let size = match (size, max) {
            (Some(size), Some(max)) => Some(size.min(max)),
            (size, _) => size,
        };
        match (size, min) {
            (Some(size), Some(min)) => Some(size.max(min)),
            (size, min) => size.or(min.filter(|&m| m > 0.0)),
        }
    }

    /// Whether what's laid out is the same with `a`'s bars as with `b`'s.
    pub(super) fn same_room(a: Option<&Self>, b: Option<&Self>) -> bool {
        let room = |bars: Option<&Self>| bars.map(|b| [b.thickness(true), b.thickness(false)]);
        room(a) == room(b)
    }
}

impl ComputedStyle {
    /// The scroll bars that a page of the web's gives this scroll container with `::-webkit-scrollbar` rules, in place of
    /// Ruin's: only the browser component's pages have any.
    #[inline]
    pub fn web_bars(&self) -> Option<&WebBars> {
        self.generated.as_ref().filter(|_| WEB)?.bars.as_deref()
    }
}
