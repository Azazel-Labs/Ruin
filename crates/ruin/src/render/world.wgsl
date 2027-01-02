
// A page as a panel in a 3D scene, drawn straight into the scene's frame with no texture of the page between (docs/world.md).
//
// The math in paint.wgsl asks, for each pixel, where that pixel is on a box: `ruin_xform` gives it the inverse of the box's
// transform, and for one in perspective the inverse is a 3 by 3 map that it takes a pixel's own derivative of. So the camera
// goes in here: a pixel in the world gets the page's own transform and the panel's place in the view as one map. Nothing on
// the CPU changes when the camera moves, and nothing is uploaded.
//
// A curved panel isn't flat, so no one map is right for all of it. But each pixel asks for its own, and gets the one of the
// plane that touches the panel where the pixel sees it.
//
// A panel bends side to side (about y), top to bottom (about x) or both ways, as a dome. One about x is one about y in a panel
// space whose x and y have changed places, which is how `WorldView::record` gives it: only the page's own points are turned here.
//
// Panel space is the page's pixels from its middle: x right, y down, z out of the page toward whoever reads it.
//
// It follows paint.wgsl and paths.wgsl, and reads through three accessors more: `ruin_world` (the uniform),
// `ruin_xform_record` and `ruin_clip_record` (the records as they are, which `ruin_xform` and `ruin_clip` answer from here),
// and `ruin_world_depths` (the scene's depth).

struct World {
    // The rows of the matrix from panel space to clip space, for x, y and w.
    clip_x: vec4<f32>,
    clip_y: vec4<f32>,
    clip_w: vec4<f32>,
    // The camera in panel space; w is the radius of the page's bend in page pixels, 0 for a flat one and less than 0 for one
    // that bulges toward its reader.
    eye: vec4<f32>,
    // The way pixel (0, 0) of the view looks, as far as one unit of view depth goes; w is how far off the
    // page the eye of its own projections is, in its pixels: `WORLD_PERSPECTIVE`.
    ray: vec4<f32>,
    // What a pixel to the right adds to it; w is how near the camera's plane a corner may be, in units of view depth.
    ray_x: vec4<f32>,
    // And one down; w is CSS pixels to a page pixel.
    ray_y: vec4<f32>,
    // The page's size, and the view's, in pixels of each.
    page: vec4<f32>,
    // The view's corner in the target, and how far away a depth d of the scene's is, for `ruin_world_depths` to answer with:
    // 1 / (d z + w).
    view: vec4<f32>,
    // From the view's pixels to the scene depth's: scale and offset.
    depth_map: vec4<f32>,
    // Brightness, opacity, how much of hidden text shows, and the view depth a panel fades over before what's behind it.
    glow: vec4<f32>,
    // Scan lines, a flicker's light now, time, and how much of the page shows from behind, where it's mirrored.
    wear: vec4<f32>,
    // The pointer's place on the page and how wide the ring around it is, in the page's pixels: 0 for no pointer. w is which way
    // the page bends: `WORLD_ABOUT_X`, `WORLD_DOME`, or 0 for about y and for a flat one.
    mark: vec4<f32>,
    // Its color, premultiplied, in linear light.
    mark_color: vec4<f32>,
}

// Stands for the page itself where the math has 0 for "no transform", which would mean a pixel of the page is one of the
// view.
const WORLD_PAGE: u32 = 0xffffffffu;

// `World`'s mark.w.
const WORLD_ABOUT_X: f32 = 1.0;
const WORLD_DOME: f32 = 2.0;

// Whether the records are asked for by a pixel of the world, which sees them through its camera. The vertex stage reads them
// as they are: it places a page's boxes on the page first.
var<private> world_pixel: bool = false;

// The sight at the last height asked for; the transform of the item that's being drawn; how far away the pixel sees what's drawn
// through the one worked out last; and the transform of the clip read last. The paint shader's math asks for one of the two in
// a hundred places, and Direct3D's old compiler copies what it calls into each: so `ruin_xform` works nothing out.
var<private> world_sight_z: f32 = 1e30;
var<private> world_sight_now: WorldSight;
var<private> world_xform_at: u32 = 0u;
var<private> world_xform_now: Xform;
var<private> world_xform_depth: f32 = 0.0;
var<private> world_clip_at: u32 = 0u;
var<private> world_clip_now: Xform;
// The item's that's being drawn.
var<private> world_item: WorldSight;
var<private> world_item_depth: f32 = 0.0;

// What a pixel looks along, from the page's own corner and in its pixels, z out of it: eye + (x . c, y . c, z . c) t, with
// c = (pixel, 1) and t the view depth. Of a curved panel, as the plane that touches it where the pixel sees it has it.
struct WorldSight {
    eye: vec3<f32>,
    x: vec3<f32>,
    y: vec3<f32>,
    z: vec3<f32>,
    // How much of the page this side of it shows: 1 for its front.
    shown: f32,
}

// Record i whole: one that only moves from its parent's is resolved, as `xform` does.
fn world_record(i: u32) -> Xform {
    if i == WORLD_PAGE {
        return Xform(vec4(1.0, 0.0, 0.0, 1.0), vec4(0.0, 0.0, 1.0, 0.0), vec4(1.0, 0.0, 0.0, 1.0), vec4(0.0));
    }
    let f = ruin_xform_record(i);
    if f.it.w == 0.0 {
        return f;
    }
    let p = ruin_xform_record(bitcast<u32>(f.it.z));
    let d = f.t.xy;
    let t = vec2(p.m.x * d.x + p.m.z * d.y + p.t.x, p.m.y * d.x + p.m.w * d.y + p.t.y);
    return Xform(p.m, vec4(t, p.t.zw), p.im, vec4(p.it.xy - d, 0.0, 0.0));
}

