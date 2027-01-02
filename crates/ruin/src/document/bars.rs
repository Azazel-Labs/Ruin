//! Scrollbars that come and go, as systems have them: what scrolls shows its scrollbar while it does, and for a while
//! after; the mouse over the scrollbar's lane widens it. The native style's do, each as its system's (see
//! [`Platform`]), and the page's own ([`Document::set_page_scrollbar`]) does whatever the page's style. Other pages'
//! scroll containers have scrollbars that always show.
//!
//! What's drawn is [`ruin::paint`](crate::paint)'s; here is when.

use super::*;
use crate::Change;
use crate::paint::{PageBar, Scrollbar, ScrollbarLook, WebBarUse, page_scrollbar, root_element, web_bar_part};
use crate::style::computed::{BarBox, Position};

/// How a system's scrollbars look, and when they come and go. Times are in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Kind {
    look: ScrollbarLook,
    /// Whether the mouse moving over what scrolls shows them, and not scrolling alone.
    on_move: bool,
    /// How long they stay after the last of either, and how long they then take to go.
    stay: f64,
    fade: f64,
    /// How long the mouse is over a lane before its scrollbar widens, how long it's away before it's thin again, and
    /// how long either takes.
    widen_after: f64,
    narrow_after: f64,
    widen: f64,
}

/// The page's own, when no system says.
const PLAIN: Kind = Kind {
    look: ScrollbarLook {
        thin: 8.0,
        wide: 8.0,
        inset: 2.0,
    },
    on_move: false,
    stay: 1.5,
    fade: 0.25,
    widen_after: 0.0,
    narrow_after: 0.0,
    widen: 0.0,
};

/// `platform`'s, where its look is drawn.
fn kind(platform: Option<Platform>) -> Option<Kind> {
    match platform? {
        // WinUI's `ScrollBar`: `ScrollBarThumbStrokeThickness` and the times beside it in its theme resources.
        Platform::Windows => Some(Kind {
            look: ScrollbarLook {
                thin: 2.0,
                wide: 6.0,
                inset: 3.0,
            },
            on_move: true,
            stay: 2.0,
            fade: 0.083,
            widen_after: 0.4,
            narrow_after: 0.5,
            widen: 0.167,
        }),
        Platform::Ios => Some(Kind {
            look: ScrollbarLook {
                thin: 3.0,
                wide: 3.0,
                inset: 3.0,
            },
            stay: 0.5,
            ..PLAIN
        }),
        // `ViewConfiguration`'s: a bar 4 dp thick that waits 300 ms and fades for 250.
        Platform::Android => Some(Kind {
            look: ScrollbarLook {
                thin: 4.0,
                wide: 4.0,
                inset: 0.0,
            },
            stay: 0.3,
            ..PLAIN
        }),
        // AppKit's overlay scrollers, measured on macOS 26, as it publishes no numbers for them. The wide one is as thick
        // as those that always show, and how long one takes to widen under the mouse is an estimate.
        Platform::MacOs => Some(Kind {
            look: ScrollbarLook {
                thin: 6.0,
                wide: 11.0,
                inset: 3.0,
            },
            on_move: false,
            stay: 1.0,
            fade: 0.25,
            widen_after: 0.0,
            narrow_after: 0.0,
            widen: 0.15,
        }),
        // Breeze's always show.
        Platform::Kde => None,
        // libadwaita's sizes, and `INDICATOR_FADE_OUT_DELAY` and the times beside it in GTK's scrolled window.
        Platform::Linux => Some(Kind {
            look: ScrollbarLook {
                thin: 3.0,
                wide: 8.0,
                inset: 4.0,
            },
            on_move: true,
            stay: 2.0,
            fade: 1.0,
            widen_after: 0.0,
            narrow_after: 0.0,
            widen: 0.2,
        }),
    }
}

/// A scroll container (or the root element, for the page) whose scrollbars show, or are on their way out.
#[derive(Clone, Debug)]
struct Bar {
    node: NodeId,
    /// When it last scrolled, or the mouse moved over it.
    used: f64,
    /// For the vertical scrollbar and the horizontal one, whether the mouse is over it (or drags it), and since when
    /// it is or isn't.
    over: [(bool, f64); 2],
}

