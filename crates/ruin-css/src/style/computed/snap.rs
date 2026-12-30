//! CSS Scroll Snap's properties: a scroll container's `scroll-snap-type` and `scroll-padding`, and its snap
//! areas' `scroll-snap-align`, `scroll-snap-stop` and `scroll-margin`; and its `scroll-behavior`.

use super::ComputedStyle;
use super::Display;
use crate::style::values::Length;
use std::sync::{Arc, LazyLock};

/// Which axes a scroll container snaps in (`scroll-snap-type`'s first keyword), in Ruin's horizontal writing
/// mode: `block` is `y`, `inline` is `x`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapAxis {
    #[default]
    None,
    X,
    Y,
    Both,
}

impl SnapAxis {
    /// Whether it snaps along x (`0`) or y (`1`).
    pub fn has(self, axis: usize) -> bool {
        matches!((self, axis), (SnapAxis::Both, _) | (SnapAxis::X, 0) | (SnapAxis::Y, 1))
    }
}

/// How a snap area lines up with its scroll container's snapport, along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapAlign {
    #[default]
    None,
    Start,
    End,
    Center,
}

/// `scroll-marker-group`: whether a scroll container has a `::scroll-marker-group`, and which side of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerGroup {
    #[default]
    None,
    Before,
    After,
}

/// The scroll snap properties, and the scroll navigation ones beside them (`scroll-marker-group` and the rest); [`crate::style::computed::ComputedStyle::snap`] has them, initial where unset.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ScrollSnap {
    pub axis: SnapAxis,
    /// `mandatory`: a scroll always ends at a snap position; otherwise (`proximity`) only near one.
    pub mandatory: bool,
    /// `scroll-padding`, top, right, bottom, left: `None` is `auto` (0). Percentages are of the scroll
    /// container's padding box.
    pub padding: [Option<Length>; 4],
    /// `scroll-snap-align`, along x then y.
    pub align: [SnapAlign; 2],
    /// `scroll-snap-stop: always`: a scroll can't pass over it.
    pub always: bool,
    /// `scroll-margin`, top, right, bottom, left.
    pub margin: [Length; 4],
    /// `scroll-behavior: smooth`: a scroll container glides where a key, the focus or the app sends it.
    pub smooth: bool,
    /// `scroll-marker-group`: where the group of its content's markers is.
    pub markers: MarkerGroup,
    /// `scroll-marker-group: tabs`: its markers are tabs, of which Tab stops at one, not links.
    pub tabs: bool,
    /// `scroll-target-group: auto`: the links in it are markers of what they link to.
    pub target_group: bool,
    /// `scroll-initial-target: nearest`: its scroll container starts out scrolled to it.
    pub initial_target: bool,
}

impl Default for ScrollSnap {
    fn default() -> ScrollSnap {
        ScrollSnap {
            axis: SnapAxis::None,
            mandatory: false,
            padding: [None; 4],
            align: [SnapAlign::None; 2],
            always: false,
            margin: [Length::ZERO; 4],
            smooth: false,
            markers: MarkerGroup::None,
            tabs: false,
            target_group: false,
            initial_target: false,
        }
    }
}

impl ComputedStyle {
    /// Whether it's a scroll container: its content scrolls on an axis.
    pub fn is_scroller(&self) -> bool {
        (self.overflow_x.scrolls() || self.overflow_y.scrolls()) && self.display != Display::Contents
    }

    /// The scroll snap properties' values.
    pub fn snap(&self) -> &ScrollSnap {
        static INITIAL: LazyLock<ScrollSnap> = LazyLock::new(ScrollSnap::default);
        self.scroll_snap.as_deref().unwrap_or(&INITIAL)
    }

    pub(crate) fn set_snap(&mut self, change: impl FnOnce(&mut ScrollSnap)) {
        let mut s = self.scroll_snap.as_deref().cloned().unwrap_or_default();
        change(&mut s);
        self.scroll_snap = (s != ScrollSnap::default()).then(|| Arc::new(s));
    }
}

/// Which way the scroll buttons of an element with this style scroll, by slot: to its block start, inline start,
/// inline end and block end.
pub fn scroll_sides(style: &ComputedStyle) -> [crate::dom::Side; 4] {
    use crate::dom::Side;
    let [block_start, inline_end, block_end, inline_start] =
        (style.writing_mode).sides(style.direction == super::TextDirection::Rtl);
    [block_start, inline_start, inline_end, block_end].map(|s| [Side::Up, Side::Right, Side::Down, Side::Left][s])
}
