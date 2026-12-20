// A 3D view's solids (`ruin::paint` view3d/solids.rs), drawn into the view's image: each texel is a sample, hit
// by a ray from the eye and shaded where it meets a solid, the depth test keeping the nearest. Its math ports
// solids.rs `Solid::sample`, `lit`, `ball_hit`, `rod_hit` and `block_hit`; change them together. `ruin::render`'s
// `solids_job` gives its uniforms and instances.

struct View {
    // The image's pixel box's corner in the list's coordinates (xy), and list pixels a texel covers (zw).
    box_: vec4<f32>,
    // The page point straight ahead of the eye (xy), and the image's size in texels (zw).
    eye: vec4<f32>,
    // Pixels a unit at depth 1 covers (x).
    lens: vec4<f32>,
}

struct Solid {
    a: vec4<f32>,       // xyz, radius
    b: vec4<f32>,       // xyz, outline width (scene units)
    color: vec4<f32>,   // sRGB, straight alpha
    outline: vec4<f32>, // sRGB, straight alpha
    light: vec4<f32>,   // xyz toward the light, w 1 for a block
    u: vec4<f32>,       // a block's half sides: across (w its taper), up and deep
    v: vec4<f32>,
    w: vec4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;

const AMBIENT: f32 = 0.3;
const SHINE: f32 = 0.5;
const SHININESS: f32 = 32.0;

fn ball_hit(d: vec3<f32>, c: vec3<f32>, r: f32) -> f32 {
    let b = dot(d, c);
    let k = dot(c, c) - r * r;
    let h = b * b - k;
    if (k <= 0.0 || h < 0.0) {
        return -1.0;
    }
    return b - sqrt(h);
}

fn rod_hit(d: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r: f32) -> f32 {
    let ba = b - a;
    let oa = -a;
    let baba = dot(ba, ba);
    let bard = dot(ba, d);
    let baoa = dot(ba, oa);
    let k2 = baba - bard * bard;
    let k1 = baba * dot(d, oa) - baoa * bard;
    let k0 = baba * dot(oa, oa) - baoa * baoa - r * r * baba;
    let h = k1 * k1 - k2 * k0;
    if (h < 0.0) {
        return -1.0;
    }
    if (k2 > 1e-6 * baba) {
        let t = (-k1 - sqrt(h)) / k2;
        let y = baoa + t * bard;
        if (y > 0.0 && y < baba) {
            return t;
        }
    }
    let x = ball_hit(d, a, r);
    let z = ball_hit(d, b, r);
    if (x >= 0.0 && z >= 0.0) {
        return min(x, z);
    }
    return max(x, z);
}

struct BlockHit {
    t: f32,
    n: vec3<f32>,
}

// Where unit ray `d` from the eye first meets the block round `c`: t < 0 for nothing.
fn block_hit(d: vec3<f32>, c: vec3<f32>, s: Solid) -> BlockHit {
    let axes = array<vec3<f32>, 3>(s.u.xyz, s.v.xyz, s.w.xyz);
    var inv: array<vec3<f32>, 3>;
    for (var k = 0u; k < 3u; k++) {
        let l = dot(axes[k], axes[k]);
        if (!(l > 0.0)) {
            return BlockHit(-1.0, vec3<f32>(0.0));
        }
        inv[k] = axes[k] / l;
    }
    let o = vec3<f32>(-dot(c, inv[0]), -dot(c, inv[1]), -dot(c, inv[2]));
    let dl = vec3<f32>(dot(d, inv[0]), dot(d, inv[1]), dot(d, inv[2]));
    let h = s.u.w / 2.0;
    let normals = array<vec3<f32>, 6>(
        vec3<f32>(0.0, -1.0, 0.0),
        vec3<f32>(0.0, 1.0, 0.0),
        vec3<f32>(0.0, 0.0, -1.0),
        vec3<f32>(0.0, 0.0, 1.0),
        vec3<f32>(1.0, h, 0.0),
        vec3<f32>(-1.0, h, 0.0),
    );
    var near = -1e30;
    var far = 1e30;
    var face = vec3<f32>(0.0);
    for (var k = 0u; k < 6u; k++) {
        let n = normals[k];
        var room = 1.0 - h;
        if (k < 4u) {
            room = 1.0;
        }
        let along = dot(n, dl);
        let gap = room - dot(n, o);
        if (along == 0.0) {
            if (gap < 0.0) {
                return BlockHit(-1.0, vec3<f32>(0.0));
            }
            continue;
        }
        let t = gap / along;
        if (along < 0.0) {
            if (t > near) {
                near = t;
                face = n;
            }
        } else {
            far = min(far, t);
        }
    }
    if (!(near > 0.0 && near <= far)) {
        return BlockHit(-1.0, vec3<f32>(0.0));
    }
    return BlockHit(near, normalize(inv[0] * face.x + inv[1] * face.y + inv[2] * face.z));
}

fn lit(base: vec4<f32>, n: vec3<f32>, l: vec3<f32>, v: vec3<f32>) -> vec4<f32> {
    let diffuse = max(dot(n, l), 0.0);
    let half_way = l + v;
    let hl = length(half_way);
    var spec = 0.0;
    if (diffuse > 0.0 && hl > 0.0) {
        spec = SHINE * pow(max(dot(n, half_way) / hl, 0.0), SHININESS);
    }
    let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
    return vec4<f32>(clamp(base.rgb * k + vec3<f32>(spec), vec3<f32>(0.0), vec3<f32>(1.0)), base.a);
}

fn premultiplied(c: vec4<f32>) -> vec4<f32> {
    let a = clamp(c.a, 0.0, 1.0);
    return vec4<f32>(c.rgb * a, a);
}

struct Hit {
    t: f32,
    color: vec4<f32>,
}

// What the ray through list point `p` meets of `s`: t < 0 for nothing.
fn sample(s: Solid, p: vec2<f32>) -> Hit {
    let f = view.lens.x;
    let d = normalize(vec3<f32>((p.x - view.eye.x) / f, -(p.y - view.eye.y) / f, 1.0));
    let a = s.a.xyz;
    if (s.light.w > 0.5) {
        let hit = block_hit(d, a, s);
        if (hit.t < 0.0) {
            return Hit(-1.0, vec4<f32>(0.0));
        }
        return Hit(hit.t, premultiplied(lit(s.color, hit.n, s.light.xyz, -d)));
    }
    let b = s.b.xyz;
    let radius = s.a.w;
    let outline = s.b.w;
    let sphere = all(a == b);
    var t: f32;
    if (sphere) {
        t = ball_hit(d, a, radius + outline / 2.0);
    } else {
        t = rod_hit(d, a, b, radius);
    }
    if (t < 0.0) {
        return Hit(-1.0, vec4<f32>(0.0));
    }
    if (sphere && outline > 0.0) {
        let along = dot(d, a);
        let off = dot(a, a) - along * along;
        let inner = radius - outline / 2.0;
        if (off > inner * abs(inner)) {
            return Hit(t, premultiplied(s.outline));
        }
        let fill = ball_hit(d, a, radius);
        if (fill >= 0.0) {
            t = fill;
        }
    }
    let q = d * t;
    let ba = b - a;
    let baba = dot(ba, ba);
    var k = 0.0;
    if (baba > 0.0) {
        k = clamp(dot(q - a, ba) / baba, 0.0, 1.0);
    }
    let n = normalize(q - (a + ba * k));
    return Hit(t, premultiplied(lit(s.color, n, s.light.xyz, -d)));
}

struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) a: vec4<f32>,
    @location(1) @interpolate(flat) b: vec4<f32>,
    @location(2) @interpolate(flat) color: vec4<f32>,
    @location(3) @interpolate(flat) outline: vec4<f32>,
    @location(4) @interpolate(flat) light: vec4<f32>,
    @location(5) @interpolate(flat) u: vec4<f32>,
    @location(6) @interpolate(flat) v: vec4<f32>,
    @location(7) @interpolate(flat) w: vec4<f32>,
}

