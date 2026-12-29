//! What the shader reads: instances, clips, transforms, stops, tracks and globals, as records.

use super::*;

/// One item to draw, as a command makes it. Which fields mean what depends on `kind` (see `paint.wgsl`). It's
/// kept in three parts: a [`Hot`] record every instance has, its color in a buffer of colors alone (so a patch
/// that only recolors, a theme or a hover, uploads four bytes an instance), and for all but bare glyphs a [`Cold`]
/// record with the rest. A bare glyph (a text glyph, most of what a page draws) is then 36 bytes.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Instance {
    /// Optional gap payload, stored in the cold record immediately following this instance's.
    pub(crate) tile_gap: Option<[f32; 2]>,
    pub(crate) rect: [f32; 4],
    pub(crate) radii: [f32; 4],
    pub(crate) aux0: [f32; 4],
    pub(crate) aux1: [u32; 4],
    pub(crate) color: u32,
    pub(crate) kind: u32,
    pub(crate) param: f32,
    pub(crate) stops: u32,
    pub(crate) tracks: u32,
    pub(crate) flags: u32,
}

/// A gradient's flags, in aux1.x, and its tile: the origin in aux1.yz, the width in aux1.w and the height in
/// `param` (paint.wgsl `tiled`).
pub(crate) fn gradient_tile(inst: &mut Instance, repeat: bool, tile: Option<&Tile>) {
    inst.aux1[0] = if repeat { REPEATING } else { 0 };
    if let Some(t) = tile {
        inst.aux1[0] |= TILED | [0, TILE_X][usize::from(t.repeat[0])] | [0, TILE_Y][usize::from(t.repeat[1])];
        inst.aux1[1] = t.origin[0].to_bits();
        inst.aux1[2] = t.origin[1].to_bits();
        inst.aux1[3] = t.size[0].to_bits();
        inst.param = t.size[1];
        if t.has_gaps() {
            inst.aux1[0] |= TILE_GAPS;
            inst.tile_gap = Some(std::array::from_fn(|k| if t.repeat[k] { t.gap[k] } else { 0.0 }));
        }
    }
}

/// Whether this instance owns a following gap record. Other kinds may reuse the same flag bits.
pub(crate) fn has_tile_gaps(kind: u32, cold: &Cold) -> bool {
    match kind & KIND {
        LINEAR | RADIAL | CONIC => cold.aux1[0] & TILE_GAPS != 0,
        IMAGE => cold.aux1[2] & IMAGE_GAPS != 0,
        _ => false,
    }
}

impl Instance {
    /// Its record in the instance buffer, `more` left for the caller unless it's a bare glyph, and the rest of
    /// it when it isn't one. A glyph painted with a gradient keeps the rest, as any other kind does.
    pub(crate) fn split(&self, clip: u32, transform: u32) -> (Hot, Option<Cold>) {
        let mut hot = Hot {
            rect: self.rect,
            kind: self.kind,
            clip,
            transform,
            more: 0,
        };
        let cold = Cold {
            radii: self.radii,
            aux0: self.aux0,
            aux1: self.aux1,
            param: self.param,
            stops: self.stops,
            tracks: self.tracks,
            flags: self.flags,
        };
        let mut rest = cold;
        rest.aux0[0] = 0.0;
        rest.aux0[1] = 0.0;
        if self.kind == GLYPH && same_words(cold_words(&rest), cold_words(&Cold::default())) {
            // The atlas is at most the device's largest texture, which is narrower than 65536.
            hot.kind = BARE_GLYPH;
            hot.more = self.aux0[0] as u32 | ((self.aux0[1] as u32) << 16);
            return (hot, None);
        }
        (hot, Some(cold))
    }
}

/// What the shader reads of every instance from the instance buffer: 32 bytes. `more` is a glyph's atlas corner
/// (u in the low 16 bits, v in the high) or, for any other kind, where the rest of it is in the cold records
/// (record 0, all zeros, for an instance that draws nothing). `kind` has the kind in its low 16 bits and the
/// transition it follows in the high ones (see [`tag`]).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Hot {
    pub(crate) rect: [f32; 4],
    pub(crate) kind: u32,
    pub(crate) clip: u32,
    pub(crate) transform: u32,
    pub(crate) more: u32,
}

/// The rest of an instance that isn't a glyph, in a storage buffer (`Cold` in `paint.wgsl`). `tracks` are
/// reserved for GPU-evaluated animation, so the format won't change when it comes.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Cold {
    pub(crate) radii: [f32; 4],
    pub(crate) aux0: [f32; 4],
    pub(crate) aux1: [u32; 4],
    pub(crate) param: f32,
    pub(crate) stops: u32,
    pub(crate) tracks: u32,
    pub(crate) flags: u32,
}