// Where point `p` of the page, as record f (one seen in perspective) has it alone, stands: a depth divides the page's points
// by 1 - z / perspective, and the record knows by how much.
fn world_lifted(f: Xform, p: vec2<f32>) -> vec3<f32> {
    let w = f.im.w / (f.im.x * p.x + f.im.y * p.y + f.im.z);
    return vec3(p * w, (1.0 - w) * ruin_world().ray.w);
}

// Where a point of the page, z out of it, is in clip space: x, y and w, with half of w for z, as the pixel compares its own
// depth.
fn world_place(page: vec2<f32>, z: f32) -> vec4<f32> {
    let world = ruin_world();
    var at = page - world.page.xy * 0.5;
    let r = world.eye.w;
    var p = vec4(at, z, 1.0);
    if world.mark.w == WORLD_DOME {
        let far = length(at);
        let angle = far / r;
        p = vec4(at * ((r - z) * sin(angle) / max(far, 1e-6)), r - (r - z) * cos(angle), 1.0);
    } else if r != 0.0 {
        if world.mark.w == WORLD_ABOUT_X {
            at = at.yx;
        }
        let angle = at.x / r;
        p = vec4((r - z) * sin(angle), at.y, r - (r - z) * cos(angle), 1.0);
    }
    let w = dot(world.clip_w, p);
    return vec4(dot(world.clip_x, p), dot(world.clip_y, p), 0.5 * w, w);
}

// The pixel of the view a point of clip space is at.
fn world_view_pixel(clip: vec4<f32>) -> vec2<f32> {
    return (clip.xy / clip.w * vec2(0.5, -0.5) + 0.5) * ruin_world().page.zw;
}

// A box to place in the world: its transform's record, with its forward map when it's seen in perspective.
struct WorldBox {
    f: Xform,
    rows: Rows,
}

fn world_box(x: u32) -> WorldBox {
    var o: WorldBox;
    o.f = world_record(x);
    if o.f.t.w == PROJECTIVE {
        o.rows = forward(o.f);
    }
    return o;
}

// Where point p of box o's own coordinates is.
fn world_box_place(o: WorldBox, p: vec2<f32>) -> vec4<f32> {
    if o.f.t.w != PROJECTIVE {
        return world_place(to_device(o.f, p), 0.0);
    }
    let l = vec3(p, 1.0);
    let at = world_lifted(o.f, vec2(dot(o.rows.r0, l), dot(o.rows.r1, l)) / dot(o.rows.r2, l));
    return world_place(at.xy, at.z);
}

// The page's pixels that box b of transform x reaches or stands in front of: `device_bounds`, in perspective too. All of them
// for a box that's partly behind the page's own eye.
fn world_page_bounds(x: u32, b: vec4<f32>) -> vec4<f32> {
    var f = world_record(WORLD_PAGE);
    if x != 0u {
        f = world_record(x);
    }
    if f.t.w != PROJECTIVE {
        return device_bounds(x, b);
    }
    let rows = forward(f);
    var lo = vec2(1e9);
    var hi = vec2(-1e9);
    for (var i = 0u; i < 4u; i++) {
        let l = vec3(select(b.x, b.z, (i & 1u) != 0u), select(b.y, b.w, i > 1u), 1.0);
        let w = dot(rows.r2, l);
        if w <= 1e-6 {
            return vec4(-1e9, -1e9, 1e9, 1e9);
        }
        let p = world_lifted(f, vec2(dot(rows.r0, l), dot(rows.r1, l)) / w).xy;
        lo = min(lo, p);
        hi = max(hi, p);
    }
    return vec4(lo - 1.0, hi + 1.0);
}

// The clip space place of pixel p of the view, at the depth `world_place` gives.
fn world_clip(p: vec2<f32>) -> vec4<f32> {
    let at = p / ruin_world().page.zw;
    return vec4(at.x * 2.0 - 1.0, 1.0 - at.y * 2.0, 0.5, 1.0);
}

// Component i of v.
fn world_pick(v: vec4<f32>, i: u32) -> f32 {
    return dot(v, vec4(f32(i == 0u), f32(i == 1u), f32(i == 2u), f32(i == 3u)));
}

// Corner i of box b, clockwise from its top left.
fn world_box_corner(b: vec4<f32>, i: u32) -> vec2<f32> {
    let k = i & 3u;
    return vec2(select(b.x, b.z, k == 1u || k == 2u), select(b.y, b.w, k >= 2u));
}

// The pixel of the view that a point `t` along side i of a box is at, from its corner i to the next.
fn world_side_pixel(o: WorldBox, b: vec4<f32>, i: u32, t: f32) -> vec2<f32> {
    return world_view_pixel(world_box_place(o, mix(world_box_corner(b, i), world_box_corner(b, i + 1u), t)));
}

// Four straight sides in the view, clockwise from the top one: a point p is past side i by nx[i] p.x + ny[i] p.y - k[i].
struct WorldSides {
    nx: vec4<f32>,
    ny: vec4<f32>,
    k: vec4<f32>,
}

// Where side i meets the one before it, in xy; z is 1, or 0 when they're too close to parallel to meet well.
fn world_meet(s: WorldSides, i: u32) -> vec3<f32> {
    let h = (i + 3u) & 3u;
    let a = vec3(world_pick(s.nx, h), world_pick(s.ny, h), world_pick(s.k, h));
    let b = vec3(world_pick(s.nx, i), world_pick(s.ny, i), world_pick(s.k, i));
    let det = a.x * b.y - a.y * b.x;
    if abs(det) < 0.05 {
        return vec3(0.0);
    }
    return vec3((a.z * b.y - b.z * a.y) / det, (a.x * b.z - b.x * a.z) / det, 1.0);
}

// The pixels of the view that a box's corners are at, clockwise from its top left.
struct WorldCorners {
    x: vec4<f32>,
    y: vec4<f32>,
}

