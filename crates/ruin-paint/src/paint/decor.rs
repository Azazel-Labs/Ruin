//! Borders, colors, lengths and gradients, as boxes draw them.

use super::*;
use crate::layout::ImageRows;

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
    use BorderStyle::{Double, Groove, Ridge, Solid};
    let shows = |w: [f32; 4], c: [Color; 4]| {
        w.iter()
            .zip(c)
            .any(|(&w, c)| w > 0.0 && (always || !c.is_transparent()))
    };
    // Most borders are one solid ring, of their own colors.
    if styles == [Solid; 4] {
        return [shows(widths, colors).then_some((widths, colors)), None];
    }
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

/// How far in from the border box's edges (top, right, bottom, left) a background is filled under a border of
/// `widths`, `colors` and `styles` that hides it there, or `None` when it's filled to the edges. Two layers cut
/// along the same antialiased edge add up to more than the pixel holds, and the lower one shows in it: a background
/// filled to the border's outer edge is a hairline around it. So the fill ends a pixel in, or under the middle of
/// a border thinner than 2px, clear of the soft pixels at both of its edges. No further: a box's `opacity` fades
/// its fill and border each by itself, so the border of a faded box is another color where the fill is under it.
///
/// It's filled to the edges where any side lets it show: between dashes and dots, or through a color that isn't
/// opaque. Of a double border only the outer line counts, as the background shows between the two; a groove or
/// ridge has the joint of its halves in the middle, and it's the outer one that hides the fill's edge.
#[inline]
pub(crate) fn fill_insets(widths: [f32; 4], colors: [Color; 4], styles: [BorderStyle; 4]) -> Option<[f32; 4]> {
    use BorderStyle::{Double, Groove, Inset, Outset, Ridge, Solid};
    if widths == [0.0; 4] {
        return None;
    }
    // Most borders are the same line all round.
    if styles == [Solid; 4] && widths == [widths[0]; 4] {
        return colors
            .iter()
            .all(|c| c.a >= 1.0)
            .then_some([(widths[0] / 2.0).min(1.0); 4]);
    }
    let mut insets = [0.0; 4];
    for k in 0..4 {
        if widths[k] <= 0.0 {
            continue;
        }
        let outer = match styles[k] {
            Solid | Inset | Outset => widths[k],
            Groove | Ridge => widths[k] / 2.0,
            Double => widths[k] / 3.0,
            _ => return None,
        };
        if colors[k].a < 1.0 {
            return None;
        }
        insets[k] = (outer / 2.0).min(1.0);
    }
    Some(insets)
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
    let radii = corner::fit(style.corners(size, ctx), size);
    match &style.corner_shape {
        Some(shapes) => constrain(radii, shapes, size),
        None => radii,
    }
}

/// Gives back the room of a list well past what it holds (a first build's guess, or a list that shrank), keeping some
/// more to grow into ([`with_spare`]). A list that keeps its length keeps its room.
pub fn fit<T>(v: &mut Vec<T>) {
    let room = with_spare::<T>(v.len());
    if v.capacity() > room + room / 4 {
        v.shrink_to(room);
    }
}

/// [`fit`] for a list just guessed for, which gives back all but that: it's done once, so a length that goes up
/// and down by a little can't have it give room back and take it again.
pub fn fit_guess<T>(v: &mut Vec<T>) {
    v.shrink_to(with_spare::<T>(v.len()));
}

/// Empties `v` with room for `want` items. When it has to grow, it grows by some more than that ([`with_spare`]), which
/// [`fit`] keeps: a list that grows a little each frame (a feed's) grows its room now and then, not every frame (by
/// doubling it, which `fit` would give back).
pub fn room<T>(v: &mut Vec<T>, want: usize) {
    v.clear();
    if v.capacity() < want {
        v.reserve_exact(with_spare::<T>(want));
    }
}

