// Ruin's paint shader: one instanced quad per display-list item, with the CPU reference renderer's coverage
// math (ruin-paint/src/paint/cpu.rs and cpu/) ported line for line, so the two agree to within rounding.
//
// Colors are premultiplied sRGB and blend source-over in sRGB (One, OneMinusSrcAlpha), as browsers do; the
// target must be a non-sRGB format so the hardware doesn't convert them. Where `ruin_linear_blend` says the target
// blends in linear light, colors are mixed and filtered in sRGB all the same and converted as they're drawn (`ink`):
// the target, and the layers, are of an sRGB format or a float one, and what's read of them is linear.
//
// This is the math alone: it reads its records through the `ruin_*` accessors (`ruin_clip`, `ruin_atlas`, ...)
// and is entered through `ruin_vertex` and `ruin_fragment`. paint_wgpu.wgsl gives the wgpu renderer's bindings
// for them, and ruin-capi-gen translates this part to HLSL for engines that bind their own way.

// Whether colors may be brighter than white, for a float target that keeps them: an HDR renderer's copy of this shader
// says true (shaders.rs `hdr`), and reads its colors with `ruin_light` (lights.wgsl).
const HDR: bool = false;

const FILL: u32 = 0u;
const LINEAR: u32 = 1u;
const RADIAL: u32 = 2u;
const BORDER: u32 = 3u;
// A border's flag: its sides are all the instance's color, not their own in aux1.
const ONE_COLOR: u32 = 16u;
// A border's flags, after that: its dotted sides, from top to left (lib.rs `DOTTED`).
const DOTTED: u32 = 32u;
// A gradient's flags in aux1.x (lib.rs `REPEATING`): its stops repeat; it's drawn in a tile; the tile repeats
// across; and down.
const REPEATING: u32 = 1u;
const TILED: u32 = 2u;
const TILE_X: u32 = 4u;
const TILE_Y: u32 = 8u;
const TILE_GAPS: u32 = 16u;
const FILL_JOIN_TOP: u32 = 32u;
// A fill gradient's ramp header and strip follow its stops (`ramp`).
const GRADIENT_RAMP: u32 = 512u;
const SHADOW: u32 = 4u;
const INSET: u32 = 5u;
const GLYPH: u32 = 6u;
// A GLYPH with nothing but its atlas corner, which is in `more` (lib.rs `BARE_GLYPH`); the vertex shader passes
// it on as a GLYPH.
const BARE_GLYPH: u32 = 16u;
const LAYER: u32 = 7u;
const HOST: u32 = 8u;
const MASKED: u32 = 9u;
// A MASKED composite's flag: its second layer is a copy of what's under it, which it mixes with by the blend mode
// in the flags from MASKED_BLEND_SHIFT (lib.rs `MASKED_BLEND`, `blend_mixed`).
const MASKED_BLEND: u32 = 4u;
const MASKED_BLEND_SHIFT: u32 = 8u;
const CONIC: u32 = 10u;
const IMAGE: u32 = 11u;
// One pass of a filter's blur (lib.rs `BLUR`), along y with flag BLUR_DOWN, as far each way as MAX_BLUR_REACH at
// most (paint `blur_reach`).
const BLUR: u32 = 12u;
const BLUR_DOWN: u32 = 1u;
// A BLUR that shrinks its layer by its param each way through a tent filter, or grows it back bilinearly (lib.rs
// `BLUR_SHRINK`, `BLUR_GROW`): a big blur runs at a fraction of the size.
const BLUR_SHRINK: u32 = 2u;
const BLUR_GROW: u32 = 4u;
const MAX_BLUR_REACH: i32 = 512;
// A BLUR in one of an animated blur's chains of passes, one for each level of shrinking (lib.rs `BLUR_GATED`,
// `gated_blur`): its chain's factor in the bits from BLUR_LEVEL_SHIFT, the first chain also takes sigmas below its
// level (BLUR_FLOOR), the last those above (BLUR_CEIL).
const BLUR_GATED: u32 = 8u;
const BLUR_FLOOR: u32 = 16u;
const BLUR_CEIL: u32 = 32u;
const BLUR_LEVEL_SHIFT: u32 = 8u;
const FIELD: u32 = 13u;
// A path covered exactly from its edges, by the program in the stops aux0.x names (paths.wgsl `path_coverage`).
const PATH: u32 = 14u;
// How far a glyph field's distances reach, in texels (`ruin::text` `FIELD_RANGE`).
const FIELD_RANGE: f32 = 8.0;
// The least of an inset shadow that's drawn (cpu `INSET_CLEAR`): less moves no 8-bit channel by half a step. Five
// blurs inside its hole, the four samples down the blur leave under a 600th, so that middle draws nothing.
const INSET_CLEAR: f32 = 1.0 / 512.0;
// A layer composite's flag: its color goes through the matrix in the cold record tail.y names (lib.rs
// `LAYER_MATRIX`).
const LAYER_MATRIX: u32 = 1u;
const LAYER_TINT: u32 = 2u;
// A layer composite's flag: its color goes through the tritone in the cold record after its matrix's, or in the
// one tail.y names when it has no matrix (lib.rs `LAYER_TRITONE`).
const LAYER_TRITONE: u32 = 16u;
// A layer composite that reads its pass through a projection (projection.rs): the cold record tail.y names
// holds its map's rows (a c e), (b d f), (g h i) in radii, aux0 and aux1.x, and the page rectangle its pass
// covers in aux1.yzw and the param word.
const LAYER_PROJECT: u32 = 4u;
// A layer composite that reads a blur still shrunk by the factor in aux1.x, growing it back as it reads (lib.rs
// `LAYER_GROW`, `grown_layer`).
const LAYER_GROW: u32 = 8u;
// How near the eye a point may come before it's taken as behind it (vector.rs NEAR_W).
const NEAR_W: f32 = 0.0001;

// NEAR_W for a map whose w's row is r, at any scale (vector.rs `near_w`).
fn near_w(r: vec3<f32>) -> f32 {
    return NEAR_W * max(max(abs(r.x), abs(r.y)), abs(r.z));
}

// A transform record's t.w when it's seen in perspective (lib.rs `PROJECTIVE`), and the most its quad grows past
// what it draws, in local units (vector.rs `MAX_PROJECTIVE_REACH`). A pixel behind the eye is at BEHIND.
const PROJECTIVE: f32 = 2.0;
const MAX_PROJECTIVE_REACH: f32 = 4096.0;
const BEHIND: vec2<f32> = vec2(-1e9, -1e9);
// An image's flags (lib.rs `IMAGE_NEAREST`, `IMAGE_REPEAT_X`, `IMAGE_REPEAT_Y`).
const IMAGE_NEAREST: u32 = 1u;
const IMAGE_REPEAT_X: u32 = 2u;
const IMAGE_REPEAT_Y: u32 = 4u;
// Its sides another image meets edge to edge, from top to left (lib.rs `IMAGE_JOIN_TOP`).
const IMAGE_JOIN_TOP: u32 = 8u;
const IMAGE_JOIN_RIGHT: u32 = 16u;
const IMAGE_JOIN_BOTTOM: u32 = 32u;
const IMAGE_JOIN_LEFT: u32 = 64u;
const IMAGE_CUT: u32 = 128u;
const IMAGE_GAPS: u32 = 256u;
// A pixelated image's flag; its squares' size in drawn pixels in bits 16-23 and 24-31 (lib.rs `IMAGE_PIXELATED`).
const IMAGE_PIXELATED: u32 = 512u;
// A color glyph's image, as opaque as the color in head.x (lib.rs `IMAGE_GLYPH`).
const IMAGE_GLYPH: u32 = 1024u;
// How its texels are read (lib.rs `IMAGE_STRAIGHT`): straight alpha, linear light, no alpha, one channel of gray; and any
// of them.
const IMAGE_STRAIGHT: u32 = 2048u;
const IMAGE_LINEAR: u32 = 4096u;
const IMAGE_OPAQUE: u32 = 8192u;
const IMAGE_GRAY: u32 = 16384u;
const IMAGE_READ: u32 = 30720u;
// A color glyph on a page in a 3D scene, its levels side by side in its texture (lib.rs `IMAGE_LEVELS`), and the last of them.
const IMAGE_LEVELS: u32 = 32768u;
const WORLD_GLYPH_LAST: u32 = 6u;
// How far past a joined side its rectangle is taken to reach (cpu.rs `JOIN_PAST`).
const JOIN_PAST: f32 = 1024.0;
// The brightest a channel gets in an HDR renderer: past PQ's 10,000 cd/m², as ruin-css's color_spaces.rs `MAX_LIGHT`.
const MOST_LIGHT: f32 = 128.0;
const TAU: f32 = 6.2831855;
// A gradient's clear end this far out or more is taken as none: it's infinite (stats.rs `REACH_FAR`).
const REACH_FAR: f32 = 1e30;
// The fewest device pixels the corners cut off a radial gradient's quad, or the clear middle left out of it, take
// for it to be drawn around them (stats.rs `CUT_AREA`): fewer save too little to pay for the ring's vertices.
const CUT_AREA: f32 = 4096.0;
// The part of its radius a radial gradient's clear middle reaches for its box to be left out, rather than its
// corners (stats.rs `RADIAL_HOLE`).
const RADIAL_HOLE: f32 = 0.25;

struct Globals {
    // The target's size in pixels, and the page pixel at its top-left corner.
    size: vec2<f32>,
    origin: vec2<f32>,
    // The record in `colds` the transitions' records start from (see `track`).
    tracks: u32,
}

struct Clip {
    rect: vec4<f32>,
    radii: vec4<f32>,
    // The intersection of this clip's rectangle and its ancestors': x0, y0, x1, y1.
    bounds: vec4<f32>,
    parent: u32,
    // The transform its rect is in.
    xform: u32,
    // The fade that multiplies the alpha of what's drawn in it (lib.rs `ClipRecord::alpha`): itself, for one; 0
    // for none.
    alpha: u32,
    // FADES for a record that fades rather than clips (its opacity in rect.x), with its opacity's transition in
    // the high 16 bits.
    flags: u32,
}

// A clip record's mark of one that fades instead of clipping (lib.rs `FADES`).
const FADES: u32 = 1u;
// A clip record's mark of a clip path that's one polygon with a box inside it, in the last two stops of its
// program (records.rs `INSCRIBED`).
const INSCRIBED: u32 = 16u;

// A transform (cpu.rs `Xf`): x' = m.x x + m.z y + t.x, y' = m.y x + m.w y + t.y; `im` and `it` undo it. t.z is how
// much it scales distances, t.w is 0 when it only moves things (coverage is then exact) and 1 otherwise. Record 0
// is the identity. A record with it.w set only moves by t.xy from record it.z (its bits), its parent (lib.rs
// `XformRecord::relative`): `xform` composes it. One seen in perspective has t.w PROJECTIVE and holds only its
// inverse, whole, rows (m.x m.z t.x), (m.y m.w t.y), (im.x im.y im.z); t.z is then 1 (0 when it flattens
// everything). Each pixel is taken back through it (`frame`).
struct Xform {
    m: vec4<f32>,
    t: vec4<f32>,
    im: vec4<f32>,
    it: vec4<f32>,
}

struct Stop {
    offset: f32,
    color: u32,
}

// What every instance has (lib.rs `Hot`): 32 bytes, with its color from a buffer of its own, so recoloring
// rewrites four bytes an item.
struct Instance {
    @location(0) rect: vec4<f32>,
    // kind, clip, transform, more: a bare glyph's atlas corner (u in the low 16 bits, v in the high) or, for any
    // other kind, its record in `colds`
    @location(1) head: vec4<u32>,
    @location(2) color: u32,
}

// The rest of an instance that isn't a bare glyph (lib.rs `Cold`). Record 0 is all zeros.
struct Cold {
    radii: vec4<f32>,
    aux0: vec4<f32>,
    aux1: vec4<u32>,
    // param (f32 bits), stops start, tracks, flags
    tail: vec4<u32>,
}

// A running transition (lib.rs `TrackRecord`): head is the easing's kind (0 a curve, 1 steps, 2 linear points) | its step
// position << 8, the step count, and the start and duration (f32 bits, seconds from the renderer's base); ease
// the curve's x1, y1, x2, y2; a and b its ends, four colors (a border's sides; one color in x) or an
// opacity (f32 bits, in x). Record 0 holds the time, in head.z. They follow the cold records, in their buffer.
struct Track {
    head: vec4<u32>,
    ease: vec4<f32>,
    a: vec4<u32>,
    b: vec4<u32>,
}

struct Varyings {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) radii: vec4<f32>,
    @location(2) @interpolate(flat) aux0: vec4<f32>,
    @location(3) @interpolate(flat) aux1: vec4<u32>,
    @location(4) @interpolate(flat) head: vec4<u32>,
    @location(5) @interpolate(flat) tail: vec4<u32>,
    // What its alpha is multiplied by: the fades it's drawn in (see `ruin_vertex`).
    @location(6) @interpolate(flat) alpha: f32,
    @location(7) @interpolate(flat) tile_gap: vec2<f32>,
}

// The device pixels the local rectangle b (x0, y0, x1, y1) may touch through transform x (cpu.rs
// `Xf::device_bounds`).
fn device_bounds(x: u32, b: vec4<f32>) -> vec4<f32> {
    if x == 0u {
        return b;
    }
    let f = xform(x);
    if f.t.w == 0.0 {
        return b + vec4(f.t.xy, f.t.xy);
    }
    let p0 = to_device(f, b.xy);
    let p1 = to_device(f, b.zy);
    let p2 = to_device(f, b.xw);
    let p3 = to_device(f, b.zw);
    let lo = min(min(p0, p1), min(p2, p3));
    let hi = max(max(p0, p1), max(p2, p3));
    return vec4(lo - 1.0, hi + 1.0);
}

// Transform record x, composed with its parent's when it only moves from it (lib.rs `compose`).
fn xform(x: u32) -> Xform {
    let f = ruin_xform(x);
    if f.it.w == 0.0 {
        return f;
    }
    let p = ruin_xform(bitcast<u32>(f.it.z));
    let d = f.t.xy;
    let t = vec2(p.m.x * d.x + p.m.z * d.y + p.t.x, p.m.y * d.x + p.m.w * d.y + p.t.y);
    return Xform(p.m, vec4(t, p.t.zw), p.im, vec4(p.it.xy - d, 0.0, 0.0));
}

// A device point c taken back through a record seen in perspective (vector.rs `projective_frame`, in its order of
// operations): its local point l, how that changes across the device there (j: dx/dpx, dy/dpx, dx/dpy, dy/dpy),
// and w, which isn't above 0 behind the eye.
struct PixelFrame {
    l: vec2<f32>,
    j: vec4<f32>,
    w: f32,
}

fn frame(f: Xform, c: vec2<f32>) -> PixelFrame {
    var out: PixelFrame;
    out.w = f.im.x * c.x + f.im.y * c.y + f.im.z;
    if out.w <= 0.0 {
        return out;
    }
    out.l = vec2((f.m.x * c.x + f.m.z * c.y + f.t.x) / out.w, (f.m.y * c.x + f.m.w * c.y + f.t.y) / out.w);
    out.j = vec4(
        (f.m.x - out.l.x * f.im.x) / out.w,
        (f.m.y - out.l.y * f.im.x) / out.w,
        (f.m.z - out.l.x * f.im.y) / out.w,
        (f.m.w - out.l.y * f.im.y) / out.w,
    );
    return out;
}

// Transform record x as it is right around device point c: itself, or for one seen in perspective the affine map that
// goes the way it does there, which keeps straight edges straight and is right to a small part of a pixel within one.
// Behind the eye, what puts everything in one place.
fn tangent(x: u32, c: vec2<f32>) -> Xform {
    let f = xform(x);
    if f.t.w != PROJECTIVE {
        return f;
    }
    let fr = frame(f, c);
    let det = fr.j.x * fr.j.w - fr.j.y * fr.j.z;
    if fr.w <= 0.0 {
        return Xform(vec4(0.0), vec4(0.0, 0.0, 0.0, 1.0), vec4(0.0), vec4(0.0));
    }
    if det == 0.0 {
        return Xform(vec4(0.0), vec4(0.0, 0.0, 0.0, 1.0), vec4(0.0), vec4(0.0));
    }
    let m = vec4(fr.j.w, -fr.j.y, -fr.j.z, fr.j.x) / det;
    let t = c - vec2(m.x * fr.l.x + m.z * fr.l.y, m.y * fr.l.x + m.w * fr.l.y);
    let it = fr.l - vec2(fr.j.x * c.x + fr.j.z * c.y, fr.j.y * c.x + fr.j.w * c.y);
    return Xform(m, vec4(t, 1.0 / sqrt(abs(det)), 1.0), fr.j, vec4(it, 0.0, 0.0));
}

// The forward map of a record seen in perspective, as rows: its inverse inverted again, scaled so its largest entry
// is 1 and a point in front of the eye keeps w > 0 (vector.rs `invert_projective`).
struct Rows {
    r0: vec3<f32>,
    r1: vec3<f32>,
    r2: vec3<f32>,
}

fn forward(f: Xform) -> Rows {
    let a = f.m.x;
    let b = f.m.y;
    let c = f.m.z;
    let d = f.m.w;
    let e = f.t.x;
    let ff = f.t.y;
    let g = f.im.x;
    let h = f.im.y;
    let i = f.im.z;
    let r0 = vec3(d * i - ff * h, e * h - c * i, c * ff - e * d);
    let r1 = vec3(ff * g - b * i, a * i - e * g, e * b - a * ff);
    let r2 = vec3(b * h - d * g, c * g - a * h, a * d - c * b);
    let det = a * r0.x + c * r1.x + e * r2.x;
    let m = max(max(abs(r0), abs(r1)), abs(r2));
    let big = max(max(m.x, m.y), m.z);
    let k = big * sign(det);
    var out: Rows;
    out.r0 = r0 / k;
    out.r1 = r1 / k;
    out.r2 = r2 / k;
    return out;
}

// How far past what it draws a record seen in perspective may cover pixels, in local units, at local corner p:
// the size of a device pixel there, if p is in front of the eye (vector.rs `projective_reach`).
fn corner_reach(f: Xform, m: Rows, p: vec2<f32>) -> f32 {
    let w = m.r2.x * p.x + m.r2.y * p.y + m.r2.z;
    if w > near_w(m.r2) {
        let d = vec2((m.r0.x * p.x + m.r0.y * p.y + m.r0.z) / w, (m.r1.x * p.x + m.r1.y * p.y + m.r1.z) / w);
        let fr = frame(f, d);
        if fr.w > 0.0 {
            return sqrt(fr.j.x * fr.j.x + fr.j.y * fr.j.y + fr.j.z * fr.j.z + fr.j.w * fr.j.w);
        }
    }
    return 0.0;
}

// The center of the pixel being shaded, which `pixel_axes` measures at.
var<private> pixel_center: vec2<f32>;

// How transform x's local coordinates change across the device at the pixel being shaded (cpu `Xf::axes`).
fn pixel_axes(x: u32) -> vec4<f32> {
    if x == 0u {
        return vec4(1.0, 0.0, 0.0, 1.0);
    }
    let f = xform(x);
    if f.t.w == PROJECTIVE {
        let fr = frame(f, pixel_center);
        return select(vec4(0.0), fr.j, fr.w > 0.0);
    }
    return f.im;
}

// How many device pixels a unit of transform x is at the pixel being shaded (cpu `Xf::scale_at`).
fn pixel_scale(x: u32) -> f32 {
    if x == 0u {
        return 1.0;
    }
    let f = xform(x);
    if f.t.w != PROJECTIVE {
        return f.t.z;
    }
    let a = pixel_axes(x);
    let det = abs(a.x * a.w - a.y * a.z);
    return select(0.0, 1.0 / sqrt(det), det > 0.0);
}

fn to_device(f: Xform, p: vec2<f32>) -> vec2<f32> {
    return vec2(f.m.x * p.x + f.m.z * p.y + f.t.x, f.m.y * p.x + f.m.w * p.y + f.t.y);
}

// The device point c in transform x's local coordinates (cpu.rs `local`).
fn local(x: u32, c: vec2<f32>) -> vec2<f32> {
    if x == 0u {
        return c;
    }
    let f = xform(x);
    if f.t.w == 0.0 {
        return c - f.t.xy;
    }
    if f.t.w == PROJECTIVE {
        let fr = frame(f, c);
        return select(BEHIND, fr.l, fr.w > 0.0);
    }
    return vec2(f.im.x * c.x + f.im.z * c.y + f.it.x, f.im.y * c.x + f.im.w * c.y + f.it.y);
}

// Transition record k.
fn track(k: u32) -> Track {
    let c = ruin_cold(ruin_globals().tracks + 2u * k);
    return Track(bitcast<vec4<u32>>(c.radii), c.aux0, c.aux1, c.tail);
}

// Sixteen [input, output] pairs per TrackRecord, eight per cold slot. Only linear() uses this data.
fn linear_point(first: u32, i: u32) -> vec2<f32> {
    let cold = ruin_cold(ruin_globals().tracks + 2u * first + i / 8u);
    let lane = (i % 8u) / 2u;
    var values = cold.radii;
    if lane == 1u { values = cold.aux0; }
    else if lane == 2u { values = bitcast<vec4<f32>>(cold.aux1); }
    else if lane == 3u { values = bitcast<vec4<f32>>(cold.tail); }
    if (i & 1u) == 0u { return values.xy; }
    return values.zw;
}