fn world_corners(p0: vec4<f32>, p1: vec4<f32>, p2: vec4<f32>, p3: vec4<f32>) -> WorldCorners {
    let a = world_view_pixel(p0);
    let b = world_view_pixel(p1);
    let c = world_view_pixel(p2);
    let d = world_view_pixel(p3);
    return WorldCorners(vec4(a.x, b.x, c.x, d.x), vec4(a.y, b.y, c.y, d.y));
}

// The straight sides around all that box b, with its corners at c, covers in the view (`grow` above 0, that many pixels out),
// or inside it (below 0, that many in): it may bend, so they're through points of its sides, `steps` along each.
fn world_sides(o: WorldBox, b: vec4<f32>, c: WorldCorners, steps: u32, grow: f32) -> WorldSides {
    let dx = c.x.yzwx - c.x;
    let dy = c.y.yzwx - c.y;
    let long = max(sqrt(dx * dx + dy * dy), vec4(1e-6));
    // Clockwise in the view, or not when it's seen from behind.
    let turn = (c.x.z - c.x.x) * (c.y.w - c.y.y) - (c.y.z - c.y.x) * (c.x.w - c.x.y);
    let way = select(-1.0, 1.0, turn >= 0.0);
    var s: WorldSides;
    s.nx = way * dy / long;
    s.ny = -way * dx / long;
    s.k = s.nx * c.x + s.ny * c.y;
    // With no steps between them, the corners are all there is.
    for (var i = 0u; i < 4u && steps > 1u; i++) {
        let mine = vec4(f32(i == 0u), f32(i == 1u), f32(i == 2u), f32(i == 3u));
        for (var j = 1u; j < steps; j++) {
            let p = world_side_pixel(o, b, i, f32(j) / f32(steps));
            let at = s.nx * p.x + s.ny * p.y;
            if grow > 0.0 {
                s.k = max(s.k, at);
            } else {
                s.k = min(s.k, mix(s.k, at, mine));
            }
        }
    }
    s.k += vec4(grow);
    return s;
}

// Whether something that covers rectangle b of the page goes past the page's edge, by more than its own softness.
fn world_leaves(b: vec4<f32>) -> bool {
    let page = ruin_world().page.xy;
    return min(b.x, b.y) < -2.0 || max(b.z - page.x, b.w - page.y) > 2.0;
}

// `ruin_vertex` in the world: vertex `vi`, of a triangle strip of ten, around what the instance draws, with a pixel and a half
// more for its soft edges, and around the hollow it draws nothing in. A fill's color goes along in aux0, as light.
fn ruin_world_vertex(vi: u32, inst: Instance) -> Varyings {
    world_pixel = false;
    var v = ruin_vertex(0u, inst);
    let kind = v.head.y;
    var b = vec4(v.rect.xy, v.rect.xy + v.rect.zw);
    if kind == SHADOW {
        let pad = 3.0 * bitcast<f32>(v.tail.x) + 1.0;
        b += vec4(-pad, -pad, pad, pad);
    } else if kind == LINEAR || kind == RADIAL {
        b = gradient_reach(v, kind, b);
    } else if kind == GLYPH {
        // Filtered, a mask reaches half a texel past its texels.
        b += vec4(-0.5, -0.5, 0.5, 0.5);
    }
    // `ruin_vertex` cuts what it draws to its clips' bounds, and leaves out the clips that then hold it: the quad here isn't
    // cut, so only those that hold all of it may go. Clips that hold what it stands in front of don't cut it in the
    // world either, however far it stands off them.
    let on_page = world_page_bounds(inst.head.z, b);
    v.head.z = inst.head.y;
    if kind != HOST && clips_hold(inst.head.y, on_page) {
        v.head.z = 0u;
    }
    if v.head.w == 0u {
        v.head.w = WORLD_PAGE;
    }
    if kind == FILL {
        v.aux0 = ink(premul(v.head.x)) * v.alpha;
    }
    let o = world_box(v.head.w);
    if v.alpha <= 0.0 || o.f.t.z <= 0.0 || b.z <= b.x || b.w <= b.y {
        v.position = vec4(0.0, 0.0, 0.0, 1.0);
        return v;
    }
    v.position = world_corner(vi, v, o, b);
    if world_leaves(on_page) {
        // For `world_light` to cut it at the page's edge: nothing else is said by a depth here.
        v.position.z *= 0.5;
    }
    return v;
}

// Where point i of the 7 by 7 inside box b is, a grid's eighth apart.
fn world_inside(o: WorldBox, b: vec4<f32>, i: u32) -> vec4<f32> {
    return world_box_place(o, mix(b.xy, b.zw, vec2(f32(i % 7u + 1u), f32(i / 7u + 1u)) / 8.0));
}