/// The scrollbars that come and go.
#[derive(Debug, Default)]
pub(crate) struct Bars {
    /// Those that show.
    live: Vec<Bar>,
    /// The scrollbar each user's mouse is over.
    over: Vec<(User, NodeId, bool)>,
    /// What each user's mouse is over, or presses, of the scrollbars that a page of the web's styles.
    web: Vec<(User, WebBarUse)>,
    /// When they were last brought up to date.
    time: f64,
    /// Whether the host has the page's own drawn.
    page: bool,
    /// Whether how much one shows changed since it was drawn.
    pub(super) page_stale: bool,
}

impl Bars {
    /// Whether one is on its way: in or out, or waiting to go.
    pub(crate) fn moving(&self) -> bool {
        !self.live.is_empty()
    }

    fn bar(&mut self, node: NodeId, now: f64) -> &mut Bar {
        let at = match self.live.iter().position(|b| b.node == node) {
            Some(at) => at,
            None => {
                self.live.push(Bar {
                    node,
                    used: now,
                    over: [(false, f64::NEG_INFINITY); 2],
                });
                self.live.len() - 1
            }
        };
        &mut self.live[at]
    }
}

impl Document {
    /// Has Ruin draw the page's own scrollbar, for a host that lays the page out taller than its view and scrolls it
    /// ([`Document::set_page_scroll`]): along the right edge of the view, over the page, while it scrolls and for a
    /// while after. The view is as large as the viewport the page is updated with. Dragging it, or pressing beside its
    /// thumb, scrolls the page by [`Response::unscrolled`]. The root element's `scrollbar-color` and `scrollbar-width`
    /// style it. Ruin's window has it on.
    pub fn set_page_scrollbar(&mut self, on: bool) -> Change {
        if self.bars.page == on {
            return Change::Unchanged;
        }
        self.bars.page = on;
        self.media.page_bar = on.then_some(PageBar {
            view: Rect::default(),
            range: 0.0,
        });
        self.current = None;
        Change::Changed
    }

    pub fn page_scrollbar(&self) -> bool {
        self.bars.page
    }

    /// How scroll containers' scrollbars come and go. `None` for those that always show.
    fn bar_kind(&self) -> Option<Kind> {
        kind(self.platform).filter(|_| self.has_native_style())
    }

    /// Whether `node` is the root element, whose scrollbar is the page's.
    pub(crate) fn is_page(&self, node: NodeId) -> bool {
        self.bars.page && root_element(&self.tree) == Some(node)
    }

    /// Scroll container `node` scrolled, or the mouse moved over it.
    pub(crate) fn use_bar(&mut self, node: NodeId) {
        if self.media.bars.is_some() || self.is_page(node) {
            let now = self.media.time;
            self.bars.bar(node, now).used = now;
        }
    }

    /// The page scrolled in the host's view.
    pub(crate) fn use_page_bar(&mut self) {
        if self.bars.page
            && let Some(root) = root_element(&self.tree)
        {
            self.use_bar(root);
        }
    }

    /// `user`'s mouse is at `at` on the page, over `origin`: what scrolls there shows its scrollbars, and the one it's
    /// over (or `dragged`) widens. `None` when it left.
    pub(crate) fn mouse_near_bars(
        &mut self,
        user: User,
        at: Option<(f32, f32)>,
        origin: Option<NodeId>,
        dragged: Option<(NodeId, bool)>,
    ) {
        if self.imports.web {
            self.mouse_near_web_bars(user, at, origin);
        }
        if self.media.bars.is_none() && !self.bars.page {
            return;
        }
        let over = dragged.or_else(|| {
            let (node, bar) = self.bar_at(origin, at?)?;
            (self.media.bars.is_some() || self.is_page(node)).then_some((node, bar.vertical))
        });
        self.bars.over.retain(|o| o.0 != user);
        self.bars
            .over
            .extend(over.map(|(node, vertical)| (user, node, vertical)));
        if let Some((node, _)) = over {
            self.use_bar(node);
        }
        if at.is_some() && self.bar_kind().is_some_and(|k| k.on_move) {
            let mut next = origin;
            while let Some(n) = next {
                next = self.tree.node(n).parent();
                if self.media.scroll_range.contains_key(&n) {
                    self.use_bar(n);
                }
            }
            if self.media.page_bar.is_some_and(|p| p.range > 0.0) {
                self.use_page_bar();
            }
        }
    }