/// A running transition, as the shader evaluates it (`Track` in `paint.wgsl`): `head` is the easing's kind (0 a
/// curve, 1 steps, 2 linear points) with its step position in the next byte, the step count, and the start and duration (f32
/// bits, seconds from [`RenderCore::track_base`]); `ease` the curve; `from` and `to` its ends, packed colors
/// or an opacity's f32 bits. A border-color longhand sets [`BORDER_COLOR_TRACK`] in `head[0]`, with its
/// side (top/right/bottom/left = 0/1/2/3) at [`BORDER_SIDE_SHIFT`]; its color is in `from[0]`/`to[0]`.
/// Record 0 holds the time, in `head[2]`.
/// They follow the cold records in their buffer. A track occupies two cold-record slots: the first holds the
/// common payload, the second extra components for values such as shadows (WebGPU guarantees only four storage
/// buffers to a shader). For linear easing, head[1] counts points and ease[0] holds their first
/// track-record index as u32 bits. Point records pack sixteen [input, output] f32 pairs each,
/// zero-padded, and are addressed only through those references.
///
/// A keyframe animation's has [`ANIMATION`] in `head[0]`; its `head[1]` holds its stop count (the low 8
/// bits, and what's over 255 `<< 13`), its direction (`<< 8`), fill (`<< 10`) and whether it's paused (`1 << 12`), and `ease` its iteration count, the seconds it's
/// held at while paused, and its first stop's record (u32 bits); an iteration count of -1 is forever. `from` and `to` are both the element's own
/// value. Its stops follow all the tracks' records, one to a record: the easing to the next in `head[0]` and
/// `head[1]` as a transition's, the offset's f32 bits in `head[2]`, the curve in `ease`, and the value in `from`.
///
/// A radius command binding uses `reserved[0..4]` for additional TL/TR/BR/BL track indices (zero uses the
/// primary track). All samples combine before overlap reduction. Additional corner slots are unreachable
/// through the binding chain; consumers must follow `head[2]`, not increment the record index.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct TrackRecord {
    pub(crate) head: [u32; 4],
    pub(crate) ease: [f32; 4],
    pub(crate) from: [u32; 4],
    pub(crate) to: [u32; 4],
    pub(crate) extra_from: [u32; 4],
    pub(crate) extra_to: [u32; 4],
    pub(crate) reserved: [u32; 8],
}

/// A keyframe animation's flag in [`TrackRecord::head`]`[0]`.
pub(crate) const ANIMATION: u32 = 1 << 16;
pub(crate) const RADIUS_TRACK: u32 = 1 << 17;
pub(crate) const TRACK_BINDING: u32 = 1 << 18;
pub(crate) const SHADOW_TRACK: u32 = 1 << 19;
pub(crate) const DISCRETE_TRACK: u32 = 1 << 20;
pub(crate) const FILTER_TRACK: u32 = 1 << 21;
pub(crate) const FILTER_TINT: u32 = 1 << 22;
pub(crate) const BORDER_COLOR_TRACK: u32 = 1 << 23;
pub(crate) const BORDER_SIDE_SHIFT: u32 = 24;

/// A value as a record holds it (see [`TrackRecord`]).
pub(crate) fn track_value(v: &AnimatedValue) -> [u32; 4] {
    match v {
        AnimatedValue::Colors(c) => c.map(pack),
        AnimatedValue::Opacity(o) => [o.to_bits(), 0, 0, 0],
        AnimatedValue::Radii(r) => r.map(f32::to_bits),
        AnimatedValue::FilterData(v) => [v.values[0].to_bits(), v.values[1].to_bits(), v.values[2].to_bits(), 0],
        // A transform's is evaluated here, not in the shader (see `RenderCore::set_time`).
        AnimatedValue::Transform(_) | AnimatedValue::TextStrokeWidth(_) | AnimatedValue::Navigation(_) => [0; 4],
        // Lists are lowered to their individual drawing records before they are bound to commands.
        AnimatedValue::Shadows(_) | AnimatedValue::RadiusLengths(_) | AnimatedValue::Filters(_) => [0; 4],
        // Laid out by the document: nothing draws with one.
        AnimatedValue::Layout(_) => [0; 4],
        // Drawn by svg paint, which samples it itself.
        AnimatedValue::SvgLength(_) => [0; 4],
        // Placed by paint along the box's path, which rewrites its transform each frame.
        AnimatedValue::OffsetDistance(_) | AnimatedValue::OffsetRotate(_) => [0; 4],
        // The app reads it, to bend what it draws the page on.
        AnimatedValue::HostBend(_) => [0; 4],
        // Paint samples it and rewrites the box's transform, and what it draws where its size runs.
        AnimatedValue::Place(_) => [0; 4],
        // Paint samples these and writes what they draw again.
        AnimatedValue::ClipPath(_)
        | AnimatedValue::Images(_)
        | AnimatedValue::SoleImage(_)
        | AnimatedValue::Positions(_)
        | AnimatedValue::Sizes(_)
        | AnimatedValue::CornerShape(_) => [0; 4],
        AnimatedValue::ShadowItem(s) => [s.value.x, s.value.y, s.value.blur, s.value.spread].map(f32::to_bits),
    }
}

fn track_extra(v: &AnimatedValue) -> [u32; 4] {
    match v {
        AnimatedValue::FilterData(v) => [v.color.map_or(0, pack), 0, 0, 0],
        AnimatedValue::ShadowItem(s) => [
            pack(s.value.color),
            u32::from(s.present) | u32::from(s.value.inset) << 1,
            0,
            0,
        ],
        _ => [0; 4],
    }
}