// Where vertex `vi` of the strip around box b of o goes: all that v draws.
fn world_corner(vi: u32, v: Varyings, o: WorldBox, b: vec4<f32>) -> vec4<f32> {
    let world = ruin_world();
    // The quad's corners as its strip has them.
    var quad = vi;
    if vi >= 2u {
        quad = select(2u, 3u, vi == 2u);
    }
    let p0 = world_box_place(o, b.xy);
    let p1 = world_box_place(o, b.zy);
    let p2 = world_box_place(o, b.xw);
    let p3 = world_box_place(o, b.zw);
    if min(min(p0.w, p1.w), min(p2.w, p3.w)) <= world.ray_x.w {
        // Partly behind the camera: the rasterizer cuts it there.
        return world_box_place(o, world_box_corner(b + vec4(-4.0, -4.0, 4.0, 4.0), quad));
    }
    let corners = world_corners(p0, p1, p3, p2);
    let size = b.zw - b.xy;
    var steps = 1u;
    var slack = 0.0;
    if world.eye.w != 0.0 {
        let turn = max(size.x, size.y) * o.f.t.z / abs(world.eye.w);
        if turn > 0.02 {
            // Between two of eight steps an arc goes no farther from its chord than its length times its turn over 512.
            steps = 8u;
            let across = length(vec2(corners.x.z - corners.x.x, corners.y.z - corners.y.x))
                + length(vec2(corners.x.w - corners.x.y, corners.y.w - corners.y.y));
            slack = across * min(turn, 6.3) / 512.0;
        }
    }
    var sides = world_sides(o, b, corners, steps, 2.0 + slack);
    if world.mark.w == WORLD_DOME {
        // Its middle can stand out past its sides: a grid of points between them, and twice the slack, as it bends both ways.
        for (var i = 0u; i < 49u && steps > 1u; i++) {
            let p = world_view_pixel(world_inside(o, b, i));
            sides.k = max(sides.k, sides.nx * p.x + sides.ny * p.y + vec4(2.0 + 2.0 * slack));
        }
    }
    var good = true;
    for (var i = 0u; i < 4u; i++) {
        good = good && world_meet(sides, i).z > 0.0;
    }
    let h = hollow(v.head.y, v);
    if good && h.z > h.x && h.w > h.y {
        let within = world_corners(
            world_box_place(o, h.xy),
            world_box_place(o, h.zy),
            world_box_place(o, h.zw),
            world_box_place(o, h.xw),
        );
        let inner = world_sides(o, h, within, steps, -2.0 - slack);
        var open = true;
        for (var i = 0u; i < 4u; i++) {
            // It's no hollow when its sides have passed each other.
            let p = world_meet(inner, i);
            let past = inner.nx * p.x + inner.ny * p.y - inner.k;
            open = open && p.z > 0.0 && max(max(past.x, past.y), max(past.z, past.w)) < 0.01;
        }
        if open {
            let ring = (vi >> 1u) & 3u;
            var p = world_meet(sides, ring);
            if (vi & 1u) != 0u {
                p = world_meet(inner, ring);
            }
            return world_clip(p.xy);
        }
    }
    if good {
        return world_clip(world_meet(sides, quad).xy);
    }
    // Seen from its edge, or rolled up: the rectangle of the view around it.
    var lo = vec2(1e9);
    var hi = vec2(-1e9);
    for (var i = 0u; i < 4u; i++) {
        for (var j = 0u; j < steps; j++) {
            let p = world_side_pixel(o, b, i, f32(j) / f32(steps));
            lo = min(lo, p);
            hi = max(hi, p);
        }
    }
    if world.mark.w == WORLD_DOME {
        for (var i = 0u; i < 49u && steps > 1u; i++) {
            let p = world_view_pixel(world_inside(o, b, i));
            lo = min(lo, p);
            hi = max(hi, p);
        }
    }
    let reach = 2.0 + 2.0 * slack;
    return world_clip(world_box_corner(vec4(lo - reach, hi + reach), quad));
}

// `world_sight_at` of a dome, d being the way the pixel looks. Of a page's point only how far it is from the page's middle and
// which way say where it is on the ball, so what's around the middle stays round.
fn world_dome_sight(d: vec3<f32>, z: f32) -> WorldSight {
    var s: WorldSight;
    let world = ruin_world();
    let e = world.eye.xyz;
    let r = world.eye.w;
    let middle = world.page.xy * 0.5;
    let c = vec3(e.xy, e.z - r);
    let a = dot(d, d);
    let b = dot(c, d);
    let under = b * b - a * (dot(c, c) - (r - z) * (r - z));
    if under < 0.0 {
        return s;
    }
    let root = sign(r) * sqrt(under);
    var h = e + d * ((root - b) / a);
    var dome = world_dome_point(h, z);
    if world.wear.w * max(max(abs(dome.x) - middle.x, abs(dome.y) - middle.y), b - root) > 0.0 {
        // From behind, as below.
        let back = e + d * ((-root - b) / a);
        let there = world_dome_point(back, z);
        if max(max(abs(there.x) - middle.x, abs(there.y) - middle.y), b + root) < 0.0 {
            h = back;
            dome = there;
        }
    }
    let m = h.xy / (r - z);
    let up = (r - h.z) / (r - z);
    // The way the page faces there, and what a step along the ball adds to the page's x and y.
    let n = vec3(-m, up);
    let less = m * dome.w;
    let t = vec3(dome.z + m.x * less.x, m.x * less.y, m.x) * (r / (r - z));
    let u = vec3(m.y * less.x, dome.z + m.y * less.y, m.y) * (r / (r - z));
    let ray_x = world.ray_x.xyz;
    let ray_y = world.ray_y.xyz;
    let ray = world.ray.xyz;
    s.eye = vec3(middle + dome.xy + vec2(dot(e - h, t), dot(e - h, u)), z + dot(e - h, n));
    s.x = vec3(dot(t, ray_x), dot(t, ray_y), dot(t, ray));
    s.y = vec3(dot(u, ray_x), dot(u, ray_y), dot(u, ray));
    s.z = vec3(dot(n, ray_x), dot(n, ray_y), dot(n, ray));
    s.shown = select(world.wear.w, 1.0, dot(n, d) <= 0.0);
    return s;
}

// The page's point, from its middle, that point h of the ball around its layer z is at: xy. z is how much farther apart points
// are on the page than on the ball, straight across the way to the middle: the angle to there over its sine. w is how much
// less they are along that way, over the sine's square.
fn world_dome_point(h: vec3<f32>, z: f32) -> vec4<f32> {
    let r = ruin_world().eye.w;
    let m = h.xy / (r - z);
    let up = (r - h.z) / (r - z);
    let square = dot(m, m);
    // Next to the middle both are told by their series, as they're nothing over nothing there.
    var wider = 1.0 + square * (1.0 / 6.0 + square * 0.075);
    var less = -2.0 / 3.0 - 0.2 * square;
    if max(square - 0.01, -up) > 0.0 {
        let sine = max(sqrt(square), 1e-4);
        wider = atan2(sine, up) / sine;
        less = (up - wider) / max(square, 1e-8);
    }
    return vec4(m * (wider * r), wider, less);
}