/// The room for a list of `len` that's built again each time it changes, to grow into now and then rather than every
/// time: an eighth more, but no more than 64 KB, which on a page of thousands of elements stays empty.
pub fn with_spare<T>(len: usize) -> usize {
    len + (len / 8 + 16).min((64 << 10) / size_of::<T>().max(1))
}

/// `a.map(f)` for the four sides or corners of a box, built in place: an array's `map` is a loop the compiler
/// leaves as a call of its own, on paths that run for every box.
#[inline]
pub(crate) fn map4<T: Copy, U>(a: [T; 4], mut f: impl FnMut(T) -> U) -> [U; 4] {
    [f(a[0]), f(a[1]), f(a[2]), f(a[3])]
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
        GradientKind::Linear { angle, to_corner, .. } => {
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
            let radius = size.radii(*circle, (c[0] - rect.x, c[1] - rect.y), (rect.w, rect.h), ctx);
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

/// How much smaller than it is a box this long is looked at, across or down, in at most `most` pixels.
fn looked_at(long: f32, most: f32) -> f32 {
    (most / long).min(1.0)
}

/// Where a gradient is opaque, for [`crate::layout::OpaqueRows`], looked at in at most `most` pixels across and down:
/// `None` in a box of no size there is.
#[doc(hidden)]
pub fn gradient_rows(
    g: &Gradient,
    [w, h]: [f32; 2],
    current: Color,
    ctx: &LengthCtx,
    threshold: f32,
    most: f32,
) -> Option<ImageRows> {
    if !(w.is_finite() && h.is_finite()) {
        return None;
    }
    let paint = gradient(g, Rect::new(0.0, 0.0, w, h), current, ctx, None);
    let ready = cpu::gradient::Prepared::new(&paint);
    let scale = [looked_at(w, most), looked_at(h, most)];
    Some(opaque_rows([w, h], most, |x, y| {
        ready.at((x as f32 + 0.5) / scale[0], (y as f32 + 0.5) / scale[1], 0.0)[3] > threshold
    }))
}

/// [`gradient_rows`] of an image, stretched over the box. `None` too when its pixels are on the GPU alone.
#[doc(hidden)]
pub fn sprite_rows(sprite: &Sprite, [w, h]: [f32; 2], threshold: f32, most: f32) -> Option<ImageRows> {
    if (sprite.picture.is_none() && !sprite.image.has_cpu_pixels()) || !(w.is_finite() && h.is_finite()) {
        return None;
    }
    let size = [w * looked_at(w, most), h * looked_at(h, most)];
    let shape = RRect::new(Rect::new(0.0, 0.0, size[0], size[1]), [0.0; 4]);
    let tile = Tile {
        origin: [0.0; 2],
        size,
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
        size: (size[0].ceil(), size[1].ceil()),
        cmds,
        ..DisplayList::default()
    };
    let drawn = cpu::render(&list, &mut NoGlyphs);
    let least = threshold * 255.0;
    Some(opaque_rows([w, h], most, |x, y| {
        f32::from(drawn.pixels[(y * drawn.width as usize + x) * 4 + 3]) > least
    }))
}

/// The first and the last pixels that are `opaque` in each row of a box's, as it's [`looked_at`].
fn opaque_rows([w, h]: [f32; 2], most: f32, opaque: impl Fn(usize, usize) -> bool) -> ImageRows {
    let (across, down) = (looked_at(w, most), looked_at(h, most));
    // Rounding aside, no more than the most.
    let count = |long: f32| long.ceil().min(most) as usize;
    let columns = count(w * across);
    let ends = (0..count(h * down))
        .map(|y| {
            let first = (0..columns).find(|&x| opaque(x, y))?;
            let last = (first..columns).rev().find(|&x| opaque(x, y))?;
            Some([first as f32 / across, (last + 1) as f32 / across])
        })
        .collect();
    ImageRows { tall: 1.0 / down, ends }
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