fn value_flags(v: &AnimatedValue) -> u32 {
    match v {
        AnimatedValue::Radii(_) => RADIUS_TRACK,
        AnimatedValue::FilterData(v) => {
            FILTER_TRACK | if v.discrete { DISCRETE_TRACK } else { 0 } | if v.color.is_some() { FILTER_TINT } else { 0 }
        }
        AnimatedValue::ShadowItem(s) => SHADOW_TRACK | if s.discrete { DISCRETE_TRACK } else { 0 },
        _ => 0,
    }
}

/// An easing as a record holds it: its kind and step position, its step count, and its curve.
pub(crate) fn track_easing(e: &Easing, first: u32, extra: &mut Vec<TrackRecord>) -> (u32, u32, [f32; 4]) {
    match e {
        Easing::CubicBezier(p) => (0, 0, *p),
        Easing::Linear(curve) => {
            let start = extra.len();
            let points = curve.points();
            extra.resize(start + points.len().div_ceil(16), TrackRecord::default());
            let floats: &mut [f32] = bytemuck::cast_slice_mut(&mut extra[start..]);
            floats[..points.len() * 2].copy_from_slice(bytemuck::cast_slice(points));
            (
                2,
                points.len() as u32,
                [f32::from_bits(first + start as u32), 0.0, 0.0, 0.0],
            )
        }
        Easing::Steps(n, position) => {
            let position = match position {
                StepPosition::Start => 0,
                StepPosition::End => 1,
                StepPosition::None => 2,
                StepPosition::Both => 3,
            };
            (1 | position << 8, *n, [0.0; 4])
        }
    }
}

impl TrackRecord {
    /// Track `t`'s record, its time counted from `base`; an animation's stops are pushed to `stops`, whose
    /// first record is `first`.
    pub(crate) fn of(t: &Track, base: f64, first: u32, stops: &mut Vec<TrackRecord>) -> TrackRecord {
        let extra = |v: &AnimatedValue| {
            if matches!(v, AnimatedValue::Radii(_)) {
                [u32::from(t.radii_mask), 0, 0, 0]
            } else {
                track_extra(v)
            }
        };
        let border = t
            .property
            .border_side()
            .map_or(0, |side| BORDER_COLOR_TRACK | (side as u32) << BORDER_SIDE_SHIFT);
        let kind = value_flags(&t.from) | border;
        let start = ((t.start - base) as f32).to_bits();
        let Some(a) = &t.animation else {
            let (easing, steps, ease) = track_easing(&t.easing, first, stops);
            return TrackRecord {
                head: [kind | easing, steps, start, t.duration.to_bits()],
                ease,
                from: track_value(&t.from),
                to: track_value(&t.to),
                extra_from: extra(&t.from),
                extra_to: track_extra(&t.to),
                ..TrackRecord::default()
            };
        };
        let at = first + stops.len() as u32;
        let stop_start = stops.len();
        stops.resize(stop_start + a.stops.len(), TrackRecord::default());
        for (i, s) in a.stops.iter().enumerate() {
            let (kind, steps, ease) = track_easing(&s.easing, first, stops);
            let value = s.value.scaled(t.scale);
            stops[stop_start + i] = TrackRecord {
                head: [kind | value_flags(&value), steps, s.offset.to_bits(), 0],
                ease,
                from: track_value(&value),
                to: [0; 4],
                extra_from: track_extra(&value),
                ..TrackRecord::default()
            };
        }
        let n = a.stops.len() as u32;
        let flags = (n & 0xff)
            | (n >> 8) << 13
            | (a.direction as u32) << 8
            | (a.fill as u32) << 10
            | u32::from(a.held.is_some()) << 12;
        TrackRecord {
            head: [
                ANIMATION | border | (kind & (RADIUS_TRACK | SHADOW_TRACK | FILTER_TRACK | FILTER_TINT)),
                flags,
                start,
                t.duration.to_bits(),
            ],
            // Forever as -1: WGSL leaves infinities to the implementation.
            ease: [
                if a.iterations.is_finite() { a.iterations } else { -1.0 },
                a.held.unwrap_or(0.0),
                f32::from_bits(at),
                0.0,
            ],
            from: track_value(&t.from),
            to: track_value(&t.to),
            extra_from: extra(&t.from),
            extra_to: track_extra(&t.to),
            ..TrackRecord::default()
        }
    }
}

/// The transition command `cmd` of `list` follows, as instances carry it: its index plus one, or 0 for none (and
/// for any past the 65535th, which draw their end values).
pub(crate) fn track_of(list: &DisplayList, cmd: usize) -> u32 {
    if list.animated.is_empty() {
        return 0;
    }
    let k = list.animated.partition_point(|a| a.0 < cmd as u32);
    let Some(&(c, t)) = list.animated.get(k).filter(|a| a.0 == cmd as u32) else {
        return 0;
    };
    let record = if list.animated.get(k + 1).is_some_and(|a| a.0 == c)
        || matches!(list.tracks[t as usize].to, AnimatedValue::Radii(_))
    {
        list.tracks.len() + 1 + k
    } else {
        t as usize + 1
    };
    if record <= KIND as usize { record as u32 } else { 0 }
}

