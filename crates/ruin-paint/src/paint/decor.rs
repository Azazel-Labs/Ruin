//! Borders, colors, lengths and gradients, as boxes draw them.

use super::*;

/// Whether a border's sides are drawn in their colors as they are, so a transition of them can be evaluated
/// by mixing them: none is `groove`, `ridge`, `inset` or `outset`, which shade them.
pub(crate) fn plain_border(style: &ComputedStyle) -> bool {
    style.border_style.iter().all(|s| {
        !matches!(
            s,
            BorderStyle::Groove | BorderStyle::Ridge | BorderStyle::Inset | BorderStyle::Outset
        )
    })
}

/// Side `side`'s color (top, right, bottom, left) in border style `style`: the 3D styles shade it darker or
/// lighter, the inner ring of a groove or ridge (`inner`) the other way round.
pub(crate) fn side_color(color: Color, style: BorderStyle, side: usize, inner: bool) -> Color {
    let sunk = match style {
        BorderStyle::Inset => true,
        BorderStyle::Outset => false,
        BorderStyle::Groove => !inner,
        BorderStyle::Ridge => inner,
        _ => return color,
    };
    let top_left = side == 0 || side == 3;
    shade(color, top_left == sunk)
}

/// `color` a third darker or lighter in its brightest channel, for a 3D border's sides. Colors already near
/// black aren't darkened, nor those near white lightened, and black lightens to a dark gray, so a bevel still
/// shows on them.
pub(crate) fn shade(color: Color, darker: bool) -> Color {
    let distance = |c: Color, to: f32| (c.r - to).powi(2) + (c.g - to).powi(2) + (c.b - to).powi(2);
    let v = color.r.max(color.g).max(color.b);
    let scale = if darker {
        if distance(color, 0.0) <= 3.0 * (32.0f32 / 255.0).powi(2) {
            return color;
        }
        (v - 0.33).max(0.0) / v
    } else {
        if distance(color, 1.0) <= 3.0 * (20.0f32 / 255.0).powi(2) {
            return color;
        }
        if v == 0.0 {
            let gray = 84.0 / 255.0;
            return Color::rgba(gray, gray, gray, color.a);
        }
        (v + 0.33).min(1.0) / v
    };
    Color::rgba(color.r * scale, color.g * scale, color.b * scale, color.a)
}

/// The rings a border of `widths`, `colors` and `styles` per side (top, right, bottom, left) draws, outer then
/// inner, each as its widths and side colors where it shows: a second inside the first where a side is double
/// (thirds, with a gap) or a groove or ridge (halves shaded opposite ways). A ring shows where a side of it is
/// wider than nothing and not transparent, or any color when `always` (its colors are transitioning).
#[inline]
pub(crate) fn rings(
    widths: [f32; 4],
    colors: [Color; 4],
    styles: [BorderStyle; 4],
    always: bool,
) -> [Option<([f32; 4], [Color; 4])>; 2] {
    use BorderStyle::{Double, Groove, Ridge};
    let shows = |w: [f32; 4], c: [Color; 4]| {
        w.iter()
            .zip(c)
            .any(|(&w, c)| w > 0.0 && (always || !c.is_transparent()))
    };
    let sides = [0, 1, 2, 3];
    let outer = map4(sides, |i| match styles[i] {
        Double => widths[i] / 3.0,
        Groove | Ridge => widths[i] / 2.0,
        _ => widths[i],
    });
    let outer_colors = map4(sides, |i| side_color(colors[i], styles[i], i, false));
    let outer = shows(outer, outer_colors).then_some((outer, outer_colors));
    if !styles
        .iter()
        .zip(widths)
        .any(|(s, w)| w > 0.0 && matches!(s, Double | Groove | Ridge))
    {
        return [outer, None];
    }
    let inner = map4(sides, |i| match styles[i] {
        Double => widths[i] / 3.0,
        Groove | Ridge => widths[i] / 2.0,
        _ => 0.0,
    });
    let inner_colors = map4(sides, |i| side_color(colors[i], styles[i], i, true));
    [outer, shows(inner, inner_colors).then_some((inner, inner_colors))]
}