// What the pixel centered on `pixel` looks along, for what's about z out of the page: how far doesn't matter to a flat panel.
fn world_sight_at(pixel: vec2<f32>, z: f32) -> WorldSight {
    var s: WorldSight;
    let world = ruin_world();
    let e = world.eye.xyz;
    let ray_x = world.ray_x.xyz;
    let ray_y = world.ray_y.xyz;
    let ray = world.ray.xyz;
    let middle = world.page.xy * 0.5;
    let r = world.eye.w;
    s.y = vec3(ray_x.y, ray_y.y, ray.y);
    if r == 0.0 {
        s.eye = vec3(e.xy + middle, e.z);
        s.x = vec3(ray_x.x, ray_y.x, ray.x);
        s.z = vec3(ray_x.z, ray_y.z, ray.z);
        s.shown = select(world.wear.w, 1.0, e.z >= 0.0);
        return s;
    }
    let d = ray + ray_x * pixel.x + ray_y * pixel.y;
    if world.mark.w == WORLD_DOME {
        return world_dome_sight(d, z);
    }
    let about_x = world.mark.w == WORLD_ABOUT_X;
    // Along the bend and across it.
    let half = select(middle, middle.yx, about_x);
    let c = vec2(e.x, e.z - r);
    let a = dot(d.xz, d.xz);
    let b = dot(c, d.xz);
    let under = b * b - a * (dot(c, c) - (r - z) * (r - z));
    if under < 0.0 {
        return s;
    }
    // Its hollow side is met going out of the circle, its bulging side going in.
    let root = sign(r) * sqrt(under);
    var h = e + d * ((root - b) / a);
    // The point is on the circle, so its angle's sine and cosine are its place over the radius.
    var round = vec2(h.x, r - h.z) / (r - z);
    var angle = atan2(round.x, round.y);
    let half_turn = abs(half.x / r);
    if world.wear.w * max(abs(angle) - half_turn, b - root) > 0.0 {
        // It can be seen from behind too: where that front isn't the page, or is behind the camera, but its back is there.
        let back = e + d * ((-root - b) / a);
        let there = vec2(back.x, r - back.z) / (r - z);
        let around = atan2(there.x, there.y);
        if max(abs(around) - half_turn, b + root) < 0.0 {
            h = back;
            round = there;
            angle = around;
        }
    }
    // The way the page faces there, the way it goes along, and how much of it goes by.
    let n = vec3(-round.x, 0.0, round.y);
    let t = vec3(round.y, 0.0, round.x) * (r / (r - z));
    s.eye = vec3(half.x + r * angle + dot(e - h, t), e.y + half.y, z + dot(e - h, n));
    s.x = vec3(dot(t, ray_x), dot(t, ray_y), dot(t, ray));
    if about_x {
        s.eye = s.eye.yxz;
        let along = s.x;
        s.x = s.y;
        s.y = along;
    }
    s.z = vec3(dot(n, ray_x), dot(n, ray_y), dot(n, ray));
    s.shown = select(world.wear.w, 1.0, dot(n, d) <= 0.0);
    return s;
}

// What the pixel being shaded looks along. Most of what it asks about is at one height.
fn world_sight(z: f32) -> WorldSight {
    if z != world_sight_z {
        world_sight_z = z;
        world_sight_now = world_sight_at(pixel_center, z);
    }
    return world_sight_now;
}

// Record i as the pixel being shaded sees it: where its plane is on the pixel's line of sight, and what of it is there.
//
// No `&&` or `||` here, nor in what else `ruin_xform` calls: naga makes a variable named `local` for each, and paint.wgsl's
// `local` would then have another name in the HLSL this is added to.
fn world_xform(i: u32) -> Xform {
    let f = world_record(i);
    world_xform_depth = 0.0;
    let c = vec3(pixel_center, 1.0);
    var z = 0.0;
    if f.t.w == PROJECTIVE {
        if ruin_world().eye.w != 0.0 {
            var q = vec2(0.0);
            if abs(f.im.x) + abs(f.im.y) > 0.0 {
                // Turned, so it stands off the page by more in one place than another: where the pixel sees the page says how
                // far.
                let page = world_sight(0.0);
                let on = -page.eye.z / dot(page.z, c);
                q = vec2(page.eye.x + dot(page.x, c) * on, page.eye.y + dot(page.y, c) * on);
            }
            z = world_lifted(f, q).z;
        }
    }
    let s = world_sight(z);
    // Of the plane's own coordinates along the line of sight, a . c and b . c over w . c, and how far away it's met, k over
    // `toward` . c.
    var a = vec3(0.0);
    var b = vec3(0.0);
    var w = vec3(0.0);
    var toward = s.z;
    var k = -s.eye.z;
    if f.t.w == PROJECTIVE {
        let world = ruin_world();
        // The record takes (x, y, 1 - z / perspective) of the page to its own (x, y, 1), times im.w.
        let e = vec3(s.eye.xy, 1.0 - s.eye.z / world.ray.w);
        let deep = s.z / -world.ray.w;
        toward = f.im.x * s.x + f.im.y * s.y + f.im.z * deep;
        k = f.im.w - dot(f.im.xyz, e);
        a = toward * dot(vec3(f.m.x, f.m.z, f.t.x), e) + k * (f.m.x * s.x + f.m.z * s.y + f.t.x * deep);
        b = toward * dot(vec3(f.m.y, f.m.w, f.t.y), e) + k * (f.m.y * s.x + f.m.w * s.y + f.t.y * deep);
        w = f.im.w * toward;
    } else {
        var back = f.it.xy;
        if f.t.w == 0.0 {
            back = -f.t.xy;
        }
        let x = toward * s.eye.x + k * s.x;
        let y = toward * s.eye.y + k * s.y;
        a = f.im.x * x + f.im.z * y + back.x * toward;
        b = f.im.y * x + f.im.w * y + back.y * toward;
        w = toward;
    }
    // Met from its other side, all of them are the other way round.
    let way = sign(k);
    let depth = k / dot(toward, c);
    if min(min(depth, s.shown), f.t.z) <= 0.0 {
        return Xform(vec4(0.0), vec4(0.0, 0.0, 0.0, PROJECTIVE), vec4(0.0), vec4(0.0));
    }
    world_xform_depth = depth;
    a *= way;
    b *= way;
    w *= way;
    return Xform(vec4(a.x, b.x, a.y, b.y), vec4(a.z, b.z, f.t.z, PROJECTIVE), vec4(w, 0.0), vec4(0.0));
}