/// The transition that moves transform command `cmd` of `list` (a `PushTransform`), if one does: the renderer
/// evaluates it each frame, rewriting the transform's record (see [`RenderCore::set_time`]).
pub(crate) fn motion_of(list: &DisplayList, cmd: usize) -> Option<usize> {
    crate::paint::cpu::motion_of(list, cmd)
}

/// Sets the transition instances follow (see [`track_of`]) in their kind's high bits, and returns whether that
/// changed any.
pub(crate) fn tag(hot: &mut [Hot], track: u32) -> bool {
    let mut changed = false;
    for h in hot {
        let kind = (h.kind & KIND) | track << 16;
        changed |= kind != h.kind;
        h.kind = kind;
    }
    changed
}

const _: () = assert!(size_of::<TrackRecord>() == 2 * size_of::<Cold>());

pub(crate) const HOT_WORDS: usize = size_of::<Hot>() / 4;
pub(crate) const COLD_WORDS: usize = size_of::<Cold>() / 4;

/// Records as words, to compare without calling out to `memcmp` (a patch compares one per glyph).
pub(crate) fn hot_words(h: &Hot) -> &[u32; HOT_WORDS] {
    bytemuck::cast_ref(h)
}

pub(crate) fn cold_words(c: &Cold) -> &[u32; COLD_WORDS] {
    bytemuck::cast_ref(c)
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct ClipRecord {
    pub(crate) rect: [f32; 4],
    pub(crate) radii: [f32; 4],
    pub(crate) bounds: [f32; 4],
    pub(crate) parent: u32,
    /// The transform its rect is in.
    pub(crate) xform: u32,
    /// The fade (a record with [`FADES`]) that multiplies the alpha of what's drawn in it: itself, for one;
    /// that of its parent, for a clip; 0 for none.
    pub(crate) alpha: u32,
    /// [`FADES`] for a record that fades rather than clips (a `PushOpacity`'s, its opacity in `rect[0]`, or one
    /// that ends the fades around it, whose `alpha` is 0), with the transition of its opacity in the high 16 bits.
    pub(crate) flags: u32,
}

/// [`ClipRecord::flags`]' mark of a record that fades what's drawn in it instead of clipping it.
pub(crate) const FADES: u32 = 1;
/// [`ClipRecord::flags`]' mark of a clip whose corners a transition changes (its binding in the high 16 bits):
/// the core rewrites its radii each frame ([`RenderCore::animate_clips`]), so the shader reads them as they are.
pub(crate) const RADIUS_CLIP: u32 = 2;
/// [`ClipRecord::flags`]' mark of a clip path with a part covered from its edges (exact.rs `PART_PROGRAM`), which
/// only the clipped shaders cover ([`RenderCore::shading`]). The shader doesn't read this bit.
pub(crate) const PATH_CLIP: u32 = 8;
/// [`ClipRecord::flags`]' mark of a clip path that's one polygon with a rectangle inside it ([`inscribed_box`]),
/// x0, y0, x1, y1 in its transform's coordinates in the last two stops of its program: the shader covers a pixel
/// there whole without its edges, and a quad there holds it (paint.wgsl `INSCRIBED`, stats.rs `clip_holds`).
pub(crate) const INSCRIBED: u32 = 16;

impl ClipRecord {
    /// A record that multiplies the alpha of what's drawn in it by `opacity` (or that transition, which isn't 0),
    /// inside clip `parent`, whose bounds it keeps, and its fades.
    pub(crate) fn fade(opacity: f32, track: u32, parent: u32, clips: &[ClipRecord], xform: u32) -> ClipRecord {
        ClipRecord {
            rect: [opacity, 0.0, 0.0, 0.0],
            radii: [0.0; 4],
            bounds: clips[parent as usize].bounds,
            parent,
            xform,
            alpha: clips.len() as u32,
            flags: FADES | track << 16,
        }
    }
}

/// A transform as the shader reads it (`Xform` in `paint.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct XformRecord {
    pub(crate) m: [f32; 4],
    pub(crate) t: [f32; 4],
    pub(crate) im: [f32; 4],
    pub(crate) it: [f32; 4],
}

impl XformRecord {
    /// A record that moves by `t` from its parent's, record `parent` (which isn't one of these): `it.w` marks it
    /// and `it.z` holds `parent`'s bits (`xform` in paint.wgsl). Changing the parent leaves it as it is.
    pub(crate) fn relative(parent: u32, t: [f32; 2]) -> XformRecord {
        XformRecord {
            m: [1.0, 0.0, 0.0, 1.0],
            t: [t[0], t[1], 1.0, 0.0],
            im: [1.0, 0.0, 0.0, 1.0],
            it: [-t[0], -t[1], f32::from_bits(parent), 1.0],
        }
    }