/// The rule a multi-column box with style `style` draws between its columns (`column-rule`), if it draws one:
/// its width, color and style.
pub(crate) fn column_rule(style: &ComputedStyle, ctx: &LengthCtx) -> Option<(f32, Color, BorderStyle)> {
    let c = style.multicol.as_deref()?;
    if c.rule_style == BorderStyle::None || style.visibility != Visibility::Visible {
        return None;
    }
    let width = px(c.rule_width, ctx).max(0.0);
    let color = c.rule_color.resolve(style.color);
    (width > 0.0 && !color.is_transparent()).then_some((width, color, c.rule_style))
}

impl Builder<'_> {
    /// The rules between multi-column box `b`'s columns, each drawn as the left side of a border as wide as the
    /// rule, centered in its gap.
    pub(crate) fn column_rules(&mut self, b: &BoxLayout, style: &ComputedStyle) {
        let layout = self.layout;
        if style.multicol.is_none() {
            return;
        }
        let Some(rules) = layout.box_index(b.node).map(|i| layout.column_rules(i)) else {
            return;
        };
        if rules.is_empty() {
            return;
        }
        let Some((width, color, rule)) = column_rule(style, &self.ctx(style)) else {
            return;
        };
        let (x, y) = self.origin;
        for r in rules {
            let shape = RRect::new(Rect::new(r.x - x - 0.5 * width, r.y - y, width, r.h), [0.0; 4]);
            self.border(shape, [0.0, 0.0, 0.0, width], [color; 4], [rule; 4], false);
        }
    }
}

pub(crate) fn px(l: Length, ctx: &LengthCtx) -> f32 {
    l.to_px(ctx).unwrap_or(0.0)
}

/// Used corner radii: percentages of the width across and the height down, scaled down together when neighbors would
/// overlap.
pub fn radii(style: &ComputedStyle, rect: Rect, ctx: &LengthCtx) -> [f32; 4] {
    // Square corners (most boxes) are the same in any box.
    if style.border_radius_down.is_none()
        && style
            .border_radius
            .iter()
            .all(|l| matches!(l, Length::Px(v) if *v <= 0.0))
    {
        return [0.0; 4];
    }
    let size = (rect.w, rect.h);
    corner::fit(style.corners(size, ctx), size)
}

/// Gives back the room of a list well past what it holds (a first build's guess, or a list that shrank), keeping an
/// eighth more to grow into. A list that keeps its length keeps its room.
pub fn fit<T>(v: &mut Vec<T>) {
    let room = v.len() + v.len() / 8 + 16;
    if v.capacity() > room + room / 4 {
        v.shrink_to(room);
    }
}

/// `a.map(f)` for the four sides or corners of a box, built in place: an array's `map` is a loop the compiler
/// leaves as a call of its own, on paths that run for every box.
#[inline]
pub(crate) fn map4<T: Copy, U>(a: [T; 4], mut f: impl FnMut(T) -> U) -> [U; 4] {
    [f(a[0]), f(a[1]), f(a[2]), f(a[3])]
}

/// Where background layer `k` of a box with padding box `area` is drawn: the rect of its first tile, and on which
/// axes it repeats; `None` when it's empty. `natural` is an image's size, `None` for a gradient's.
pub(crate) fn layer_tile(
    style: &ComputedStyle,
    k: usize,
    area: Rect,
    ctx: &LengthCtx,
    natural: Option<(f32, f32)>,
) -> Option<(Rect, Tile)> {
    fn nth<T: Copy>(list: &Option<Arc<[T]>>, k: usize, initial: T) -> T {
        list.as_ref().map_or(initial, |l| l[k % l.len()])
    }
    let size = nth(&style.background_size, k, BgSize::AUTO);
    let repeat = nth(&style.background_repeat, k, [BgRepeat::Repeat; 2]);
    let at = nth(&style.background_position, k, BG_ORIGIN);
    place_tile(size, repeat, at, area, ctx, natural)
}

