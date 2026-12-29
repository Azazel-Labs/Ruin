// 3D views: solids kept on the GPU as instances of shared unit meshes, and flat shapes as chunks of vertices,
// drawn through the camera in the uniforms with depth. See render/view3d.rs; the CPU's port is paint/view3d/raster.rs.

struct Camera {
    // The eye, and the near plane's depth.
    eye: vec4f,
    // The camera's axes in the scene; with them image pixels a unit at depth 1, the view's height in image
    // pixels, and image pixels a CSS pixel.
    right: vec4f,
    up: vec4f,
    forward: vec4f,
    // Where the camera's axis meets the image, and the image's size, in its pixels.
    image: vec4f,
    // Where what's drawn is placed (a model's shapes; everything else is where it was recorded): stretched and turned
    // by `across`, `rise` and `deep` (a matrix's rows, the most it stretches in the first's w), then moved by `at` and
    // faded to its w. Normals are turned by `turn`, a unit quaternion. `rise`'s w is how deep past its near plane an
    // orthographic camera sees, and 0 for a perspective one.
    at: vec4f,
    across: vec4f,
    rise: vec4f,
    deep: vec4f,
    turn: vec4f,
}

@group(0) @binding(0) var<uniform> cam: Camera;

// Where solids end, an image pixel a texel: the nearest of closed ones' far sides and of all of what isn't closed, drawn
// with one sample a pixel before the view is, and 0 where there's none. Only fs_hidden reads it.
@group(2) @binding(0) var far_sides: texture_depth_2d;

const AMBIENT: f32 = 0.3;
const SHINE: f32 = 0.5;
const SHININESS: f32 = 32.0;

struct Lit {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) world: vec3f,
    @location(2) color: vec4f,
    // The way to the light, and in w 1 for a matte surface, with no highlight.
    @location(3) light: vec4f,
}

// A model's point `p` in the scene.
fn put(p: vec3f) -> vec3f {
    return cam.at.xyz + way(p);
}

// Where a model's direction `v` points in the scene, as long as it's stretched.
fn way(v: vec3f) -> vec3f {
    return vec3f(dot(cam.across.xyz, v), dot(cam.rise.xyz, v), dot(cam.deep.xyz, v));
}