    /// The record for transform `k` of `info`.
    pub(crate) fn at(info: &[XfInfo], k: usize) -> XformRecord {
        let i = &info[k];
        if i.relative {
            XformRecord::relative(i.parent, [i.local[4], i.local[5]])
        } else {
            XformRecord::of(&i.xf)
        }
    }

    pub(crate) fn of(xf: &Xf) -> XformRecord {
        // Seen in perspective, only its inverse, whole: `t.w` marks it (paint.wgsl `PROJECTIVE`), and the vertex
        // stage inverts it again.
        if let Some(p) = &xf.persp {
            let (f, i) = (p.fwd, p.inv);
            // Both maps are scaled so their largest entry is 1, which loses how far away anything is: what they were
            // scaled by, so that the page's own w at a pixel is this over the inverse's w there.
            let depth = (i[6] * f[4] + i[7] * f[5] + i[8] * f[8]) * p.depth;
            return XformRecord {
                m: [i[0], i[1], i[2], i[3]],
                t: [i[4], i[5], xf.scale, PROJECTIVE],
                im: [i[6], i[7], i[8], depth],
                it: [0.0; 4],
            };
        }
        let [a, b, c, d, e, f] = xf.fwd;
        let [ia, ib, ic, id, ie, iff] = xf.inv;
        XformRecord {
            m: [a, b, c, d],
            t: [e, f, xf.scale, if xf.moves_only() { 0.0 } else { 1.0 }],
            im: [ia, ib, ic, id],
            it: [ie, iff, 0.0, 0.0],
        }
    }
}

/// Transform `local` inside `outer`. One that only moves is added to `outer`'s offset, as paint.wgsl `xform`
/// composes a record [`XformRecord::relative`] to its parent's.
pub(crate) fn compose(outer: &Xf, local: &vector::Transform) -> Xf {
    if outer.persp.is_some() || !vector::is_translation(local) {
        return outer.then(local);
    }
    let [a, b, c, d, e, f] = outer.fwd;
    let [ia, ib, ic, id, ie, iff] = outer.inv;
    let (x, y) = (local[4], local[5]);
    Xf {
        fwd: [a, b, c, d, a * x + c * y + e, b * x + d * y + f],
        inv: [ia, ib, ic, id, ie - x, iff - y],
        scale: outer.scale,
        persp: None,
        motion: outer.motion,
        keeps_pixels: outer.keeps_pixels && vector::keeps_pixels(local),
    }
}

/// Transform `info` inside `outer`: a projection's map ([`XfInfo::h`]), or its matrix ([`compose`]).
pub(crate) fn compose_info(outer: &Xf, info: &XfInfo) -> Xf {
    match &info.h {
        Some(h) => outer.project(h),
        None if info.moving => compose(outer, &info.local).moving(outer, info.text_motion()),
        None => compose(outer, &info.local),
    }
}

/// Transform `k` of `info` composed with those around it. One that's relative moves from its parent's, which
/// isn't.
pub(crate) fn xf_at(info: &[XfInfo], k: usize) -> Xf {
    let i = &info[k];
    if i.relative {
        compose(&info[i.parent as usize].xf, &i.local)
    } else {
        i.xf
    }
}

/// The device bounds of `bounds` through transform `k` of `info`, as [`xf_at`]'s, without composing one that's
/// relative: its move is added to `bounds`, then its parent's taken.
#[inline]
pub(crate) fn device_bounds_at(info: &[XfInfo], k: usize, bounds: Bounds) -> Bounds {
    let i = &info[k];
    if !i.relative {
        return i.xf.device_bounds(bounds);
    }
    let (x, y) = (i.local[4], i.local[5]);
    info[i.parent as usize]
        .xf
        .device_bounds([bounds[0] + x, bounds[1] + y, bounds[2] + x, bounds[3] + y])
}

/// Whether transform `k` of `info` only moves things, as [`xf_at`]'s does.
#[inline]
pub(crate) fn moves_only_at(info: &[XfInfo], k: usize) -> bool {
    let i = &info[k];
    if i.relative { &info[i.parent as usize] } else { i }.xf.moves_only()
}