/// Where an image `size`d, `repeat`ed and placed `at` in positioning area `area` is drawn, as a background
/// layer or a mask is: the rect of its first tile, and on which axes it repeats; `None` when it's empty.
pub(crate) fn place_tile(
    size: BgSize,
    repeat: [BgRepeat; 2],
    (x, y): (Length, Length),
    area: Rect,
    ctx: &LengthCtx,
    natural: Option<(f32, f32)>,
) -> Option<(Rect, Tile)> {
    // A gradient has no size of its own: auto, cover and contain are the area's. An image's auto is its natural
    // size, or its shape when the other side is set, and cover and contain scale it to the area.
    let (w0, h0) = match (size, natural.filter(|&(w, h)| w > 0.0 && h > 0.0)) {
        (BgSize::Size(w, h), natural) => {
            let w = w.map(|l| l.resolve(area.w, ctx));
            let h = h.map(|l| l.resolve(area.h, ctx));
            match (w, h, natural) {
                (Some(w), Some(h), _) => (w, h),
                (Some(w), None, Some((nw, nh))) => (w, w * nh / nw),
                (None, Some(h), Some((nw, nh))) => (h * nw / nh, h),
                (None, None, Some(n)) => n,
                (w, h, None) => (w.unwrap_or(area.w), h.unwrap_or(area.h)),
            }
        }
        (BgSize::Cover | BgSize::Contain, Some((nw, nh))) => {
            let (sx, sy) = (area.w / nw, area.h / nh);
            let s = if size == BgSize::Cover { sx.max(sy) } else { sx.min(sy) };
            (nw * s, nh * s)
        }
        (BgSize::Cover | BgSize::Contain, None) => (area.w, area.h),
    };
    // `round` fits a whole number of tiles; when it's on one axis, an auto size on the other keeps the shape.
    let round = repeat.map(|r| r == BgRepeat::Round);
    let fit = |len: f32, tile: f32| len / (len / tile).round().max(1.0);
    let (mut w, mut h) = (w0, h0);
    if round[0] && w0 > 0.0 {
        w = fit(area.w, w0);
    }
    if round[1] && h0 > 0.0 {
        h = fit(area.h, h0);
    }
    match (size, round) {
        (BgSize::Size(_, None), [true, false]) if w0 > 0.0 => h = h0 * w / w0,
        (BgSize::Size(None, _), [false, true]) if h0 > 0.0 => w = w0 * h / h0,
        _ => {}
    }
    if !(w > 0.0 && h > 0.0) {
        return None;
    }
    // A percentage places that point of the tile at that point of the area.
    let mut rect = Rect::new(
        area.x + x.resolve(area.w - w, ctx),
        area.y + y.resolve(area.h - h, ctx),
        w,
        h,
    );
    let mut tile = Tile {
        origin: [rect.x, rect.y],
        size: [w, h],
        repeat: repeat.map(|r| r != BgRepeat::NoRepeat),
        gap: [0.0; 2],
    };
    for axis in 0..2 {
        if repeat[axis] != BgRepeat::Space {
            continue;
        }
        let length = [area.w, area.h][axis];
        let count = (length / tile.size[axis]).floor();
        if count >= 2.0 {
            tile.origin[axis] = [area.x, area.y][axis];
            tile.gap[axis] = ((length - count * tile.size[axis]) / (count - 1.0)).max(0.0);
        } else {
            tile.repeat[axis] = false;
        }
    }
    rect.x = tile.origin[0];
    rect.y = tile.origin[1];
    Some((rect, tile))
}