// Direction `v` turned by unit quaternion `q`.
fn spun(q: vec4f, v: vec3f) -> vec3f {
    return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// A model's unit normal turned as it is: what lights it.
fn spin(n: vec3f) -> vec3f {
    return spun(cam.turn, n);
}

// Which way a face whose normal is `n` in the model faces, stretched and turned: longer or shorter than `n`.
fn facing(n: vec3f) -> vec3f {
    let a = cam.across.xyz;
    let b = cam.rise.xyz;
    let c = cam.deep.xyz;
    return vec3f(dot(cross(b, c), n), dot(cross(c, a), n), dot(cross(a, b), n));
}

// Scene point `p` in the camera's coordinates: x right, y up, z its depth ahead.
fn to_view(p: vec3f) -> vec3f {
    let d = p - cam.eye.xyz;
    return vec3f(dot(d, cam.right.xyz), dot(d, cam.up.xyz), dot(d, cam.forward.xyz));
}

// Whether the camera is orthographic.
fn even() -> bool {
    return cam.rise.w > 0.0;
}

// What a point at depth `z` is divided by to fall on the image: its depth, or nothing in an orthographic view.
fn divisor(z: f32) -> f32 {
    return select(z, 1.0, even());
}

// The way from scene point `p` to the eye, or in an orthographic view to where it's seen from. Not a unit long.
fn toward_eye(p: vec3f) -> vec3f {
    return select(cam.eye.xyz - p, -cam.forward.xyz, even());
}

// Clip space's z for a point at depth `z`, divided by its `divisor`: reversed, 1 at the near plane, and in an
// orthographic view 0 as deep as it sees.
fn clip_depth(z: f32) -> f32 {
    if even() {
        return 1.0 - (z - cam.eye.w) / cam.rise.w;
    }
    return cam.eye.w;
}

// The same a hair nearer, so that what lies on a surface isn't hidden by it.
fn clip_nearer(z: f32) -> f32 {
    if even() {
        return clip_depth(z) + EVEN_BIAS;
    }
    return cam.eye.w * (1.0 + DEPTH_BIAS);
}

// A point in the camera's coordinates in clip space: x and y on the image, depth reversed (1 at the near plane).
fn to_clip(q: vec3f) -> vec4f {
    let size = cam.image.zw;
    let c = cam.image.xy;
    let f = cam.right.w;
    let d = divisor(q.z);
    return vec4f(
        (2.0 * c.x / size.x - 1.0) * d + 2.0 * f / size.x * q.x,
        (1.0 - 2.0 * c.y / size.y) * d + 2.0 * f / size.y * q.y,
        clip_depth(q.z),
        d,
    );
}

// A length given as a value and a unit (0 scene units, 1 CSS pixels, 2 a share of the view's height) in scene
// units at depth `z`.
fn units(value: f32, unit: f32, z: f32) -> f32 {
    let per_unit = cam.right.w / divisor(max(z, cam.eye.w));
    if unit == 1.0 {
        return value * cam.forward.w / per_unit;
    }
    if unit == 2.0 {
        return value * cam.up.w / per_unit;
    }
    return value;
}

// Nothing drawn: every vertex of an instance in the same place, outside the clip volume.
fn nothing() -> Lit {
    var out: Lit;
    out.position = vec4f(0.0, 0.0, -1.0, 1.0);
    out.normal = vec3f(0.0, 0.0, 1.0);
    out.world = vec3f(0.0);
    out.color = vec4f(0.0);
    out.light = vec4f(0.0, 1.0, 0.0, 0.0);
    return out;
}

// A sphere or capsule: the unit capsule's vertex (its direction from its end, and which end) placed on the
// instance's ends, its axis along them, or for a sphere toward the eye. Drawn whole or not at all: none of it
// may be behind the near plane.
@vertex
fn vs_round(
    @location(0) v: vec4f,
    @location(1) a_r: vec4f,
    @location(2) b_unit: vec4f,
    @location(3) color: vec4f,
    @location(4) light: vec4f,
) -> Lit {
    let a = put(a_r.xyz);
    let b = put(b_unit.xyz);
    // One whose radius is in scene units is stretched with its model.
    let world = b_unit.w == 0.0;
    let grown = select(1.0, cam.across.w, world);
    let za = to_view(a).z;
    let zb = to_view(b).z;
    let r = units(a_r.w, b_unit.w, (za + zb) * 0.5);
    if !(r > 0.0) || min(za, zb) - r * grown < cam.eye.w {
        return nothing();
    }
    let ab = select(b - a, b_unit.xyz - a_r.xyz, world);
    let eye = toward_eye(a);
    var z = normalize(select(eye, spun(vec4f(-cam.turn.xyz, cam.turn.w), eye), world));
    if dot(ab, ab) > 0.0 {
        z = normalize(ab);
    }
    var x = cross(z, vec3f(0.0, 1.0, 0.0));
    if dot(x, x) < 1e-12 {
        x = cross(z, vec3f(1.0, 0.0, 0.0));
    }
    x = normalize(x);
    let y = cross(z, x);
    let n = x * v.x + y * v.y + z * v.z;
    let p = select(a, b, v.w > 0.5) + select(n * r, way(n * r), world);
    var out: Lit;
    out.position = to_clip(to_view(p));
    out.normal = select(n, spin(n), world);
    out.world = p;
    out.color = vec4f(color.rgb, color.a * cam.at.w);
    out.light = light;
    return out;
}

// A block: the unit cube's corner on the instance's axes, its top narrowed by the taper, and its face's normal
// through the axes' inverse (a side across leaning in by half the taper). Drawn whole or not at all, but for the faces
// turned away, or with `far` for those that aren't.
fn block(
    corner: vec3f,
    face: vec3f,
    center_taper: vec4f,
    across: vec4f,
    up: vec4f,
    deep: vec4f,
    color: vec4f,
    light: vec4f,
    far: bool,
) -> Lit {
    let c = center_taper.xyz;
    let taper = center_taper.w;
    let u = across.xyz;
    let v = up.xyz;
    let w = deep.xyz;
    if dot(u, u) == 0.0 || dot(v, v) == 0.0 || dot(w, w) == 0.0 {
        return nothing();
    }
    // Any corner behind the near plane leaves it out.
    for (var k = 0u; k < 8u; k++) {
        let sx = select(-1.0, 1.0, (k & 1u) != 0u);
        let sy = select(-1.0, 1.0, (k & 2u) != 0u);
        let sz = select(-1.0, 1.0, (k & 4u) != 0u);
        let x = select(sx, sx * (1.0 - taper), sy > 0.0);
        if to_view(put(c + u * x + v * sy + w * sz)).z < cam.eye.w {
            return nothing();
        }
    }
    let x = select(corner.x, corner.x * (1.0 - taper), corner.y > 0.0);
    let p = put(c + u * x + v * corner.y + w * corner.z);
    let ny = select(face.y, taper * 0.5, face.x != 0.0);
    var n = normalize(u / dot(u, u) * face.x + v / dot(v, v) * ny + w / dot(w, w) * face.z);
    // Axes that turn the block inside out turn its normals in.
    let side = u * select(0.0, corner.x, face.x != 0.0) + v * select(0.0, corner.y, face.y != 0.0 && face.x == 0.0)
        + w * select(0.0, corner.z, face.z != 0.0);
    if dot(n, side) < 0.0 {
        n = -n;
    }
    // A face turned away from the eye would show through a faded model's others. Judged at its middle, so that its four
    // corners agree.
    let middle = put(c + u * (face.x * (1.0 - taper * 0.5)) + v * face.y + w * face.z);
    if (dot(facing(n), toward_eye(middle)) <= 0.0) != far {
        return nothing();
    }
    var out: Lit;
    out.position = to_clip(to_view(p));
    out.normal = spin(n);
    out.world = p;
    out.color = vec4f(color.rgb, color.a * cam.at.w);
    out.light = light;
    return out;
}

@vertex
fn vs_block(
    @location(0) corner: vec3f,
    @location(1) face: vec3f,
    @location(2) center_taper: vec4f,
    @location(3) across: vec4f,
    @location(4) up: vec4f,
    @location(5) deep: vec4f,
    @location(6) color: vec4f,
    @location(7) light: vec4f,
) -> Lit {
    return block(corner, face, center_taper, across, up, deep, color, light, false);
}

// A mesh's vertex: its normal and its light's direction are zero where it isn't lit, its normal's w is 1 where the mesh has
// an inside, and its light's 1 where it's matte.
@vertex
fn vs_mesh(
    @location(0) at: vec3f,
    @location(1) color: vec4f,
    @location(2) normal: vec4f,
    @location(3) light: vec4f,
) -> Lit {
    let p = put(at);
    var out: Lit;
    out.position = to_clip(to_view(p));
    out.normal = spin(normal.xyz);
    out.world = p;
    out.color = vec4f(color.rgb, color.a * cam.at.w);
    out.light = light;
    return out;
}

// Lit as both renderers light: ambient, Lambert and a Blinn highlight, on the color's sRGB values; premultiplied.
// It has one return, at the end: WARP 1.0.21 to 1.0.23 drops the device where a shader FXC compiled returns inside an `if`
// and depth is tested.
fn lit(in: Lit) -> vec4f {
    var rgb = in.color.rgb;
    if dot(in.light.xyz, in.light.xyz) >= 0.01 {
        let n = normalize(in.normal);
        let l = normalize(in.light.xyz);
        let v = normalize(toward_eye(in.world));
        let diffuse = max(dot(n, l), 0.0);
        let h = l + v;
        var spec = 0.0;
        if diffuse > 0.0 && dot(h, h) > 0.0 {
            spec = SHINE * (1.0 - in.light.w) * pow(max(dot(n, normalize(h)), 0.0), SHININESS);
        }
        let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
        rgb = clamp(in.color.rgb * k + spec, vec3f(0.0), vec3f(1.0));
    }
    return vec4f(rgb * in.color.a, in.color.a);
}

@fragment
fn fs_lit(in: Lit) -> @location(0) vec4f {
    return lit(in);
}

// Flat shapes (paint/view3d/flat.rs): fills, lines, arrow heads, text and translucent solids, each vertex a point
// of its shape's frame, `A + s (U c.x + V c.y + N c.z)`, placed through the camera here. Drawn over the solids in
// recorded order, tested against their depth (a hair nearer than they are) and not writing it, blended over; a
// second draw (`vs_hidden`) fades lines where solids hide them, its depth test reversed. Those are dashed where they're
// behind a solid and unbroken inside one, which `fs_hidden` tells apart: `fs_flat` dashes them in both.

const FILL: u32 = 0u;
const LINE: u32 = 1u;
const OUTLINE: u32 = 2u;
const HEAD: u32 = 3u;
const LIT: u32 = 4u;
const FACING: u32 = 16u;
const CAP_SHIFT: u32 = 5u;
const BEVEL: u32 = 256u;
const DASHED: u32 = 512u;
const CLOSED: u32 = 1024u;
const CULL_BACK: u32 = 2048u;
const EDGE: u32 = 4096u;
const SECOND: u32 = 8192u;
const JOIN_FIRST: u32 = 16384u;
const JOIN_SECOND: u32 = 32768u;
const MATTE: u32 = 65536u;
const DEPTH_BIAS: f32 = 5e-4;
// The same in an orthographic view, as a share of how deep it sees (paint/view3d/render3d.rs).
const EVEN_BIAS: f32 = 5e-7;
// The dashes and gaps, in CSS pixels, of a line that's behind a solid.
const BEHIND_ON: f32 = 6.0;
const BEHIND_OFF: f32 = 5.0;
// How much longer than a line's half width a miter may reach.
const MITER_LIMIT: f32 = 4.0;

struct Flat {
    @builtin(position) position: vec4f,
    // Straight alpha.
    @location(0) color: vec4f,
    @location(1) normal: vec3f,
    @location(2) world: vec3f,
    @location(3) light: vec3f,
    // A line's: how far along its segment from its first end, the segment's length and the half width, in image
    // pixels, and the side (-1 to 1).
    @location(4) @interpolate(linear) seg: vec4f,
    // A line's: how far along it, the dash and the period, in scene units, and 1 where it's dashed. One that isn't has
    // the dashes it's drawn with behind what hides it.
    @location(5) dash: vec4f,
    @location(6) @interpolate(flat) flags: u32,
}

struct FlatIn {
    @location(0) a_s: vec4f,
    @location(1) u_unit: vec4f,
    @location(2) v_width: vec4f,
    @location(3) c_unit: vec4f,
    @location(4) other_at: vec4f,
    @location(5) beyond_total: vec4f,
    @location(6) dash_side_hidden: vec4f,
    @location(7) mid: vec4f,
    @location(8) second_normal: vec4f,
    @location(9) words: vec4u,
}

fn no_flat() -> Flat {
    var out: Flat;
    out.position = vec4f(0.0, 0.0, -1.0, 1.0);
    out.color = vec4f(0.0);
    out.normal = vec3f(0.0, 0.0, 1.0);
    out.world = vec3f(0.0);
    out.light = vec3f(0.0, 1.0, 0.0);
    out.seg = vec4f(0.0);
    out.dash = vec4f(0.0);
    out.flags = 0u;
    return out;
}

// A point in the camera's coordinates on the image, in its pixels (y down).
fn to_image(q: vec3f) -> vec2f {
    let f = cam.right.w;
    let d = divisor(q.z);
    return vec2f(cam.image.x + f * q.x / d, cam.image.y - f * q.y / d);
}

// Image pixel `p` at depth `z` in clip space, its depth tested as `depth`'s, a hair nearer.
fn image_clip(p: vec2f, z: f32, depth: f32) -> vec4f {
    let size = cam.image.zw;
    let d = divisor(z);
    var nearer = clip_nearer(depth);
    if even() {
        // What's drawn on the image is cut at the near plane already, where that hair would take it past it.
        nearer = min(nearer, 1.0);
    }
    return vec4f((2.0 * p.x / size.x - 1.0) * d, (1.0 - 2.0 * p.y / size.y) * d, nearer * d / divisor(depth), d);
}

// A length given as a value and a unit in image pixels at depth `z`.
fn pixels(value: f32, unit: f32, z: f32) -> f32 {
    if unit == 1.0 {
        return value * cam.forward.w;
    }
    if unit == 2.0 {
        return value * cam.up.w;
    }
    return value * cam.right.w / divisor(max(z, cam.eye.w));
}

fn place(a: vec3f, s: f32, u: vec3f, v: vec3f, c: vec3f) -> vec3f {
    return a + s * (u * c.x + v * c.y + cross(u, v) * c.z);
}

// How a flat shape's points are placed: its frame, and whether it's stretched and turned with its model.
struct Placing {
    a: vec3f,
    s: f32,
    u: vec3f,
    v: vec3f,
    local: bool,
}

fn placed(f: Placing, c: vec3f) -> vec3f {
    let p = place(f.a, f.s, f.u, f.v, c);
    if f.local {
        return put(p);
    }
    return p;
}

fn left(d: vec2f) -> vec2f {
    return vec2f(-d.y, d.x);
}

@vertex
fn vs_flat(in: FlatIn) -> Flat {
    return flat(in, false);
}

@vertex
fn vs_hidden(in: FlatIn) -> Flat {
    return flat(in, true);
}

fn flat(in: FlatIn, hidden: bool) -> Flat {
    let flags = in.words.x;
    let mode = flags & 15u;
    var color = unpack4x8unorm(in.words.y);
    if hidden {
        // Only lines, where solids hide them, faded by their share.
        if in.dash_side_hidden.w <= 0.0 {
            return no_flat();
        }
        color.a *= in.dash_side_hidden.w;
    }
    color.a *= cam.at.w;
    // A shape whose lengths are its scene's own is stretched and turned with its model, point by point; one facing the
    // camera or measured in pixels keeps its size round where it's put.
    let world = in.u_unit.w == 0.0;
    var shape: Placing;
    shape.local = world && (flags & FACING) == 0u && mode != OUTLINE && mode != HEAD;
    var a = put(in.a_s.xyz);
    var u = in.u_unit.xyz;
    var v = in.v_width.xyz;
    if (flags & FACING) != 0u {
        u = cam.right.xyz;
        v = cam.up.xyz;
    } else if !shape.local && mode != HEAD {
        u = spin(u);
        v = spin(v);
    }
    var s = units(in.a_s.w, in.u_unit.w, to_view(a).z);
    if mode == OUTLINE && world {
        s *= cam.across.w;
    }
    if shape.local {
        shape.a = in.a_s.xyz;
    } else {
        shape.a = a;
    }
    shape.s = s;
    shape.u = u;
    shape.v = v;
    let zm = to_view(put(in.mid.xyz)).z;
    let c = in.c_unit.xyz;
    let near = cam.eye.w;
    // Faded behind solids, and so dashed there. One that shows whole there is drawn as it is in sight.
    let dashed = (flags & DASHED) != 0u || (hidden && in.dash_side_hidden.w < 1.0);
    var out = no_flat();
    out.flags = flags;
    out.color = color;
    if mode == FILL || mode == LIT {
        let p = placed(shape, c);
        let q = to_view(p);
        // Clipped at the near plane where it reaches behind it.
        out.position = vec4f(to_clip(q).xy, clip_nearer(q.z), divisor(q.z));
        out.world = p;
        if mode == LIT {
            let n = normalize(u * in.other_at.x + v * in.other_at.y + cross(u, v) * in.other_at.z);
            out.normal = select(n, spin(n), shape.local);
            out.light = in.beyond_total.xyz;
        }
        return out;
    }
    if mode == HEAD {
        // A is the tip, U the tail, s the head's length.
        let qt = to_view(a);
        if qt.z < near {
            return no_flat();
        }
        var qb = to_view(a + (put(u) - a) * 1e-3);
        if qb.z < near {
            qb = qt;
        }
        let tip = to_image(qt);
        let d = tip - to_image(qb);
        let l = length(d);
        let h = pixels(in.a_s.w, in.u_unit.w, zm);
        if !(l > 0.0) || !(h > 0.0) {
            return no_flat();
        }
        let way = d / l;
        let p = tip - way * h * c.x + left(way) * h * c.y;
        out.position = image_clip(p, qt.z, qt.z);
        return out;
    }
    // A line: this end, the other and the point beyond this one.
    var depth_at = 0.0;
    if mode == OUTLINE {
        // The circle where the cone from the eye touches the sphere round A, s its radius: with no perspective, the one
        // round its middle.
        let to_eye = toward_eye(a);
        let d2 = dot(to_eye, to_eye);
        let d = sqrt(d2);
        let axis = to_eye / d;
        depth_at = to_view(a).z - s;
        if !even() {
            if !(d2 > s * s) {
                return no_flat();
            }
            a = a + to_eye * (s * s / d2);
            s = s * sqrt(d2 - s * s) / d;
        }
        var x = cam.right.xyz - axis * dot(cam.right.xyz, axis);
        if dot(x, x) < 1e-12 {
            x = cam.up.xyz - axis * dot(cam.up.xyz, axis);
        }
        u = normalize(x);
        v = cross(axis, u);
        shape.a = a;
        shape.s = s;
        shape.u = u;
        shape.v = v;
    }
    let p = placed(shape, c);
    let o = placed(shape, in.other_at.xyz);
    if (flags & EDGE) != 0u {
        // A block's edge: drawn where a face beside it faces the eye.
        let m = toward_eye((p + o) * 0.5);
        let n1 = facing(in.beyond_total.xyz);
        let n2 = facing(in.second_normal.xyz);
        let seen = (dot(n1, n1) > 0.0 && dot(n1, m) > 0.0) || (dot(n2, n2) > 0.0 && dot(n2, m) > 0.0);
        if !seen {
            return no_flat();
        }
    }
    var qp = to_view(p);
    var qo = to_view(o);
    let lim = near * 1.0001;
    if qp.z < lim && qo.z < lim {
        return no_flat();
    }
    let second = (flags & SECOND) != 0u;
    var joined = (flags & select(JOIN_FIRST, JOIN_SECOND, second)) != 0u;
    var along = in.other_at.w;
    var cut = false;
    if qp.z < lim {
        let t = (lim - qp.z) / (qo.z - qp.z);
        qp = mix(qp, qo, t);
        // How far along the other end is, in coefficients.
        let to_other = length(in.other_at.xyz - c) * select(1.0, -1.0, second);
        along = along + t * to_other;
        cut = true;
        joined = false;
    } else if qo.z < lim {
        qo = mix(qo, qp, (lim - qo.z) / (qp.z - qo.z));
    }
    let sp = to_image(qp);
    let so = to_image(qo);
    // No thinner than its least width.
    let hw = max(pixels(in.v_width.w, in.c_unit.w, zm), bitcast<f32>(in.words.w) * cam.forward.w) * 0.5;
    if !(hw > 0.0) {
        return no_flat();
    }
    var dir = so - sp;
    let len = length(dir);
    if len > 1e-6 {
        dir = dir / len;
    } else {
        dir = vec2f(1.0, 0.0);
    }
    // The way from the segment's first end to its second, and its left.
    let way = select(dir, -dir, second);
    let side = in.dash_side_hidden.z;
    let n = left(way);
    var offset = n * side * hw;
    var ext = 0.0;
    let cap = (flags >> CAP_SHIFT) & 3u;
    if joined {
        let qb = to_view(placed(shape, in.beyond_total.xyz));
        if qb.z >= lim {
            let sb = to_image(qb);
            // The neighbor's way, from first end to second as this one's.
            let nb = select(sb - sp, sp - sb, !second);
            let lb = length(nb);
            if lb > 1e-6 && (flags & BEVEL) == 0u {
                let m = normalize(n + left(nb / lb));
                let k = dot(m, n);
                if k > 1.0 / MITER_LIMIT {
                    offset = m * side * hw / k;
                } else {
                    ext = hw;
                }
            } else {
                ext = hw;
            }
        } else {
            ext = hw;
        }
    } else if cap != 0u && !cut {
        ext = hw;
    }
    let corner = sp + offset - dir * ext;
    // Along the segment from its first end, in image pixels.
    let first = select(sp, so, second);
    out.seg = vec4f(dot(corner - first, way), len, hw, side);
    out.position = image_clip(corner, qp.z, select(qp.z, depth_at, mode == OUTLINE && depth_at > near));
    var on = units(BEHIND_ON, 1.0, zm);
    var off = units(BEHIND_OFF, 1.0, zm);
    if (flags & DASHED) != 0u {
        on = units(in.dash_side_hidden.x, f32(in.words.z & 3u), zm);
        off = units(in.dash_side_hidden.y, f32((in.words.z >> 2u) & 3u), zm);
    }
    var period = on + off;
    if (flags & CLOSED) != 0u && period > 0.0 {
        let total = in.beyond_total.w * s;
        let fit = total / max(round(total / period), 1.0) / period;
        on *= fit;
        period *= fit;
    }
    // Past the end by the cap or join, in scene units at this end's depth.
    let back = ext / (cam.right.w / divisor(max(qp.z, near)));
    out.dash = vec4f(along * s + select(-back, back, second), on, period, select(0.0, 1.0, dashed));
    return out;
}

// Whether `in` is between two dashes of a line, were it dashed.
fn in_gap(in: Flat) -> bool {
    return in.dash.z > 0.0 && in.dash.x - floor(in.dash.x / in.dash.z) * in.dash.z > in.dash.y;
}

// A flat shape's color where `in` is, premultiplied, or nothing past a round end or between two dashes.
fn inked(in: Flat) -> vec4f {
    let mode = in.flags & 15u;
    var color = in.color;
    if mode == LIT {
        let n = normalize(in.normal);
        if (in.flags & CULL_BACK) != 0u && dot(n, toward_eye(in.world)) < 0.0 {
            discard;
        }
        let l = in.light;
        let v = normalize(toward_eye(in.world));
        let diffuse = max(dot(n, l), 0.0);
        let h = l + v;
        var spec = 0.0;
        if (in.flags & MATTE) == 0u && diffuse > 0.0 && dot(h, h) > 0.0 {
            spec = SHINE * pow(max(dot(n, normalize(h)), 0.0), SHININESS);
        }
        let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
        color = vec4f(clamp(color.rgb * k + spec, vec3f(0.0), vec3f(1.0)), color.a);
    }
    if mode == LINE || mode == OUTLINE {
        let cap = (in.flags >> CAP_SHIFT) & 3u;
        if cap == 1u {
            let t = in.seg.x;
            let across = in.seg.w * in.seg.z;
            let hw2 = in.seg.z * in.seg.z;
            if (in.flags & JOIN_FIRST) == 0u && t < 0.0 && t * t + across * across > hw2 {
                discard;
            }
            let past = t - in.seg.y;
            if (in.flags & JOIN_SECOND) == 0u && past > 0.0 && past * past + across * across > hw2 {
                discard;
            }
        }
        if in.dash.w > 0.5 && in_gap(in) {
            discard;
        }
    }
    return vec4f(color.rgb * color.a, color.a);
}

@fragment
fn fs_flat(in: Flat) -> @location(0) vec4f {
    return inked(in);
}

// Where solids end, drawn for fs_hidden: blocks' faces that are turned away, vs_round's with its front ones culled, and of
// meshes these.

// The faces of a block that are turned away, for where solids end.
@vertex
fn vs_block_far(
    @location(0) corner: vec3f,
    @location(1) face: vec3f,
    @location(2) center_taper: vec4f,
    @location(3) across: vec4f,
    @location(4) up: vec4f,
    @location(5) deep: vec4f,
    @location(6) color: vec4f,
    @location(7) light: vec4f,
) -> Lit {
    return block(corner, face, center_taper, across, up, deep, color, light, true);
}

// A mesh's vertex for where solids end.
struct End {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) closed: f32,
}

@vertex
fn vs_mesh_far(@location(0) at: vec3f, @location(2) normal: vec4f) -> End {
    var out: End;
    out.position = to_clip(to_view(put(at)));
    out.closed = normal.w;
    return out;
}

// All of a mesh, but the near side of one that has an inside.
@fragment
fn fs_mesh_far(in: End, @builtin(front_facing) near: bool) {
    if near && in.closed > 0.5 {
        discard;
    }
    return;
}

// Lines where solids hide them, for the pipeline that tells what's inside one from what's behind it: nearer than all the
// solids there end, it's inside, and unbroken.
@fragment
fn fs_hidden(in: Flat) -> @location(0) vec4f {
    return inked(whole_inside(in));
}

// `in`, a line that a solid hides, no longer dashed for that where it's inside one.
fn whole_inside(in: Flat) -> Flat {
    var out = in;
    let end = textureLoad(far_sides, vec2i(in.position.xy), 0);
    if (in.flags & DASHED) == 0u && end > 0.0 && in.position.z > end {
        out.dash.w = 0.0;
    }
    return out;
}
