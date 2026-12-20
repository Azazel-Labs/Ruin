// 3D views: shapes kept on the GPU as instances of shared unit meshes, drawn through the camera in the uniforms
// with depth. See render/view3d.rs; the CPU's port is paint/view3d/raster.rs.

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
}

@group(0) @binding(0) var<uniform> cam: Camera;

const AMBIENT: f32 = 0.3;
const SHINE: f32 = 0.5;
const SHININESS: f32 = 32.0;

struct Lit {
    @builtin(position) position: vec4f,
    @location(0) normal: vec3f,
    @location(1) world: vec3f,
    @location(2) color: vec4f,
    @location(3) light: vec3f,
}

// Scene point `p` in the camera's coordinates: x right, y up, z its depth ahead.
fn to_view(p: vec3f) -> vec3f {
    let d = p - cam.eye.xyz;
    return vec3f(dot(d, cam.right.xyz), dot(d, cam.up.xyz), dot(d, cam.forward.xyz));
}

// A point in the camera's coordinates in clip space: x and y on the image, depth reversed (1 at the near plane).
fn to_clip(q: vec3f) -> vec4f {
    let size = cam.image.zw;
    let c = cam.image.xy;
    let f = cam.right.w;
    return vec4f(
        (2.0 * c.x / size.x - 1.0) * q.z + 2.0 * f / size.x * q.x,
        (1.0 - 2.0 * c.y / size.y) * q.z + 2.0 * f / size.y * q.y,
        cam.eye.w,
        q.z,
    );
}

// A length given as a value and a unit (0 scene units, 1 CSS pixels, 2 a share of the view's height) in scene
// units at depth `z`.
fn units(value: f32, unit: f32, z: f32) -> f32 {
    let per_unit = cam.right.w / max(z, cam.eye.w);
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
    out.light = vec3f(0.0, 1.0, 0.0);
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
    let a = a_r.xyz;
    let b = b_unit.xyz;
    let za = to_view(a).z;
    let zb = to_view(b).z;
    let r = units(a_r.w, b_unit.w, (za + zb) * 0.5);
    if !(r > 0.0) || min(za, zb) - r < cam.eye.w {
        return nothing();
    }
    let ab = b - a;
    var z = normalize(cam.eye.xyz - a);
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
    let p = select(a, b, v.w > 0.5) + n * r;
    var out: Lit;
    out.position = to_clip(to_view(p));
    out.normal = n;
    out.world = p;
    out.color = color;
    out.light = light.xyz;
    return out;
}

// A block: the unit cube's corner on the instance's axes, its top narrowed by the taper, and its face's normal
// through the axes' inverse (a side across leaning in by half the taper). Drawn whole or not at all.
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
        if to_view(c + u * x + v * sy + w * sz).z < cam.eye.w {
            return nothing();
        }
    }
    let x = select(corner.x, corner.x * (1.0 - taper), corner.y > 0.0);
    let p = c + u * x + v * corner.y + w * corner.z;
    let ny = select(face.y, taper * 0.5, face.x != 0.0);
    var n = normalize(u / dot(u, u) * face.x + v / dot(v, v) * ny + w / dot(w, w) * face.z);
    // Axes that turn the block inside out turn its normals in.
    let side = u * select(0.0, corner.x, face.x != 0.0) + v * select(0.0, corner.y, face.y != 0.0 && face.x == 0.0)
        + w * select(0.0, corner.z, face.z != 0.0);
    if dot(n, side) < 0.0 {
        n = -n;
    }
    var out: Lit;
    out.position = to_clip(to_view(p));
    out.normal = n;
    out.world = p;
    out.color = color;
    out.light = light.xyz;
    return out;
}

// Lit as both renderers light: ambient, Lambert and a Blinn highlight, on the color's sRGB values; premultiplied.
@fragment
fn fs_lit(in: Lit) -> @location(0) vec4f {
    let n = normalize(in.normal);
    let l = in.light;
    let v = normalize(cam.eye.xyz - in.world);
    let diffuse = max(dot(n, l), 0.0);
    let h = l + v;
    var spec = 0.0;
    if diffuse > 0.0 && dot(h, h) > 0.0 {
        spec = SHINE * pow(max(dot(n, normalize(h)), 0.0), SHININESS);
    }
    let k = AMBIENT + (1.0 - AMBIENT) * diffuse;
    let rgb = clamp(in.color.rgb * k + spec, vec3f(0.0), vec3f(1.0));
    return vec4f(rgb * in.color.a, in.color.a);
}