/// Resolves a gradient against the box it's laid out in, drawn in `tile`. A repeating one whose stops span less
/// than [`FINEST_REPEAT`] is its stops' average color, as CSS allows: finer stripes would only shimmer.
pub(crate) fn gradient(g: &Gradient, rect: Rect, current: Color, ctx: &LengthCtx, tile: Option<Tile>) -> Paint {
    let (cx, cy) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    let repeat = g.repeating;
    // A color can't stop at a tile's edge.
    let everywhere = tile.is_none_or(|t| t.repeat == [true; 2] && !t.has_gaps());
    let too_fine = |stops: &[Stop], len: f32| match stops {
        [first, .., last] => everywhere && repeat && (last.offset - first.offset) * len < FINEST_REPEAT,
        _ => false,
    };
    match &g.kind {
        GradientKind::Linear { angle, to_corner } => {
            let a = angle.to_radians();
            // Cardinal gradients are exactly horizontal or vertical. A trig approximation's tiny
            // cross-axis component can put different rows on opposite sides of the same hard stop.
            let (dx, dy) = match angle.rem_euclid(360.0) {
                0.0 => (0.0, -1.0),
                90.0 => (1.0, 0.0),
                180.0 => (0.0, 1.0),
                270.0 => (-1.0, 0.0),
                // Across the diagonal between the corners beside the one it's toward.
                _ if *to_corner && rect.w > 0.0 && rect.h > 0.0 => {
                    let diagonal = rect.w.hypot(rect.h);
                    (
                        (rect.h / diagonal).copysign(a.sin()),
                        (rect.w / diagonal).copysign(-a.cos()),
                    )
                }
                _ => (a.sin(), -a.cos()),
            };
            let len = (rect.w * dx).abs() + (rect.h * dy).abs();
            let half = len / 2.0;
            let stops = stops(g, len, current, ctx);
            if too_fine(&stops, len) {
                return Paint::Solid(average(&stops));
            }
            Paint::Linear {
                start: [cx - dx * half, cy - dy * half],
                end: [cx + dx * half, cy + dy * half],
                stops,
                repeat,
                tile: tile.map(Arc::new),
            }
        }
        GradientKind::Radial { circle, size, center } => {
            let c = [
                rect.x + center.0.resolve(rect.w, ctx),
                rect.y + center.1.resolve(rect.h, ctx),
            ];
            let (l, r, t, b) = (c[0] - rect.x, rect.right() - c[0], c[1] - rect.y, rect.bottom() - c[1]);
            let (sx, sy) = match size {
                RadialSize::ClosestSide | RadialSize::ClosestCorner => (l.min(r), t.min(b)),
                RadialSize::FarthestSide | RadialSize::FarthestCorner => (l.max(r), t.max(b)),
                // Percentages of the gradient box's width and height.
                RadialSize::Radii(x, y) => (x.resolve(rect.w, ctx).max(0.0), y.resolve(rect.h, ctx).max(0.0)),
            };
            let corner = matches!(size, RadialSize::ClosestCorner | RadialSize::FarthestCorner);
            let radius = if let RadialSize::Radii(..) = size {
                [sx, sy]
            } else if *circle {
                let r = if corner {
                    sx.hypot(sy)
                } else if matches!(size, RadialSize::ClosestSide) {
                    sx.min(sy)
                } else {
                    sx.max(sy)
                };
                [r, r]
            } else if corner {
                // An ellipse through the corner with the side ratio kept.
                [sx * std::f32::consts::SQRT_2, sy * std::f32::consts::SQRT_2]
            } else {
                [sx, sy]
            };
            let len = radius[0].max(1e-3);
            let stops = stops(g, len, current, ctx);
            if too_fine(&stops, len.min(radius[1].max(1e-3))) {
                return Paint::Solid(average(&stops));
            }
            Paint::Radial {
                center: c,
                radius: [len, radius[1].max(1e-3)],
                stops,
                repeat,
                tile: tile.map(Arc::new),
            }
        }
        GradientKind::Conic { from, center } => Paint::Conic {
            center: [
                rect.x + center.0.resolve(rect.w, ctx),
                rect.y + center.1.resolve(rect.h, ctx),
            ],
            from: from.to_radians(),
            aspect: 1.0,
            // Its stops are percentages of a turn.
            stops: stops(g, 1.0, current, ctx),
            repeat,
            tile: tile.map(Arc::new),
        },
    }
}

