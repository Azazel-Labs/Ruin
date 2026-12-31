//! Scrollbars as a page of the web's styles them with `::-webkit-scrollbar` rules ([`WebBars`]): where their boxes are, and
//! what draws them. A thumb is as thick as its lane, and as long as the rules let it be.

use super::draw::border_cmds;
use super::*;
use crate::style::computed::{BarBox, BarState, BgBox, BgClip, WebBars};
use crate::style::values::LengthAuto;

/// The shortest a thumb gets that its rules give no length.
const SHORTEST: f32 = 15.0;

/// What a mouse is over of a styled scrollbar, or presses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WebBarUse {
    pub node: NodeId,
    pub vertical: bool,
    pub part: BarBox,
    pub pressed: bool,
}

/// `rect` from `start` to `end` along a bar.
fn along(rect: Rect, vertical: bool, start: f32, end: f32) -> Rect {
    let len = (end - start).max(0.0);
    match vertical {
        true => Rect::new(rect.x, start, rect.w, len),
        false => Rect::new(start, rect.y, len, rect.h),
    }
}

/// Where `rect` starts and ends along a bar.
fn ends(rect: Rect, vertical: bool) -> [f32; 2] {
    match vertical {
        true => [rect.y, rect.bottom()],
        false => [rect.x, rect.right()],
    }
}

/// How long the buttons at the ends of `lane` are: as their rules say, but no longer together than it is.
fn buttons(bars: &WebBars, vertical: bool, lane: Rect) -> [f32; 2] {
    let long = [BarBox::StartButton, BarBox::EndButton].map(|b| {
        let style = bars.of(vertical, b, BarState::Rest);
        style.and_then(|s| bars.size(s, !vertical)).unwrap_or(0.0).max(0.0)
    });
    let [start, end] = ends(lane, vertical);
    let (room, both) = ((end - start).max(0.0), long[0] + long[1]);
    if both > room {
        long.map(|l| l * (room / both))
    } else {
        long
    }
}

/// What the thumb of the bar in `lane` goes along: between the buttons, and inside the track's margins.
pub(crate) fn web_track(bars: &WebBars, vertical: bool, lane: Rect) -> Rect {
    let [start, end] = ends(lane, vertical);
    let [before, after] = buttons(bars, vertical, lane);
    let margins = bars.of(vertical, BarBox::Track, BarState::Rest).map_or([0.0; 2], |s| {
        let ctx = bars.length_ctx(s);
        let sides = if vertical { [0, 2] } else { [3, 1] };
        sides.map(|k| match s.margin[k] {
            LengthAuto::Length(l) => px(l, &ctx),
            _ => 0.0,
        })
    });
    along(lane, vertical, start + before + margins[0], end - after - margins[1])
}

/// The styled bar in `lane` along the edge of a view `seen` long, of what's scrolled by `offset` of `range`.
pub(crate) fn web_scrollbar(
    bars: &WebBars,
    vertical: bool,
    lane: Rect,
    seen: f32,
    (offset, range): (f32, f32),
) -> Option<Scrollbar> {
    if lane.w <= 0.0 || lane.h <= 0.0 {
        return None;
    }
    let [start, end] = ends(web_track(bars, vertical, lane), vertical);
    let room = end - start;
    let least = bars
        .of(vertical, BarBox::Thumb, BarState::Rest)
        .and_then(|s| bars.size(s, !vertical))
        .unwrap_or(SHORTEST);
    let len = (room * seen / (seen + range)).max(least).min(room);
    let at = start + (room - len) * (offset / range).clamp(0.0, 1.0);
    Some(Scrollbar {
        vertical,
        lane,
        thumb: along(lane, vertical, at, at + len),
    })
}

/// Where box `of` of `bar` is.
fn box_rect(bars: &WebBars, bar: &Scrollbar, of: BarBox) -> Rect {
    let Scrollbar { vertical, lane, thumb } = *bar;
    let [start, end] = ends(lane, vertical);
    let track = || ends(web_track(bars, vertical, lane), vertical);
    // The pieces of the track meet under the thumb, whose corners may let them show.
    let middle = || {
        let [a, b] = ends(thumb, vertical);
        (a + b) / 2.0
    };
    let long = || buttons(bars, vertical, lane);
    let [from, to] = match of {
        BarBox::Lane => return lane,
        BarBox::Thumb => return thumb,
        BarBox::Track => track(),
        BarBox::Before => [track()[0], middle()],
        BarBox::After => [middle(), track()[1]],
        BarBox::StartButton => [start, start + long()[0]],
        BarBox::EndButton => [end - long()[1], end],
    };
    along(lane, vertical, from, to)
}

/// The topmost box of `bar`, a scrollbar of a box styled `style`, at `at`: `None` for a scrollbar no rules style.
#[doc(hidden)]
pub fn web_bar_part(style: &ComputedStyle, bar: &Scrollbar, at: (f32, f32)) -> Option<BarBox> {
    let bars = style.web_bars()?;
    let p = if bar.vertical { at.1 } else { at.0 };
    let over = |of: &BarBox| {
        let [start, end] = ends(box_rect(bars, bar, *of), bar.vertical);
        // The track is one thing to the mouse where its pieces have no rules of their own.
        (start..end).contains(&p)
    };
    BarBox::ALL.into_iter().rev().find(over)
}

