// Puts a page on a camera's picture. Ruin draws into a texture of its own and blends in sRGB, as CSS says, or in linear
// light if the game asks; Bevy's picture is linear light, or in the space its cameras composite in. A camera's last page goes straight onto the window
// with the picture, in linear light, which the window's sRGB format encodes. Each pass covers its target with a triangle.

// The space Bevy's picture is in: 0 linear, 1 sRGB, 2 Oklab.
override SPACE: u32 = 0u;

// The space the page is in and mixes with the picture in: 0 linear, 1 sRGB.
override MIX: u32 = 1u;

// The space `over` and `instead` write in: the picture's own, or 0 for linear.
override INTO: u32 = 0u;

struct Place {
    // Where the page is in the picture, in pixels, and how big.
    origin: vec2<u32>,
    size: vec2<u32>,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var<uniform> place: Place;
@group(1) @binding(0) var page: texture_2d<f32>;

@vertex
fn whole(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4(p * 2.0 - 1.0, 0.0, 1.0);
}

fn encode(c: vec3<f32>) -> vec3<f32> {
    let v = max(c, vec3(0.0));
    return select(1.055 * pow(v, vec3(1.0 / 2.4)) - 0.055, 12.92 * v, v <= vec3(0.0031308));
}

fn decode(c: vec3<f32>) -> vec3<f32> {
    let v = max(c, vec3(0.0));
    return select(pow((v + 0.055) / 1.055, vec3(2.4)), v / 12.92, v <= vec3(0.04045));
}

fn oklab_to_linear(c: vec3<f32>) -> vec3<f32> {
    let l = c.x + 0.3963377774 * c.y + 0.2158037573 * c.z;
    let m = c.x - 0.1055613458 * c.y - 0.0638541728 * c.z;
    let s = c.x - 0.0894841775 * c.y - 1.2914855480 * c.z;
    let v = vec3(l * l * l, m * m * m, s * s * s);
    return vec3(
        4.0767416621 * v.x - 3.3077115913 * v.y + 0.2309699292 * v.z,
        -1.2684380046 * v.x + 2.6097574011 * v.y - 0.3413193965 * v.z,
        -0.0041960863 * v.x - 0.7034186147 * v.y + 1.7076147010 * v.z,
    );
}

fn linear_to_oklab(c: vec3<f32>) -> vec3<f32> {
    let v = max(c, vec3(0.0));
    let l = pow(0.4122214708 * v.x + 0.5363325363 * v.y + 0.0514459929 * v.z, 1.0 / 3.0);
    let m = pow(0.2119034982 * v.x + 0.6806995451 * v.y + 0.1073969566 * v.z, 1.0 / 3.0);
    let s = pow(0.0883024619 * v.x + 0.2817188376 * v.y + 0.6299787005 * v.z, 1.0 / 3.0);
    return vec3(
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    );
}

// A color of the picture, in the space the page mixes in.
fn to_mix(c: vec3<f32>) -> vec3<f32> {
    if SPACE == MIX {
        return c;
    }
    var light = c;
    if SPACE == 1u {
        light = decode(c);
    } else if SPACE == 2u {
        light = oklab_to_linear(c);
    }
    if MIX == 1u {
        return encode(light);
    }
    return light;
}

// A mixed color, in the space it's written in.
fn from_mix(c: vec3<f32>) -> vec3<f32> {
    if INTO == MIX {
        return c;
    }
    var light = c;
    if MIX == 1u {
        light = decode(c);
    }
    if INTO == 1u {
        return encode(light);
    }
    if INTO == 2u {
        return linear_to_oklab(light);
    }
    return light;
}

// A color of the picture no page changes, in the space it's written in.
fn passed(c: vec4<f32>) -> vec4<f32> {
    if INTO == SPACE {
        return c;
    }
    if SPACE == 1u {
        return vec4(decode(c.rgb), c.a);
    }
    return vec4(oklab_to_linear(c.rgb), c.a);
}

// Into the page's texture: what's under the page, premultiplied, for the page to be drawn over.
@fragment
fn under(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(picture, vec2<u32>(at.xy) + place.origin, 0);
    return vec4(to_mix(c.rgb) * c.a, c.a);
}

fn on_page(at: vec4<f32>) -> bool {
    let p = vec2<u32>(at.xy);
    return all(p >= place.origin) && all(p < place.origin + place.size);
}

// Into the picture's other texture, or the window: the picture, and the page over it.
@fragment
fn over(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(picture, vec2<u32>(at.xy), 0);
    if !on_page(at) {
        return passed(c);
    }
    let p = textureLoad(page, vec2<u32>(at.xy) - place.origin, 0);
    if p.a == 0.0 {
        return passed(c);
    }
    let sum = vec4(to_mix(c.rgb) * c.a, c.a) * (1.0 - p.a) + p;
    return vec4(from_mix(sum.rgb / max(sum.a, 1.0e-5)), sum.a);
}

// The same, when what was under the page is in its texture already.
@fragment
fn instead(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let c = textureLoad(picture, vec2<u32>(at.xy), 0);
    if !on_page(at) {
        return passed(c);
    }
    let p = textureLoad(page, vec2<u32>(at.xy) - place.origin, 0);
    return vec4(from_mix(p.rgb / max(p.a, 1.0e-5)), p.a);
}
