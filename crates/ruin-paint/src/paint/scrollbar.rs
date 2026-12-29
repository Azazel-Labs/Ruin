//! Scrollbars: where they are, and what draws them.

use super::*;

/// A scroll container's scrollbar along one axis, in the coordinates its box is drawn in: the lane along its
/// padding box's edge the thumb moves in, and the thumb, as long as the view is of all there is to see. Scrollbars
/// overlay the content, as on phones, so they take no room from it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrollbar {
    pub vertical: bool,
    pub lane: Rect,
    pub thumb: Rect,
}

/// How far a thumb is from the edges of its lane.
pub const SCROLLBAR_INSET: f32 = 2.0;

/// The shortest a thumb gets, so it can still be grabbed.
pub(crate) const MIN_THUMB: f32 = 24.0;

/// The thumb's color when `scrollbar-color` is `auto`: a grey that shows on light and dark pages.
pub(crate) const THUMB: Color = Color::rgba(0.47, 0.47, 0.47, 0.6);

/// How thick a scroll container's scrollbars are, lane and all: none at `scrollbar-width: none`.
pub fn scrollbar_thickness(style: &ComputedStyle) -> Option<f32> {
    match style.scrollbar_width {
        ScrollbarWidth::Auto => Some(12.0),
        ScrollbarWidth::Thin => Some(8.0),
        ScrollbarWidth::None => None,
    }
}

/// The scrollbars of a scroll container with padding box `padding`, scrolled by `offset` of `range`: the
/// vertical one first, then the horizontal one, each where its axis scrolls and there's somewhere to scroll to.
pub fn scrollbars(
    padding: Rect,
    offset: (f32, f32),
    range: (f32, f32),
    style: &ComputedStyle,
) -> [Option<Scrollbar>; 2] {
    let Some(t) = scrollbar_thickness(style) else {
        return [None, None];
    };
    let y = style.overflow_y.user_scrolls() && range.1 > 0.0;
    let x = style.overflow_x.user_scrolls() && range.0 > 0.0;
    let bar = |vertical: bool| {
        let (range, offset) = if vertical {
            (range.1, offset.1)
        } else {
            (range.0, offset.0)
        };
        // Where both are, neither goes into the corner; nor into the grip there.
        let corner = if x && y { t } else { 0.0 };
        let short = resize_grip(padding, style).map_or(corner, |g| corner.max(g.w));
        scrollbar(vertical, padding, short, offset, range, t)
    };
    [y.then(|| bar(true)).flatten(), x.then(|| bar(false)).flatten()]
}

/// The scrollbar `t` thick along one edge of `view`, `short` of its end, of what's scrolled by `offset` of `range`.
fn scrollbar(vertical: bool, view: Rect, short: f32, offset: f32, range: f32, t: f32) -> Option<Scrollbar> {
    let (lane, seen) = if vertical {
        (Rect::new(view.x + view.w - t, view.y, t, view.h - short), view.h)
    } else {
        (Rect::new(view.x, view.y + view.h - t, view.w - short, t), view.w)
    };
    let i = SCROLLBAR_INSET;
    let along = if vertical { lane.h } else { lane.w } - 2.0 * i;
    if along <= 0.0 || t <= 2.0 * i {
        return None;
    }
    let len = (along * seen / (seen + range)).max(MIN_THUMB).min(along);
    let at = (along - len) * (offset / range).clamp(0.0, 1.0);
    let thumb = if vertical {
        Rect::new(lane.x + i, lane.y + i + at, t - 2.0 * i, len)
    } else {
        Rect::new(lane.x + i + at, lane.y + i, len, t - 2.0 * i)
    };
    Some(Scrollbar { vertical, lane, thumb })
}

/// How big the corner a user resizes a box by is, across and down.
const GRIP: f32 = 15.0;