    /// As [`Document::mouse_near_bars`], for the scrollbars that a page of the web's styles: what the mouse is over of one
    /// is `:hover`. One that's pressed stays so until it's let go.
    fn mouse_near_web_bars(&mut self, user: User, at: Option<(f32, f32)>, origin: Option<NodeId>) {
        if at.is_some() && self.bars.web.iter().any(|(u, b)| *u == user && b.pressed) {
            return;
        }
        let over = at.and_then(|at| {
            let (node, bar) = self.bar_at(origin, at)?;
            Some(WebBarUse {
                node,
                vertical: bar.vertical,
                part: self.web_bar_part(node, &bar, at)?,
                pressed: false,
            })
        });
        self.use_web_bar(user, over);
    }

    /// The part at `at` of `bar`, a scrollbar of `node`'s that a page of the web's styles.
    pub(crate) fn web_bar_part(&self, node: NodeId, bar: &Scrollbar, at: (f32, f32)) -> Option<BarBox> {
        // The page's own is Ruin's.
        if !self.imports.web || self.is_page(node) {
            return None;
        }
        web_bar_part(self.current.as_ref()?.0.styles.get(node)?, bar, at)
    }

    /// `user`'s mouse is over `now`, or presses it, and nothing else of a styled scrollbar's.
    pub(crate) fn use_web_bar(&mut self, user: User, now: Option<WebBarUse>) {
        let was = self.bars.web.iter().position(|b| b.0 == user);
        let was = was.map(|k| self.bars.web.swap_remove(k).1);
        self.bars.web.extend(now.map(|now| (user, now)));
        if was == now {
            return;
        }
        self.media.web_bars.clear();
        self.media.web_bars.extend(self.bars.web.iter().map(|b| b.1));
        for bar in was.into_iter().chain(now) {
            if self.media.scroll_range.contains_key(&bar.node) && !self.scrolled.contains(&bar.node) {
                self.scrolled.push(bar.node);
            }
        }
    }

    /// `user` let go of the scrollbar it pressed, if it did.
    pub(crate) fn release_web_bar(&mut self, user: User) {
        let pressed = self.bars.web.iter().find(|(u, b)| *u == user && b.pressed);
        if let Some(&(_, bar)) = pressed {
            self.use_web_bar(user, Some(WebBarUse { pressed: false, ..bar }));
        }
    }

    /// The scrollbar at `at`, page coordinates: the page's own, which is over everything, or that of a scroll
    /// container `origin`, the topmost element there, is in, innermost first (itself first). One that `origin` covers
    /// isn't: see [`Document::drawn_in`].
    pub(crate) fn bar_at(&self, origin: Option<NodeId>, at: (f32, f32)) -> Option<(NodeId, Scrollbar)> {
        if let Some(bar) = self.page_bar()
            && bar.lane.contains(at.0, at.1)
        {
            return Some((root_element(&self.tree)?, bar));
        }
        let mut next = origin;
        while let Some(n) = next {
            next = self.tree.node(n).parent();
            let mut bars = self.scrollbars_of(n).into_iter().flatten();
            if let Some(bar) = bars.find(|b| b.lane.contains(at.0, at.1))
                && origin.is_some_and(|o| self.drawn_in(o, n))
            {
                return Some((n, bar));
            }
        }
        None
    }

    /// Whether `node` is drawn in the box of `scroller`, which it's in, and so under its scrollbars. What's placed
    /// against a box further out (`position: fixed`, say) or is over the page isn't: it's drawn after them.
    fn drawn_in(&self, node: NodeId, scroller: NodeId) -> bool {
        let Some((frame, _)) = self.current.as_ref() else {
            return false;
        };
        let layout = &frame.layout;
        let out_of_flow = |n: NodeId| {
            let placed = |s: &ComputedStyle| matches!(s.position, Position::Absolute | Position::Fixed);
            frame.styles.get(n).is_some_and(|s| placed(s) || s.overlay.is_on())
        };
        let mut at = node;
        while at != scroller {
            // The box that draws it is up the tree: what it's placed against, or a stacking context before that.
            let holds = |n: &NodeId| {
                let item = layout.box_index(at).map(Item::Box);
                let items = layout.box_of(*n).map_or(&[][..], |b| layout.children(b));
                item.is_some_and(|i| items.contains(&i))
            };
            let next = match out_of_flow(at) && layout.box_of(at).is_some() {
                true => self
                    .tree
                    .ancestors(at)
                    .take_while(|&n| n != scroller)
                    .chain([scroller])
                    .find(holds),
                false => self.tree.node(at).parent(),
            };
            let Some(next) = next else { return false };
            at = next;
        }
        true
    }

    /// The page's own scrollbar, where it is on the page, and there's somewhere to scroll to.
    fn page_bar(&self) -> Option<Scrollbar> {
        let style = self.current.as_ref()?.0.styles.get(root_element(&self.tree)?)?;
        page_scrollbar(self.media.page_bar?, style)
    }