fn linear_ease(tr: Track, input: f32, before: bool) -> f32 {
    let first = bitcast<u32>(tr.ease.x);
    let n = tr.head.y;
    let p0 = linear_point(first, 0u);
    if n == 1u || (before && input == p0.x) { return p0.y; }
    var lo = 0u;
    var hi = n;
    // Upper bound: last authored point wins at duplicate inputs.
    while lo < hi {
        let mid = lo + (hi - lo) / 2u;
        if linear_point(first, mid).x <= input { lo = mid + 1u; }
        else { hi = mid; }
    }
    if lo > 0u {
        let last = linear_point(first, lo - 1u);
        if last.x == input { return last.y; }
    }
    let right = clamp(lo, 1u, n - 1u);
    let a = linear_point(first, right - 1u);
    let b = linear_point(first, right);
    if a.x == b.x {
        if lo == 0u { return a.y; }
        return b.y;
    }
    return a.y + (b.y - a.y) * ((input - a.x) / (b.x - a.x));
}

fn bezier(a: f32, b: f32, s: f32) -> f32 {
    let r = 1.0 - s;
    return 3.0 * r * r * s * a + 3.0 * r * s * s * b + s * s * s;
}

// How far along transition tr is at t of the way through (transition.rs `Easing::at`): a curve solved by the
// same number of halvings, so the two agree to within rounding.
fn ease(tr: Track, t0: f32, before: bool) -> f32 {
    let t = clamp(t0, 0.0, 1.0);
    if (tr.head.x & 0xffu) == 2u { return linear_ease(tr, t, before); }
    if (tr.head.x & 0xffu) == 1u {
        let n = f32(max(tr.head.y, 1u));
        let position = (tr.head.x >> 8u) & 3u;
        var step = floor(t * n);
        if position == 0u || position == 3u {
            step += 1.0;
        }
        var jumps = n;
        if position == 2u {
            jumps = max(n - 1.0, 1.0);
        } else if position == 3u {
            jumps = n + 1.0;
        }
        if before && fract(t * n) == 0.0 { step -= 1.0; }
        return clamp(step, 0.0, jumps) / jumps;
    }
    let p = tr.ease;
    if (p.x == p.y && p.z == p.w) || t == 0.0 || t == 1.0 {
        return t;
    }
    var lo = 0.0;
    var hi = 1.0;
    for (var k = 0u; k < 20u; k++) {
        let mid = 0.5 * (lo + hi);
        if bezier(p.x, p.z, mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    return bezier(p.y, p.w, 0.5 * (lo + hi));
}

// How far through its time transition tr is now, before easing (transition.rs `Track::progress`), and 1 where it's under
// way: before its start and from its end on, it's 0 and 1, whatever its easing.
fn transition_time(tr: Track) -> vec2<f32> {
    let time = bitcast<f32>(track(0u).head.z);
    let start = bitcast<f32>(tr.head.z);
    let duration = bitcast<f32>(tr.head.w);
    if time < start {
        return vec2(0.0, 0.0);
    }
    if duration <= 0.0 || time >= start + duration { return vec2(1.0, 0.0); }
    return vec2((time - start) / duration, 1.0);
}

// A keyframe animation's flag in a track's head.x (lib.rs `ANIMATION`).
const ANIMATION: u32 = 0x10000u;
const RADIUS_TRACK: u32 = 0x20000u;
const SEAM_UNDERLAY: u32 = 1u;
const TRACK_BINDING: u32 = 0x40000u;
const SHADOW_TRACK: u32 = 0x80000u;
const FILTER_TRACK: u32 = 0x200000u;
const FILTER_TINT: u32 = 0x400000u;
const BORDER_COLOR_TRACK: u32 = 0x800000u;
const BORDER_SIDE_SHIFT: u32 = 24u;
const DISCRETE_TRACK: u32 = 0x100000u;

// What track tr draws now: from a to b, e of the way (a transition's ends, or the two stops of a keyframe
// animation it's between).
struct Mix {
    a: vec4<u32>,
    b: vec4<u32>,
    e: f32,
    extra_a: vec4<u32>,
    extra_b: vec4<u32>,
}

fn track_extra(k: u32) -> Cold {
    return ruin_cold(ruin_globals().tracks + 2u * k + 1u);
}

fn segment_ease(flags: u32, e: f32) -> f32 {
    if (flags & DISCRETE_TRACK) != 0u { return select(0.0, 1.0, e >= 0.5); }
    return e;
}

// Iteration n's progress f of the way through it, in direction d (animation.rs `Animation::directed`).
fn directed(d: u32, n: f32, f: f32) -> f32 {
    let odd = (n - 2.0 * floor(n * 0.5)) == 1.0;
    var backward = d == 1u;
    if d == 2u {
        backward = odd;
    } else if d == 3u {
        backward = !odd;
    }
    return select(f, 1.0 - f, backward);
}

// Whether an animation is past its last iteration. Just before that, a GPU's division may round up to the next one, as
// Apple's do, which would show the animation's other end for a frame.
fn animation_over(elapsed: f32, duration: f32, iterations: f32) -> bool {
    if duration <= 0.0 { return true; }
    return iterations >= 0.0 && (elapsed >= duration * iterations || elapsed / duration >= iterations);
}

// Where keyframe animation tr is through its keyframes, 0 to 1 before easing, or -1 when it has no effect
// (animation.rs `Animation::progress`).
fn animation_progress(tr: Track) -> f32 {
    let time = bitcast<f32>(track(0u).head.z);
    let d = (tr.head.y >> 8u) & 3u;
    let fill = (tr.head.y >> 10u) & 3u;
    var elapsed = time - bitcast<f32>(tr.head.z);
    if (tr.head.y & 0x1000u) != 0u {
        elapsed = tr.ease.y;
    }
    if elapsed < 0.0 {
        return select(-1.0, directed(d, 0.0, 0.0), (fill & 2u) != 0u);
    }
    let duration = bitcast<f32>(tr.head.w);
    let iterations = tr.ease.x;
    if animation_over(elapsed, duration, iterations) {
        if (fill & 1u) == 0u || iterations < 0.0 {
            return select(-1.0, directed(d, 0.0, 1.0), iterations < 0.0 && (fill & 1u) != 0u);
        }
        let whole = iterations > 0.0 && fract(iterations) == 0.0;
        return directed(d, select(floor(iterations), iterations - 1.0, whole), select(fract(iterations), 1.0, whole));
    }
    let it = elapsed / duration;
    return directed(d, floor(it), fract(it));
}

// Which side of an easing discontinuity to use while filling outside the active interval.
fn animation_before(tr: Track) -> bool {
    let d = (tr.head.y >> 8u) & 3u;
    var elapsed = bitcast<f32>(track(0u).head.z) - bitcast<f32>(tr.head.z);
    if (tr.head.y & 0x1000u) != 0u { elapsed = tr.ease.y; }
    if elapsed < 0.0 { return directed(d, 0.0, 0.0) == 0.0; }
    let duration = bitcast<f32>(tr.head.w);
    let iterations = tr.ease.x;
    if animation_over(elapsed, duration, iterations) {
        var last = 0.0;
        if iterations >= 0.0 { last = max(ceil(iterations) - 1.0, 0.0); }
        return directed(d, last, 0.0) == 1.0;
    }
    return false;
}

// What track k draws now (transition.rs `Track::at`). One call to `ease` for a transition and an animation both: FXC
// inlines every call, and the easing solvers are most of what the vertex shader takes to compile.
fn track_mix(k: u32) -> Mix {
    let tr = track(k);
    let shadow = (tr.head.x & (SHADOW_TRACK | FILTER_TINT)) != 0u;
    var xa = vec4(0u);
    var xb = vec4(0u);
    // The ends, the track whose easing is between them, and how far along before it.
    var a = tr.a;
    var b = tr.b;
    var eased = tr;
    var t = 0.0;
    var under_way = false;
    var before = false;
    if (tr.head.x & ANIMATION) == 0u {
        if shadow {
            let extra = track_extra(k);
            xa = bitcast<vec4<u32>>(extra.radii);
            xb = bitcast<vec4<u32>>(extra.aux0);
        }
        let now = transition_time(tr);
        t = now.x;
        under_way = now.y != 0.0;
    } else {
        let p = animation_progress(tr);
        if p < 0.0 {
            if shadow { xb = bitcast<vec4<u32>>(track_extra(k).aux0); }
            return Mix(tr.b, tr.b, 0.0, xb, xb);
        }
        // The stops around p (animation.rs `Animation::value_at`): the last at or before it, short of the end.
        let first = bitcast<u32>(tr.ease.z);
        let n = (tr.head.y & 0xffu) | ((tr.head.y >> 13u) << 8u);
        var at = 0u;
        for (var i = 1u; i + 1u < n; i++) {
            if bitcast<f32>(track(first + i).head.z) <= p {
                at = i;
            }
        }
        eased = track(first + at);
        let next = track(first + min(at + 1u, n - 1u));
        let span = bitcast<f32>(next.head.z) - bitcast<f32>(eased.head.z);
        t = 1.0;
        if span > 0.0 {
            t = (p - bitcast<f32>(eased.head.z)) / span;
        }
        a = eased.a;
        b = next.a;
        if shadow {
            xa = bitcast<vec4<u32>>(track_extra(first + at).radii);
            xb = bitcast<vec4<u32>>(track_extra(first + min(at + 1u, n - 1u)).radii);
        }
        if (eased.head.x & 0xffu) != 0u { before = animation_before(tr); }
        under_way = true;
    }
    var e = t;
    if under_way { e = ease(eased, t, before); }
    return Mix(a, b, segment_ease(eased.head.x, e), xa, xb);
}

// a to b, e of the way, premultiplied, each channel kept within 0 to 1 (transition.rs `mix_color`).
fn mix_color(a: u32, b: u32, e: f32) -> u32 {
    // A mix through colors past white is worked out before (lights.rs `move_lights`): both ends name it.
    if HDR && a == b {
        return a;
    }
    let pa = premul(a);
    let m = clamp(pa + (premul(b) - pa) * e, vec4(0.0), vec4(1.0));
    if m.a <= 0.0 {
        return 0u;
    }
    return pack4x8unorm(vec4(min(m.rgb / m.a, vec3(1.0)), m.a));
}

// The CSS overlap factor for one pair of corners. Zero sums need no reduction.
fn radius_ratio(sum: f32, side: f32) -> f32 {
    if sum > side && sum > 0.0 { return side / sum; }
    return 1.0;
}

// The smallest unit an ellipse's radii are packed in, a 64th of a pixel, and how far a corner's two may differ and
// still be a circle's (ruin-css's corner.rs).
const RADIUS_UNIT: f32 = 0.015625;
const RADIUS_SAME: f32 = 0.0078125;

// Four corners' radii across and down.
struct Corners {
    x: vec4<f32>,
    y: vec4<f32>,
}

// Whether any of four corners is an ellipse's. A circle's is its radius; an ellipse's is negative, its two radii
// packed in one number (corner.rs `pack`): bits 16 to 30 its radius across plus 128, bits 0 to 13 its radius down, in
// units of a 64th of a pixel times 1, 4, 16 or 64 by bits 14 and 15.
fn elliptical(r: vec4<f32>) -> bool {
    return min(min(r.x, r.y), min(r.z, r.w)) < 0.0;
}

// In arithmetic from here, not selects: this common source stays valid in HLSL 2018, HLSL 2021 and Slang too. The 0/1
// masks keep each number exact.
fn radii_unit(bits: vec4<u32>) -> vec4<f32> {
    return RADIUS_UNIT * vec4<f32>(vec4(1u) << (((bits >> vec4(14u)) & vec4(3u)) * vec4(2u)));
}

// Four corners' radii across, and down (corner.rs `radii`).
fn radii_x(r: vec4<f32>) -> vec4<f32> {
    let bits = bitcast<vec4<u32>>(r);
    let across = vec4<f32>((bits >> vec4(16u)) & vec4(0x7fffu)) - vec4(128.0);
    return max(r, vec4(0.0)) + across * radii_unit(bits) * (vec4(1.0) - step(vec4(0.0), r));
}

fn radii_y(r: vec4<f32>) -> vec4<f32> {
    let bits = bitcast<vec4<u32>>(r);
    let down = vec4<f32>(bits & vec4(0x3fffu));
    return max(r, vec4(0.0)) + down * radii_unit(bits) * (vec4(1.0) - step(vec4(0.0), r));
}

// Four ellipses' corners, packed (corner.rs `pack`).
fn corner_pairs(x: vec4<f32>, y: vec4<f32>) -> vec4<f32> {
    let need = max(x / 32511.0, y / 16383.0);
    let s = step(vec4(RADIUS_UNIT), need);
    let t = step(vec4(4.0 * RADIUS_UNIT), need);
    let u = step(vec4(16.0 * RADIUS_UNIT), need);
    let unit = RADIUS_UNIT * (vec4(1.0) + 3.0 * s + 12.0 * t + 48.0 * u);
    let across = vec4<u32>(clamp(floor(x / unit + 0.5), vec4(1.0), vec4(32511.0))) + vec4(128u);
    let down = vec4<u32>(clamp(floor(y / unit + 0.5), vec4(1.0), vec4(16383.0)));
    return bitcast<vec4<f32>>(vec4(0x80000000u) | (across << vec4(16u)) | (vec4<u32>(s + t + u) << vec4(14u)) | down);
}

// Four corners with radii c in one number each, square where either is 0, a circle's where they're the same and at
// most `half` (corner.rs `fit`).
fn joined_corners(c: Corners, half: f32) -> vec4<f32> {
    let circle = step(abs(c.x - c.y), vec4(0.0)) * step(c.x, vec4(half + RADIUS_SAME));
    let round = vec4(1.0) - step(min(c.x, c.y), vec4(RADIUS_UNIT));
    return c.x * circle + corner_pairs(c.x, c.y) * round * (vec4(1.0) - circle);
}

// Corners r with radii longer by dx across and dy down, or shorter. A square corner stays square, and a circle's a
// circle's while it grows alike both ways (corner.rs `grow`).
fn grown_radii(r: vec4<f32>, dx: vec4<f32>, dy: vec4<f32>) -> vec4<f32> {
    if all(r == vec4(0.0)) {
        return r;
    }
    let circles = max(r + min(dx, dy), vec4(0.0)) * sign(r);
    if !elliptical(r) && all(abs(dx - dy) <= vec4(RADIUS_SAME)) {
        return circles;
    }
    let x = radii_x(r) + dx;
    let y = radii_y(r) + dy;
    let round = (vec4(1.0) - step(min(x, y), vec4(RADIUS_UNIT))) * abs(sign(r));
    let circle = step(abs(dx - dy), vec4(RADIUS_SAME)) * step(vec4(0.0), r);
    return circles * circle + corner_pairs(x, y) * round * (vec4(1.0) - circle);
}

// A square corner stays square when an outset expands a rounded box (paint RRect::outset).
fn outset_radii(r: vec4<f32>, spread: f32) -> vec4<f32> {
    return grown_radii(r, vec4(spread), vec4(spread));
}

// Corners r drawn s times as big (corner.rs `scale`).
fn scaled_radii(r: vec4<f32>, s: f32) -> vec4<f32> {
    if !elliptical(r) {
        return r * s;
    }
    let circle = step(vec4(0.0), r);
    return max(r, vec4(0.0)) * s + corner_pairs(radii_x(r) * s, radii_y(r) * s) * (vec4(1.0) - circle);
}

// The corner radii track_mix has a radius track at.
//
// Radius interpolation happens before reducing overlapping corners (corner.rs `fit`). The binding's
// base rectangle is the border box; backgrounds and clips may use an inset of it.
fn mixed_radii(now: Mix) -> Corners {
    let a = bitcast<vec4<f32>>(now.a);
    let b = bitcast<vec4<f32>>(now.b);
    let x = radii_x(a);
    let y = radii_y(a);
    return Corners(max(x + (radii_x(b) - x) * now.e, vec4(0.0)), max(y + (radii_y(b) - y) * now.e, vec4(0.0)));
}

fn track_radii(k: u32, r: Corners, base: vec4<f32>, rect: vec4<f32>) -> vec4<f32> {
    let sums = vec4(r.x.x + r.x.y, r.y.y + r.y.z, r.x.z + r.x.w, r.y.w + r.y.x);
    let sides = base.zwzw;
    let ratios = vec4(radius_ratio(sums.x, sides.x), radius_ratio(sums.y, sides.y),
        radius_ratio(sums.z, sides.z), radius_ratio(sums.w, sides.w));
    let f = min(min(ratios.x, ratios.y), min(ratios.z, ratios.w));
    let inset = vec4(rect.y - base.y, base.x + base.z - rect.x - rect.z,
        base.y + base.w - rect.y - rect.w, rect.x - base.x);
    let mask = bitcast<vec4<u32>>(track_extra(k).radii).x;
    let kept = vec4<f32>((vec4(mask) >> vec4(0u, 1u, 2u, 3u)) & vec4(1u)) * f;
    let reduced = joined_corners(Corners(r.x * kept, r.y * kept), min(base.z, base.w) * 0.5);
    return inset_radii(reduced, inset);
}

// The box, in the item's own coordinates (x0 y0 x1 y1), inside which an item of `kind` draws nothing: a border's
// inside past its inner corners, or the box an outer shadow is cut out around. Empty (no area) for other kinds.
fn hollow(kind: u32, v: Varyings) -> vec4<f32> {
    var inner = vec4(0.0);
    var r = vec4(0.0);
    if kind == BORDER {
        let w = v.aux0;
        inner = vec4(v.rect.xy + w.wx, max(v.rect.zw - w.yz - w.wx, vec2(0.0)));
        r = inset_radii(v.radii, w);
    } else if kind == SHADOW {
        inner = v.aux0;
        r = bitcast<vec4<f32>>(v.aux1);
    } else if kind == RADIAL {
        return radial_hole(v);
    } else if kind == INSET {
        // The hole five blurs in from its sides and clear of its largest corner, where less than INSET_CLEAR of
        // the shadow is left (stats.rs `hollow`).
        let reach = 5.0 * bitcast<f32>(v.tail.x);
        let hole = v.aux0;
        let hr = bitcast<vec4<f32>>(v.aux1);
        inner = vec4(hole.xy + reach, max(hole.zw - 2.0 * reach, vec2(0.0)));
        let hx = radii_x(hr);
        let hy = radii_y(hr);
        r = vec4(max(max(max(hx.x, hx.y), max(hx.z, hx.w)), max(max(hy.x, hy.y), max(hy.z, hy.w))));
    } else {
        return vec4(0.0);
    }
    // Clear of the rounded corners across or down, or in from every side to where each corner's curve is at 45
    // degrees, whichever leaves most.
    let rx = radii_x(r);
    let ry = radii_y(r);
    let across = vec4(inner.x + max(rx.x, rx.w), inner.y, inner.x + inner.z - max(rx.y, rx.z), inner.y + inner.w);
    let down = vec4(inner.x, inner.y + max(ry.x, ry.y), inner.x + inner.z, inner.y + inner.w - max(ry.z, ry.w));
    let a = max(across.zw - across.xy, vec2(0.0));
    let d = max(down.zw - down.xy, vec2(0.0));
    var h = down;
    if a.x * a.y >= d.x * d.y {
        h = across;
    }
    return hollow_round(inner, rx, ry, h);
}

// Whether a radial fill gradient's clear ends can cut its quad: it has a ramp header saying where it's clear, and
// isn't repeating, tiled across or down, or tiled with gaps, and its ellipse has a size.
fn radial_cuts(v: Varyings) -> bool {
    return (v.aux1.x & GRADIENT_RAMP) != 0u && (v.aux1.x & (REPEATING | TILE_X | TILE_Y | TILE_GAPS)) == 0u
        && v.aux0.z > 0.0 && v.aux0.w > 0.0;
}

// The box inside the clear middle of a radial fill gradient whose first stops are transparent, out to
// RADIAL_HOLE of its radius or more: the box inside the ellipse there, where every pixel shades to nothing (stats.rs
// `radial_hole`). Empty for any other.
fn radial_hole(v: Varyings) -> vec4<f32> {
    if !radial_cuts(v) {
        return vec4(0.0);
    }
    let lo = ruin_stop(v.tail.y + v.tail.w).offset;
    if !(lo >= RADIAL_HOLE && lo < REACH_FAR) {
        return vec4(0.0);
    }
    let k = v.aux0.zw * (lo * 0.70710678);
    return vec4(v.aux0.xy - k, v.aux0.xy + k);
}

// The ellipse a radial fill gradient fading out by its last stops colors, in device pixels through transform x:
// its center and half-size (cx, cy, hx, hy), the half-size grown a pixel; a zero size when it has none, when its
// clear middle is left out instead (`radial_hole`), or when x turns or slants it (stats.rs `radial_box`).
fn radial_box(v: Varyings, x: u32) -> vec4<f32> {
    if !radial_cuts(v) {
        return vec4(0.0);
    }
    let clear = ruin_stop(v.tail.y + v.tail.w);
    let hi = bitcast<f32>(clear.color);
    if !(hi > 0.0 && hi < REACH_FAR) || clear.offset >= RADIAL_HOLE {
        return vec4(0.0);
    }
    var c = v.aux0.xy;
    var e = v.aux0.zw * hi;
    if x != 0u {
        let f = xform(x);
        if f.t.w == 0.0 {
            c += f.t.xy;
        } else if f.t.w == 1.0 && level(f.m) {
            let d = to_device(f, c);
            e = abs(to_device(f, c + e) - d);
            c = d;
        } else {
            return vec4(0.0);
        }
    }
    return vec4(c, e + 1.0);
}

// The circle a fill or a gradient colors when its box is a square rounded to a circle, in device pixels through
// transform x: its center and half-size (cx, cy, hx, hy), the half-size grown a pixel, an ellipse when x scales it
// unevenly; a zero size for any other box, for joined sides, or when x slants it or sees it in perspective
// (stats.rs `round_box`).
fn round_box(v: Varyings, x: u32) -> vec4<f32> {
    let h = v.rect.zw * 0.5;
    let r = min(min(v.radii.x, v.radii.y), min(v.radii.z, v.radii.w));
    if h.x != h.y || !(h.x > 0.0) || r < h.x || ((v.aux1.x / FILL_JOIN_TOP) & 15u) != 0u {
        return vec4(0.0);
    }
    var c = v.rect.xy + h;
    var e = h;
    if x != 0u {
        let f = xform(x);
        if f.t.w == 0.0 {
            c += f.t.xy;
        } else if f.t.w == 1.0 && level(f.m) {
            let d = to_device(f, c);
            e = abs(to_device(f, c + e) - d);
            c = d;
        } else if f.t.w == 1.0 && even(f.m) {
            // Turned and scaled the same both ways: still a circle.
            c = to_device(f, c);
            e = h * length(f.m.xy);
        } else {
            return vec4(0.0);
        }
    }
    return vec4(c, e + 1.0);
}

// Whether a matrix scales the same both ways, turning or flipping or not: its columns as long as each other and
// square to each other, give or take a part in 10^5 (stats.rs `even`).
fn even(m: vec4<f32>) -> bool {
    let a = dot(m.xy, m.xy);
    let b = dot(m.zw, m.zw);
    return abs(a - b) <= 1e-5 * (a + b) && abs(dot(m.xy, m.zw)) <= 1e-5 * (a + b);
}

// Point j (0 to 7, clockwise from the top side's left end) of box b (x0 y0 x1 y1) cut to the octagon around ellipse
// e (center, half-size): |x - cx| / hx + |y - cy| / hy <= sqrt(2) wherever the ellipse's t is 1 or less, and each
// slanted side of it can only cut the corner of b on its side. Where that side crosses b's sides by the corner,
// clamped to them: the corner itself where it doesn't cut it (stats.rs `cut_point`). Points 7 and 0 are by the top
// left corner, 1 and 2 the top right, 3 and 4 the bottom right, 5 and 6 the bottom left.
fn cut_point(b: vec4<f32>, e: vec4<f32>, j: u32) -> vec2<f32> {
    let corner = ((j + 1u) >> 1u) & 3u;
    let right = corner == 1u || corner == 2u;
    let down = corner >= 2u;
    let c = vec2(select(b.x, b.z, right), select(b.y, b.w, down));
    let s = vec2(select(-1.0, 1.0, right), select(-1.0, 1.0, down));
    let uv = (c - e.xy) / e.zw;
    if j == 0u || j == 1u || j == 4u || j == 5u {
        let u = s.x * (SQRT_2 - s.y * uv.y);
        return vec2(clamp(e.x + e.z * u, b.x, b.z), c.y);
    }
    let w = s.y * (SQRT_2 - s.x * uv.x);
    return vec2(c.x, clamp(e.y + e.w * w, b.y, b.w));
}

// The device pixels `cut_point`'s octagon leaves out of box b: a right triangle at each corner it cuts (stats.rs
// `cut_area`).
fn cut_area(b: vec4<f32>, e: vec4<f32>) -> f32 {
    var out = 0.0;
    for (var k = 0u; k < 4u; k++) {
        let c = vec2(select(b.x, b.z, k == 1u || k == 2u), select(b.y, b.w, k >= 2u));
        let across = cut_point(b, e, select(select(4u, 5u, k == 3u), select(0u, 1u, k == 1u), k < 2u));
        let down = cut_point(b, e, select(select(3u, 6u, k == 3u), select(7u, 2u, k == 1u), k < 2u));
        out += 0.5 * abs(across.x - c.x) * abs(down.y - c.y);
    }
    return out;
}

// The rectangle inside `inner`, whose corners are rounded by rx across and ry down, in from each side by its corners' curves at 45
// degrees (1 - 1/sqrt(2) of the larger radius), or h when that leaves more: a round dial's shadow then skips the
// square inside its circle, rather than only the band between its corners (stats.rs `hollow`).
fn hollow_round(inner: vec4<f32>, rx: vec4<f32>, ry: vec4<f32>, h: vec4<f32>) -> vec4<f32> {
    let kx = rx * (1.0 - 0.70710678);
    let ky = ry * (1.0 - 0.70710678);
    let round = vec4(
        inner.x + max(kx.x, kx.w),
        inner.y + max(ky.x, ky.y),
        inner.x + inner.z - max(kx.y, kx.z),
        inner.y + inner.w - max(ky.z, ky.w),
    );
    let o = max(round.zw - round.xy, vec2(0.0));
    let e = max(h.zw - h.xy, vec2(0.0));
    if o.x * o.y > e.x * e.y {
        return round;
    }
    return h;
}

// Item `inst`'s corner `vi`: where it is in clip space, +y up as in wgpu, Direct3D and Metal, and what the fragment
// math needs. Vertices 0 to 3 are its quad, a triangle strip. Vertices 4 to 13, a strip of ten, are a ring around
// its hollow (`hollow`), so a border's or a shadow's inside, or an inset shadow's or a radial gradient's clear middle,
// isn't shaded at all, or the octagon around a radial gradient's ellipse or a round box's circle, so the clear corners
// of its box aren't (`cut_point`); an item with neither draws its quad with them, and the rest of the strip comes to
// nothing.
// How much a blur of sigma runs shrunk (filter.rs `shrink_factor`): 1 for not at all.
fn blur_level(sigma: f32) -> u32 {
    if sigma < 4.0 || sigma > f32(MAX_BLUR_REACH) / 3.0 {
        return 1u;
    }
    if sigma >= 32.0 {
        return 8u;
    }
    if sigma >= 14.0 {
        return 4u;
    }
    return 2u;
}

// The param a gated BLUR (BLUR_GATED) draws with, from the sigma its tail holds, or -1 when its sigma's level isn't
// its chain's: the factor shrinking or growing, or the sigma left to blur shrunk (filter.rs `shrunk_sigma`).
fn gated_blur(tail: vec4<u32>) -> f32 {
    let sigma = bitcast<f32>(tail.x);
    let f = (tail.w >> BLUR_LEVEL_SHIFT) & 0xffu;
    let level = blur_level(sigma);
    let open = level == f || (level < f && (tail.w & BLUR_FLOOR) != 0u) || (level > f && (tail.w & BLUR_CEIL) != 0u);
    if !open {
        return -1.0;
    }
    if f == 1u {
        return sigma;
    }
    let ff = f32(f);
    if (tail.w & (BLUR_SHRINK | BLUR_GROW)) != 0u {
        return ff;
    }
    return sqrt(max(sigma * sigma / (ff * ff) - 1.0 / 3.0 - 1.0 / (6.0 * ff * ff), 0.0));
}

fn ruin_vertex(vi: u32, inst: Instance) -> Varyings {
    // The kind, and the transition it follows (lib.rs `tag`): its record, or 0 for none.
    var kind = inst.head.x & 0xffffu;
    let follows = inst.head.x >> 16u;
    let more = inst.head.w;
    var rest: Cold;
    if kind == BARE_GLYPH {
        kind = GLYPH;
        rest.aux0 = vec4(f32(more & 0xffffu), f32(more >> 16u), 0.0, 0.0);
    } else {
        rest = ruin_cold(more);
    }
    var out: Varyings;
    out.rect = inst.rect;
    out.radii = rest.radii;
    out.aux0 = rest.aux0;
    out.aux1 = rest.aux1;
    out.head = vec4(inst.color, kind, inst.head.yz);
    out.tail = rest.tail;
    out.tile_gap = vec2(0.0);
    let gradient = kind == LINEAR || kind == RADIAL || kind == CONIC;
    if (gradient && (rest.aux1.x & TILE_GAPS) != 0u) || (kind == IMAGE && (rest.aux1.z & IMAGE_GAPS) != 0u) {
        out.tile_gap = ruin_cold(more + 1u).radii.xy;
    }
    // A transition sets what it changes, from the time (paint `animated`): a layer's opacity, a border's
    // colors, or the color of anything else. After those it follows come the fades it's in, whose opacities multiply
    // (lib.rs `ClipRecord::fade`), each its transition's now if it has one.
    //
    // All in one loop, so that `track_mix` is called in one place: FXC inlines every call, and takes twice as long over
    // this shader with a call for each.
    //
    // It ends by itself, after a turn for each: the count is for GitHub's Intel Macs, whose graphics card is a virtual one.
    // Without one that card hung here in some in-world pages, and drew nothing from then on. How high it goes makes no
    // difference there, so it's one no page gets to, as each turn has a record of its own.
    var following = follows;
    var fade = ruin_clip(inst.head.y).alpha;
    var alpha = 1.0;
    for (var turn = 0u; turn < 0xffffffffu; turn++) {
        let fades = following == 0u;
        if fades && (fade == 0u || alpha <= 0.0) { break; }
        let binding_index = following;
        let binding = track(binding_index);
        var k = following;
        var base = inst.rect;
        following = 0u;
        if fades {
            let r = ruin_clip(fade);
            fade = ruin_clip(r.parent).alpha;
            k = r.flags >> 16u;
            if k == 0u {
                alpha *= r.rect.x;
                continue;
            }
        } else if (binding.head.x & TRACK_BINDING) != 0u {
            k = binding.head.y;
            following = binding.head.z;
            base = bitcast<vec4<f32>>(binding.a);
        }
        // Radii have a track for all four corners, then one for each corner that has its own, which takes its place. The
        // 0/1 mask keeps the merge exact (r * 1 + s * 0, never a vector-of-bool select or mix).
        let rounds = !fades && (track(k).head.x & RADIUS_TRACK) != 0u;
        var corners = vec4(0u);
        if rounds { corners = track_extra(binding_index).aux1; }
        var radii_now = Corners(vec4(0.0), vec4(0.0));
        var tr: Mix;
        for (var n = 0u; n < 5u; n++) {
            let c = n - 1u;
            var one = k;
            var mask = vec4(1.0);
            if n > 0u {
                one = select(select(select(corners.x, corners.y, c == 1u), corners.z, c == 2u), corners.w, c == 3u);
                mask = vec4(f32(c == 0u), f32(c == 1u), f32(c == 2u), f32(c == 3u));
            }
            if n == 0u || one != 0u {
                tr = track_mix(one);
                if !rounds { break; }
                let now = mixed_radii(tr);
                radii_now.x = radii_now.x * (vec4(1.0) - mask) + now.x * mask;
                radii_now.y = radii_now.y * (vec4(1.0) - mask) + now.y * mask;
            }
        }
        if fades {
            let start = bitcast<f32>(tr.a.x);
            alpha *= clamp(start + (bitcast<f32>(tr.b.x) - start) * tr.e, 0.0, 1.0);
        } else if rounds {
            if kind == HOST {
                out.radii = scaled_radii(track_radii(k, radii_now, base, bitcast<vec4<f32>>(binding.b)), bitcast<f32>(binding.head.w));
            } else if kind == SHADOW && (rest.tail.w & SEAM_UNDERLAY) != 0u {
                // Seam underlay: constrain the grown child's corners to its animated parent.
                let bound = bitcast<vec4<f32>>(binding.b);
                let radii = track_radii(k, radii_now, base, bound);
                let lo = max(inst.rect.xy - bound.xy, vec2(0.0));
                let hi = max(bound.xy + bound.zw - inst.rect.xy - inst.rect.zw, vec2(0.0));
                let dx = vec4(lo.x, hi.x, hi.x, lo.x);
                let dy = vec4(lo.y, lo.y, hi.y, hi.y);
                let own = track_extra(binding_index).radii;
                out.radii = max(max(own, radii - dx - dy - sqrt(2.0 * dx * dy)), vec4(0.0));
                // A child may be shorter than the parent's corners are long.
                let half = min(inst.rect.z, inst.rect.w) * 0.5;
                if elliptical(own) || elliptical(radii) || any(out.radii > vec4(half)) {
                    // Those with an ellipse about its bound's center (seam.rs `SeamUnderlay::shape`).
                    let round = step(vec4(0.0), min(own, radii)) * out.radii;
                    let pair = vec4(1.0) - step(vec4(0.0), min(own, radii));
                    let x = round + max(radii_x(own), radii_x(radii) - dx) * pair;
                    let y = round + max(radii_y(own), radii_y(radii) - dy) * pair;
                    out.radii = joined_corners(Corners(x, y), half);
                }
                out.aux1 = bitcast<vec4<u32>>(track_radii(k, radii_now, base, rest.aux0));
            } else if kind == SHADOW {
                let radii = track_radii(k, radii_now, base, base);
                let spread = (inst.rect.z - base.z) * 0.5;
                out.radii = outset_radii(radii, spread);
                out.aux1 = bitcast<vec4<u32>>(track_radii(k, radii_now, base, rest.aux0));
            } else {
                out.radii = track_radii(k, radii_now, base, inst.rect);
                if kind == INSET {
                    let spread = (rest.aux0.z - inst.rect.z) * 0.5;
                    out.aux1 = bitcast<vec4<u32>>(outset_radii(out.radii, spread));
                }
            }
        } else {
            let e = tr.e;
            if (track(k).head.x & SHADOW_TRACK) != 0u {
                let a = bitcast<vec4<f32>>(tr.a);
                let s = a + (bitcast<vec4<f32>>(tr.b) - a) * e;
                let present_a = (tr.extra_a.y & 1u) != 0u;
                let present_b = (tr.extra_b.y & 1u) != 0u;
                let use_b = !present_a || (present_b && e >= 0.5);
                let flags = select(tr.extra_a.y, tr.extra_b.y, use_b);
                let inset = (flags & 2u) != 0u;
                let visible_shadow = (present_a || present_b) && (inset == (kind == INSET));
                out.head.x = select(0u, mix_color(tr.extra_a.x, tr.extra_b.x, e), visible_shadow);
                out.tail.x = bitcast<u32>(max(s.z, 0.0) * 0.5);
                let spread = select(s.w, -s.w, kind == INSET);
                let r = vec4(out.rect.xy + s.xy - vec2(spread), max(out.rect.zw + vec2(2.0 * spread), vec2(0.0)));
                let radii = outset_radii(out.radii, spread);
                if kind == INSET {
                    out.aux0 = r;
                    out.aux1 = bitcast<vec4<u32>>(radii);
                } else {
                    out.rect = r;
                    out.radii = radii;
                }
            } else if (track(k).head.x & FILTER_TRACK) != 0u {
                let a = bitcast<vec4<f32>>(tr.a);
                let value = a + (bitcast<vec4<f32>>(tr.b) - a) * e;
                if kind == BLUR {
                    out.tail.x = bitcast<u32>(max(value.x, 0.0));
                } else if kind == LAYER {
                    // Rust's round is away from zero on a tie; WGSL round may choose ties-to-even.
                    out.rect = vec4(out.rect.xy + sign(value.yz) * floor(abs(value.yz) + vec2(0.5)), out.rect.zw);
                    if (track(k).head.x & FILTER_TINT) != 0u {
                        out.head.x = mix_color(tr.extra_a.x, tr.extra_b.x, e);
                        out.tail.w |= LAYER_TINT;
                    }
                }
            } else if kind == LAYER || kind == MASKED {
                // How opaque a layer is, a blended one's too (`MASKED_BLEND`).
                let a = bitcast<f32>(tr.a.x);
                out.tail.x = bitcast<u32>(clamp(a + (bitcast<f32>(tr.b.x) - a) * e, 0.0, 1.0));
            } else if kind == BORDER {
                if (track(k).head.x & BORDER_COLOR_TRACK) != 0u {
                    // Expand the static one-color border only once. Each track then replaces
                    // its own side, preserving static sides and earlier independent tracks.
                    if (out.tail.w & ONE_COLOR) != 0u { out.aux1 = vec4(out.head.x); }
                    let side = (track(k).head.x >> BORDER_SIDE_SHIFT) & 3u;
                    let color = mix_color(tr.a.x, tr.b.x, e);
                    // Constant component writes also compile on FXC's shader model 5 path.
                    switch side {
                        case 0u: { out.aux1.x = color; }
                        case 1u: { out.aux1.y = color; }
                        case 2u: { out.aux1.z = color; }
                        default: { out.aux1.w = color; }
                    }
                } else {
                    out.aux1 = vec4(
                        mix_color(tr.a.x, tr.b.x, e),
                        mix_color(tr.a.y, tr.b.y, e),
                        mix_color(tr.a.z, tr.b.z, e),
                        mix_color(tr.a.w, tr.b.w, e),
                    );
                }
                out.tail.w &= ~ONE_COLOR;
            } else {
                out.head.x = mix_color(tr.a.x, tr.b.x, e);
            }
        }
    }
    // A pass of an animated blur's chain draws only while its sigma's level is the chain's.
    var shut = false;
    if kind == BLUR && (out.tail.w & BLUR_GATED) != 0u {
        let param = gated_blur(out.tail);
        shut = param < 0.0;
        out.tail.x = bitcast<u32>(param);
    }
    // Geometry tracks must be evaluated before generating the quad, including a shadow's blur reach.
    var b = vec4(out.rect.xy, out.rect.xy + out.rect.zw);
    if kind == SHADOW {
        let pad = 3.0 * bitcast<f32>(out.tail.x) + 1.0;
        b += vec4(-pad, -pad, pad, pad);
    }
    if kind == LINEAR || kind == RADIAL {
        b = gradient_reach(out, kind, b);
    }
    if kind == GLYPH && inst.head.z != 0u && xform(inst.head.z).t.w != 0.0 {
        // A mask through a transform that scales, turns or slants it is filtered: it reaches half a texel past
        // its texels, which have no clear ones around them (atlas.rs `trimmed`).
        b += vec4(-0.5, -0.5, 0.5, 0.5);
    }
    var quad = vi;
    if vi >= 4u {
        quad = min(vi - 4u, 3u);
    }
    let corner = vec2(f32(quad & 1u), f32(quad >> 1u));
    let g = ruin_globals();
    out.alpha = alpha;
    if inst.head.z != 0u {
        let f = xform(inst.head.z);
        if f.t.w == PROJECTIVE {
            // Seen in perspective: the quad of what it draws, grown by how far its antialiasing reaches, through
            // the forward map in homogeneous coordinates, so the rasterizer clips it where it passes behind the eye
            // (cpu `Xf::grown`).
            let m = forward(f);
            let reach = min(
                max(max(corner_reach(f, m, b.xy), corner_reach(f, m, b.zy)), max(corner_reach(f, m, b.zw), corner_reach(f, m, b.xw))),
                MAX_PROJECTIVE_REACH,
            );
            let grown = b + vec4(-reach, -reach, reach, reach);
            let lp = mix(grown.xy, grown.zw, corner);
            let w = m.r2.x * lp.x + m.r2.y * lp.y + m.r2.z;
            let x = m.r0.x * lp.x + m.r0.y * lp.y + m.r0.z;
            let y = m.r1.x * lp.x + m.r1.y * lp.y + m.r1.z;
            out.position = vec4((x - g.origin.x * w) / g.size.x * 2.0 - w, -((y - g.origin.y * w) / g.size.y * 2.0 - w), 0.0, w);
            if alpha <= 0.0 || f.t.z <= 0.0 {
                out.position = vec4(0.0, 0.0, 0.0, 1.0);
            }
            return out;
        }
    }
    b = device_bounds(inst.head.z, b);
    let cb = ruin_clip(inst.head.y).bounds;
    b = vec4(max(b.xy, cb.xy), min(b.zw, cb.zw));
    b = vec4(floor(b.xy), ceil(b.zw));
    b = vec4(b.xy, max(b.zw, b.xy));
    // Clips that each pass every pixel of the quad whole aren't tested (`clips_hold`); a canvas keeps them, which
    // say whether it's masked (`host_masked`).
    if kind != HOST && clips_hold(inst.head.y, b) {
        out.head.z = 0u;
    }
    if alpha <= 0.0 || shut { b = vec4(b.xy, b.xy); }
    var p = mix(b.xy, b.zw, corner);
    var e = vec4(0.0);
    if vi >= 4u && (kind == FILL || kind == LINEAR || kind == RADIAL || kind == CONIC) {
        if kind == RADIAL {
            e = radial_box(out, inst.head.z);
        }
        let o = round_box(out, inst.head.z);
        if o.z > 0.0 && (e.z <= 0.0 || o.z * o.w < e.z * e.w) {
            e = o;
        }
        if e.z > 0.0 {
            // The quad no bigger than the ellipse's box, in whole pixels, then its corners cut, when that leaves
            // out enough.
            let t = vec4(max(b.xy, floor(e.xy - e.zw)), min(b.zw, ceil(e.xy + e.zw)));
            let size = max(b.zw - b.xy, vec2(0.0));
            let kept = max(t.zw - t.xy, vec2(0.0));
            if t.z > t.x && t.w > t.y && size.x * size.y - kept.x * kept.y + cut_area(t, e) >= CUT_AREA {
                b = t;
            } else {
                e = vec4(0.0);
            }
        }
    }
    if e.z > 0.0 {
        // Around the octagon a radial gradient's ellipse is inside, its points zigzagging from the first: 0, 1,
        // 7, 2, 6, 3, 5 and 4, then 4 again to the strip's end.
        let j = vi - 4u;
        var i = 4u;
        if j == 0u {
            i = 0u;
        } else if j < 8u {
            i = select(8u - j / 2u, (j + 1u) / 2u, (j & 1u) != 0u);
        }
        p = cut_point(b, e, i);
    } else if vi >= 4u {
        // In whole device pixels a pixel in from where the shader's coverage first reaches 1, so every pixel in it
        // shades to exactly 0: the hollow itself when its sides stay level, moved, scaled, flipped or turned by
        // quarter turns, or the largest level box inside it when it's turned or slanted and that box is big enough
        // (stats.rs `hollow`).
        var h = hollow(kind, out);
        var flat = inst.head.z == 0u;
        if !flat {
            let f = xform(inst.head.z);
            if f.t.w == 0.0 {
                flat = true;
                h += vec4(f.t.xy, f.t.xy);
            } else if f.t.w == 1.0 && level(f.m) {
                flat = true;
                if h.z > h.x && h.w > h.y {
                    let a = to_device(f, h.xy);
                    let c = to_device(f, h.zw);
                    h = vec4(min(a, c), max(a, c));
                }
            } else if f.t.w == 1.0 && h.z > h.x && h.w > h.y {
                h = inscribed(f, h);
                flat = (h.z - h.x) * (h.w - h.y) >= INSCRIBED_AREA;
            }
        }
        h = vec4(max(ceil(h.xy) + 1.0, b.xy), min(floor(h.zw) - 1.0, b.zw));
        let size = max(h.zw - h.xy, vec2(0.0));
        if kind == RADIAL && size.x * size.y < CUT_AREA {
            flat = false;
        }
        if flat && h.z > h.x && h.w > h.y {
            // Around the ring: the quad's corner, then the hollow's, top left, top right, bottom right, bottom left
            // and top left again.
            let j = vi - 4u;
            let c = (j >> 1u) & 3u;
            let at = vec2(f32(c == 1u || c == 2u), f32(c >= 2u));
            if (j & 1u) != 0u {
                p = mix(h.xy, h.zw, at);
            } else {
                p = mix(b.xy, b.zw, at);
            }
        }
    }
    let ndc = (p - g.origin) / g.size * 2.0 - 1.0;
    out.position = vec4(ndc.x, -ndc.y, 0.0, 1.0);
    return out;
}

// Whether a matrix keeps sides level: it scales or flips, or turns by quarter turns, give or take a part in 10^5
// (the cosine of a quarter turn in f32 isn't 0), which moves no corner of a box under 10^5 pixels a pixel
// (stats.rs `level`).
fn level(m: vec4<f32>) -> bool {
    let along = abs(m.x) + abs(m.w);
    let across = abs(m.y) + abs(m.z);
    return across <= 1e-5 * along || along <= 1e-5 * across;
}

// The fewest device pixels the level box inside a turned or slanted hollow covers for its ring to be drawn: a
// smaller one saves too little to pay for the ring (stats.rs `INSCRIBED_AREA`).
const INSCRIBED_AREA: f32 = 8192.0;

// The largest device box, level and centered where local box h's (x0 y0 x1 y1) center lands through f, whose corners
// taken back through f stay inside h: its half-size (x, y) keeps |im.x| x + |im.z| y within h's half-width and
// |im.y| x + |im.w| y within its half-height. The most area under one of those is half of each of its intercepts,
// when that's within the other; else it's where they cross (stats.rs `inscribed`).
fn inscribed(f: Xform, h: vec4<f32>) -> vec4<f32> {
    let half = (h.zw - h.xy) * 0.5;
    let c = to_device(f, (h.xy + h.zw) * 0.5);
    let p = abs(f.im.xy);
    let q = abs(f.im.zw);
    var best = vec2(0.0);
    let a = vec2(half.x / (2.0 * p.x), half.x / (2.0 * q.x));
    if p.y * a.x + q.y * a.y <= half.y {
        best = a;
    }
    let b = vec2(half.y / (2.0 * p.y), half.y / (2.0 * q.y));
    if p.x * b.x + q.x * b.y <= half.x && b.x * b.y > best.x * best.y {
        best = b;
    }
    let det = p.x * q.y - q.x * p.y;
    if det != 0.0 {
        let x = vec2(half.x * q.y - q.x * half.y, p.x * half.y - half.x * p.y) / det;
        if x.x >= 0.0 && x.y >= 0.0 && x.x * x.y > best.x * best.y {
            best = x;
        }
    }
    return vec4(c - best, c + best);
}

fn premul(c: u32) -> vec4<f32> {
    let v = unpack4x8unorm(c);
    return vec4(v.rgb * v.a, v.a);
}

// A channel of an sRGB color in linear light, and back; past 1 the curves go on (ruin-layout's blend.rs `linear`, `srgb`).
fn channel_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        return v / 12.92;
    }
    return pow(max((v + 0.055) / 1.055, 0.0), 2.4);
}

