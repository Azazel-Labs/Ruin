// An HDR page on a display (hdr.rs): the bloom of its light past white, by halving that again and again and adding the
// halves back up, and the two together within the display's range, encoded as it takes them.

struct Uniforms {
    // One over the size of the texture read.
    texel: vec2<f32>,
    // The share of the wider level (fs_up), or the bloom's strength (fs_out).
    amount: f32,
    headroom: f32,
    // hdr.rs `Encoding`: 0 sRGB clipped at white, 1 sRGB past it, 2 linear with white at `white`, 3 PQ with white at
    // `white` cd/m2.
    encoding: u32,
    white: f32,
}

@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var from_texture: texture_2d<f32>;
@group(0) @binding(2) var bloom: texture_2d<f32>;
@group(0) @binding(3) var smooth_sampler: sampler;

struct Corner {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs(@builtin(vertex_index) i: u32) -> Corner {
    let p = vec2(f32((i << 1u) & 2u), f32(i & 2u));
    return Corner(vec4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), p);
}

fn channel_linear(v: f32) -> f32 {
    if v <= 0.04045 {
        return v / 12.92;
    }
    return pow((v + 0.055) / 1.055, 2.4);
}

fn channel_srgb(v: f32) -> f32 {
    if v <= 0.0031308 {
        return v * 12.92;
    }
    return 1.055 * pow(v, 1.0 / 2.4) - 0.055;
}

fn linear(c: vec3<f32>) -> vec3<f32> {
    return vec3(channel_linear(c.r), channel_linear(c.g), channel_linear(c.b));
}

fn srgb(c: vec3<f32>) -> vec3<f32> {
    return vec3(channel_srgb(c.r), channel_srgb(c.g), channel_srgb(c.b));
}

fn most(c: vec3<f32>) -> f32 {
    return max(c.r, max(c.g, c.b));
}

// The light of the page's texel p that's past white: its color, as much of it as is.
fn past_white(p: vec2<i32>) -> vec3<f32> {
    let size = vec2<i32>(textureDimensions(from_texture));
    let c = textureLoad(from_texture, clamp(p, vec2(0), size - 1), 0).rgb;
    let m = most(c);
    if m <= 1.0 {
        return vec3(0.0);
    }
    let l = linear(max(c, vec3(0.0)));
    let k = most(l);
    return l * ((k - 1.0) / k);
}

// Each texel is the four under it: read one by one, as they're encoded, and light is what's averaged.
@fragment
fn fs_bright(in: Corner) -> @location(0) vec4<f32> {
    let p = vec2<i32>(in.position.xy) * 2;
    let sum = past_white(p) + past_white(p + vec2(1, 0)) + past_white(p + vec2(0, 1)) + past_white(p + vec2(1, 1));
    return vec4(sum * 0.25, 1.0);
}

fn tap(uv: vec2<f32>, x: f32, y: f32) -> vec3<f32> {
    return textureSampleLevel(from_texture, smooth_sampler, uv + vec2(x, y) * u.texel, 0.0).rgb;
}

// Halved through thirteen bilinear reads, which overlap their neighbors' so that nothing shimmers as it moves (Jimenez,
// "Next Generation Post Processing in Call of Duty: Advanced Warfare", 2014).
@fragment
fn fs_down(in: Corner) -> @location(0) vec4<f32> {
    let uv = in.position.xy * 2.0 * u.texel;
    let near = tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0);
    let sides = tap(uv, 0.0, -2.0) + tap(uv, -2.0, 0.0) + tap(uv, 2.0, 0.0) + tap(uv, 0.0, 2.0);
    let corners = tap(uv, -2.0, -2.0) + tap(uv, 2.0, -2.0) + tap(uv, -2.0, 2.0) + tap(uv, 2.0, 2.0);
    return vec4(near * 0.125 + sides * 0.0625 + corners * 0.03125 + tap(uv, 0.0, 0.0) * 0.125, 1.0);
}

// Doubled through a three by three tent, and mixed into the level it's drawn over (One, SrcAlpha).
@fragment
fn fs_up(in: Corner) -> @location(0) vec4<f32> {
    let uv = in.position.xy * 0.5 * u.texel;
    let sides = tap(uv, 0.0, -1.0) + tap(uv, -1.0, 0.0) + tap(uv, 1.0, 0.0) + tap(uv, 0.0, 1.0);
    let corners = tap(uv, -1.0, -1.0) + tap(uv, 1.0, -1.0) + tap(uv, -1.0, 1.0) + tap(uv, 1.0, 1.0);
    let c = tap(uv, 0.0, 0.0) * 0.25 + sides * 0.125 + corners * 0.0625;
    return vec4(c * u.amount, 1.0 - u.amount);
}

// Light c within the display's range: as it is up to white, and what's past it eased in under the most the display
// shows. What it can't show of a color's brightness goes to its color instead, toward white, as a bright lamp's does in
// a photograph.
fn shown(c: vec3<f32>) -> vec3<f32> {
    let m = most(c);
    if m <= 1.0 {
        return c;
    }
    let room = u.headroom - 1.0;
    var top = 1.0;
    if room > 0.0 {
        let x = (m - 1.0) / room;
        top = 1.0 + room * x / sqrt(1.0 + x * x);
    }
    let kept = top / m;
    return mix(c * kept, vec3(top), 1.0 - pow(kept, 0.25));
}

// Linear light, 1 being 10,000 cd/m2, as PQ (SMPTE ST 2084).
fn pq(c: vec3<f32>) -> vec3<f32> {
    let y = pow(clamp(c, vec3(0.0), vec3(1.0)), vec3(0.1593017578125));
    return pow((0.8359375 + 18.8515625 * y) / (1.0 + 18.6875 * y), vec3(78.84375));
}

// An even scatter of values from 0 to 1 over the pixels, the same each frame (Jimenez's interleaved gradient noise).
fn scatter(p: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715))));
}

@fragment
fn fs_out(in: Corner) -> @location(0) vec4<f32> {
    let page = textureLoad(from_texture, vec2<i32>(in.position.xy), 0);
    var glow = vec3(0.0);
    if u.amount > 0.0 {
        glow = textureSampleLevel(bloom, smooth_sampler, in.position.xy * 0.5 * u.texel, 0.0).rgb * u.amount;
    }
    let plain = most(glow) <= 0.0 && most(page.rgb) <= 1.0;
    // Most of a page is neither past white nor in a glow: to a display that takes it as it is, it goes untouched.
    if plain && u.encoding <= 1u {
        return page;
    }
    let c = shown(linear(max(page.rgb, vec3(0.0))) + glow);
    if u.encoding == 2u {
        return vec4(c * u.white, page.a);
    }
    if u.encoding == 3u {
        // BT.709's primaries in BT.2020's.
        let wide = vec3(
            dot(c, vec3(0.627403896, 0.329283038, 0.043313066)),
            dot(c, vec3(0.069097289, 0.919540395, 0.011362316)),
            dot(c, vec3(0.016391439, 0.088013308, 0.895595253)),
        );
        return vec4(pq(wide * u.white / 10000.0), page.a);
    }
    var out = srgb(c);
    if u.encoding == 0u {
        // A glow's slow fade shows as bands in 8 bits: scattered by half a step, it doesn't.
        out += (scatter(in.position.xy) - 0.5) / 255.0;
    }
    return vec4(out, page.a);
}