/// Where a gradient is opaque, for [`crate::layout::OpaqueRows`]: the first and the last places in each row of pixels, in
/// a box `w` by `h`, where `g` is more opaque than `threshold` at a pixel's middle.
#[doc(hidden)]
pub fn gradient_rows(
    g: &Gradient,
    [w, h]: [f32; 2],
    current: Color,
    ctx: &LengthCtx,
    threshold: f32,
) -> Vec<Option<[f32; 2]>> {
    let paint = gradient(g, Rect::new(0.0, 0.0, w, h), current, ctx, None);
    let ready = cpu::gradient::Prepared::new(&paint);
    opaque_rows([w, h], |x, y| {
        ready.at(x as f32 + 0.5, y as f32 + 0.5, 0.0)[3] > threshold
    })
}

/// [`gradient_rows`] of an image, stretched over the box. `None` when its pixels are on the GPU alone.
#[doc(hidden)]
pub fn sprite_rows(sprite: &Sprite, [w, h]: [f32; 2], threshold: f32) -> Option<Vec<Option<[f32; 2]>>> {
    if sprite.picture.is_none() && !sprite.image.has_cpu_pixels() {
        return None;
    }
    let shape = RRect::new(Rect::new(0.0, 0.0, w, h), [0.0; 4]);
    let tile = Tile {
        origin: [0.0; 2],
        size: [w, h],
        repeat: [false; 2],
        gap: [0.0; 2],
    };
    let mut cmds = Vec::new();
    match &sprite.picture {
        Some(picture) => picture.draw(tile, shape, &mut cmds),
        None => cmds.push(Cmd::Image {
            image: sprite.image.clone(),
            region: sprite.region,
            tint: [255; 4],
            tile,
            shape,
            filter: ImageFilter::Smooth,
            joins: [false; 4],
        }),
    }
    let list = DisplayList {
        size: (w.ceil(), h.ceil()),
        cmds,
        ..DisplayList::default()
    };
    let drawn = cpu::render(&list, &mut NoGlyphs);
    let least = threshold * 255.0;
    Some(opaque_rows([w, h], |x, y| {
        f32::from(drawn.pixels[(y * drawn.width as usize + x) * 4 + 3]) > least
    }))
}

/// The first and the last pixels that are `opaque` in each row of a box's.
fn opaque_rows([w, h]: [f32; 2], opaque: impl Fn(usize, usize) -> bool) -> Vec<Option<[f32; 2]>> {
    let columns = w.ceil() as usize;
    (0..h.ceil() as usize)
        .map(|y| {
            let first = (0..columns).find(|&x| opaque(x, y))?;
            let last = (first..columns).rev().find(|&x| opaque(x, y))?;
            Some([first as f32, (last + 1) as f32])
        })
        .collect()
}

/// An image has no glyphs: an SVG file's are paths.
struct NoGlyphs;

impl crate::text::GlyphSource for NoGlyphs {
    fn outline(&mut self, _: FontId, _: u32) -> crate::text::Outline {
        Vec::new().into()
    }
}

/// The narrowest span, in pixels, a repeating gradient's stops repeat over; any finer and it's one color.
pub(crate) const FINEST_REPEAT: f32 = 0.5;