fn ruin_xform(i: u32) -> Xform {
    if !world_pixel {
        return ruin_xform_record(i);
    }
    if i == world_xform_at {
        return world_xform_now;
    }
    // The math asks for no other than its item's and that of the clip it has just read.
    return world_clip_now;
}

fn ruin_clip(i: u32) -> Clip {
    var k = ruin_clip_record(i);
    if world_pixel {
        if k.xform == 0u {
            k.xform = WORLD_PAGE;
        }
        // Bounds are the page's pixels, not the view's.
        k.bounds = vec4(-1e9, -1e9, 1e9, 1e9);
        // For `ruin_xform` to have, but for a fade's, which has no shape.
        var at = k.xform;
        if (k.flags & FADES) != 0u {
            at = world_clip_at;
        }
        if at == world_xform_at {
            at = world_clip_at;
        }
        if at != world_clip_at {
            world_clip_at = at;
            world_clip_now = world_xform(at);
        }
    }
    return k;
}

// Starts a pixel of the world: its place in the view, for the math to read, whatever the page's own globals say.
fn world_start(v: Varyings) -> Varyings {
    var o = v;
    let at = floor(v.position.xy - ruin_world().view.xy);
    pixel_center = at + 0.5;
    o.position = vec4(at + 0.5 - ruin_globals().origin, v.position.zw);
    world_pixel = true;
    world_xform_at = v.head.w;
    world_xform_now = world_xform(v.head.w);
    world_item = world_sight_now;
    world_item_depth = world_xform_depth;
    return o;
}

// How much of the pixel centered on `pixel` is in front of the scene, what it shows being `depth` away: the four texels of
// the scene's depth a pixel's square reaches, each counting as much as it reaches of it.
fn world_seen(pixel: vec2<f32>, depth: f32) -> f32 {
    let world = ruin_world();
    let q = pixel * world.depth_map.xy + world.depth_map.zw - 0.5;
    let i = floor(q);
    let f = q - i;
    let there = ruin_world_depths(vec2<i32>(i));
    let shows = clamp((there - depth) / world.glow.w, vec4(0.0), vec4(1.0));
    return mix(mix(shows.x, shows.y, f.x), mix(shows.z, shows.w, f.x), f.y);
}

// How far the page's point that the pixel sees, `far` along its sight s, moves for a pixel right (xy) and one down (zw).
fn world_slide(s: WorldSight, far: f32) -> vec4<f32> {
    let at = vec3(pixel_center, 1.0);
    let across = vec2(dot(s.x, at), dot(s.y, at)) / dot(s.z, at);
    return vec4(vec2(s.x.x, s.y.x) - across * s.z.x, vec2(s.x.y, s.y.y) - across * s.z.y) * far;
}

// How much of the pixel is over the page, straight out of it from what it sees: a page is cut at its edge, as in a window.
fn world_page_holds() -> f32 {
    let at = vec3(pixel_center, 1.0);
    let q = world_item.eye.xy + vec2(dot(world_item.x, at), dot(world_item.y, at)) * world_item_depth;
    let slide = world_slide(world_item, world_item_depth);
    let wide = max(vec2(length(slide.xz), length(slide.yw)), vec2(1e-6));
    let inside = clamp(min(q, ruin_world().page.xy - q) / wide + 0.5, vec2(0.0), vec2(1.0));
    return inside.x * inside.y;
}

// Premultiplied color c of the page, in linear light, as light in the scene: fragment v's, which has the page's own marks
// already.
fn world_light(v: Varyings, c: vec4<f32>) -> vec4<f32> {
    if c.a <= 0.0 {
        return vec4(0.0);
    }
    let world = ruin_world();
    var least = 0.0;
    if v.head.y == GLYPH || v.head.y == FIELD {
        least = world.glow.z;
    }
    var shown = world.glow.y * world_item.shown * mix(least, 1.0, world_seen(pixel_center, world_item_depth));
    if v.position.z < 0.375 {
        shown *= world_page_holds();
    }
    var light = world.glow.x * world.wear.y;
    if world.wear.x > 0.0 {
        // Scan lines, 3 CSS pixels each, and a band that goes down the page.
        let at = vec3(pixel_center, 1.0);
        let far = world_item_depth;
        let down = dot(world_item.y, at);
        let y = world_item.eye.y + down * far;
        let step = length(world_slide(world_item, far).yw) * world.ray_y.w;
        light *= 1.0 - world.wear.x * clamp(1.6 - step, 0.0, 1.0) * (0.5 + 0.5 * cos(y * world.ray_y.w * TAU / 3.0));
        let band = (fract(y / world.page.y * 0.6 - world.wear.z * 0.11) - 0.5) * 9.0;
        light *= 1.0 + 0.5 * world.wear.x * exp(-band * band);
    }
    // A tonemapper comes after, and makes half of a light as bright as a hologram look like nearly all of it: edges would
    // step and letters swell. So what covers part of a pixel gives the less light the brighter it is past white.
    let lit = c.rgb * light;
    let bright = max(max(lit.r, max(lit.g, lit.b)) / max(c.a, 1e-4) - 1.0, 0.0);
    return vec4(lit / (1.0 + bright * (1.0 - c.a)), c.a) * shown;
}