fn channel_srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        return v * 12.92;
    }
    return 1.055 * pow(max(v, 0.0), 1.0 / 2.4) - 0.055;
}

// Premultiplied sRGB color c as the target holds it (ruin-layout's blend.rs `Blend::ink`): itself, or in linear light,
// premultiplied still. Light, whose color is more than its alpha, has its brightest channel to divide by.
fn ink(c: vec4<f32>) -> vec4<f32> {
    if !ruin_linear_blend() {
        return c;
    }
    var k = max(max(c.a, c.r), max(c.g, c.b));
    if HDR && c.a > 0.0 {
        // A color past white is its own, however much more than its alpha.
        k = c.a;
    }
    if k <= 0.0 {
        return c;
    }
    return vec4(vec3(channel_linear(c.r / k), channel_linear(c.g / k), channel_linear(c.b / k)) * k, c.a);
}

// Premultiplied color c of the target, or of a layer, in premultiplied sRGB (ruin-layout's blend.rs `Blend::encoded`).
fn encoded(c: vec4<f32>) -> vec4<f32> {
    if !ruin_linear_blend() || c.a <= 0.0 {
        return c;
    }
    return vec4(vec3(channel_srgb(c.r / c.a), channel_srgb(c.g / c.a), channel_srgb(c.b / c.a)) * c.a, c.a);
}

