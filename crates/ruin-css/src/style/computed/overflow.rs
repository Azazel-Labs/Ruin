//! `overflow` and what goes with scrolling: `overscroll-behavior` and `touch-action`.

use super::*;

/// An axis's `overflow`. `Scroll` and `Auto` both scroll; with classic scrollbars (see
/// `Document::set_scrollbar_width`), `Scroll` keeps room for its bar and `Auto` doesn't (a browser keeps room
/// for an `auto` bar once the content overflows).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Visible,
    /// Cuts what overflows this way, and only this way: the box isn't a scroll container, so beside a `visible`
    /// axis the other isn't cut.
    Clip,
    Hidden,
    /// `hidden` on a box whose style scrolls it: with `scroll-snap-type`, `scroll-marker-group`, scroll buttons
    /// or `container-type: scroll-state`. Those
    /// and the app scroll it, but a user's wheel, drag or key doesn't, and it has no scrollbar.
    Held,
    Scroll,
    Auto,
}

impl Overflow {
    /// Whether the axis scrolls: `scroll` or `auto`, or a `hidden` one its style scrolls.
    pub fn scrolls(self) -> bool {
        matches!(self, Overflow::Scroll | Overflow::Auto | Overflow::Held)
    }

    /// Whether a user scrolls the axis by hand, and it has a scrollbar.
    pub fn user_scrolls(self) -> bool {
        matches!(self, Overflow::Scroll | Overflow::Auto)
    }
}

/// `overscroll-behavior`, along one axis: what a scroll container does with a scroll it can't take, being at
/// its edge. `auto` passes it on to the scroll container around it (scroll chaining), and past the page's to the
/// host; `contain` and `none` keep it, so nothing behind moves. Ruin draws no bounce or glow at an edge, so the
/// two differ only for a host that draws its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverscrollBehavior {
    #[default]
    Auto,
    Contain,
    None,
}

impl OverscrollBehavior {
    /// Whether a scroll goes on past it to what's around it.
    pub fn chains(self) -> bool {
        self == OverscrollBehavior::Auto
    }
}

/// `touch-action`: what a touch that starts on the element may do by itself. A drag it doesn't allow (or a
/// pinch) is the page's pointer drag instead, as a game's on-screen stick or a drawing canvas wants. An element's
/// own value narrows what its ancestors allow, up to the scroll container the touch would move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TouchAction {
    /// A sideways drag scrolls.
    pub pan_x: bool,
    /// An up-and-down drag scrolls.
    pub pan_y: bool,
    /// Two fingers pinch to zoom (the host's to do).
    pub pinch_zoom: bool,
}

impl TouchAction {
    /// `auto`: everything.
    pub const AUTO: TouchAction = TouchAction {
        pan_x: true,
        pan_y: true,
        pinch_zoom: true,
    };
    /// `none`: nothing.
    pub const NONE: TouchAction = TouchAction {
        pan_x: false,
        pan_y: false,
        pinch_zoom: false,
    };

    /// What both allow.
    pub fn and(self, other: TouchAction) -> TouchAction {
        TouchAction {
            pan_x: self.pan_x && other.pan_x,
            pan_y: self.pan_y && other.pan_y,
            pinch_zoom: self.pinch_zoom && other.pinch_zoom,
        }
    }
}

impl ComputedStyle {
    /// Computes `overflow-x` and `overflow-y` together, as CSS has it: beside an axis that's `hidden` or scrolls,
    /// `visible` is `auto` and `clip` is `hidden`, so a list that scrolls down scrolls sideways too when a row is
    /// too wide. A table's don't scroll.
    pub fn finish_overflow(&mut self) {
        // One inherited is held only if this box's own style scrolls it (see `hold_overflow`).
        for o in [&mut self.overflow_x, &mut self.overflow_y] {
            if *o == Overflow::Held {
                *o = Overflow::Hidden;
            }
        }
        // A table cuts what's in it or it doesn't, but it never scrolls (CSS 2.2, 11.1.1).
        if self.display.inner() == Display::Table {
            for o in [&mut self.overflow_x, &mut self.overflow_y] {
                if o.scrolls() {
                    *o = Overflow::Visible;
                }
            }
            return;
        }
        let contains = |o: Overflow| !matches!(o, Overflow::Visible | Overflow::Clip);
        let beside = |o: Overflow| match o {
            Overflow::Visible => Overflow::Auto,
            Overflow::Clip => Overflow::Hidden,
            o => o,
        };
        if contains(self.overflow_x) || contains(self.overflow_y) {
            (self.overflow_x, self.overflow_y) = (beside(self.overflow_x), beside(self.overflow_y));
        }
    }

    /// Makes the axes that are `hidden` scroll for the box's style alone, when that asks for it: by its scroll snap,
    /// marker group or `container-type: scroll-state`, or by its scroll `buttons`. In a browser every `overflow: hidden`
    /// box can be scrolled so; here one that isn't costs only its clip.
    pub(crate) fn hold_overflow(&mut self, buttons: bool) {
        let snap = self.snap();
        if !buttons && snap.markers == MarkerGroup::None && snap.axis == SnapAxis::None && !self.container.scroll {
            return;
        }
        for o in [&mut self.overflow_x, &mut self.overflow_y] {
            if *o == Overflow::Hidden {
                *o = Overflow::Held;
            }
        }
    }

    /// Whether the box clips what overflows its padding box: overflow other than visible, or paint containment (which
    /// `content-visibility` brings).
    #[inline]
    pub fn clips(&self) -> bool {
        let [x, y] = self.clip_axes();
        x || y
    }

    /// Whether the box clips what overflows its padding box across, and down: `overflow: clip` can cut one way
    /// alone.
    #[inline]
    pub fn clip_axes(&self) -> [bool; 2] {
        if self.display == Display::Contents {
            return [false; 2];
        }
        let contained = self.contains_paint();
        [self.overflow_x, self.overflow_y].map(|o| o != Overflow::Visible || contained)
    }

    /// Whether the box has paint containment, by `contain` or `content-visibility`.
    #[doc(hidden)]
    #[inline]
    pub fn contains_paint(&self) -> bool {
        let skips = || self.content_visibility() != ContentVisibility::Visible;
        self.contain.paint || (self.skipping.is_some() && skips())
    }
}