// Texel i of the mask's layer, `size` texels big with its corner at `corner` in its texture: transparent outside it.
fn world_mask_texel(i: vec2<f32>, size: vec2<f32>, corner: vec2<f32>) -> vec4<f32> {
    if i.x < 0.0 || i.y < 0.0 || i.x >= size.x || i.y >= size.y {
        return vec4(0.0);
    }
    return ruin_mask_layer(vec2<i32>(i + corner));
}

// The layer (`mask` false) or the mask's layer at q, in its texels from its corner, between the four around.
fn world_layer(q: vec2<f32>, size: vec2<f32>, corner: vec2<f32>, source: u32, mask: bool) -> vec4<f32> {
    let i = floor(q - 0.5);
    let f = q - 0.5 - i;
    let right = vec2(1.0, 0.0);
    let down = vec2(0.0, 1.0);
    if mask {
        return mix(
            mix(world_mask_texel(i, size, corner), world_mask_texel(i + right, size, corner), f.x),
            mix(world_mask_texel(i + down, size, corner), world_mask_texel(i + 1.0, size, corner), f.x),
            f.y,
        );
    }
    return mix(
        mix(layer_texel(i, size, corner, source), layer_texel(i + right, size, corner, source), f.x),
        mix(layer_texel(i + down, size, corner, source), layer_texel(i + 1.0, size, corner, source), f.x),
        f.y,
    );
}

// What `shade` draws for a LAYER, MASKED or HOST, in no clips: passes of a flat page's own pixels (sheet.rs), which the world sees from
// any side through the instance's transform. They hold sRGB colors, as a page's do on any screen, whatever the scene's
// frame holds.
fn world_shade_layer(v: Varyings) -> vec4<f32> {
    let fr = frame(ruin_xform(v.head.w), pixel_center);
    if fr.w <= 0.0 {
        return vec4(0.0);
    }
    let q = fr.l;
    let p = pixel_center - 0.5;
    var cov = bitcast<f32>(v.tail.x);
    var src = vec4(0.0);
    if v.head.y == HOST {
        cov = coverage_x(v.rect, v.radii, v.head.w, p);
        src = world_layer(q - v.aux0.xy, v.rect.xy + v.rect.zw - v.aux0.xy, vec2(0.0), v.tail.z, false);
    } else if v.head.y == LAYER {
        if (v.tail.w & LAYER_PROJECT) != 0u {
            src = projected_layer(q, v.radii.xy, v.tail.y, v.tail.z);
        } else if (v.tail.w & LAYER_GROW) != 0u {
            src = grown_layer(v, q - 0.5);
        } else {
            src = world_layer(q - v.rect.xy, v.rect.zw, v.radii.xy, v.tail.z, false);
        }
        // As `toned`.
        if (v.tail.w & LAYER_TINT) != 0u {
            src = premul(v.head.x) * src.a;
        } else if (v.tail.w & LAYER_MATRIX) != 0u {
            src = color_matrix(ruin_cold(v.tail.y), src);
        }
        if (v.tail.w & LAYER_TRITONE) != 0u {
            src = tritone(ruin_cold(v.tail.y + select(0u, 1u, (v.tail.w & LAYER_MATRIX) != 0u)), src);
        }
    } else {
        src = world_layer(q - v.rect.xy, v.rect.zw, v.radii.xy, v.tail.z, false);
        if (v.tail.w & MASKED_BLEND) != 0u {
            let under = world_layer(q - v.rect.xy, v.rect.zw, v.radii.zw, 0u, true);
            src = blend_mixed(v.tail.w >> MASKED_BLEND_SHIFT, under, src);
        } else {
            let s = world_layer(q - v.aux0.xy, v.aux0.zw, v.radii.zw, 0u, true);
            var m = s.a;
            if (v.tail.w & 1u) != 0u {
                m = 0.2125 * s.r + 0.7154 * s.g + 0.0721 * s.b;
            }
            m = clamp(m, 0.0, 1.0);
            if (v.tail.w & 2u) != 0u {
                m = 1.0 - m;
            }
            cov *= m;
        }
    }
    return ink(src) * (max(cov, 0.0) * v.alpha);
}

// What a backdrop filter or a blend mode reads of the scene: the copy pass is a flat page's (sheet.rs) like the passes after
// it, so each of its pixels q takes the scene from the view's pixel where transform x has it (z above 0 when it's in front of
// the camera), and `ruin_world_backdrop_color` makes the light there the page's color that would give it back.
fn ruin_world_backdrop_pixel(x: u32, q: vec2<f32>) -> vec3<f32> {
    let at = world_box_place(world_box(x), q);
    if at.w <= ruin_world().ray_x.w {
        return vec3(0.0);
    }
    return vec3(world_view_pixel(at), at.w);
}

fn ruin_world_backdrop_color(light: vec3<f32>) -> vec4<f32> {
    let world = ruin_world();
    return encoded(vec4(clamp(light / max(world.glow.x * world.wear.y, 1e-4), vec3(0.0), vec3(1.0)), 1.0));
}

// The pointer's mark, for a page whose user points at it with something that isn't in the scene: a dot in a ring, drawn after
// the page. Vertex `vi` of a triangle strip of four, and what a fragment at `position` gives its pixel.
fn ruin_world_mark_vertex(vi: u32) -> vec4<f32> {
    let world = ruin_world();
    let reach = world.mark.z + 2.0 / world.ray_y.w;
    var lo = vec2(1e9);
    var hi = vec2(-1e9);
    var near = 1e9;
    for (var i = 0u; i < 4u; i++) {
        let at = world_place(world.mark.xy + world_box_corner(vec4(-reach, -reach, reach, reach), i), 0.0);
        let p = world_view_pixel(at);
        lo = min(lo, p);
        hi = max(hi, p);
        near = min(near, at.w);
    }
    if world.mark.z <= 0.0 || near <= world.ray_x.w {
        return vec4(0.0, 0.0, 0.0, 1.0);
    }
    return world_clip(world_box_corner(vec4(lo - 1.0, hi + 1.0), select(vi, 5u - vi, vi >= 2u)));
}