// Distance from p to a rounded rectangle's edge (negative inside) in x, and the edge's outward normal there in
// yz: along an axis by a side, out from the corner's center by a corner (cpu.rs `edge`).
fn edge(rect: vec4<f32>, radii: vec4<f32>, p: vec2<f32>) -> vec3<f32> {
    if elliptical(radii) {
        return elliptical_edge(rect, radii, p);
    }
    let h = rect.zw * 0.5;
    let q0 = p - (rect.xy + h);
    var r: f32;
    if q0.x < 0.0 {
        r = select(radii.w, radii.x, q0.y < 0.0);
    } else {
        r = select(radii.z, radii.y, q0.y < 0.0);
    }
    r = min(r, min(h.x, h.y));
    let q = abs(q0) - h + r;
    // Selects and remainders are per component in this file, so its HLSL compiles as HLSL 2021 too.
    let s = vec2(select(1.0, -1.0, q0.x < 0.0), select(1.0, -1.0, q0.y < 0.0));
    if q.x > 0.0 && q.y > 0.0 {
        let l = sqrt(q.x * q.x + q.y * q.y);
        return vec3(l - r, s * q / l);
    }
    let d = max(q.x, q.y) - r;
    if q.x > q.y {
        return vec3(d, s.x, 0.0);
    }
    return vec3(d, 0.0, s.y);
}

// `edge` of a box with an ellipse's corner: the edge p is farthest out from, or least far in from, of its sides and
// of the ellipse of each corner whose box p is in, going on past the sides (cpu coverage.rs `elliptical_edge`).
fn elliptical_edge(rect: vec4<f32>, radii: vec4<f32>, p: vec2<f32>) -> vec3<f32> {
    let h = rect.zw * 0.5;
    let c = p - (rect.xy + h);
    let q = abs(c) - h;
    var out = vec3(q.y, 0.0, select(1.0, -1.0, c.y < 0.0));
    if q.x > q.y {
        out = vec3(q.x, select(1.0, -1.0, c.x < 0.0), 0.0);
    }
    let rx = radii_x(radii);
    let ry = radii_y(radii);
    for (var k = 0u; k < 4u; k++) {
        let r = vec2(rx[k], ry[k]);
        let s = vec2(select(-1.0, 1.0, k == 1u || k == 2u), select(-1.0, 1.0, k >= 2u));
        // From the corner's center.
        let u = s * c - h + r;
        if r.x > 0.0 && u.x > 0.0 && u.y > 0.0 {
            let e = ellipse_edge(vec2(0.0), r, u);
            if e.x > out.x {
                out = vec3(e.x, s * e.yz);
            }
        }
    }
    return out;
}

// How much of a pixel's square lies inside a straight edge d pixels from its center (negative inside) whose
// outward normal is n: where the trapezoid the square spreads its area into along n is cut (cpu.rs
// `edge_coverage`). An edge along an axis gives 0.5 - d.
fn edge_coverage(d: f32, n: vec2<f32>) -> f32 {
    let m = abs(n);
    let a = max(m.x, m.y);
    let b = min(m.x, m.y);
    let flat = (a - b) * 0.5;
    let end = (a + b) * 0.5;
    let t = abs(d);
    var near = 1.0;
    if t <= flat {
        near = 0.5 + t / a;
    } else if t < end {
        let u = end - t;
        near = 1.0 - u * u / (2.0 * a * b);
    }
    return select(1.0 - near, near, d <= 0.0);
}

// How much of the pixel whose top-left corner is p a rounded rectangle covers.
fn coverage(rect: vec4<f32>, radii: vec4<f32>, p: vec2<f32>) -> f32 {
    if all(radii == vec4(0.0)) {
        let w = clamp(min(p.x + 1.0, rect.x + rect.z) - max(p.x, rect.x), 0.0, 1.0);
        let h = clamp(min(p.y + 1.0, rect.y + rect.w) - max(p.y, rect.y), 0.0, 1.0);
        return w * h;
    }
    let e = edge(rect, radii, p + 0.5);
    return edge_coverage(e.x, e.yz);
}

// How much of device pixel p a rounded rectangle in transform x's coordinates covers (cpu.rs `coverage`): the
// distance and normal carried into device pixels through the inverse's transpose, or in perspective through its
// Jacobian there (cpu `projective_coverage`). One call to each of `coverage` and `edge`, as FXC inlines every one.
fn coverage_x(rect: vec4<f32>, radii: vec4<f32>, x: u32, p: vec2<f32>) -> f32 {
    var q = p;
    if x != 0u {
        let f = xform(x);
        if f.t.w != 0.0 {
            var l = vec2(0.0);
            var j = f.im;
            if f.t.w == PROJECTIVE {
                let fr = frame(f, p + 0.5);
                if fr.w <= 0.0 {
                    return 0.0;
                }
                l = fr.l;
                j = fr.j;
            } else {
                l = local(x, p + 0.5);
            }
            let e = edge(rect, radii, l);
            return affine_edge_coverage(e.x, vec2(j.x * e.y + j.y * e.z, j.z * e.y + j.w * e.z));
        }
        q = p - f.t.xy;
    }
    return coverage(rect, radii, q);
}

// `edge_coverage` of an edge d local units from a pixel's center, where g is how fast that distance changes across
// the device (the local normal through the inverse's transpose): d / |g| device pixels away, along g / |g| (cpu.rs
// `affine_edge_coverage`).
fn affine_edge_coverage(d: f32, g: vec2<f32>) -> f32 {
    let len2 = g.x * g.x + g.y * g.y;
    if len2 <= 0.0 {
        return 0.0;
    }
    let k = 1.0 / sqrt(len2);
    return edge_coverage(d * k, g * k);
}

// How much of device pixel p, its center at local point lc, an image's rectangle covers whose sides in flags meet
// another's edge to edge: each pixel there wholly the one's whose side its center is on, at or past the left and top
// sides and before the right and bottom ones, so two that meet split it between them (cpu.rs `joined_coverage`).
// flags is the low four join bits, top/right/bottom/left.
fn joined_coverage(rect: vec4<f32>, radii: vec4<f32>, flags: u32, x: u32, p: vec2<f32>, lc: vec2<f32>) -> f32 {
    return joined_side(rect, flags, lc) * coverage_x(joined_rect(rect, flags), radii, x, p);
}

// Both in arithmetic, the joined sides 0 or 1 and the tests steps: FXC, the Direct3D compiler wgpu may use, dropped
// every text draw from this shader when they were comparisons and selects.
fn joined_sides(flags: u32) -> vec4<f32> {
    return vec4<f32>(min(vec4(flags) & vec4(1u, 2u, 4u, 8u), vec4(1u)));
}

// 1 where lc is on the rectangle's side of the sides it's joined at, 0 past one.
fn joined_side(rect: vec4<f32>, flags: u32, lc: vec2<f32>) -> f32 {
    let inside = vec4(
        step(rect.y, lc.y),
        1.0 - step(rect.x + rect.z, lc.x),
        1.0 - step(rect.y + rect.w, lc.y),
        step(rect.x, lc.x),
    );
    let keep = mix(vec4(1.0), inside, joined_sides(flags));
    return keep.x * keep.y * keep.z * keep.w;
}

// The rectangle grown past the sides it's joined at, so that none of them is an edge.
fn joined_rect(rect: vec4<f32>, flags: u32) -> vec4<f32> {
    let g = joined_sides(flags) * JOIN_PAST;
    return vec4(rect.x - g.w, rect.y - g.x, rect.z + g.y + g.w, rect.w + g.x + g.z);
}

// Fill joins occupy aux1.x bits 5..8; ordinary fills take their existing coverage path.
fn fill_coverage(rect: vec4<f32>, radii: vec4<f32>, flags: u32, x: u32, p: vec2<f32>, lc: vec2<f32>) -> f32 {
    let joins = (flags / FILL_JOIN_TOP) & 15u;
    if joins == 0u { return coverage_x(rect, radii, x, p); }
    return joined_coverage(rect, radii, joins, x, p, lc);
}

// A square canvas fills its integer scissor directly. A retained canvas pass at an animation's square
// endpoint must do the same; rounded/transformed clips or a fade still require geometric coverage.
fn host_masked(radii: vec4<f32>, alpha: f32, clip: u32) -> bool {
    if alpha < 1.0 || any(radii != vec4(0.0)) { return true; }
    var i = clip;
    while i != 0u {
        let k = ruin_clip(i);
        if (k.flags & FADES) == 0u {
            // Rounded, or a clip path.
            if any(k.radii != vec4(0.0)) || (k.xform != 0u && xform(k.xform).t.w != 0.0) { return true; }
        }
        i = k.parent;
    }
    return false;
}

// Whether clip record k passes every pixel of b (whole device pixels x0, y0, x1, y1) whole: a rectangle, rounded
// or not, untransformed or only moved, that b lies inside and clear of its corners' squares. Its coverage is 1 at
// each of those pixels (`coverage`: wholly inside the rectangle, or along an axis half a pixel or more inside it,
// away from the corners), so testing it changes nothing (stats.rs `clip_holds`).
fn clip_holds(k: Clip, b: vec4<f32>) -> bool {
    var lo = b.xy;
    var hi = b.zw;
    var r = vec4(k.rect.xy, k.rect.xy + k.rect.zw);
    var sx = radii_x(k.radii);
    var sy = radii_y(k.radii);
    if k.radii.w == MASK_CLIP {
        return false;
    }
    if k.radii.w == EXACT_CLIP {
        // A polygon holds what's inside the box inside it.
        if (k.flags & INSCRIBED) == 0u {
            return false;
        }
        r = polygon_box(k);
        sx = vec4(0.0);
        sy = vec4(0.0);
    }
    if k.xform != 0u {
        let f = xform(k.xform);
        if f.t.w == 0.0 {
            // In the clip's coordinates, as `coverage_x` takes the pixel there.
            lo -= f.t.xy;
            hi -= f.t.xy;
        } else if f.t.w == 1.0 && f.m.y == 0.0 && f.m.z == 0.0 {
            // Scaled along the axes: its rect in device pixels, where `coverage_x` finds a pixel inside its sides
            // whole, and each corner's square as big as the largest radius through the larger scale.
            let a = vec4(f.m.x * r.x, f.m.w * r.y, f.m.x * r.z, f.m.w * r.w) + f.t.xyxy;
            r = vec4(min(a.xy, a.zw), max(a.xy, a.zw));
            let most = max(sx, sy);
            sx = vec4(max(max(most.x, most.y), max(most.z, most.w)) * max(abs(f.m.x), abs(f.m.w)));
            sy = sx;
        } else {
            return false;
        }
    }
    if any(lo < r.xy) || any(hi > r.zw) {
        return false;
    }
    // Clear of each corner's square: top left, top right, bottom right, bottom left.
    return (sx.x <= 0.0 || lo.x >= r.x + sx.x || lo.y >= r.y + sy.x)
        && (sx.y <= 0.0 || hi.x <= r.z - sx.y || lo.y >= r.y + sy.y)
        && (sx.z <= 0.0 || hi.x <= r.z - sx.z || hi.y <= r.w - sy.z)
        && (sx.w <= 0.0 || lo.x >= r.x + sx.w || hi.y <= r.w - sy.w);
}

// Whether every clip quad b (whole device pixels) is drawn in, from record `clip` out, holds it whole
// (`clip_holds`), so the fragment shader needn't test any (stats.rs `RenderCore::clips_hold`). Fades are passed
// over: they don't clip. One loop that stops at the first clip that cuts: a vertex stage with more slows the
// draws after it on some GPUs.
fn clips_hold(clip: u32, b: vec4<f32>) -> bool {
    var i = clip;
    while i != 0u {
        let k = ruin_clip(i);
        if (k.flags & FADES) == 0u && !clip_holds(k, b) {
            return false;
        }
        i = k.parent;
    }
    return true;
}

// How much of pixel p the clips from record `clip` out leave; clip paths' parts covered from their edges only when
// `paths` is (`shade`).
fn clip_coverage(clip: u32, p: vec2<f32>, paths: bool) -> f32 {
    var c = 1.0;
    var i = clip;
    while i != 0u && c > 0.0 {
        let k = ruin_clip(i);
        if (k.flags & FADES) != 0u {
            // A fade, which doesn't clip.
        } else if k.radii.w == EXACT_CLIP {
            c *= exact_clip(k, p, paths);
        } else if k.radii.w == MASK_CLIP {
            c *= clip_mask(k, p);
        } else {
            c *= coverage_x(k.rect, k.radii, k.xform, p);
        }
        i = k.parent;
    }
    return c;
}

// A clip path's coverage (cpu.rs `ClipShape::Mask`): its mask lies at rect in its transform's coordinates, with its
// atlas corner in radii.xy, filtered bilinearly (cpu.rs `bilinear`). One too big for the atlas is kept at a lower
// resolution, radii.z pixels a side to a texel (0 for one).
fn clip_mask(k: Clip, p: vec2<f32>) -> f32 {
    let s = max(k.radii.z, 1.0);
    let u = (local(k.xform, p + 0.5) - k.rect.xy) / s - 0.5;
    let i = floor(u);
    let f = u - i;
    let base = k.radii.xy;
    let size = k.rect.zw / s;
    let top = mix(mask_texel(base, size, i), mask_texel(base, size, i + vec2(1.0, 0.0)), f.x);
    let bottom = mix(mask_texel(base, size, i + vec2(0.0, 1.0)), mask_texel(base, size, i + 1.0), f.x);
    return mix(top, bottom, f.y);
}

// A clip record's radii.w when it's a clip path (exact.rs): from its mask in the atlas, or covered exactly. No corner's
// is either, an ellipse's never being a whole power of two.
const MASK_CLIP: f32 = -1.0;
const EXACT_CLIP: f32 = -2.0;

// A clip path's part kinds in its program (exact.rs `PART_POLYGON`, ...), in bits 0 and 1 of its first stop's
// word, and its flags: the even-odd rule in bit 2, a polygon that's a cut in bit 3 (covered edge by edge, a stop
// with its edges word in its color before its points), the op in bits 5 and 6 (union, subtract, intersect, difference), inverted in bit 7, and in bit 8 a transform to the
// shape's coordinates after its shape; a polygon's point count from bit 16.
const PART_POLYGON: u32 = 1u;
const PART_ROUNDED: u32 = 3u;
const PART_EVEN_ODD: u32 = 4u;
const PART_WHOLE: u32 = 8u;
const PART_INVERTED: u32 = 128u;
const PART_MATRIX: u32 = 256u;
// A part covered from its edges, its program after it, as many stops as its count (paths.wgsl `path_coverage`).
const PART_PROGRAM: u32 = 512u;

// The two floats stop i holds: one in its offset, the other's bits in its color (exact.rs `pair`).
fn stop_pair(i: u32) -> vec2<f32> {
    let s = ruin_stop(i);
    return vec2(s.offset, bitcast<f32>(s.color));
}