/// How far the thumb of `bar`, a scrollbar of a box styled `style`, can go.
#[doc(hidden)]
pub fn scrollbar_travel(style: &ComputedStyle, bar: &Scrollbar) -> f32 {
    let length = |r: Rect| if bar.vertical { r.h } else { r.w };
    let room = match style.web_bars() {
        Some(bars) => length(web_track(bars, bar.vertical, bar.lane)),
        None => length(bar.lane) - 2.0 * SCROLLBAR_INSET,
    };
    room - length(bar.thumb)
}

/// What `media`'s mice do to box `of` of `node`'s bar: what they do to a box on top of it, they do to it.
fn state_of(media: &Media, node: NodeId, vertical: bool, of: BarBox) -> BarState {
    let holds = |part: BarBox| match of {
        BarBox::Lane => true,
        BarBox::Track => matches!(part, BarBox::Track | BarBox::Before | BarBox::After | BarBox::Thumb),
        of => of == part,
    };
    let used = media.web_bars.iter();
    used.filter(|u| u.node == node && u.vertical == vertical && holds(u.part))
        .map(|u| if u.pressed { BarState::Active } else { BarState::Hover })
        .max_by_key(|s| *s as u8)
        .unwrap_or_default()
}

/// The commands that draw `drawn`, the scrollbars of `node`, whose padding box is `padding`, as `bars` styles them.
pub(super) fn web_bar_cmds(
    cmds: &mut Vec<Cmd>,
    node: NodeId,
    padding: Rect,
    media: &Media,
    bars: &WebBars,
    drawn: [Option<Scrollbar>; 2],
) {
    for bar in drawn.iter().flatten() {
        for of in BarBox::ALL {
            if let Some(style) = bars.of(bar.vertical, of, state_of(media, node, bar.vertical, of)) {
                box_cmds(cmds, style, box_rect(bars, bar, of), &bars.length_ctx(style));
            }
        }
    }
    if let [Some(down), Some(across)] = drawn
        && let Some(style) = bars.corner()
    {
        let (w, h) = (down.lane.w, across.lane.h);
        let corner = Rect::new(padding.right() - w, padding.bottom() - h, w, h);
        box_cmds(cmds, style, corner, &bars.length_ctx(style));
    }
}

/// The shadows, background and border of a box of a bar: `rect`, styled `style`.
fn box_cmds(cmds: &mut Vec<Cmd>, style: &ComputedStyle, rect: Rect, ctx: &LengthCtx) {
    if rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let shape = RRect::new(rect, radii(style, rect, ctx));
    let border = map4([0, 1, 2, 3], |k| style.border_px(k, ctx));
    let colors = map4(style.border_color, |c| c.resolve(style.color));
    let within = shape.inset(border);
    let content = || within.inset(map4(style.padding, |l| l.resolve(rect.w, ctx).max(0.0)));
    let shadows = |inset: bool| {
        let all = style.box_shadow.iter().rev().filter(move |s| s.inset == inset);
        all.map(|s| (s, s.color.resolve(style.color)))
            .filter(|(_, color)| !color.is_transparent())
    };
    for (s, color) in shadows(false) {
        cmds.push(Cmd::Shadow {
            shape: shape.outset(px(s.spread, ctx)).translate(px(s.x, ctx), px(s.y, ctx)),
            color,
            sigma: px(s.blur, ctx).max(0.0) / 2.0,
            clip_out: shape,
        });
    }
    let layers = style.background_layers.as_deref();
    // The box layer `k` shows in; `None` for one that shows through text, as there's none.
    let clip = |k: usize| {
        let clips = layers.and_then(|l| l.clip.as_deref()).filter(|c| !c.is_empty());
        Some(match clips.map_or(BgClip::BorderBox, |c| c[k % c.len()]) {
            // Where the border hides it, short of the border's soft edge.
            BgClip::BorderBox => fill_insets(border, colors, style.border_style).map_or(shape, |s| shape.inset(s)),
            BgClip::PaddingBox => within,
            BgClip::ContentBox => content(),
            BgClip::Text => return None,
        })
    };
    let images = style.background_image.as_deref().unwrap_or(&[]);
    let fill = style.background_color.resolve(style.color);
    if !fill.is_transparent()
        && let Some(shape) = clip(images.len().max(1) - 1)
    {
        cmds.push(Cmd::Fill {
            joins: [false; 4],
            shape,
            paint: Paint::Solid(fill),
        });
    }
    let still = Moved::default();
    for (k, image) in images.iter().enumerate().rev() {
        let (BgImage::Gradient(g), Some(shape)) = (image, clip(k)) else {
            continue;
        };
        let origins = layers.and_then(|l| l.origin.as_deref()).filter(|o| !o.is_empty());
        let area = match origins.map_or(BgBox::PaddingBox, |o| o[k % o.len()]) {
            BgBox::BorderBox => rect,
            BgBox::PaddingBox => within.rect,
            BgBox::ContentBox => content().rect,
        };
        let Some((tile_rect, tile)) = Tiling::of_layer(style, k, &still, area).place(area, ctx, Default::default())
        else {
            continue;
        };
        // One that fills all that shows of it has no tile.
        let tile = (tile_rect != area || shape.rect != area).then_some(tile);
        cmds.push(Cmd::Fill {
            joins: [false; 4],
            shape,
            paint: gradient(g, tile_rect, style.color, ctx, tile),
        });
    }
    for (s, color) in shadows(true) {
        cmds.push(Cmd::InsetShadow {
            shape: within,
            hole: within.outset(-px(s.spread, ctx)).translate(px(s.x, ctx), px(s.y, ctx)),
            color,
            sigma: px(s.blur, ctx).max(0.0) / 2.0,
        });
    }
    border_cmds(cmds, shape, border, colors, style.border_style, false);
}