/// The average color of one repeat of `stops`, in premultiplied sRGB as they're blended: each stretch between
/// two stops counts by its length, or every stop the same when they're all at one place.
pub(crate) fn average(stops: &[Stop]) -> Color {
    let pm = |c: Color| [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
    let mut sum = [0.0f32; 4];
    let mut total = 0.0;
    for w in stops.windows(2) {
        let len = w[1].offset - w[0].offset;
        let (a, b) = (pm(w[0].color), pm(w[1].color));
        for k in 0..4 {
            sum[k] += len * (a[k] + b[k]) / 2.0;
        }
        total += len;
    }
    if total <= 0.0 {
        sum = [0.0; 4];
        for s in stops {
            let c = pm(s.color);
            for k in 0..4 {
                sum[k] += c[k];
            }
        }
        total = stops.len().max(1) as f32;
    }
    let [r, g, b, a] = sum.map(|v| v / total);
    if a <= 0.0 {
        Color::TRANSPARENT
    } else {
        Color::rgba(r / a, g / a, b / a, a)
    }
}

/// Color stop offsets, per CSS: missing first and last stops at the ends, missing middles spread evenly,
/// and no stop before the one ahead of it.
pub(crate) fn stops(g: &Gradient, len: f32, current: Color, ctx: &LengthCtx) -> Arc<[Stop]> {
    let n = g.stops.len();
    let mut offs: Vec<Option<f32>> = g
        .stops
        .iter()
        .map(|s| {
            s.position
                .map(|p| if len > 0.0 { p.resolve(len, ctx) / len } else { 0.0 })
        })
        .collect();
    if n > 0 {
        offs[0].get_or_insert(0.0);
        offs[n - 1].get_or_insert(1.0);
    }
    let mut prev = f32::NEG_INFINITY;
    for o in offs.iter_mut().flatten() {
        *o = o.max(prev);
        prev = *o;
    }
    let mut i = 0;
    while i < n {
        if offs[i].is_some() {
            i += 1;
            continue;
        }
        let start = i - 1;
        let mut end = i;
        while offs[end].is_none() {
            end += 1;
        }
        let (a, b) = (offs[start].unwrap_or(0.0), offs[end].unwrap_or(1.0));
        for (k, o) in offs.iter_mut().enumerate().take(end).skip(i) {
            *o = Some(a + (b - a) * (k - start) as f32 / (end - start) as f32);
        }
        i = end;
    }
    let stops = g.stops.iter().zip(offs).map(|(s, o)| Stop {
        offset: o.unwrap_or(0.0),
        color: s.color.resolve(current),
    });
    match g.mixing {
        None => stops.collect(),
        Some(mixing) => mixed(mixing, &stops.collect::<Vec<_>>()),
    }
}

/// `stops` mixed as `mixing` says, as stops close enough together that mixing between them in sRGB, as they're drawn,
/// looks the same: within half a level of 255 halfway between each two.
fn mixed(mixing: Mixing, stops: &[Stop]) -> Arc<[Stop]> {
    /// A hue can go all the way around, so halfway alone doesn't tell how straight the way is.
    const PARTS: usize = 8;
    /// How often a part is halved at most: a turn in HSL is sharp, and is closed in on.
    const HALVES: u32 = 6;
    fn split(at: &dyn Fn(f32) -> Color, a: (f32, Color), b: (f32, Color), halves: u32, out: &mut Vec<(f32, Color)>) {
        let t = 0.5 * (a.0 + b.0);
        let mid = at(t);
        let premul = |c: Color| [c.r * c.a, c.g * c.a, c.b * c.a, c.a];
        let (from, to, there) = (premul(a.1), premul(b.1), premul(mid));
        let off = (0..4).any(|i| (0.5 * (from[i] + to[i]) - there[i]).abs() > 0.5 / 255.0);
        if off && halves > 0 {
            split(at, a, (t, mid), halves - 1, out);
            out.push((t, mid));
            split(at, (t, mid), b, halves - 1, out);
        }
    }
    let around = mixing.hue == Hue::Longer && mixing.space.hue().is_some();
    let mut out = Vec::with_capacity(stops.len() * PARTS);
    let mut between = Vec::new();
    for w in stops.windows(2) {
        let [a, b] = [w[0], w[1]];
        out.push(a);
        if b.offset <= a.offset || (a.color == b.color && !around) {
            continue;
        }
        let at = |t: f32| mixing.mix([(a.color, f64::from(1.0 - t)), (b.color, f64::from(t))]);
        between.clear();
        let mut last = (0.0, a.color);
        for k in 1..=PARTS {
            let t = k as f32 / PARTS as f32;
            let next = (t, if k == PARTS { b.color } else { at(t) });
            split(&at, last, next, HALVES, &mut between);
            if k < PARTS {
                between.push(next);
            }
            last = next;
        }
        out.extend(between.iter().map(|&(t, color)| Stop {
            offset: a.offset + (b.offset - a.offset) * t,
            color,
        }));
    }
    out.extend(stops.last());
    out.into()
}