// The box inside clip path k's lone polygon (INSCRIBED), x0, y0, x1, y1 in its transform's coordinates, from the
// last two stops of its program (stats.rs `polygon_box`).
fn polygon_box(k: Clip) -> vec4<f32> {
    let end = u32(k.radii.x + k.radii.z);
    return vec4(stop_pair(end - 2u), stop_pair(end - 1u));
}

// That box in device pixels, when its transform only moves or scales it along the axes: none (x0 past x1)
// otherwise (cpu.rs `ClipShape::Exact`, which places it in device pixels).
fn polygon_box_on_device(k: Clip) -> vec4<f32> {
    var r = polygon_box(k);
    if k.xform != 0u {
        let f = xform(k.xform);
        if f.t.w == 0.0 {
            r += f.t.xyxy;
        } else if f.t.w == 1.0 && f.m.y == 0.0 && f.m.z == 0.0 {
            let a = vec4(f.m.x * r.x, f.m.w * r.y, f.m.x * r.z, f.m.w * r.w) + f.t.xyxy;
            r = vec4(min(a.xy, a.zw), max(a.xy, a.zw));
        } else {
            r = vec4(1.0, 1.0, 0.0, 0.0);
        }
    }
    return r;
}

// A clip path covered exactly (cpu.rs `ClipShape::Exact`, exact.rs `exact_coverage`): the radii.y parts of its
// program, from stop radii.x, each covering the pixel exactly and combined with those before it in order, from 0.
fn exact_clip(k: Clip, p: vec2<f32>, paths: bool) -> f32 {
    var at = u32(k.radii.x);
    // A pixel wholly inside a lone polygon's box is covered as strongly as the polygon covers, its edges passed over.
    if (k.flags & INSCRIBED) != 0u {
        let r = polygon_box_on_device(k);
        if all(p >= r.xy) && all(p + 1.0 <= r.zw) {
            return ruin_stop(at).offset;
        }
        if k.xform != 0u {
            let f = xform(k.xform);
            if f.t.w == PROJECTIVE {
                // As far as the pixel's square reaches along the box's own axes.
                let fr = frame(f, p + 0.5);
                let half = 0.5 * (abs(fr.j.xy) + abs(fr.j.zw));
                let box = polygon_box(k);
                if fr.w > 0.0 && all(fr.l - half >= box.xy) && all(fr.l + half <= box.zw) {
                    return ruin_stop(at).offset;
                }
            }
        }
    }
    let parts = u32(k.radii.y);
    var c = 0.0;
    for (var i = 0u; i < parts; i++) {
        let head = ruin_stop(at);
        let word = head.color;
        let kind = word & 3u;
        let matrix = (word & PART_MATRIX) != 0u;
        var v = 0.0;
        var next = at + 1u;
        if (word & PART_PROGRAM) != 0u {
            if paths {
                v = clip_path_coverage(at + 1u, k.xform, p + 0.5);
            }
            next = at + 1u + (word >> 16u);
        } else if kind == PART_POLYGON {
            let count = word >> 16u;
            if (word & PART_WHOLE) != 0u {
                v = cut_coverage(at + 2u, count, ruin_stop(at + 1u).color, k.xform, p);
                next = at + 2u + count;
            } else {
                v = polygon_coverage(at + 1u, count, (word & PART_EVEN_ODD) != 0u, k.xform, p);
                next = at + 1u + count;
            }
        } else if kind != 0u {
            v = shape_coverage(kind, at + 1u, matrix, k.xform, p);
            next = at + select(3u, 5u, kind == PART_ROUNDED) + select(0u, 3u, matrix);
        }
        if (word & PART_INVERTED) != 0u {
            v = 1.0 - v;
        }
        v *= head.offset;
        let op = (word >> 5u) & 3u;
        if op == 0u {
            c = max(c, v);
        } else if op == 1u {
            c = c * (1.0 - v);
        } else if op == 2u {
            c = min(c, v);
        } else {
            c = abs(c - v);
        }
        at = next;
    }
    return c;
}

// How much of the pixel whose top-left corner is p a polygon covers, its n points from stop at in its transform
// x's coordinates (exact.rs `polygon_coverage`): each edge's signed area to its right within the pixel, in device
// pixels, summed and taken by the fill rule.
fn polygon_coverage(at: u32, n: u32, even_odd: bool, x: u32, p: vec2<f32>) -> f32 {
    if n == 0u {
        return 0.0;
    }
    let f = tangent(x, p + 0.5);
    var prev = to_device(f, stop_pair(at + n - 1u));
    var a = 0.0;
    for (var i = 0u; i < n; i++) {
        let q = to_device(f, stop_pair(at + i));
        a += edge_area(prev, q, p);
        prev = q;
    }
    if !even_odd {
        return min(abs(a), 1.0);
    }
    let s = abs(a) % 2.0;
    return select(s, 2.0 - s, s > 1.0);
}

// How much of the pixel whose top-left corner is p a convex polygon covers, its n points from stop at in its
// transform x's coordinates, each edge k covering it as bits 2k and 2k + 1 of edges say (0 by its center, 1 any of
// it, 2 antialiased), the pixel taking the least of them (exact.rs `cut_coverage`): a cut through a plane of a 3D
// scene, whose two pieces meet with no seam.
fn cut_coverage(at: u32, n: u32, edges: u32, x: u32, p: vec2<f32>) -> f32 {
    if n < 3u {
        return 0.0;
    }
    let f = tangent(x, p + 0.5);
    let o = to_device(f, stop_pair(at));
    var area = 0.0;
    var a = to_device(f, stop_pair(at + 1u));
    for (var i = 2u; i < n; i++) {
        let b = to_device(f, stop_pair(at + i));
        area += (a.x - o.x) * (b.y - o.y) - (b.x - o.x) * (a.y - o.y);
        a = b;
    }
    if area == 0.0 {
        return 0.0;
    }
    let turn = select(-1.0, 1.0, area > 0.0);
    let c = p + 0.5;
    var v = 1.0;
    var prev = o;
    for (var i = 0u; i < n; i++) {
        let q = to_device(f, stop_pair(at + (i + 1u) % n));
        let e = q - prev;
        let len = sqrt(e.x * e.x + e.y * e.y);
        if len > 0.0 {
            let m = vec2(-e.y * turn / len, e.x * turn / len);
            let d = (c.x - prev.x) * m.x + (c.y - prev.y) * m.y;
            let mode = (edges >> (2u * i)) & 3u;
            var edge = 0.0;
            if mode == 0u {
                if d > 0.0 || (d == 0.0 && (m.x > 0.0 || (m.x == 0.0 && m.y > 0.0))) {
                    edge = 1.0;
                }
            } else if mode == 1u {
                if d + 0.5 * (abs(m.x) + abs(m.y)) > 0.0 {
                    edge = 1.0;
                }
            } else {
                edge = edge_coverage(-d, m);
            }
            v = min(v, edge);
        }
        prev = q;
    }
    return v;
}

// The signed area of the pixel whose top-left corner is p to the right of the edge from p0 to p1, within the rows
// the edge spans: positive going down (exact.rs `edge_area`).
fn edge_area(p0: vec2<f32>, p1: vec2<f32>, p: vec2<f32>) -> f32 {
    if p0.y == p1.y {
        return 0.0;
    }
    var dir = 1.0;
    var a = p0;
    var b = p1;
    if p0.y > p1.y {
        dir = -1.0;
        a = p1;
        b = p0;
    }
    let y0 = max(a.y, p.y);
    let y1 = min(b.y, p.y + 1.0);
    if y1 <= y0 {
        return 0.0;
    }
    let d = b - a;
    let x0 = a.x + (y0 - a.y) / d.y * d.x;
    let x1 = a.x + (y1 - a.y) / d.y * d.x;
    return dir * (y1 - y0) * mean_clamped(p.x + 1.0 - x0, p.x + 1.0 - x1);
}

// The mean of u clamped to 0..1 as u goes evenly from u0 to u1 (exact.rs `mean_clamped`).
fn mean_clamped(u0: f32, u1: f32) -> f32 {
    let lo = min(u0, u1);
    let hi = max(u0, u1);
    if hi <= 0.0 {
        return 0.0;
    }
    if lo >= 1.0 {
        return 1.0;
    }
    let span = hi - lo;
    if span < 1e-6 {
        return clamp(0.5 * (lo + hi), 0.0, 1.0);
    }
    let t0 = clamp(-lo / span, 0.0, 1.0);
    let t1 = clamp((1.0 - lo) / span, 0.0, 1.0);
    return (t1 - t0) * 0.5 * (max(lo, 0.0) + min(hi, 1.0)) + (1.0 - t1);
}

// How much of device pixel p an ellipse or rounded rectangle covers, its shape from stop at in transform x's
// coordinates, or in those the transform after it takes them to (exact.rs `shape_coverage`).
fn shape_coverage(kind: u32, at: u32, matrix: bool, x: u32, p: vec2<f32>) -> f32 {
    let a = stop_pair(at);
    let b = stop_pair(at + 1u);
    let rect = vec4(a, b);
    var radii = vec4(0.0);
    var m = at + 2u;
    if kind == PART_ROUNDED {
        radii = vec4(stop_pair(at + 2u), stop_pair(at + 3u));
        m = at + 4u;
        if !matrix {
            return coverage_x(rect, radii, x, p);
        }
    }
    let f = tangent(x, p + 0.5);
    let moves = f.t.w == 0.0;
    var l = local(x, p + 0.5);
    if moves {
        l = p - f.t.xy + 0.5;
    }
    var s = vec4(1.0, 0.0, 0.0, 1.0);
    if matrix {
        s = vec4(stop_pair(m), stop_pair(m + 1u));
        let st = stop_pair(m + 2u);
        l = vec2(s.x * l.x + s.z * l.y + st.x, s.y * l.x + s.w * l.y + st.y);
    }
    var e: vec3<f32>;
    if kind == PART_ROUNDED {
        e = edge(rect, radii, l);
    } else {
        e = ellipse_edge(a, b, l);
    }
    if !matrix && moves {
        return edge_coverage(e.x, e.yz);
    }
    // The normal back through the shape's transform, then the page's: each inverse's transpose.
    let n = vec2(s.x * e.y + s.y * e.z, s.z * e.y + s.w * e.z);
    var g = n;
    if !moves {
        g = vec2(f.im.x * n.x + f.im.y * n.y, f.im.z * n.x + f.im.w * n.y);
    }
    return affine_edge_coverage(e.x, g);
}

// Distance from p to the edge of the ellipse centered at c with radii r (negative inside), to first order (exact
// for a circle), in x, and the edge's outward normal there in yz (exact.rs `ellipse_edge`).
fn ellipse_edge(c: vec2<f32>, r: vec2<f32>, p: vec2<f32>) -> vec3<f32> {
    let u = (p - c) / r;
    let g = u / r;
    let k1 = sqrt(u.x * u.x + u.y * u.y);
    let k2 = sqrt(g.x * g.x + g.y * g.y);
    if k2 <= 0.0 {
        return vec3(-min(r.x, r.y), 1.0, 0.0);
    }
    return vec3(k1 * (k1 - 1.0) / k2, g / k2);
}

// Shrinks by [top, right, bottom, left], each corner's radii by its neighboring sides (paint RRect::inset).
fn inset_radii(r: vec4<f32>, s: vec4<f32>) -> vec4<f32> {
    return grown_radii(r, -s.wyyw, -s.xxzz);
}

// Evan Wallace, "Fast Rounded Rectangle Shadows" (2015): exact along x through erf, four samples along y.

fn erf(x: f32) -> f32 {
    let s = sign(x);
    let a = abs(x);
    var t = 1.0 + (0.278393 + (0.230389 + 0.078108 * (a * a)) * a) * a;
    t = t * t;
    return s - s / (t * t);
}

// A Gaussian's weight over a step of 1.5 blurs around 0.75 and 2.25 blurs from its center: `gaussian` times the
// step (cpu coverage.rs `SHADOW_INNER_WEIGHT`).
const SHADOW_INNER_WEIGHT: f32 = 0.45170614;
const SHADOW_OUTER_WEIGHT: f32 = 0.04760948;

fn gaussian(x: f32, sigma: f32) -> f32 {
    return exp(-(x * x) / (2.0 * sigma * sigma)) / (2.5066283 * sigma);
}

// `corner` is every corner's radii, across and down, and the first over the second.
fn rounded_box_shadow_x(x: f32, y: f32, sigma: f32, corner: vec3<f32>, half: vec2<f32>) -> f32 {
    let delta = min(half.y - corner.y - abs(y), 0.0);
    let curved = half.x - corner.x + sqrt(max(corner.y * corner.y - delta * delta, 0.0)) * corner.z;
    let k = 0.70710678 / sigma;
    let lo = 0.5 + 0.5 * erf((x - curved) * k);
    let hi = 0.5 + 0.5 * erf((x + curved) * k);
    return hi - lo;
}

fn shadow_value(rect: vec4<f32>, radii: vec4<f32>, sigma: f32, x: u32, p: vec2<f32>) -> f32 {
    if sigma < 0.05 {
        return coverage_x(rect, radii, x, p);
    }
    // Every corner as its longest, across and down (cpu coverage.rs `shadow_value`).
    let across = radii_x(radii);
    let down = radii_y(radii);
    var most = vec2(max(max(across.x, across.y), max(across.z, across.w)), max(max(down.x, down.y), max(down.z, down.w)));
    var half = rect.zw * 0.5;
    if elliptical(radii) {
        most = min(most, half);
    } else {
        most = vec2(min(most.x, min(half.x, half.y)));
    }
    var q = local(x, p + 0.5) - (rect.xy + half);
    // Sampled along its longer side, crossed exactly along its shorter: more of the samples then lie along a
    // straight side, sharing a crossing, and more reach no farther than the box, taking fixed weights (cpu
    // coverage.rs `rounded_box_shadow`).
    if half.x > half.y {
        half = half.yx;
        q = q.yx;
        most = most.yx;
    }
    var corner = vec3(most, 1.0);
    if most.x != most.y { corner.z = most.x / most.y; }
    let low = q.y - half.y;
    let high = q.y + half.y;
    let start = clamp(-3.0 * sigma, low, high);
    let end = clamp(3.0 * sigma, low, high);
    let step = (end - start) / 4.0;
    // A sample along the box's straight sides crosses it as any other there does: one crossing (two erf) stands
    // for all of those, weighed together (cpu coverage.rs `rounded_box_shadow`). Beside the box it's all four.
    let flat = half.y - most.y;
    // With the blur's whole reach inside the box's height, the samples sit at -2.25, -0.75, 0.75 and 2.25 blurs
    // and weigh the same at any blur: no exp.
    let whole = start == -3.0 * sigma && end == 3.0 * sigma;
    var y = start + step * 0.5;
    // Otherwise each sample's Gaussian is the last one's times a ratio that itself changes by a fixed factor: three
    // exp for the four (cpu coverage.rs `rounded_box_shadow`).
    var next = 0.0;
    var ratio = 0.0;
    var turn = 0.0;
    if !whole {
        let k = 0.5 / (sigma * sigma);
        next = gaussian(y, sigma) * step;
        ratio = exp(-(2.0 * y + step) * step * k);
        turn = exp(-2.0 * step * step * k);
    }
    var value = 0.0;
    var straight = 0.0;
    for (var i = 0; i < 4; i++) {
        var weight = select(SHADOW_INNER_WEIGHT, SHADOW_OUTER_WEIGHT, i == 0 || i == 3);
        if !whole {
            weight = next;
            next *= ratio;
            ratio *= turn;
        }
        if abs(q.y - y) <= flat {
            straight += weight;
        } else {
            value += rounded_box_shadow_x(q.x, q.y - y, sigma, corner, half) * weight;
        }
        y += step;
    }
    if straight > 0.0 {
        value += rounded_box_shadow_x(q.x, 0.0, sigma, corner, half) * straight;
    }
    return value;
}

// Mask texel i of the glyph whose atlas corner is base and whose size is size: 0 outside it.
fn mask_texel(base: vec2<f32>, size: vec2<f32>, i: vec2<f32>) -> f32 {
    if any(i < vec2(0.0)) || any(i >= size) {
        return 0.0;
    }
    return ruin_atlas(vec2<i32>(base + i));
}

// Texel i of a mask's piece whose atlas corner is base, 0 outside lo to hi (its own texels, and one more past each
// side it shares with the rest of the mask).
fn piece_texel(base: vec2<f32>, lo: vec2<f32>, hi: vec2<f32>, i: vec2<f32>) -> f32 {
    if any(i < lo) || any(i >= hi) {
        return 0.0;
    }
    return ruin_atlas(vec2<i32>(base + i));
}

// Texel i of the image level whose atlas corner is base and whose size is size: clamped to its edge texels, or
// wrapped around on an axis that repeats (cpu.rs `image_color`).
fn image_texel(base: vec2<i32>, size: vec2<i32>, flags: u32, i: vec2<i32>, source: u32) -> vec4<f32> {
    var at = clamp(i, vec2(0), size - 1);
    // Few pictures repeat, and dividing whole numbers is slow.
    if (flags & (IMAGE_REPEAT_X | IMAGE_REPEAT_Y)) != 0u {
        let wrapped = vec2(((i.x % size.x) + size.x) % size.x, ((i.y % size.y) + size.y) % size.y);
        at.x = select(at.x, wrapped.x, (flags & IMAGE_REPEAT_X) != 0u);
        at.y = select(at.y, wrapped.y, (flags & IMAGE_REPEAT_Y) != 0u);
    }
    let texel = ruin_image(base + at, source);
    if (flags & IMAGE_READ) == 0u {
        return texel;
    }
    return read_texel(texel, flags);
}

// A texel of a texture that holds other than premultiplied sRGB-encoded colors, as one that does (image/mod.rs `make`,
// which does the same as it decodes a block-compressed picture for the CPU).
fn read_texel(texel: vec4<f32>, flags: u32) -> vec4<f32> {
    var c = texel;
    if (flags & IMAGE_GRAY) != 0u {
        c = vec4(c.r, c.r, c.r, c.a);
    }
    if (flags & IMAGE_OPAQUE) != 0u {
        c.a = 1.0;
    }
    c.a = clamp(c.a, 0.0, 1.0);
    if (flags & IMAGE_LINEAR) != 0u {
        var k = 1.0;
        if (flags & IMAGE_STRAIGHT) == 0u {
            k = max(c.a, 1e-6);
        }
        let l = clamp(c.rgb / k, vec3(0.0), vec3(select(1.0, MOST_LIGHT, HDR)));
        c = vec4(vec3(channel_srgb(l.r), channel_srgb(l.g), channel_srgb(l.b)) * k, c.a);
    }
    if (flags & IMAGE_STRAIGHT) != 0u {
        c = vec4(c.rgb * c.a, c.a);
    }
    return c;
}

// Premultiplied color c through a filter's matrix, its rows in m's radii, aux0, aux1 and tail (f32 bits), clamped
// to a premultiplied color (paint `apply_matrix`).
// What the page pixel centered on p shows of a projected layer (LAYER_PROJECT): the pass read where the projection
// in cold record `record` takes p from, bilinearly between the four texels around, those outside the pass
// transparent; nothing past the horizon. `corner` is the pass's corner in its texture. As paint's cpu/projection.rs `sample`.
fn projected_layer(p: vec2<f32>, corner: vec2<f32>, record: u32, source: u32) -> vec4<f32> {
    let c = ruin_cold(record);
    let r = vec3(c.aux0.z, c.aux0.w, bitcast<f32>(c.aux1.x));
    let w = r.x * p.x + r.y * p.y + r.z;
    if w <= near_w(r) {
        return vec4(0.0);
    }
    let q = vec2((c.radii.x * p.x + c.radii.z * p.y + c.aux0.x) / w, (c.radii.y * p.x + c.radii.w * p.y + c.aux0.y) / w);
    let origin = vec2(bitcast<f32>(c.aux1.y), bitcast<f32>(c.aux1.z));
    let size = vec2(bitcast<f32>(c.aux1.w), bitcast<f32>(c.tail.x));
    let s = q - origin - vec2(0.5);
    let i = floor(s);
    let f = s - i;
    let t00 = layer_texel(i, size, corner, source);
    let t10 = layer_texel(i + vec2(1.0, 0.0), size, corner, source);
    let t01 = layer_texel(i + vec2(0.0, 1.0), size, corner, source);
    let t11 = layer_texel(i + vec2(1.0, 1.0), size, corner, source);
    return mix(mix(t00, t10, f.x), mix(t01, t11, f.x), f.y);
}

// Texel i of a pass `size` texels big whose corner is at `corner` in its texture: transparent outside it.
fn layer_texel(i: vec2<f32>, size: vec2<f32>, corner: vec2<f32>, source: u32) -> vec4<f32> {
    if i.x < 0.0 || i.y < 0.0 || i.x >= size.x || i.y >= size.y {
        return vec4(0.0);
    }
    return ruin_layer(vec2<i32>(i + corner), source);
}

fn color_matrix(m: Cold, c: vec4<f32>) -> vec4<f32> {
    let a = clamp(dot(bitcast<vec4<f32>>(m.tail), c), 0.0, 1.0);
    let rgb = vec3(dot(m.radii, c), dot(m.aux0, c), dot(bitcast<vec4<f32>>(m.aux1), c));
    return vec4(clamp(rgb, vec3(0.0), vec3(brightest(a, c))), a);
}