    /// Takes the thumb of the page's own scrollbar, grabbed `grab` from its start, to `y` on the page: how far the
    /// host is to scroll.
    pub(crate) fn drag_page_thumb(&self, y: f32, grab: f32) -> f32 {
        let (Some(bar), Some(page)) = (self.page_bar(), self.media.page_bar) else {
            return 0.0;
        };
        let travel = bar.lane.h - 2.0 * crate::paint::SCROLLBAR_INSET - bar.thumb.h;
        if travel <= 0.0 {
            return 0.0;
        }
        let by = (y - grab - bar.thumb.y) * page.range / travel;
        (page.view.y + by).clamp(0.0, page.range) - page.view.y
    }

    /// The scrollbars at the clock's time, for the update to draw.
    pub(crate) fn sync_bars(&mut self) {
        let kind = self.bar_kind();
        let look = kind.map(|k| k.look);
        if self.media.bars != look {
            self.media.bars = look;
            // Every scroll container's scrollbars are drawn otherwise.
            self.scrolled.extend(self.media.scroll_range.keys());
            self.scrolled.sort_unstable();
            self.scrolled.dedup();
            self.bars.page_stale = true;
        }
        let now = self.media.time;
        let step = (now - std::mem::replace(&mut self.bars.time, now)).max(0.0);
        if self.bars.live.is_empty() {
            return;
        }
        let kind = kind.unwrap_or(PLAIN);
        let jump = self.media_preferences.reduced_motion;
        // How far something that takes `long` comes in this step.
        let part = |long: f64| {
            if jump || long <= 0.0 { 1.0 } else { (step / long) as f32 }
        };
        let root = root_element(&self.tree);
        let mut live = std::mem::take(&mut self.bars.live);
        live.retain_mut(|bar| {
            if self.tree.get(bar.node).is_none() {
                self.media.bars_shown.remove(&bar.node);
                return false;
            }
            let was = self.media.bars_shown.get(&bar.node).copied();
            let mut shown = was.unwrap_or_default();
            for (axis, (over, since)) in bar.over.iter_mut().enumerate() {
                let is = (self.bars.over.iter()).any(|&(_, n, vertical)| n == bar.node && vertical == (axis == 0));
                if *over != is {
                    (*over, *since) = (is, now);
                }
                let width = &mut shown[axis].width;
                if is {
                    bar.used = now;
                    if now - *since >= kind.widen_after {
                        *width = (*width + part(kind.widen)).min(1.0);
                    }
                } else if now - *since >= kind.narrow_after {
                    *width = (*width - part(kind.widen)).max(0.0);
                }
            }
            // It comes at once, and goes when it has been idle.
            let opacity = if now - bar.used < kind.stay {
                1.0
            } else {
                (shown[0].opacity - part(kind.fade)).max(0.0)
            };
            shown[0].opacity = opacity;
            shown[1].opacity = opacity;
            let gone = opacity <= 0.0;
            if gone {
                self.media.bars_shown.remove(&bar.node);
            } else {
                self.media.bars_shown.insert(bar.node, shown);
            }
            if was != (!gone).then_some(shown) {
                if Some(bar.node) == root {
                    self.bars.page_stale = true;
                }
                if self.media.scroll_range.contains_key(&bar.node) && !self.scrolled.contains(&bar.node) {
                    self.scrolled.push(bar.node);
                }
            }
            !gone
        });
        self.bars.live = live;
    }

    /// Draws the page's own scrollbar where the view and the page's length have it now, after the update's pass.
    pub(crate) fn paint_page_bar(&mut self, viewport: Viewport) -> Damage {
        debug_assert!(self.page_scrollbar());
        let Some((frame, _)) = &mut self.current else {
            return Damage::None;
        };
        let (x, y) = self.page_scroll;
        let now = PageBar {
            view: Rect::new(x, y, viewport.width, viewport.height),
            range: (frame.layout.size.1 - viewport.height).max(0.0),
        };
        if self.media.page_bar.replace(now) == Some(now) && !std::mem::take(&mut self.bars.page_stale) {
            return Damage::None;
        }
        let root = root_element(&self.tree);
        match crate::paint::repaint_page_bar(&mut frame.display_list, root, &frame.styles, &self.media) {
            Some(range) => Damage::Paint(vec![range]),
            None => Damage::None,
        }
    }
}