/// What a transform record came from, to compose it again when a patch changes it or one around it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct XfInfo {
    /// The transform it's inside (0, the identity, for none).
    pub(crate) parent: u32,
    /// Its `PushTransform`'s place in the list it was built for ([`NO_PUSH`] for the root, or a projection).
    pub(crate) cmd: u32,
    /// Its own matrix, from the display list.
    pub(crate) local: vector::Transform,
    /// For a projection drawn through it ([`Cmd::PushProjection`]), its map, which it's composed with instead.
    pub(crate) h: Option<vector::Projective>,
    /// It composed with those around it, kept up to date for one that isn't [`XfInfo::relative`] ([`xf_at`]
    /// composes one that is: a patch that moves the transform around it leaves it as it is).
    pub(crate) xf: Xf,
    /// Whether its record only moves from its parent's ([`XformRecord::relative`]): one that only moves with no
    /// transform inside it (a group's, a row's), so rewriting the transform around it (a scroll container's)
    /// leaves its record as it is.
    pub(crate) relative: bool,
    /// Whether a patch can change it by rewriting its record alone: nothing inside it opened a layer or a canvas
    /// with a texture of its own, whose bounds were worked out through it. (A canvas drawn straight into its pass
    /// is moved along with it, and so are the clips inside it, see [`RenderCore::move_clips`], and the masks,
    /// see [`MaskPlace`].)
    pub(crate) simple: bool,
    /// Whether a transition moves it, each frame, with nothing else rewritten ([`RenderCore::set_time`]): the
    /// clips and layers inside it are bounded by those around it, not through it, and it's never
    /// [`XfInfo::relative`]. A mask, clip path or canvas inside one pins it where it is (paint repaints those).
    pub(crate) moving: bool,
    /// How little and how much its transition scales it, at any time (`Track::scales`), when it's
    /// [`XfInfo::moving`]: what the paths inside it are made for (`Build::units`), so they hold as it runs.
    pub(crate) motion: [f32; 2],
    /// Whether a path or picture was drawn inside it, moving: another transition of it that scales it past
    /// [`XfInfo::motion`] builds it again.
    pub(crate) motion_paths: bool,
    /// Whether a patch had changed it before it was built (a map panned by setting its transform each frame): the
    /// clips and layers inside it are bounded by those around it, as a moving one's are, so a patch that moves it
    /// rewrites its record alone. What's inside is drawn as a fresh frame draws it.
    pub(crate) loose: bool,
    /// Whether a patch had scaled, turned or slanted it before it was built (a map zoomed): loose, and the paths
    /// inside are covered from their edges by programs made for a range of its scales ([`XfInfo::scales`],
    /// [`XfInfo::cut`], see `Build::units`), so a patch that zooms it rewrites its record alone too.
    pub(crate) zoomed: bool,
    /// How much a patch may scale it from `built` with what's inside it drawn as a build would draw it, at least
    /// and at most: a path covered from its edges is made for some scales, one drawn from its mask for scales
    /// that don't magnify it, text from bitmaps or from fields as its size on the screen says, a picture from one of
    /// its levels.
    pub(crate) scales: [f32; 2],
    /// What the text inside allows of it.
    pub(crate) text: TextLimits,
    /// Whether the transition that moves it scales or turns it.
    pub(crate) reshapes: bool,
    /// How much it scaled lengths at most and at least when it was built.
    pub(crate) built: [f32; 2],
    /// For a zoomed one that scales evenly, the scale its paths' programs are made for, in device pixels to its unit
    /// (`edges::Units::Cut`): a patch zooms it with those programs while `edges::keeps_cut` says so, and the build
    /// after keeps it while it does, so zooming builds again only when the zoom has gone past it, both ways. 0 for
    /// one whose programs are made for the scale they're drawn at, or a power of two of it.
    pub(crate) cut: f32,
    /// The transform with a [`XfInfo::cut`] it's inside or is (0 for none), and the transform from that one's
    /// coordinates to its own: the locals of those between, which a patch that zooms the cut one leaves as they are.
    pub(crate) cut_at: u32,
    pub(crate) cut_rel: vector::Transform,
    /// How much it scaled lengths at most the two times before it came to scale as it does (0 for not known), the
    /// earlier first, as patches and the builds between saw it: where a zoom is going, for the cut a patch that
    /// zoomed it past its cut picks (`edges::cut_toward`).
    pub(crate) trail: [f32; 2],
    /// Whether it's a sheet's ([`sheet::Sheet`]), which isn't what's around it composed with a matrix of its own: a patch
    /// leaves it as the build made it, and one that changes a transform around it builds again.
    pub(crate) sheet: bool,
}

/// [`XfInfo::cmd`] of a transform opened by no `PushTransform`.
pub(crate) const NO_PUSH: u32 = u32::MAX;

/// In `RenderCore::xf_moved`: a patch moved the transform ([`XfInfo::loose`]).
pub(crate) const MOVED: u8 = 1;
/// In `RenderCore::xf_moved`: a patch scaled, turned or slanted it ([`XfInfo::zoomed`]).
pub(crate) const ZOOMED: u8 = 2;
/// In `RenderCore::xf_seen`: the last list didn't have the transform, so one that changes in the next is likely moved
/// each frame.
pub(crate) const NEW: u8 = 4;

impl XfInfo {
    /// A transform's info as a build opens it, with no limit yet on how a patch may scale it.
    pub(crate) fn new(parent: u32, local: vector::Transform, h: Option<vector::Projective>, xf: Xf) -> XfInfo {
        XfInfo {
            parent,
            cmd: NO_PUSH,
            local,
            h,
            built: [
                crate::paint::edges::max_scale(&xf.fwd),
                crate::paint::edges::min_scale(&xf.fwd),
            ],
            xf,
            relative: false,
            simple: true,
            moving: false,
            motion: [1.0; 2],
            motion_paths: false,
            loose: false,
            zoomed: false,
            text: TextLimits::NONE,
            reshapes: false,
            scales: [0.0, f32::INFINITY],
            cut: 0.0,
            cut_at: 0,
            cut_rel: vector::IDENTITY,
            trail: [0.0; 2],
            sheet: false,
        }
    }