// The most a filter makes a channel of premultiplied color c, whose alpha it makes a: white, or as bright as c is when
// that's past white. A filter keeps light, and makes none.
fn brightest(a: f32, c: vec4<f32>) -> f32 {
    if HDR && c.a > 0.0 {
        return a * max(max(c.r, max(c.g, c.b)) / c.a, 1.0);
    }
    return a;
}

// What a layer's premultiplied color s becomes over premultiplied backdrop b once blend mode `mode` has mixed them,
// to composite over b as any color is (cpu `mix::mixed`, which this ports): (1 - b.a) s + b.a B(cb, cs), straight,
// times s.a. The modes are numbered as `BlendMode`'s.
fn blend_mixed(mode: u32, b: vec4<f32>, s: vec4<f32>) -> vec4<f32> {
    // `plus-lighter`: what composites over b to their sum. A color too faint for its alpha to be more than none is in the
    // sum too: by itself it'd be added as light, which is several steps of a dark color.
    if mode == 16u {
        let sum = min(b + s, vec4(1.0));
        if sum.a >= 1.0 {
            return sum;
        }
        let a = s.a / (1.0 - b.a);
        return vec4(s.rgb + b.rgb * a, a);
    }
    if mode == 0u || s.a <= 0.0 {
        return s;
    }
    let most = vec3(select(1.0, MOST_LIGHT, HDR));
    let cs = clamp(s.rgb / s.a, vec3(0.0), most);
    var cb = vec3(0.0);
    if b.a > 0.0 {
        cb = clamp(b.rgb / b.a, vec3(0.0), most);
    }
    var m: vec3<f32>;
    if HDR {
        m = blended_light(mode, cb, cs);
    } else {
        m = blended(mode, cb, cs);
    }
    let ab = clamp(b.a, 0.0, 1.0);
    return vec4(((1.0 - ab) * cs + ab * m) * s.a, s.a);
}

// B(cb, cs) where either may be past white, which the modes have no word for. Those that only multiply, compare or
// subtract do so. The others mix the colors up to white, then make the result as many times brighter as what it's made
// of was: so a lamp under white, or white under a lamp, is the lamp in every mode that has white for the two.
fn blended_light(mode: u32, cb: vec3<f32>, cs: vec3<f32>) -> vec3<f32> {
    if mode == 1u || mode == 4u || mode == 5u || mode == 10u {
        return blended(mode, cb, cs);
    }
    let m = blended(mode, min(cb, vec3(1.0)), min(cs, vec3(1.0)));
    if mode == 7u {
        // A brighter color burns no less than white does, which burns nothing.
        return m * max(cb, vec3(1.0));
    }
    if mode >= 12u {
        // The hue of one and the luminance of the other: as bright as the other.
        var l = cb;
        if mode == 15u {
            l = cs;
        }
        return m * max(max(l.r, max(l.g, l.b)), 1.0);
    }
    return m * max(max(cb, cs), vec3(1.0));
}

// B(cb, cs) of blend mode `mode` (cpu `mix::blended`).
fn blended(mode: u32, cb: vec3<f32>, cs: vec3<f32>) -> vec3<f32> {
    switch mode {
        case 1u: { return cb * cs; }
        case 2u: { return blend_screen(cb, cs); }
        case 3u: { return blend_hard_light(cs, cb); }
        case 4u: { return min(cb, cs); }
        case 5u: { return max(cb, cs); }
        case 6u: { return vec3(blend_dodge(cb.r, cs.r), blend_dodge(cb.g, cs.g), blend_dodge(cb.b, cs.b)); }
        case 7u: { return vec3(blend_burn(cb.r, cs.r), blend_burn(cb.g, cs.g), blend_burn(cb.b, cs.b)); }
        case 8u: { return blend_hard_light(cb, cs); }
        case 9u: { return vec3(blend_soft(cb.r, cs.r), blend_soft(cb.g, cs.g), blend_soft(cb.b, cs.b)); }
        case 10u: { return abs(cb - cs); }
        case 11u: { return cb + cs - 2.0 * cb * cs; }
        case 12u: { return blend_set_lum(blend_set_sat(cs, blend_sat(cb)), blend_lum(cb)); }
        case 13u: { return blend_set_lum(blend_set_sat(cb, blend_sat(cs)), blend_lum(cb)); }
        case 14u: { return blend_set_lum(cs, blend_lum(cb)); }
        case 15u: { return blend_set_lum(cb, blend_lum(cs)); }
        default: { return cs; }
    }
}

fn blend_screen(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    return b + s - b * s;
}

// B(cb, cs) for hard-light: overlay is it with the two swapped.
fn blend_hard_light(b: vec3<f32>, s: vec3<f32>) -> vec3<f32> {
    // A mix by 0 or 1 a channel, not a select: HLSL's ternary takes only a scalar condition.
    return mix(blend_screen(b, 2.0 * s - 1.0), b * 2.0 * s, vec3<f32>(s <= vec3(0.5)));
}

fn blend_dodge(b: f32, s: f32) -> f32 {
    if b <= 0.0 {
        return 0.0;
    }
    if s >= 1.0 {
        return 1.0;
    }
    return min(b / (1.0 - s), 1.0);
}

fn blend_burn(b: f32, s: f32) -> f32 {
    if b >= 1.0 {
        return 1.0;
    }
    if s <= 0.0 {
        return 0.0;
    }
    return 1.0 - min((1.0 - b) / s, 1.0);
}

fn blend_soft(b: f32, s: f32) -> f32 {
    if s <= 0.5 {
        return b - (1.0 - 2.0 * s) * b * (1.0 - b);
    }
    var d = sqrt(b);
    if b <= 0.25 {
        d = ((16.0 * b - 12.0) * b + 4.0) * b;
    }
    return b + (2.0 * s - 1.0) * (d - b);
}

fn blend_lum(c: vec3<f32>) -> f32 {
    return dot(c, vec3(0.3, 0.59, 0.11));
}

fn blend_set_lum(c: vec3<f32>, l: f32) -> vec3<f32> {
    var o = c + (l - blend_lum(c));
    let ol = blend_lum(o);
    let n = min(min(o.r, o.g), o.b);
    let x = max(max(o.r, o.g), o.b);
    if n < 0.0 && ol - n > 0.0 {
        o = ol + (o - ol) * ol / (ol - n);
    }
    if x > 1.0 && x - ol > 0.0 {
        o = ol + (o - ol) * (1.0 - ol) / (x - ol);
    }
    return o;
}

fn blend_sat(c: vec3<f32>) -> f32 {
    return max(max(c.r, c.g), c.b) - min(min(c.r, c.g), c.b);
}

fn blend_set_sat(c: vec3<f32>, s: f32) -> vec3<f32> {
    let n = min(min(c.r, c.g), c.b);
    let x = max(max(c.r, c.g), c.b);
    if x <= n {
        return vec3(0.0);
    }
    return (c - n) * s / (x - n);
}

// A tritone over premultiplied color c (paint `apply_tritone`): its straight color's luminance picks a tone
// between the dark color (radii.rgb) and the midtone (aux0.rgb) below a half, or the midtone and the bright color
// (aux1.rgb, f32 bits) above, which keeps c's alpha and is mixed radii.w of the way back to c.
fn tritone(t: Cold, c: vec4<f32>) -> vec4<f32> {
    if c.a <= 0.0 {
        return vec4(0.0);
    }
    let l = clamp(dot(c.rgb, vec3(0.2126, 0.7152, 0.0722)) / c.a, 0.0, 1.0);
    var tone = mix(t.radii.rgb, t.aux0.rgb, 2.0 * l);
    if l >= 0.5 {
        tone = mix(t.aux0.rgb, bitcast<vec4<f32>>(t.aux1).rgb, 2.0 * l - 1.0);
    }
    let rgb = mix(tone * c.a, c.rgb, t.radii.w);
    return vec4(clamp(rgb, vec3(0.0), vec3(brightest(c.a, c))), c.a);
}

// What a LAYER composite makes of its layer's color c: its tint's, or its matrix's, then its tritone's. They change
// sRGB colors, whatever the target blends in.
fn toned(v: Varyings, c: vec4<f32>) -> vec4<f32> {
    if ruin_linear_blend() && (v.tail.w & (LAYER_TINT | LAYER_MATRIX | LAYER_TRITONE)) == 0u {
        return c;
    }
    var src = encoded(c);
    if (v.tail.w & LAYER_TINT) != 0u {
        src = premul(v.head.x) * src.a;
    } else if (v.tail.w & LAYER_MATRIX) != 0u {
        src = color_matrix(ruin_cold(v.tail.y), src);
    }
    if (v.tail.w & LAYER_TRITONE) != 0u {
        src = tritone(ruin_cold(v.tail.y + select(0u, 1u, (v.tail.w & LAYER_MATRIX) != 0u)), src);
    }
    return ink(src);
}

// An image's color at local point c: its tile's origin in aux0.xy and the level's texels to a unit of it in
// aux0.zw, the level's atlas corner in aux1.x and its size in aux1.y (16 bits each: the corner and size of the
// image's region in that level), its flags in aux1.z (cpu.rs `image_color`).
fn image_color(v: Varyings, point: vec2<f32>) -> vec4<f32> {
    let base = vec2<i32>(vec2(v.aux1.x & 0xffffu, v.aux1.x >> 16u));
    let size = vec2<i32>(vec2(v.aux1.y & 0xffffu, v.aux1.y >> 16u));
    var flags = v.aux1.z;
    var c = point;
    let tile_size = vec2<f32>(size) / v.aux0.zw;
    if v.tile_gap.x > 0.0 {
        let period = tile_size.x + v.tile_gap.x;
        c.x -= period * floor((c.x - v.aux0.x + v.tile_gap.x * 0.5) / period);
        flags &= ~IMAGE_REPEAT_X;
    }
    if v.tile_gap.y > 0.0 {
        let period = tile_size.y + v.tile_gap.y;
        c.y -= period * floor((c.y - v.aux0.y + v.tile_gap.y * 0.5) / period);
        flags &= ~IMAGE_REPEAT_Y;
    }
    let u = (c - v.aux0.xy) * v.aux0.zw;
    if (flags & IMAGE_NEAREST) != 0u {
        return image_texel(base, size, flags, vec2<i32>(floor(u)), v.tail.z);
    }
    var q = u - 0.5;
    if (flags & IMAGE_PIXELATED) != 0u {
        q = vec2(pixelated(u.x, (flags >> 16u) & 0xffu), pixelated(u.y, flags >> 24u));
    }
    // A picture's own texture, as it is: the GPU blends the four texels around itself.
    if v.tail.z != 0u && (flags & (IMAGE_READ | IMAGE_REPEAT_X | IMAGE_REPEAT_Y)) == 0u {
        return ruin_picture(vec2<f32>(base) + clamp(q + 0.5, vec2(0.5), vec2<f32>(size) - 0.5), v.tail.z);
    }
    let i = floor(q);
    let f = q - i;
    let k = vec2<i32>(i);
    let top = mix(image_texel(base, size, flags, k, v.tail.z), image_texel(base, size, flags, k + vec2(1, 0), v.tail.z), f.x);
    let bottom = mix(image_texel(base, size, flags, k + vec2(0, 1), v.tail.z), image_texel(base, size, flags, k + vec2(1, 1), v.tail.z), f.x);
    return mix(top, bottom, f.y);
}

// Level k of a color glyph's levels at u, in the biggest's texels, `size` being its size: at the left of its texture, and each
// other half as big as the one before, down its right.
fn world_glyph_level(u: vec2<f32>, size: vec2<u32>, k: u32, source: u32) -> vec4<f32> {
    let small = vec2<f32>(size >> vec2(k));
    var corner = vec2(0.0);
    if k > 0u {
        corner = vec2(f32(size.x), f32(size.y - (size.y >> (k - 1u))));
    }
    return ruin_picture(corner + clamp(u / f32(1u << k), vec2(0.5), small - 0.5), source);
}

// A color glyph's color at local point lc, from the levels as big as the pixel sees it: a few points along the way the pixel
// reaches farthest over it, each as wide as the pixel is the other way, so that one seen from the side is neither blurred nor
// left to shimmer.
fn world_glyph(v: Varyings, lc: vec2<f32>) -> vec4<f32> {
    let size = vec2(v.aux1.y & 0xffffu, v.aux1.y >> 16u);
    let u = (lc - v.aux0.xy) * v.aux0.zw;
    let j = frame(ruin_xform(v.head.w), pixel_center).j;
    let a = j.xy * v.aux0.zw;
    let b = j.zw * v.aux0.zw;
    // The ellipse a pixel's circle is in texels.
    let p = a.x * a.x + b.x * b.x;
    let q = a.y * a.y + b.y * b.y;
    let r = a.x * a.y + b.x * b.y;
    let lean = 0.5 * (p - q);
    let apart = sqrt(lean * lean + r * r);
    let wide = sqrt(max(0.5 * (p + q) + apart, 1e-8));
    let thin = sqrt(max(0.5 * (p + q) - apart, 1e-8));
    var way = vec2(lean + apart, r);
    if lean < 0.0 {
        way = vec2(r, apart - lean);
    }
    let reach = length(way);
    if reach > 1e-12 {
        way /= reach;
    } else {
        way = vec2(1.0, 0.0);
    }
    let points = clamp(ceil(wide / max(thin, 1.0) - 0.05), 1.0, 8.0);
    // Most of a level bigger: blending texels softens them already.
    let level = clamp(log2(max(max(thin, wide / points), 1.0)) - 0.75, 0.0, f32(WORLD_GLYPH_LAST));
    let k = u32(level);
    let f = level - f32(k);
    var sum = vec4(0.0);
    for (var i = 0.0; i < points; i += 1.0) {
        let at = u + way * (wide * ((i + 0.5) / points - 0.5));
        var c = world_glyph_level(at, size, k, v.tail.z);
        if f > 0.0 {
            c = mix(c, world_glyph_level(at, size, min(k + 1u, WORLD_GLYPH_LAST), v.tail.z), f);
        }
        sum += c;
    }
    return sum / points;
}

// Where to blend from on an axis at u texels along it, for texels that are squares k drawn pixels wide (cpu.rs
// `pixelated`): the texel's center, or in the last pixel of its square, as far toward the next as u is past it.
fn pixelated(u: f32, k: u32) -> f32 {
    if k <= 1u {
        return u - 0.5;
    }
    let n = f32(k);
    let q = u * n - 0.5;
    let i = floor(q);
    // Half a pixel in: division here is inexact, and i / n may land a hair under a whole number.
    let t = floor((i + 0.5) / n);
    return select(t, t + (q - i), i + 1.0 == n * (t + 1.0));
}

// A path's gradient at local point c (lib.rs `PathGradient::t`): the matrix to unit space in radii and aux0.zw,
// the focal point in aux1.xy, whether it's radial in aux1.z and the spread in aux1.w.
fn path_paint(v: Varyings, c: vec2<f32>) -> vec4<f32> {
    let m = v.radii;
    let q = vec2(m.x * c.x + m.z * c.y + v.aux0.z, m.y * c.x + m.w * c.y + v.aux0.w);
    var t = q.x;
    if v.aux1.z != 0u {
        let f = bitcast<vec2<f32>>(v.aux1.xy);
        let d = q - f;
        let a = dot(d, d);
        let b = dot(f, d);
        let cc = dot(f, f) - 1.0;
        let s = (-b + sqrt(max(b * b - a * cc, 0.0))) / a;
        t = select(0.0, 1.0 / s, a > 0.0 && s > 0.0);
    }
    switch v.aux1.w {
        case 1u: {
            let r = t - 2.0 * floor(t / 2.0);
            t = select(r, 2.0 - r, r > 1.0);
        }
        case 2u: {
            t = t - floor(t);
        }
        default: {}
    }
    return sample(v.tail.y, v.tail.w, t);
}

// A gradient's point lc brought into the first tile on each axis that repeats, its origin in aux1.yz and its
// size in aux1.w and param (list.rs `Tile::place`).
fn tiled(aux1: vec4<u32>, param: f32, gap: vec2<f32>, lc: vec2<f32>) -> vec2<f32> {
    if (aux1.x & TILED) == 0u {
        return lc;
    }
    let o = bitcast<vec2<f32>>(aux1.yz);
    let s = vec2(bitcast<f32>(aux1.w), param);
    let d = lc - o;
    let period = s + gap;
    let w = o + d - period * floor((d + gap * 0.5) / period);
    return vec2(select(lc.x, w.x, (aux1.x & TILE_X) != 0u), select(lc.y, w.y, (aux1.x & TILE_Y) != 0u));
}

// How much of pixel p a gradient's tile covers in a fill of rect, through transform x: its sides on the axes it
// doesn't repeat on that end inside rect, antialiased as a shape's edges are; the others reach past rect, whose
// own edge is the only one there (list.rs `Tile::cut`).
fn tile_cut(aux1: vec4<u32>, param: f32, rect: vec4<f32>, x: u32, p: vec2<f32>) -> f32 {
    if (aux1.x & TILED) == 0u {
        return 1.0;
    }
    let o = bitcast<vec2<f32>>(aux1.yz);
    let e = o + vec2(bitcast<f32>(aux1.w), param);
    let lo = rect.xy;
    let hi = rect.xy + rect.zw;
    // Scalar conditions only: HLSL has no ternary over vectors of bools.
    let free_x = (aux1.x & TILE_X) == 0u;
    let free_y = (aux1.x & TILE_Y) == 0u;
    let cut_x0 = free_x && o.x > lo.x + 1e-3;
    let cut_y0 = free_y && o.y > lo.y + 1e-3;
    let cut_x1 = free_x && e.x < hi.x - 1e-3;
    let cut_y1 = free_y && e.y < hi.y - 1e-3;
    if !(cut_x0 || cut_y0 || cut_x1 || cut_y1) {
        return 1.0;
    }
    let a = vec2(select(lo.x - 2.0, o.x, cut_x0), select(lo.y - 2.0, o.y, cut_y0));
    let b = vec2(select(hi.x + 2.0, e.x, cut_x1), select(hi.y + 2.0, e.y, cut_y1));
    return coverage_x(vec4(a, max(b - a, vec2(0.0))), vec4(0.0), x, p);
}

// Integral of the empty part of a periodic axis, measured from the first tile's origin.
fn gap_integral(at: f32, size: f32, gap: f32) -> f32 {
    let period = size + gap;
    let n = floor(at / period);
    return n * gap + clamp(at - n * period - size, 0.0, gap);
}

// Box-filtered coverage of one repeating axis. Work does not depend on the number of tiles.
// Clip the footprint first so the outer shape alone covers a shared edge (tile.rs `gap_coverage`).
fn gap_axis(origin: f32, size: f32, gap: f32, lo: f32, hi: f32, p: f32, footprint: f32) -> f32 {
    if gap <= 0.0 { return 1.0; }
    let a = max(p - footprint * 0.5, lo);
    let b = min(p + footprint * 0.5, hi);
    let len = b - a;
    if len <= 0.0 { return 1.0; }
    let period = size + gap;
    let d = a - origin;
    let start = d - period * floor(d / period);
    let full = floor(len / period);
    let tail = len - full * period;
    let empty = full * gap + gap_integral(start + tail, size, gap) - gap_integral(start, size, gap);
    return clamp(1.0 - empty / len, 0.0, 1.0);
}

fn tile_gaps(origin: vec2<f32>, size: vec2<f32>, gap: vec2<f32>, rect: vec4<f32>, x: u32, lc: vec2<f32>) -> f32 {
    if gap.x <= 0.0 && gap.y <= 0.0 { return 1.0; }
    let a = pixel_axes(x);
    let footprint = abs(a.xy) + abs(a.zw);
    return gap_axis(origin.x, size.x, gap.x, rect.x, rect.x + rect.z, lc.x, footprint.x)
        * gap_axis(origin.y, size.y, gap.y, rect.y, rect.y + rect.w, lc.y, footprint.y);
}

// Three centroid samples cover any number of periodic copies: whole copies and two tails.
// Weights exclude gaps; tile_gaps supplies their coverage (Tile::samples).
struct TileSamples { points: vec3<f32>, weights: vec3<f32> }
fn tile_samples(origin: f32, size: f32, gap: f32, lo: f32, hi: f32, p: f32, footprint: f32, placed: f32) -> TileSamples {
    if gap <= 0.0 { return TileSamples(vec3(placed, 0.0, 0.0), vec3(1.0, 0.0, 0.0)); }
    let a = max(p - footprint * 0.5, lo);
    let b = min(p + footprint * 0.5, hi);
    let len = max(b - a, 0.0);
    let period = size + gap;
    let d = a - origin;
    let start = d - period * floor(d / period);
    let full = floor(len / period);
    let end = start + len - full * period;
    let first = max(min(end, size) - start, 0.0);
    let second = clamp(end - period, 0.0, size);
    let weights = vec3(full * size, first, second);
    let sum = weights.x + weights.y + weights.z;
    let points = origin + vec3(size * 0.5, start + first * 0.5, second * 0.5);
    if sum <= 0.0 { return TileSamples(points, vec3(0.0)); }
    return TileSamples(points, weights / sum);
}