/// The corner that resizes a box with padding box `padding`, by its `resize`: the bottom one where its lines end. `None`
/// for a box that isn't a scroll container, or that nothing resizes.
pub fn resize_grip(padding: Rect, style: &ComputedStyle) -> Option<Rect> {
    if style.resize == Resize::None || !scrolls(style) || padding.w < GRIP || padding.h < GRIP {
        return None;
    }
    let x = match style.direction {
        TextDirection::Ltr => padding.x + padding.w - GRIP,
        TextDirection::Rtl => padding.x,
    };
    Some(Rect::new(x, padding.y + padding.h - GRIP, GRIP, GRIP))
}

/// The commands that draw `grip`: six dots in the triangle against the corner, the scrollbar's thumb's color.
fn grip_cmds(cmds: &mut Vec<Cmd>, grip: Rect, style: &ComputedStyle) {
    let color = style
        .scrollbar_color
        .map_or(THUMB, |(thumb, _)| thumb.resolve(style.color));
    for (across, up) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)] {
        let (dx, dy) = (3.0 + 4.0 * across as f32, 3.0 + 4.0 * up as f32);
        let x = match style.direction {
            TextDirection::Ltr => grip.x + grip.w - dx - 2.0,
            TextDirection::Rtl => grip.x + dx,
        };
        cmds.push(bar_part(Rect::new(x, grip.y + grip.h - dy - 2.0, 2.0, 2.0), 0.0, color));
    }
}

/// How scrollbars that come and go are drawn, as a system has them: thin until the mouse is over their lane, and not at
/// all while nothing scrolls. Those of a page that has none of these ([`Media::bars`]) always show, as thick as their
/// lane lets them be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarLook {
    /// How thick a thumb is, in CSS pixels, and how thick once the mouse is over its lane.
    pub thin: f32,
    pub wide: f32,
    /// How far it is from the edge it's along.
    pub inset: f32,
}

/// How much of a scrollbar that comes and goes shows now, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollbarShown {
    pub opacity: f32,
    /// How far it is from thin to wide. Its track shows as it widens.
    pub width: f32,
}

/// The page's own scrollbar, for a host that scrolls its view of the page: the part of the page in view, and how far
/// down it can go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PageBar {
    pub view: Rect,
    pub range: f32,
}

/// The commands that draw the scrollbars (see [`scrollbars`]) of `node`, a scroll container with padding box
/// `padding`, over its content and inside its clip: each one's track, when `scrollbar-color` gives it one that shows,
/// then its thumb. Those that come and go are as many commands while they don't show, so they're changed in place.
pub(crate) fn scrollbar_cmds(cmds: &mut Vec<Cmd>, node: NodeId, padding: Rect, media: &Media, style: &ComputedStyle) {
    if style.visibility != Visibility::Visible {
        return;
    }
    let range = media.scroll_range.get(&node).copied().unwrap_or_default();
    let bars = scrollbars(padding, media.scroll_offset(node), range, style);
    let shown = media.bars_shown.get(&node).copied().unwrap_or_default();
    for (bar, shown) in bars.into_iter().zip(shown) {
        if let Some(bar) = bar {
            bar_cmds(cmds, bar, style, media.bars.map(|look| (look, shown)));
        }
    }
    if let Some(grip) = resize_grip(padding, style) {
        grip_cmds(cmds, grip, style);
    }
}

/// The commands that draw the page's own scrollbar at the end of its list, after everything on it: always
/// [`PAGE_BAR_CMDS`], when the host has it drawn. `root` is the root element.
pub(crate) fn page_bar_cmds(cmds: &mut Vec<Cmd>, root: Option<NodeId>, styles: &Styles, media: &Media) {
    let Some(page) = media.page_bar else {
        return;
    };
    let at = cmds.len();
    if let Some(root) = root
        && let Some(style) = styles.get(root)
        && let Some(bar) = page_scrollbar(page, style)
    {
        let shown = media.bars_shown.get(&root).copied().unwrap_or_default()[0];
        let look = media.bars.unwrap_or(PAGE_LOOK);
        bar_cmds(cmds, bar, style, Some((look, shown)));
    }
    cmds.resize(
        at + PAGE_BAR_CMDS,
        bar_part(Rect::new(0.0, 0.0, 1.0, 1.0), 0.0, Color::TRANSPARENT),
    );
}