// The texels a solid can cover, a quad an instance: its box's corners seen from the eye (solids.rs
// `Solids::bounds`).
@vertex
fn vs(
    @builtin(vertex_index) vi: u32,
    @location(0) a: vec4<f32>,
    @location(1) b: vec4<f32>,
    @location(2) color: vec4<f32>,
    @location(3) outline: vec4<f32>,
    @location(4) light: vec4<f32>,
    @location(5) u: vec4<f32>,
    @location(6) v: vec4<f32>,
    @location(7) w: vec4<f32>,
) -> VertexOut {
    let s = Solid(a, b, color, outline, light, u, v, w);
    let r = s.a.w + s.b.w / 2.0;
    let lo = min(s.a.xyz, s.b.xyz) - vec3<f32>(r);
    let hi = max(s.a.xyz, s.b.xyz) + vec3<f32>(r);
    var out: VertexOut;
    out.a = a;
    out.b = b;
    out.color = color;
    out.outline = outline;
    out.light = light;
    out.u = u;
    out.v = v;
    out.w = w;
    let block = light.w > 0.5;
    var b0 = vec2<f32>(1e30);
    var b1 = vec2<f32>(-1e30);
    for (var c = 0u; c < 8u; c++) {
        var q = select(lo, hi, vec3<bool>((c & 1u) != 0u, (c & 2u) != 0u, (c & 4u) != 0u));
        if (block) {
            // Its corners as solids.rs `Block::corners` has them: the top's narrowed across by the taper.
            let i = c % 4u;
            var x = select(-1.0, 1.0, i == 1u || i == 2u);
            let y = select(-1.0, 1.0, c >= 4u);
            let z = select(-1.0, 1.0, i >= 2u);
            if (c >= 4u) {
                x = x * (1.0 - u.w);
            }
            q = a.xyz + u.xyz * x + v.xyz * y + w.xyz * z;
        }
        if (!(q.z > 0.0)) {
            out.position = vec4<f32>(0.0, 0.0, 2.0, 1.0);
            return out;
        }
        let f = view.lens.x;
        let page = vec2<f32>(view.eye.x + f * q.x / q.z, view.eye.y - f * q.y / q.z);
        let t = (page - view.box_.xy) / view.box_.zw;
        b0 = min(b0, t);
        b1 = max(b1, t);
    }
    b0 = clamp(floor(b0), vec2<f32>(0.0), view.eye.zw);
    b1 = clamp(ceil(b1) + vec2<f32>(1.0), vec2<f32>(0.0), view.eye.zw);
    let corner = vec2<f32>(f32(vi & 1u), f32((vi >> 1u) & 1u));
    let texel = mix(b0, b1, corner);
    let ndc = texel / view.eye.zw * vec2<f32>(2.0, -2.0) + vec2<f32>(-1.0, 1.0);
    out.position = vec4<f32>(ndc, 0.0, 1.0);
    return out;
}

struct FragmentOut {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@fragment
fn fs(in: VertexOut) -> FragmentOut {
    let p = view.box_.xy + in.position.xy * view.box_.zw;
    let hit = sample(Solid(in.a, in.b, in.color, in.outline, in.light, in.u, in.v, in.w), p);
    if (hit.t < 0.0) {
        discard;
    }
    var out: FragmentOut;
    out.color = hit.color;
    // Nearer is less: monotonic in t, in [0, 1).
    out.depth = hit.t / (hit.t + 1.0);
    return out;
}