fn ruin_world_mark_fragment(position: vec4<f32>) -> vec4<f32> {
    let world = ruin_world();
    var v: Varyings;
    v.position = position;
    v.head = vec4(0u, FILL, 0u, WORLD_PAGE);
    let o = world_start(v);
    let at = vec3(pixel_center, 1.0);
    let q = world_item.eye.xy + vec2(dot(world_item.x, at), dot(world_item.y, at)) * world_item_depth;
    let slide = world_slide(world_item, world_item_depth);
    let px = 1.0 / world.ray_y.w;
    let soft = max(max(length(slide.xy), length(slide.zw)), 1e-6);
    let d = length(q - world.mark.xy);
    let ring = clamp((px - abs(d - world.mark.z)) / soft + 0.5, 0.0, 1.0);
    let dot_in = clamp((2.5 * px - d) / soft + 0.5, 0.0, 1.0);
    return world_light(o, world.mark_color * max(ring, dot_in));
}

// What a fragment of the world gives its pixel, premultiplied light to blend source-over: `ruin_world_fragment` draws
// anything, and the others each some of it, as `RenderCore::world_runs` cuts it. Small ones, as a panel fills the view.
fn ruin_world_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    var color = vec4(0.0);
    if o.head.y == LAYER || o.head.y == MASKED || o.head.y == HOST {
        color = world_shade_layer(o);
    } else if o.head.y == PATH {
        color = path_shade(o, NO_CLIPS);
    } else {
        color = shade(o, NO_CLIPS, WHOLE) * o.alpha;
    }
    return world_clipped(o, color, true);
}

// The light of `color`, in the clips fragment o is in: once for all that a shader draws, as Direct3D's old compiler takes
// minutes over each loop through the clips it finds. Clip paths' parts are covered from their edges only when `paths` is.
fn world_clipped(o: Varyings, color: vec4<f32>, paths: bool) -> vec4<f32> {
    return world_light(o, color * clip_coverage(o.head.z, pixel_center - 0.5, paths));
}

// How much of the pixel a rounded rectangle covers, fr being the pixel in its coordinates: `coverage_x`.
fn world_box_coverage(rect: vec4<f32>, radii: vec4<f32>, fr: PixelFrame) -> f32 {
    let e = edge(rect, radii, fr.l);
    return affine_edge_coverage(e.x, vec2(fr.j.x * e.y + fr.j.y * e.z, fr.j.z * e.y + fr.j.w * e.z));
}

// What the others draw for most of a page (`RenderCore::plain_in_world`): fills, borders of one color, letters from their
// fields, in no clip that cuts them. Without the loop over clips it takes about half the time.
fn ruin_world_plain_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    let fr = frame(world_xform_now, pixel_center);
    if fr.w <= 0.0 {
        return vec4(0.0);
    }
    var cov = 0.0;
    if o.head.y == FIELD {
        let det = abs(fr.j.x * fr.j.w - fr.j.y * fr.j.z);
        cov = field_coverage(o, fr.l, select(0.0, 1.0 / sqrt(det), det > 0.0));
    } else {
        var rect = o.rect;
        var side = 1.0;
        let joins = (o.aux1.x / FILL_JOIN_TOP) & 15u;
        if o.head.y == FILL {
            if joins != 0u {
                side = joined_side(rect, joins, fr.l);
                rect = joined_rect(rect, joins);
            }
        }
        cov = side * world_box_coverage(rect, o.radii, fr);
        if o.head.y == BORDER {
            let w = o.aux0;
            let inner = vec4(rect.xy + w.wx, max(rect.zw - w.yz - w.wx, vec2(0.0)));
            cov -= world_box_coverage(inner, inset_radii(o.radii, w), fr);
        }
    }
    if o.head.y == FILL {
        return world_light(o, o.aux0 * max(cov, 0.0));
    }
    return world_light(o, ink(premul(o.head.x)) * (max(cov, 0.0) * o.alpha));
}

// The same for gradients that are in no tiles and don't repeat (`RenderCore::plain_in_world`). A shader of its own: a GPU gives
// every pixel of a bigger one less room to work in, whatever that pixel needs.
fn ruin_world_plain_gradients_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    let fr = frame(world_xform_now, pixel_center);
    if fr.w <= 0.0 {
        return vec4(0.0);
    }
    let src = ramp(o.tail.y, o.tail.w, (o.aux1.x & GRADIENT_RAMP) != 0u, gradient_t(o, o.head.y, fr.l));
    // Where it's clear there's nothing more to find out, which for a soft glow is most of it.
    if src.a <= 0.0 {
        return vec4(0.0);
    }
    let joins = (o.aux1.x / FILL_JOIN_TOP) & 15u;
    var rect = o.rect;
    var side = 1.0;
    if joins != 0u {
        side = joined_side(rect, joins, fr.l);
        rect = joined_rect(rect, joins);
    }
    let cov = side * world_box_coverage(rect, o.radii, fr);
    return world_light(o, ink(src) * (max(cov, 0.0) * o.alpha));
}

fn ruin_world_boxes_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    return world_clipped(o, shade(o, NO_CLIPS, BOXES) * o.alpha, false);
}

fn ruin_world_gradients_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    return world_clipped(o, shade(o, NO_CLIPS, GRADIENTS) * o.alpha, false);
}

fn ruin_world_pictures_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    var color = vec4(0.0);
    if o.head.y == LAYER || o.head.y == MASKED {
        color = world_shade_layer(o);
    } else {
        color = shade(o, NO_CLIPS, PICTURES) * o.alpha;
    }
    // A layer's is in every clip.
    return world_clipped(o, color, true);
}

fn ruin_world_path_fragment(v: Varyings) -> vec4<f32> {
    let o = world_start(v);
    return world_clipped(o, path_shade(o, NO_CLIPS), true);
}