// Where q lies along the gradient, before a repeating one wraps.
fn gradient_t(v: Varyings, kind: u32, q: vec2<f32>) -> f32 {
    var t = 0.0;
    if kind == LINEAR {
        let d = v.aux0.zw - v.aux0.xy;
        let len2 = dot(d, d);
        t = select(0.0, dot(q - v.aux0.xy, d) / len2, len2 > 0.0);
    } else if kind == RADIAL {
        t = length((q - v.aux0.xy) / v.aux0.zw);
    } else {
        let a = atan2((q.x - v.aux0.x) / v.aux0.w, v.aux0.y - q.y);
        t = (a - v.aux0.z) / TAU;
        t -= floor(t);
    }
    return t;
}

// The part of bounds b (x0, y0, x1, y1) a linear or radial fill gradient with a ramp can color: where its t is
// between the ramp's clear ends, a pixel's past (stats.rs `gradient_reach`). A radial one fading out by its last
// stops draws the box around the ellipse it colors; a linear one, the box around the band of the rectangle it
// colors. The quad is cut to it, so the clear pixels of a big soft glow aren't shaded at all. One repeating, or
// tiled across or down, colors all of b.
fn gradient_reach(v: Varyings, kind: u32, b: vec4<f32>) -> vec4<f32> {
    if (v.aux1.x & GRADIENT_RAMP) == 0u || (v.aux1.x & (REPEATING | TILE_X | TILE_Y | TILE_GAPS)) != 0u {
        return b;
    }
    let clear = ruin_stop(v.tail.y + v.tail.w);
    let lo = clear.offset;
    let hi = bitcast<f32>(clear.color);
    var r = vec4(b.zw, b.xy);
    if kind == RADIAL {
        let size = v.aux0.zw;
        if !(hi < REACH_FAR && size.x > 0.0 && size.y > 0.0) {
            return b;
        }
        let e = size * max(hi, 0.0);
        r = vec4(v.aux0.xy - e, v.aux0.xy + e);
    } else {
        let s = v.aux0.xy;
        let d = v.aux0.zw - s;
        let len2 = dot(d, d);
        if !(len2 > 0.0 && (hi < REACH_FAR || lo > -REACH_FAR)) {
            return b;
        }
        // The band of the rectangle between t = lo and hi: the corners inside it, and where its sides cross the
        // band's edges.
        for (var i = 0u; i < 4u; i++) {
            let a = vec2(select(b.x, b.z, i == 1u || i == 2u), select(b.y, b.w, i >= 2u));
            let c = vec2(select(b.x, b.z, i == 0u || i == 1u), select(b.y, b.w, i == 1u || i == 2u));
            let ta = dot(a - s, d) / len2;
            let tc = dot(c - s, d) / len2;
            if ta >= lo && ta <= hi {
                r = vec4(min(r.xy, a), max(r.zw, a));
            }
            if abs(lo) < REACH_FAR && (ta - lo) * (tc - lo) < 0.0 {
                let q = a + (c - a) * ((lo - ta) / (tc - ta));
                r = vec4(min(r.xy, q), max(r.zw, q));
            }
            if abs(hi) < REACH_FAR && (ta - hi) * (tc - hi) < 0.0 {
                let q = a + (c - a) * ((hi - ta) / (tc - ta));
                r = vec4(min(r.xy, q), max(r.zw, q));
            }
        }
    }
    // A unit's margin for rounding: a pixel whose center is past it is clear.
    r = vec4(max(r.xy - 1.0, b.xy), min(r.zw + 1.0, b.zw));
    return vec4(r.xy, max(r.zw, r.xy));
}

fn wrapped_t(v: Varyings, kind: u32, q: vec2<f32>) -> f32 {
    let t = gradient_t(v, kind, q);
    if (v.aux1.x & REPEATING) != 0u { return wrap(v.tail.y, v.tail.w, t); }
    return t;
}

fn gradient_color(v: Varyings, kind: u32, q: vec2<f32>, width: f32) -> vec4<f32> {
    if kind == LINEAR && width > 0.0 { return repeated_filtered(v.tail.y, v.tail.w, gradient_t(v, kind, q), width); }
    return ramp(v.tail.y, v.tail.w, (v.aux1.x & GRADIENT_RAMP) != 0u, wrapped_t(v, kind, q));
}

// A fill gradient's header in the stops (strip.rs), right after its stops when it has GRADIENT_RAMP: where it's
// clear, before an offset and past another (f32 bits), its stops there all transparent; its first stop's offset
// and its strip's intervals per unit of t (f32 bits), 0 for no strip; and its strip's interval count. The strip's
// points follow, two stops each: a premultiplied color as two pairs of 16-bit unorms, and in the first offset 1
// when the interval the point starts holds a stop the colors bend at, which the loop then colors.
// sample() at t, from the gradient's strip when it has one: the two points around t mixed, one stop read for
// all of its stops.
fn ramp(start: u32, count: u32, has: bool, t: f32) -> vec4<f32> {
    if !has { return sample(start, count, t); }
    let clear = ruin_stop(start + count);
    if t < clear.offset || t > bitcast<f32>(clear.color) { return vec4(0.0); }
    return strip_color(start, count, t);
}

// ramp() past its clear ends: from the strip, or the loop where there's none or t's interval bends.
fn strip_color(start: u32, count: u32, t: f32) -> vec4<f32> {
    let h = start + count;
    let head = ruin_stop(h + 1u);
    let scale = bitcast<f32>(head.color);
    if scale == 0.0 { return sample(start, count, t); }
    let n = ruin_stop(h + 2u).offset;
    let u = (t - head.offset) * scale;
    // Before the first stop, the interval before the strip (the first stop's color); past the last, or at a
    // NaN t, the one after it (the last's); between, the interval t is in and how far along it.
    var k = n + 1.0;
    var f = 0.0;
    if u < n {
        let i = max(floor(u), -1.0);
        k = i + 1.0;
        f = select(0.0, u - i, i >= 0.0);
    }
    let at = h + 3u + 2u * u32(k);
    let a = ruin_stop(at);
    let a2 = ruin_stop(at + 1u);
    let b = ruin_stop(at + 2u);
    let b2 = ruin_stop(at + 3u);
    if a.offset != 0.0 { return sample(start, count, t); }
    let ca = vec4(unpack2x16unorm(a.color), unpack2x16unorm(a2.color));
    let cb = vec4(unpack2x16unorm(b.color), unpack2x16unorm(b2.color));
    return mix(ca, cb, f);
}

fn pick3(v: vec3<f32>, i: u32) -> f32 {
    return select(select(v.x, v.y, i == 1u), v.z, i == 2u);
}

// v with component i set to x, by scalar selects: FXC aborts on a vector component written at a computed index.
fn put3(v: vec3<f32>, i: u32, x: f32) -> vec3<f32> {
    return vec3(select(v.x, x, i == 0u), select(v.y, x, i == 1u), select(v.z, x, i == 2u));
}

// sample() at t whose segment, the first stop past the first that t isn't beyond, is already known as `at`.
fn sample_at(start: u32, count: u32, t: f32, at: u32) -> vec4<f32> {
    let first = ruin_stop(start);
    if t <= first.offset {
        return premul(first.color);
    }
    if at >= count {
        return premul(ruin_stop(start + count - 1u).color);
    }
    let a = ruin_stop(start + at - 1u);
    let b = ruin_stop(start + at);
    let span = b.offset - a.offset;
    let f = select(1.0, (t - a.offset) / span, span > 0.0);
    return mix(premul(a.color), premul(b.color), f);
}

fn gradient_filtered(v: Varyings, kind: u32, param: f32, x: u32, lc: vec2<f32>) -> vec4<f32> {
    let q = tiled(v.aux1, param, v.tile_gap, lc);
    if v.tile_gap.x <= 0.0 && v.tile_gap.y <= 0.0 {
        var width = 0.0;
        if kind == LINEAR && (v.aux1.x & REPEATING) != 0u {
            let d = v.aux0.zw - v.aux0.xy;
            let len2 = dot(d, d);
            let axes = pixel_axes(x);
            if len2 > 0.0 { width = (abs(dot(d, axes.xy)) + abs(dot(d, axes.zw))) / len2; }
        }
        return gradient_color(v, kind, q, width);
    }
    let a = pixel_axes(x);
    let footprint = abs(a.xy) + abs(a.zw);
    let origin = bitcast<vec2<f32>>(v.aux1.yz);
    let size = vec2(bitcast<f32>(v.aux1.w), param);
    let sx = tile_samples(origin.x, size.x, v.tile_gap.x, v.rect.x, v.rect.x + v.rect.z, lc.x, footprint.x, q.x);
    let sy = tile_samples(origin.y, size.y, v.tile_gap.y, v.rect.y, v.rect.y + v.rect.w, lc.y, footprint.y, q.y);
    if v.tail.w == 0u { return vec4(0.0); }
    // The nine sample pairs (row i, column j) by loops, so each step has one call site: FXC and DXC inline every
    // call, and software Direct3D (WARP) compiles each copy at the first draw. No loop is inside another: WARP
    // loses the device on a loop over stops inside another loop in FXC's output. Stops are in order, so the
    // segment of t is one past the number of later stops t is beyond.
    // Vectors, not arrays: an array constructor becomes a typedef in HLSL, which Unreal's dead-code remover drops.
    var t0 = vec3(0.0);
    var t1 = vec3(0.0);
    var t2 = vec3(0.0);
    for (var n = 0u; n < 9u; n++) {
        let i = n / 3u;
        let j = n - i * 3u;
        let t = wrapped_t(v, kind, vec2(pick3(sx.points, i), pick3(sy.points, j)));
        if i == 0u { t0 = put3(t0, j, t); } else if i == 1u { t1 = put3(t1, j, t); } else { t2 = put3(t2, j, t); }
    }
    var at0 = vec3(1.0);
    var at1 = vec3(1.0);
    var at2 = vec3(1.0);
    for (var k = 1u; k < v.tail.w; k++) {
        let o = vec3(ruin_stop(v.tail.y + k).offset);
        // Not (t <= o), so a NaN t runs past every stop to the last color, as in sample().
        at0 += vec3(1.0) - vec3<f32>(t0 <= o);
        at1 += vec3(1.0) - vec3<f32>(t1 <= o);
        at2 += vec3(1.0) - vec3<f32>(t2 <= o);
    }
    var color = vec4(0.0);
    for (var n = 0u; n < 9u; n++) {
        let i = n / 3u;
        let j = n - i * 3u;
        // Row i, column j by scalar selects (an infinite t times a zero mask would be NaN).
        let weight = pick3(sx.weights, i) * pick3(sy.weights, j);
        if weight > 0.0 {
            let t = pick3(select(select(t0, t1, i == 1u), t2, i == 2u), j);
            let at = pick3(select(select(at0, at1, i == 1u), at2, i == 2u), j);
            color += sample_at(v.tail.y, v.tail.w, t, u32(at)) * weight;
        }
    }
    return color;
}

// How much of a pixel centered `along` a dotted side of width w and length len, and `across` from its outer edge,
// its nearest dot covers, a local unit `scale` device pixels: antialiased over a device pixel (cpu.rs
// `dot_coverage`).
fn dot_coverage(along: f32, across: f32, w: f32, len: f32, scale: f32) -> f32 {
    let r = 0.5 * w;
    let steps = max(floor((len - w) / (2.0 * w) + 0.5), 0.0);
    var center = 0.5 * len;
    if steps > 0.0 {
        let step = (len - w) / steps;
        center = r + clamp(floor((along - r) / step + 0.5), 0.0, steps) * step;
    }
    let dx = along - center;
    let dy = across - r;
    return clamp((r - sqrt(dx * dx + dy * dy)) * scale + 0.5, 0.0, 1.0);
}

// A repeating gradient's t brought into its first repeat, from its first stop to its last (cpu.rs `wrap`).
fn wrap(start: u32, count: u32, t: f32) -> f32 {
    if count == 0u {
        return t;
    }
    let first = ruin_stop(start).offset;
    let span = ruin_stop(start + count - 1u).offset - first;
    if span <= 0.0 {
        return t;
    }
    let d = t - first;
    return first + d - span * floor(d / span);
}

// Projected box integration, shared with cpu/gradient.rs. Work depends on stops, never repeat count.
fn gradient_segment(a: Stop, b: Stop, lo: f32, hi: f32) -> vec4<f32> {
    let left = max(lo, a.offset);
    let right = min(hi, b.offset);
    if right <= left || b.offset <= a.offset { return vec4(0.0); }
    let mid = ((left - a.offset) + (right - a.offset)) * 0.5 / (b.offset - a.offset);
    return mix(premul(a.color), premul(b.color), mid) * (right - left);
}

fn repeated_filtered(start: u32, count: u32, t: f32, width: f32) -> vec4<f32> {
    if count == 0u { return vec4(0.0); }
    let first = ruin_stop(start).offset;
    let last = ruin_stop(start + count - 1u).offset;
    let span = last - first;
    if span <= 0.0 || width <= 0.0 { return sample(start, count, t); }
    let full = floor(width / span);
    let rest = max(width - full * span, 0.0);
    let phase = (t - width * 0.5 - first) / span;
    let lo = first + (phase - floor(phase)) * span;
    let hi = lo + rest;
    let end = first + max(hi - last, 0.0);
    var color = vec4(0.0);
    for (var i = 1u; i < count; i++) {
        let a = ruin_stop(start + i - 1u);
        let b = ruin_stop(start + i);
        if full == 0.0 && lo >= a.offset && hi <= b.offset && b.offset > a.offset {
            let mid = ((lo - a.offset) + rest * 0.5) / (b.offset - a.offset);
            return mix(premul(a.color), premul(b.color), mid);
        }
        color += gradient_segment(a, b, lo, min(hi, last)) + gradient_segment(a, b, first, end);
        if full > 0.0 { color += full * gradient_segment(a, b, first, last); }
        if full == 0.0 && end == first && b.offset >= hi { break; }
    }
    return clamp(color / width, vec4(0.0), vec4(select(1.0, MOST_LIGHT, HDR)));
}

// Interpolates between stops in premultiplied sRGB.
fn sample(start: u32, count: u32, t: f32) -> vec4<f32> {
    if count == 0u {
        return vec4(0.0);
    }
    let first = ruin_stop(start);
    if t <= first.offset {
        return premul(first.color);
    }
    for (var i = 1u; i < count; i++) {
        let a = ruin_stop(start + i - 1u);
        let b = ruin_stop(start + i);
        if t <= b.offset {
            let span = b.offset - a.offset;
            let f = select(1.0, (t - a.offset) / span, span > 0.0);
            return mix(premul(a.color), premul(b.color), f);
        }
    }
    return premul(ruin_stop(start + count - 1u).color);
}

// The premultiplied color fragment v gives its pixel, to blend source-over (One, OneMinusSrcAlpha).
// A BLUR's layer at q, its pixel's offset from the corner of its rectangle (aux0): transparent outside it. In its
// texture, the rectangle's corner is at radii.xy.
fn blur_texel(v: Varyings, q: vec2<f32>) -> vec4<f32> {
    if q.x >= 0.0 && q.y >= 0.0 && q.x < v.aux0.z && q.y < v.aux0.w {
        return ruin_layer(vec2<i32>(q + v.radii.xy), v.tail.z);
    }
    return vec4(0.0);
}

// A BLUR that shrinks its layer by f along one axis, or grows it back (BLUR_SHRINK, BLUR_GROW; filter.rs
// `shrunk_blur`), at pixel p: a pixel shrunk by f covers layer pixels f p to f (p + 1) along x, or along y with
// BLUR_DOWN, and the layer's rectangle (aux0) is in the layer's own pixels. Shrinking, each of the 2f around the
// shrunk pixel's center counts f - |d|, d its center's distance from there.
fn blur_resample(v: Varyings, p: vec2<f32>, f: f32) -> vec4<f32> {
    if (v.tail.w & BLUR_SHRINK) != 0u {
        let n = 2 * i32(f);
        let step = select(vec2(1.0, 0.0), vec2(0.0, 1.0), (v.tail.w & BLUR_DOWN) != 0u);
        // The first layer pixel the tent reaches, from the rectangle's corner.
        let first = mix(p, (p + 0.5) * f - f, step) - v.aux0.xy;
        var sum = vec4(0.0);
        for (var i = 0; i < n; i++) {
            sum += (f - abs(f32(i) + 0.5 - f)) * blur_texel(v, first + step * f32(i));
        }
        return sum / (f * f);
    }
    return grown_texel(v, p, f);
}

// Page pixel p of a blur shrunk by f, grown back: bilinearly between the four shrunk pixels whose centers are
// around its own; the shrunk rectangle (aux0) is in shrunk pixels.
fn grown_texel(v: Varyings, p: vec2<f32>, f: f32) -> vec4<f32> {
    let u = (p + 0.5) / f - 0.5;
    let k = floor(u);
    let t = u - k;
    let q = k - v.aux0.xy;
    let top = mix(blur_texel(v, q), blur_texel(v, q + vec2(1.0, 0.0)), t.x);
    let bottom = mix(blur_texel(v, q + vec2(0.0, 1.0)), blur_texel(v, q + vec2(1.0, 1.0)), t.x);
    return mix(top, bottom, t.y);
}

// What a LAYER_GROW composite shows at page pixel p: the blur it reads grown back, at the page pixel p shows of
// it unmoved (its rectangle's corner shows aux1.yz).
fn grown_layer(v: Varyings, p: vec2<f32>) -> vec4<f32> {
    return grown_texel(v, p - v.rect.xy + bitcast<vec2<f32>>(v.aux1.yz), f32(v.aux1.x));
}

// Whether v is a filter's: a BLUR pass, or a LAYER composite growing a shrunk blur back (LAYER_GROW). The wgpu
// renderer draws them with a pipeline of their own (`ruin_filter_fragment`).
fn ruin_filtered(v: Varyings) -> bool {
    return v.head.y == BLUR || (v.head.y == LAYER && (v.tail.w & LAYER_GROW) != 0u);
}

// What `ruin_fragment` draws for what `ruin_filtered` says is a filter's. Neither is transformed (build.rs
// `push`).
fn ruin_filter_fragment(v: Varyings) -> vec4<f32> {
    return filter_shade(v, false);
}

// What `ruin_fragment` draws for a filter's in a clip path covered from its edges.
fn ruin_clipped_filter_fragment(v: Varyings) -> vec4<f32> {
    return filter_shade(v, true);
}

// A filter's fragment, in a clip that covers paths from their edges when paths is.
fn filter_shade(v: Varyings, paths: bool) -> vec4<f32> {
    let p = floor(v.position.xy) + ruin_globals().origin;
    pixel_center = p + 0.5;
    let param = bitcast<f32>(v.tail.x);
    var src = vec4(0.0);
    var cov = 1.0;
    if v.head.y == BLUR {
        if (v.tail.w & (BLUR_SHRINK | BLUR_GROW)) != 0u {
            src = blur_resample(v, p, param);
        } else {
            src = gaussian_pass(v, p, param);
        }
    } else {
        // As `shade`'s other LAYER composites, from the blur grown back.
        cov = param;
        src = toned(v, grown_layer(v, p));
    }
    return src * (max(cov, 0.0) * clip_coverage(v.head.z, p, paths) * v.alpha);
}

// One pass of a Gaussian blur of standard deviation sigma (paint `blur_weight`) at pixel p: the layer, whose page
// rectangle is aux0 (x, y, width, height) and whose corner is at radii.xy in its texture, summed along x (or y,
// BLUR_DOWN) as far as its reach each way, transparent outside it, over the sum of the weights.
fn gaussian_pass(v: Varyings, p: vec2<f32>, sigma: f32) -> vec4<f32> {
    let reach = min(i32(ceil(3.0 * sigma)), MAX_BLUR_REACH);
    let step = select(vec2(1.0, 0.0), vec2(0.0, 1.0), (v.tail.w & BLUR_DOWN) != 0u);
    var sum = vec4(0.0);
    var total = 0.0;
    for (var i = -reach; i <= reach; i++) {
        let x = f32(i);
        let w = exp(-(x * x) / max(2.0 * sigma * sigma, 0.000000000001));
        total += w;
        sum += w * blur_texel(v, p + step * x - v.aux0.xy);
    }
    return sum / total;
}

// Draws anything. The functions it calls each draw some of it, and `RenderCore::runs` says which draws what: a
// renderer with a pipeline for each goes without this one, as big as all three.
fn ruin_fragment(v: Varyings) -> vec4<f32> {
    if ruin_filtered(v) {
        return ruin_clipped_filter_fragment(v);
    }
    if v.head.y == PATH {
        return ruin_path_fragment(v);
    }
    return ruin_clipped_fragment(v);
}

// What `ruin_fragment` draws for anything but a path and what `ruin_filtered` says: what `ruin_page_fragment` does,
// in a clip path covered from its edges too.
fn ruin_clipped_fragment(v: Varyings) -> vec4<f32> {
    return shade(v, PATH_CLIPS, WHOLE) * v.alpha;
}

// What `ruin_fragment` draws for anything but what `ruin_filtered` says, and not a path nor in a clip path
// covered from its edges (`RenderCore::shading`): the wgpu renderer's main pipeline, kept free of a filter's blur
// loops and of the code that covers paths, which take registers the rest of the shader then can't have.
fn ruin_page_fragment(v: Varyings) -> vec4<f32> {
    return shade(v, CLIPS, WHOLE) * v.alpha;
}

// What `shade` draws of a page: all of it, or the kinds of item in one of its three parts.
const WHOLE: u32 = 0u;
const BOXES: u32 = 1u;
const GRADIENTS: u32 = 2u;
const PICTURES: u32 = 3u;