/// The page's root element.
pub fn root_element(tree: &Tree) -> Option<NodeId> {
    tree.children(tree.root()).find(|&n| tree.element(n).is_some())
}

/// How many commands the page's own scrollbar is.
pub(crate) const PAGE_BAR_CMDS: usize = 2;

/// The page's own scrollbar when no system's look says how it's drawn: it comes and goes, as there's no telling what
/// the page has under it, and otherwise is as a scroll container's.
const PAGE_LOOK: ScrollbarLook = ScrollbarLook {
    thin: 8.0,
    wide: 8.0,
    inset: SCROLLBAR_INSET,
};

/// The page's own scrollbar, on the page, where the root element's `style` lets it have one and there's somewhere to
/// scroll to.
pub fn page_scrollbar(page: PageBar, style: &ComputedStyle) -> Option<Scrollbar> {
    let t = scrollbar_thickness(style)?;
    (page.range >= 1.0).then(|| scrollbar(true, page.view, 0.0, page.view.y, page.range, t))?
}

/// Draws the page's own scrollbar again, where the list has it: the commands that changed, if any did.
pub fn repaint_page_bar(
    list: &mut DisplayList,
    root: Option<NodeId>,
    styles: &Styles,
    media: &Media,
) -> Option<Range<usize>> {
    media.page_bar?;
    let at = list.cmds.len().checked_sub(PAGE_BAR_CMDS)?;
    let mut now = Vec::with_capacity(PAGE_BAR_CMDS);
    page_bar_cmds(&mut now, root, styles, media);
    if list.cmds[at..] == now[..] {
        return None;
    }
    list.cmds.truncate(at);
    list.cmds.append(&mut now);
    Some(at..list.cmds.len())
}

/// The commands of `bar`: as `look` has it where it comes and goes, showing as much as it's said to.
fn bar_cmds(cmds: &mut Vec<Cmd>, bar: Scrollbar, style: &ComputedStyle, look: Option<(ScrollbarLook, ScrollbarShown)>) {
    let (thumb, track) = match style.scrollbar_color {
        Some((thumb, track)) => (thumb.resolve(style.color), track.resolve(style.color)),
        None => (THUMB, Color::TRANSPARENT),
    };
    let Some((look, shown)) = look else {
        if !track.is_transparent() {
            cmds.push(bar_part(bar.lane, 0.0, track));
        }
        if !thumb.is_transparent() {
            cmds.push(bar_part(bar.thumb, bar.thumb.w.min(bar.thumb.h) / 2.0, thumb));
        }
        return;
    };
    let fade = |c: Color, by: f32| Color::rgba(c.r, c.g, c.b, c.a * by);
    // As thick as the look says, or as `scrollbar-width` lets it be, from the edge the lane is along.
    let lane = if bar.vertical { bar.lane.w } else { bar.lane.h };
    let thick = (look.thin + (look.wide - look.thin) * shown.width).min(lane - look.inset);
    let across = lane - look.inset - thick;
    let part = match bar.vertical {
        true => Rect::new(bar.lane.x + across, bar.thumb.y, thick, bar.thumb.h),
        false => Rect::new(bar.thumb.x, bar.lane.y + across, bar.thumb.w, thick),
    };
    cmds.push(bar_part(bar.lane, lane / 2.0, fade(track, shown.opacity * shown.width)));
    cmds.push(bar_part(part, thick / 2.0, fade(thumb, shown.opacity)));
}

/// A filled `rect` with corners of radius `r`.
fn bar_part(rect: Rect, r: f32, color: Color) -> Cmd {
    Cmd::Fill {
        joins: [false; 4],
        shape: RRect::new(rect, [r; 4]),
        paint: Paint::Solid(color),
    }
}