    /// Whether the paths inside it, made for the transition that moved it, are as a build would draw them for one
    /// that scales it by `scales`: within what they were made for, and past what a mask is sharp at only if that
    /// was too.
    pub(crate) fn holds_motion(&self, [least, most]: [f32; 2]) -> bool {
        use crate::paint::edges::MASK_SCALE;
        let [lo, hi] = self.motion;
        !self.motion_paths
            || (least >= lo * (1.0 - 1e-4) && most <= hi * (1.0 + 1e-4) && (most > MASK_SCALE) == (hi > MASK_SCALE))
    }

    /// Whether `xf`, what a patch makes of it, scales it within [`XfInfo::scales`] from how it was built.
    pub(crate) fn scales_within(&self, xf: &Xf) -> bool {
        let [lo, hi] = self.scales;
        if lo <= 0.0 && hi == f32::INFINITY {
            return true;
        }
        // Its programs were made for its cut, scaling evenly: one that scales otherwise is built as such.
        if self.cut > 0.0 && crate::paint::edges::even_scale(&xf.fwd).is_none() {
            return false;
        }
        let now = [
            crate::paint::edges::max_scale(&xf.fwd),
            crate::paint::edges::min_scale(&xf.fwd),
        ];
        (0..2).all(|i| {
            let c = if self.built[i] > 0.0 {
                now[i] / self.built[i]
            } else if now[i] == self.built[i] {
                1.0
            } else {
                f32::NAN
            };
            c >= lo && c <= hi
        })
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct StopRecord {
    pub(crate) offset: f32,
    pub(crate) color: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct Globals {
    pub(crate) size: [f32; 2],
    pub(crate) origin: [f32; 2],
    /// The cold record the transitions' records start from.
    pub(crate) tracks: u32,
    pub(crate) pad: [u32; 3],
}

/// Straight-alpha RGBA8, red in the low byte (WGSL's `unpack4x8unorm`), as [`Rgba8::pack`] rounds it.
#[inline]
pub(crate) fn pack(c: Color) -> u32 {
    Rgba8::pack(c).0
}

/// A run's origin, rounded to the pixel its glyphs snap from.
#[inline]
pub(crate) fn run_at(origin: [f32; 2]) -> [f32; 2] {
    [round_px(origin[0]), round_px(origin[1])]
}

pub(crate) fn rect4(r: &RRect) -> [f32; 4] {
    [r.rect.x, r.rect.y, r.rect.w, r.rect.h]
}

/// x0, y0, x1, y1.
pub(crate) type Bounds = [f32; 4];

/// Where one display-list command's instances went, so [`RenderCore::patch`] can rewrite them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CmdRecord {
    /// Its first instance, and how many (a `PushLayer`'s is its layer's composite, if it drew).
    pub(crate) first: u32,
    pub(crate) count: u32,
    /// The clip it was drawn in.
    pub(crate) clip: u32,
    /// The pass it was drawn in.
    pub(crate) pass: u32,
    /// The transform it was drawn through. (A `PushTransform`'s own record is in `first`.)
    pub(crate) xform: u32,
    /// A glyph run's [`glyph_key`] and the pixel its origin snaps to: one with the same key draws the same
    /// instances, but for their color, moved by as many pixels as its origin moved. [`STALE_KEY`] once a patch
    /// gave it other glyphs.
    pub(crate) key: u64,
    pub(crate) at: [f32; 2],
    /// A glyph run's instances from `first` when it placed them all at once, built afresh (through no transform, or one that only moves), or
    /// [`NOT_WHOLE`]: a full build moves those of a run that only moved.
    pub(crate) whole: u32,
}

/// [`CmdRecord::whole`] for any command but a glyph run placed whole.
pub(crate) const NOT_WHOLE: u32 = u32::MAX;

/// How many records either side of where a glyph run's was a full build looks for it, when the commands before it
/// changed in number: about as many as a scroll container's rows that slide in or out at once draw.
pub(crate) const PREV_REACH: isize = 48;

/// [`CmdRecord::first`] of a `PushLayer` that has no composite (yet): one built as a fade past the layer budget
/// has its fade's clip record there, as a `PushOpacity` does.
pub(crate) const NO_COMPOSITE: u32 = u32::MAX;

/// [`CmdRecord::first`] of a `PushProjection` drawn into a pass of its own; one drawn directly has its transform
/// record there, as a `PushTransform` does.
pub(crate) const LAYERED: u32 = u32::MAX;

/// [`CmdRecord::key`] of a glyph run a patch gave other glyphs (text that changes, a counter or a clock): it's
/// written whole the next time it's patched without hashing its glyphs to compare, as the text most likely
/// changed again. No [`glyph_key`] is this.
pub(crate) const STALE_KEY: u64 = u64::MAX;

/// What a glyph run's instances are made from, besides its color and where it is: its font, size, skew and
/// glyphs, placed from its origin (see [`snap_glyph_at`](ruin::paint::cpu::snap_glyph_at)).
/// The record of a bare glyph in `slot` at `(ox, oy)`, its snapped origin, under the clip and transform in
/// `head`, widening `bounds` to hold it.
#[inline(always)]
pub(crate) fn bare_glyph(
    (ox, oy): (f32, f32),
    slot: AtlasSlot,
    (clip, transform): (u32, u32),
    bounds: &mut Bounds,
) -> Hot {
    let (x, y) = (ox + slot.x, oy + slot.y);
    let (w, h) = (slot.w, slot.h);
    // Compared rather than `min` and `max`, which treat NaN as missing: one instruction each for what's never NaN.
    let lower = |a: f32, b: f32| if a < b { a } else { b };
    let upper = |a: f32, b: f32| if a > b { a } else { b };
    *bounds = [
        lower(x, bounds[0]),
        lower(y, bounds[1]),
        upper(x + w, bounds[2]),
        upper(y + h, bounds[3]),
    ];
    Hot {
        rect: [x, y, w, h],
        kind: BARE_GLYPH,
        clip,
        transform,
        more: slot.uv,
    }
}

/// Writes the glyphs from the start of a run that its face's `pages` have slots for already into `out`, from
/// its start, as [`Build::direct_glyph`] would each, snapped from the run's rounded origin `(rx, ry)`. Stops at
/// the first glyph without a slot, or when `out` is full; a glyph with nothing to draw takes no record. Returns
/// how many glyphs it took and how many records it wrote.
///
/// A loop of its own, away from [`Build::cmd`]'s many locals, so what it carries from glyph to glyph stays in
/// registers. A run's glyphs are mostly on one page of the table and one baseline: the page is looked up, and the
/// baseline snapped, again only when a glyph's differs from the one before.
#[inline(never)]
pub(crate) fn known_glyphs(
    glyphs: &[GlyphPos],
    pages: &Pages,
    (rx, ry): (f32, f32),
    head: (u32, u32),
    out: &mut [Hot],
    bounds: &mut Bounds,
) -> (usize, usize) {
    let mut b = *bounds;
    let mut wrote = 0;
    let mut taken = 0;
    let (mut at, mut page) = (usize::MAX, &NO_PAGE);
    let (mut y, mut oy) = (None, 0.0);
    for g in glyphs {
        let p = g.glyph as usize / DENSE;
        if p != at {
            let Some(Some(dense)) = pages.get(p) else { break };
            (at, page) = (p, &**dense);
        }
        if y != Some(g.y.to_bits()) {
            (y, oy) = (Some(g.y.to_bits()), snap_glyph_y(g.y) + ry);
        }
        let (sx, sub) = snap_glyph_x(g.x);
        let Some(known) = page[g.glyph as usize % DENSE * 4 + usize::from(sub & 3)] else {
            break;
        };
        let Some(slot) = known else {
            taken += 1;
            continue;
        };
        let Some(record) = out.get_mut(wrote) else { break };
        *record = bare_glyph((sx + rx, oy), slot, head, &mut b);
        wrote += 1;
        taken += 1;
    }
    *bounds = b;
    (taken, wrote)
}

pub(crate) fn glyph_key(
    font: FontId,
    size: f32,
    [skew, blur, stroke]: [f32; 3],
    mask: bool,
    glyphs: &[GlyphPos],
) -> u64 {
    let mut h = FastHasher::default();
    font.hash(&mut h);
    h.write_u32(size.to_bits());
    h.write_u32(skew.to_bits());
    h.write_u32(blur.to_bits());
    h.write_u32(stroke.to_bits());
    h.write_usize(glyphs.len());
    // A glyph and where along the line it is make one word; where across, a second hash beside the first, so
    // the two run side by side rather than one after the other.
    let mut across = FastHasher::default();
    for g in glyphs {
        h.write_u64(u64::from(g.glyph) | u64::from(g.x.to_bits()) << 32);
        across.write_u32(g.y.to_bits());
    }
    h.write_u64(across.finish());
    h.write_u8(u8::from(mask));
    h.finish().min(STALE_KEY - 1)
}

pub(crate) const EVERYWHERE: Bounds = [-1e9, -1e9, 1e9, 1e9];

/// A mask being built: its pass, what it drew (once its content started), and how it masks.
pub(crate) struct MaskOpen {
    pub(crate) pass: usize,
    pub(crate) drawn: Option<[i32; 4]>,
    pub(crate) content: bool,
    pub(crate) luminance: bool,
    pub(crate) inverted: bool,
    /// Its place in [`Build::masks_through`], inside a transform.
    pub(crate) place: Option<usize>,
}

/// The `PopClip` that closes the clip `cmds[start]` opens.
pub(crate) fn clip_end(cmds: &[Cmd], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, c) in cmds.iter().enumerate().skip(start) {
        match c {
            Cmd::PushClip(_) | Cmd::PushClipPath(_) => depth += 1,
            Cmd::PopClip => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

pub(crate) fn intersect(a: Bounds, b: Bounds) -> Bounds {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

pub(crate) fn is_empty(b: Bounds) -> bool {
    b[2] <= b[0] || b[3] <= b[1]
}