// Which clips `shade` puts what it draws in: none, for a caller that does so itself (world.wgsl); its own, but for clip
// paths covered from their edges; or all of them.
const NO_CLIPS: u32 = 0u;
const CLIPS: u32 = 1u;
const PATH_CLIPS: u32 = 2u;

// What `ruin_page_fragment` draws, in three shaders that each compile in about half its time: gradients; images,
// layers and masks; and everything else (`RenderCore::set_page_parts`). They draw a page until that one has
// compiled, not after: a page that goes back and forth between them switches shaders each time, which costs a GPU
// more than they save it.
fn ruin_boxes_fragment(v: Varyings) -> vec4<f32> {
    return shade(v, CLIPS, BOXES) * v.alpha;
}

fn ruin_gradients_fragment(v: Varyings) -> vec4<f32> {
    return shade(v, CLIPS, GRADIENTS) * v.alpha;
}

fn ruin_pictures_fragment(v: Varyings) -> vec4<f32> {
    return shade(v, CLIPS, PICTURES) * v.alpha;
}

// What `ruin_fragment` draws for a plain item (`RenderCore::plain`): a fill, a glyph, or a gradient sampled once a
// pixel (no gaps between its tiles, not a repeating linear one), untransformed or only moved (text by whole pixels),
// in no clip the shader tests. A pipeline of its own, so a small shader draws most of a page.
fn ruin_plain_fragment(v: Varyings) -> vec4<f32> {
    let page = floor(v.position.xy) + ruin_globals().origin;
    pixel_center = page + 0.5;
    // The pixel and its center in the item's own coordinates, a move taken off each as `coverage_x` and `local` do.
    var p = page;
    var center = pixel_center;
    if v.head.w != 0u {
        let d = xform(v.head.w).t.xy;
        p = page - d;
        center = pixel_center - d;
    }
    let kind = v.head.y;
    if kind == LINEAR || kind == RADIAL || kind == CONIC {
        let param = bitcast<f32>(v.tail.x);
        let t = wrapped_t(v, kind, tiled(v.aux1, param, vec2(0.0), center));
        var src = vec4(0.0);
        if (v.aux1.x & GRADIENT_RAMP) != 0u {
            // As `shade`'s `once`: where it's clear, nothing, with no coverage to work out.
            let clear = ruin_stop(v.tail.y + v.tail.w);
            if t < clear.offset || t > bitcast<f32>(clear.color) { return vec4(0.0); }
            src = strip_color(v.tail.y, v.tail.w, t);
        } else {
            src = sample(v.tail.y, v.tail.w, t);
        }
        let cov = fill_coverage(v.rect, v.radii, v.aux1.x, 0u, p, center);
        return ink(src) * tile_cut(v.aux1, param, v.rect, 0u, p) * (max(cov, 0.0) * v.alpha);
    }
    var cov = 0.0;
    if kind == GLYPH {
        cov = ruin_atlas(vec2<i32>(v.aux0.xy + (p - v.rect.xy)));
    } else {
        cov = fill_coverage(v.rect, v.radii, v.aux1.x, 0u, p, center);
    }
    return ink(premul(v.head.x)) * (max(cov, 0.0) * v.alpha);
}

// What `ruin_fragment` draws for a path (`RenderCore::runs`), with only the code a path needs: a pipeline of its
// own, so its fragments don't run with the registers the rest of the shader takes.
fn ruin_path_fragment(v: Varyings) -> vec4<f32> {
    return path_shade(v, PATH_CLIPS);
}

// That, in the clips that `clips` says (a constant, as `shade`'s).
fn path_shade(v: Varyings, clips: u32) -> vec4<f32> {
    let p = floor(v.position.xy) + ruin_globals().origin;
    let center = p + 0.5;
    pixel_center = center;
    let x = v.head.w;
    if x != 0u {
        let f = xform(x);
        if f.t.z <= 0.0 {
            // A transform that flattens everything.
            return vec4(0.0);
        }
        // A quad seen in perspective isn't cut to its clip's bounds as a flat one is (`ruin_vertex`): what's past
        // them, or behind the eye, is skipped here, before any work.
        if f.t.w == PROJECTIVE {
            if clips != NO_CLIPS {
                let cb = ruin_clip(v.head.z).bounds;
                if any(p + 1.0 <= cb.xy) || any(p >= cb.zw) {
                    return vec4(0.0);
                }
            }
            if f.im.x * center.x + f.im.y * center.y + f.im.z <= 0.0 {
                return vec4(0.0);
            }
        }
    }
    let lc = local(x, center);
    // A big path is drawn in pieces (path.rs `pieces`): a pixel is the piece's whose rectangle its center is in, at
    // or past its left and top sides and before its right and bottom ones, so pieces that meet split their pixels.
    if lc.x < v.rect.x || lc.y < v.rect.y || lc.x >= v.rect.x + v.rect.z || lc.y >= v.rect.y + v.rect.w {
        return vec4(0.0);
    }
    var cov = max(path_coverage(u32(v.aux0.x), lc, pixel_axes(x)), 0.0);
    if clips != NO_CLIPS {
        cov *= clip_coverage(v.head.z, p, clips == PATH_CLIPS);
    }
    var src = premul(v.head.x);
    if v.tail.w != 0u {
        src = path_paint(v, lc);
    }
    return ink(src) * cov * v.alpha;
}

// How much of a pixel, its center at local point lc and a unit there `scale` pixels, glyph v covers, drawn from its
// multi-channel distance field in the image atlas (`ruin::text` `field_coverage`): the field's top-left texel in aux1.x
// and size in aux1.y (16 bits each), its texels to a unit in aux0.z. Sampled bilinearly, clamped to its edge texels; the
// median of red, green and blue is the distance, 0.5 on the outline, over FIELD_RANGE texels, softened over a pixel or
// over the whole range when that's less, so a glyph drawn tiny doesn't sit in a faint box. With aux0.x, the band around
// its outline half as wide as that many FIELD_RANGEs: a thin text stroke (`ruin::text` `band_coverage`).
fn field_coverage(v: Varyings, lc: vec2<f32>, scale: f32) -> f32 {
    let base = vec2<i32>(vec2(v.aux1.x & 0xffffu, v.aux1.x >> 16u));
    let size = vec2<i32>(vec2(v.aux1.y & 0xffffu, v.aux1.y >> 16u));
    let q = (lc - v.rect.xy) * v.aux0.z - 0.5;
    let i = floor(q);
    let f = q - i;
    let k = vec2<i32>(i);
    let top = mix(image_texel(base, size, 0u, k, v.tail.z), image_texel(base, size, 0u, k + vec2(1, 0), v.tail.z), f.x);
    let bottom = mix(image_texel(base, size, 0u, k + vec2(0, 1), v.tail.z), image_texel(base, size, 0u, k + vec2(1, 1), v.tail.z), f.x);
    let s = mix(top, bottom, f.y);
    let d = max(min(s.r, s.g), min(max(s.r, s.g), s.b)) - 0.5;
    let steep = max(FIELD_RANGE * scale / v.aux0.z, 1.0);
    let band = v.aux0.x;
    if band > 0.0 {
        let within = clamp(vec3(d + band, d - band, band - 0.5) * steep + 0.5, vec3(0.0), vec3(1.0));
        return max(within.x - within.y - within.z, 0.0);
    }
    return clamp(d * steep + 0.5, 0.0, 1.0);
}

// The premultiplied color of the fragment v covers, before the fades it's in (a path's is `ruin_path_fragment`);
// in the clips that `clips` says, and only the kinds of item in `part` of the page (both constants at each call, so each
// entry point has only the code it uses).
fn shade(v: Varyings, clips: u32, part: u32) -> vec4<f32> {
    // The page pixel this fragment covers, by its top-left corner (cpu.rs works in whole pixels).
    let p = floor(v.position.xy) + ruin_globals().origin;
    let center = p + 0.5;
    pixel_center = center;
    let color = v.head.x;
    let kind = v.head.y;
    let param = bitcast<f32>(v.tail.x);
    let x = v.head.w;
    if x != 0u {
        let f = xform(x);
        if f.t.z <= 0.0 {
            // A transform that flattens everything.
            return vec4(0.0);
        }
        // A quad seen in perspective isn't cut to its clip's bounds as a flat one is (`ruin_vertex`): what's past
        // them, or behind the eye, is skipped here, before any work.
        if f.t.w == PROJECTIVE {
            if clips != NO_CLIPS {
                let cb = ruin_clip(v.head.z).bounds;
                if any(p + 1.0 <= cb.xy) || any(p >= cb.zw) {
                    return vec4(0.0);
                }
            }
            if f.im.x * center.x + f.im.y * center.y + f.im.z <= 0.0 {
                return vec4(0.0);
            }
        }
    }
    // The pixel's center in the item's own coordinates.
    let lc = local(x, center);
    var src = vec4(0.0);
    var cov = 0.0;
    switch kind {
        case FILL: {
            if part != WHOLE && part != BOXES { break; }
            cov = fill_coverage(v.rect, v.radii, v.aux1.x, x, p, lc);
            src = premul(color);
        }
        case LINEAR, RADIAL, CONIC: {
            if part != WHOLE && part != GRADIENTS { break; }
            // A gradient with a ramp, sampled once at the pixel's center (not spaced tiles' nine samples, nor a
            // repeating linear gradient's pixel-wide filter): its t, once. Where every stop it would mix is
            // transparent it draws nothing, with no coverage, tile or clip to work out; most of a field of small
            // tiled dots is.
            let once = (v.aux1.x & GRADIENT_RAMP) != 0u && v.tile_gap.x <= 0.0 && v.tile_gap.y <= 0.0
                && !(kind == LINEAR && (v.aux1.x & REPEATING) != 0u);
            var t = 0.0;
            if once {
                t = wrapped_t(v, kind, tiled(v.aux1, param, v.tile_gap, lc));
                let clear = ruin_stop(v.tail.y + v.tail.w);
                if t < clear.offset || t > bitcast<f32>(clear.color) { return vec4(0.0); }
            }
            cov = fill_coverage(v.rect, v.radii, v.aux1.x, x, p, lc);
            let cut = tile_cut(v.aux1, param, v.rect, x, p) * tile_gaps(bitcast<vec2<f32>>(v.aux1.yz), vec2(bitcast<f32>(v.aux1.w), param), v.tile_gap, v.rect, x, lc);
            if once {
                src = strip_color(v.tail.y, v.tail.w, t) * cut;
            } else {
                src = gradient_filtered(v, kind, param, x, lc) * cut;
            }
        }
        case BORDER: {
            if part != WHOLE && part != BOXES { break; }
            let w = v.aux0;
            let inner = vec4(v.rect.xy + w.wx, max(v.rect.zw - w.yz - w.wx, vec2(0.0)));
            cov = coverage_x(v.rect, v.radii, x, p) - coverage_x(inner, inset_radii(v.radii, w), x, p);
            let r = v.rect;
            let center = lc;
            // The side whose edge is nearest, in that side's widths: corners split on the diagonal. Vectors, not
            // arrays: an array constructor becomes a typedef in HLSL, which Unreal's dead-code remover drops.
            let d = vec4(
                (center.y - r.y) / w.x,
                (r.x + r.z - center.x) / w.y,
                (r.y + r.w - center.y) / w.z,
                (center.x - r.x) / w.w,
            );
            let ws = w;
            var side = 0u;
            for (var i = 1u; i < 4u; i++) {
                if ws[i] > 0.0 && (ws[side] <= 0.0 || d[i] < d[side]) {
                    side = i;
                }
            }
            if ((v.tail.w >> side) & 1u) != 0u {
                let dw = max(ws[side], 1.0);
                let dash = 3.0 * dw;
                let t = select(center.y - r.y, center.x - r.x, side % 2u == 0u);
                let corner = select(ws[0], ws[3], side % 2u == 0u);
                let m = (t - corner) - floor((t - corner) / (2.0 * dash)) * (2.0 * dash);
                if t > corner && m >= dash {
                    cov = 0.0;
                }
            }
            if ((v.tail.w >> (5u + side)) & 1u) != 0u {
                // Along the side from its start, and in from its outer edge.
                var along = center.x - r.x;
                var across = center.y - r.y;
                var len = r.z;
                if side == 1u {
                    along = center.y - r.y;
                    across = r.x + r.z - center.x;
                    len = r.w;
                } else if side == 2u {
                    across = r.y + r.w - center.y;
                } else if side == 3u {
                    along = center.y - r.y;
                    across = center.x - r.x;
                    len = r.w;
                }
                cov = min(cov, dot_coverage(along, across, ws[side], len, pixel_scale(x)));
            }
            // Sides all of one color have it in `color`, so a recolor writes only that.
            src = premul(select(v.aux1[side], v.head.x, (v.tail.w & ONE_COLOR) != 0u));
        }
        case SHADOW: {
            if part != WHOLE && part != BOXES { break; }
            let outside = 1.0 - coverage_x(v.aux0, bitcast<vec4<f32>>(v.aux1), x, p);
            if outside > 0.0 {
                cov = shadow_value(v.rect, v.radii, param, x, p) * outside;
            }
            src = premul(color);
        }
        case INSET: {
            if part != WHOLE && part != BOXES { break; }
            let inside = coverage_x(v.rect, v.radii, x, p);
            if inside > 0.0 {
                // Less than INSET_CLEAR is none (cpu.rs `inset_shadow`), so the hole's middle, its ring's hollow,
                // draws nothing.
                let open = 1.0 - shadow_value(v.aux0, bitcast<vec4<f32>>(v.aux1), param, x, p);
                cov = select(0.0, open, open >= INSET_CLEAR) * inside;
            }
            src = premul(color);
        }
        case GLYPH: {
            if part != WHOLE && part != BOXES { break; }
            if x == 0u {
                let texel = vec2<i32>(v.aux0.xy + (p - v.rect.xy));
                cov = ruin_atlas(texel);
            } else {
                // Through a transform, filtered bilinearly (cpu.rs `bilinear`). A piece of a mask has the sides it
                // shares with the rest of the mask in its param (path.rs `Build::mask_pieces`): past them it shades
                // nothing, its neighbor shading those pixels, and it reads the mask's texels there.
                let u = lc - v.rect.xy - 0.5;
                let i = floor(u);
                let f = u - i;
                let base = v.aux0.xy;
                var lo = vec2(0.0);
                var hi = v.rect.zw;
                var mine = true;
                let open = u32(param);
                if open != 0u {
                    // Left, right, top and bottom, each 1 where it's shared.
                    let near = vec2(f32(open & 1u), f32((open >> 2u) & 1u));
                    let far = vec2(f32((open >> 1u) & 1u), f32((open >> 3u) & 1u));
                    let end = v.rect.xy + v.rect.zw;
                    mine = !((near.x > 0.0 && lc.x < v.rect.x) || (near.y > 0.0 && lc.y < v.rect.y)
                        || (far.x > 0.0 && lc.x >= end.x) || (far.y > 0.0 && lc.y >= end.y));
                    lo = -near;
                    hi = hi + far;
                }
                let top = mix(piece_texel(base, lo, hi, i), piece_texel(base, lo, hi, i + vec2(1.0, 0.0)), f.x);
                let bottom = mix(piece_texel(base, lo, hi, i + vec2(0.0, 1.0)), piece_texel(base, lo, hi, i + 1.0), f.x);
                cov = select(0.0, mix(top, bottom, f.y), mine);
            }
            if v.tail.w != 0u {
                src = path_paint(v, lc);
            } else {
                src = premul(color);
            }
        }
        case FIELD: {
            if part != WHOLE && part != BOXES { break; }
            cov = field_coverage(v, lc, pixel_scale(x));
            src = premul(color);
        }
        case LAYER: {
            if part != WHOLE && part != PICTURES { break; }
            // The layer's top-left corner is at rect.xy on the page, and at radii.xy in its texture, which it may
            // share with others.
            let texel = vec2<i32>(p - v.rect.xy + v.radii.xy);
            cov = param;
            if (v.tail.w & LAYER_PROJECT) != 0u {
                src = projected_layer(center, v.radii.xy, v.tail.y, v.tail.z);
            } else {
                src = ruin_layer(texel, v.tail.z);
            }
            src = toned(v, src);
        }
        case BLUR: {
            if part != WHOLE { break; }
            // The wgpu renderer draws these with `ruin_filter_fragment`, as `ruin_fragment` does. The case stays:
            // without it, this shader compiles to code that's slower for everything else on some GPUs.
            cov = 1.0;
            if (v.tail.w & (BLUR_SHRINK | BLUR_GROW)) != 0u {
                src = blur_resample(v, p, param);
            } else {
                src = gaussian_pass(v, p, param);
            }
        }
        case MASKED: {
            if part != WHOLE && part != PICTURES { break; }
            if (v.tail.w & MASKED_BLEND) != 0u {
                // A layer (its corner at rect.xy on the page, radii.xy in its texture) mixed with the copy of what's
                // under it, over the same page pixels (its corner at radii.zw in its texture).
                let k = p - v.rect.xy;
                let b = encoded(ruin_mask_layer(vec2<i32>(k + v.radii.zw)));
                cov = param;
                var s = encoded(ruin_layer(vec2<i32>(k + v.radii.xy), v.tail.z));
                let mode = v.tail.w >> MASKED_BLEND_SHIFT;
                // A sum is of the layer as faded as it is, not a sum that's faded.
                if mode == 16u {
                    s *= param;
                    cov = 1.0;
                }
                src = ink(blend_mixed(mode, b, s));
            } else {
                // What a mask masks, its layer's top-left corner at rect.xy, shown as much as the mask's layer (at
                // aux0.xy, aux0.zw in size) says: by its alpha, or by its luminance (flag 1), inverted (flag 2).
                // Outside the mask's layer, the mask is empty. As `mask_value` in cpu.rs. In their textures, the
                // layers' corners are at radii.xy and radii.zw.
                let mp = p - v.aux0.xy;
                var m = 0.0;
                if mp.x >= 0.0 && mp.y >= 0.0 && mp.x < v.aux0.z && mp.y < v.aux0.w {
                    let s = encoded(ruin_mask_layer(vec2<i32>(mp + v.radii.zw)));
                    if (v.tail.w & 1u) != 0u {
                        m = 0.2125 * s.r + 0.7154 * s.g + 0.0721 * s.b;
                    } else {
                        m = s.a;
                    }
                    m = clamp(m, 0.0, 1.0);
                }
                if (v.tail.w & 2u) != 0u {
                    m = 1.0 - m;
                }
                cov = param * m;
                src = ruin_layer(vec2<i32>(p - v.rect.xy + v.radii.xy), v.tail.z);
            }
        }
        case IMAGE: {
            if part != WHOLE && part != PICTURES { break; }
            // Times its tint, sRGB with straight alpha in aux1.w's bytes, red lowest (cpu.rs `tint_factors`).
            cov = joined_coverage(v.rect, v.radii, (v.aux1.z / IMAGE_JOIN_TOP) & 15u, x, p, lc);
            // A non-repeating tile ends inside its rounded area. Shared edges are
            // covered only by the area, as for gradients, avoiding double antialiasing.
            if (v.aux1.z & IMAGE_CUT) != 0u {
                let size = vec2(f32(v.aux1.y & 0xffffu), f32(v.aux1.y >> 16u)) / v.aux0.zw;
                let flags = TILED | select(0u, TILE_X, (v.aux1.z & IMAGE_REPEAT_X) != 0u)
                    | select(0u, TILE_Y, (v.aux1.z & IMAGE_REPEAT_Y) != 0u);
                cov *= tile_cut(vec4(flags, bitcast<u32>(v.aux0.x), bitcast<u32>(v.aux0.y), bitcast<u32>(size.x)), size.y, v.rect, x, p);
            }
            let tile_size = vec2(f32(v.aux1.y & 0xffffu), f32(v.aux1.y >> 16u)) / v.aux0.zw;
            cov *= tile_gaps(v.aux0.xy, tile_size, v.tile_gap, v.rect, x, lc);
            var t = vec4<f32>(vec4(v.aux1.w & 0xffu, (v.aux1.w >> 8u) & 0xffu, (v.aux1.w >> 16u) & 0xffu, v.aux1.w >> 24u)) / 255.0;
            if (v.aux1.z & IMAGE_GLYPH) != 0u { t.a = f32(v.head.x >> 24u) / 255.0; }
            if (v.aux1.z & IMAGE_LEVELS) != 0u {
                src = world_glyph(v, lc) * t.a;
            } else {
                src = image_color(v, lc) * vec4(t.rgb * t.a, t.a);
            }
        }
        case HOST: {
            if part != WHOLE && part != BOXES { break; }
            // A canvas the host drew into a texture whose top-left corner is page pixel aux0.xy.
            let texel = vec2<i32>(p - v.aux0.xy);
            cov = coverage(v.rect, v.radii, p);
            src = ruin_layer(texel, v.tail.z);
            if clips != NO_CLIPS && !host_masked(v.radii, v.alpha, v.head.z) { return src; }
        }
        default: {}
    }
    // What's read of a layer, or a canvas, is as the target holds it already.
    if ruin_linear_blend() && kind != LAYER && kind != BLUR && kind != MASKED && kind != HOST {
        src = ink(src);
    }
    cov = max(cov, 0.0);
    if clips != NO_CLIPS {
        cov *= clip_coverage(v.head.z, p, clips == PATH_CLIPS);
    }
    return src * cov;
}
