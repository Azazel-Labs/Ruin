// Emberfall's world, as the game draws it under its HUD: one full-screen pass, one fragment per pixel. The sky,
// the stars, the moon and its glow, the haze, the mountains, the floor running to the horizon, the rift (its aura,
// its turning rings, its pulsing core and the eye), the embers in the air and the darkened edges. hud_world.rs has the
// same math for the CPU, with what a row or a column shares worked out once: keep the two in step.
//
// Colors are premultiplied, in sRGB as Ruin blends them. Lengths are CSS pixels of the canvas, `q` a pixel
// center's place in it.

struct World {
    // The canvas's content box in target pixels: x, y, width, height.
    rect: vec4f,
    // Its size in CSS pixels, the device pixels to a CSS pixel, and the time in seconds.
    page: vec4f,
    // Embers: how many lanes, how many a lane at most, and the chance one of a lane's places has one; then the
    // seconds since the rift was last hit.
    embers: vec4f,
    // The seconds since the player was last hit.
    hurt: vec4f,
}

@group(0) @binding(0) var<uniform> world: World;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    // One triangle over the whole target; the scissor keeps it to the canvas.
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) frag: vec4f) -> @location(0) vec4f {
    let s = world.page.z;
    let q = (frag.xy - world.rect.xy) / s;
    let size = world.page.xy;
    let t = world.page.w;
    let st = still(q, size, s);
    var c = st.color + st.through * stars(q, size, s, t);
    c = over(c, aura(q, size, t));
    c = over(c, rift(q, size, s, t, world.embers.w));
    c = c + embers(q, size, s, t);
    c = over(c, vignette(q, size));
    c = over(c, hurt(q, size, world.hurt.x));
    return vec4f(clamp(c, vec3f(0.0), vec3f(1.0)), 1.0);
}

fn rgb(r: f32, g: f32, b: f32) -> vec3f {
    return vec3f(r, g, b) / 255.0;
}

/// `top`, premultiplied, over the opaque `under`.
fn over(under: vec3f, top: vec4f) -> vec3f {
    return top.rgb + under * (1.0 - top.a);
}

/// A color at `a`, premultiplied.
fn pm(c: vec3f, a: f32) -> vec4f {
    return vec4f(c * a, a);
}

/// What's drawn the same every frame, before the vignette: its color, and how much of the stars under it shows.
struct Still {
    color: vec3f,
    through: f32,
}

fn still(q: vec2f, size: vec2f, s: f32) -> Still {
    let w = size.x;
    let h = size.y;
    let y = q.y / h;
    // The sky, top to bottom, with the sun's last light at the horizon.
    var c = rgb(6.0, 8.0, 24.0);
    c = mix(c, rgb(18.0, 20.0, 51.0), clamp(y / 0.26, 0.0, 1.0));
    c = mix(c, rgb(44.0, 29.0, 79.0), clamp((y - 0.26) / 0.18, 0.0, 1.0));
    c = mix(c, rgb(107.0, 47.0, 92.0), clamp((y - 0.44) / 0.1, 0.0, 1.0));
    c = mix(c, rgb(196.0, 87.0, 78.0), clamp((y - 0.54) / 0.06, 0.0, 1.0));
    c = mix(c, rgb(58.0, 26.0, 51.0), clamp((y - 0.6) / 0.002, 0.0, 1.0));
    c = mix(c, rgb(18.0, 16.0, 31.0), clamp((y - 0.602) / 0.118, 0.0, 1.0));
    c = mix(c, rgb(7.0, 6.0, 13.0), clamp((y - 0.72) / 0.28, 0.0, 1.0));
    var through = 1.0;
    // The moon's glow, wide and faint under close and warm, then the moon; nothing of them past 400 pixels.
    let m = vec2f(0.71 * w + 48.0, 0.15 * h + 48.0);
    let d = length(q - m);
    if d < 400.0 {
        let far = pm(rgb(255.0, 120.0, 150.0), 0.12 * blurred(d, 108.0, 80.0));
        c = over(c, far);
        let near = pm(rgb(255.0, 170.0, 140.0), 0.25 * blurred(d, 66.0, 30.0));
        c = over(c, near);
        through *= (1.0 - far.a) * (1.0 - near.a);
        let lit = length(q - (m + vec2f(-11.52, -13.44))) / 85.54;
        var moon = rgb(255.0, 246.0, 232.0);
        moon = mix(moon, rgb(255.0, 217.0, 176.0), clamp(lit / 0.45, 0.0, 1.0));
        moon = mix(moon, rgb(231.0, 154.0, 131.0), clamp((lit - 0.45) / 0.3, 0.0, 1.0));
        moon = mix(moon, rgb(176.0, 96.0, 122.0), clamp((lit - 0.75) / 0.25, 0.0, 1.0));
        let disc = clamp((48.0 - d) * s + 0.5, 0.0, 1.0);
        c = over(c, pm(moon, disc));
        through *= 1.0 - disc;
    }
    // Haze over the horizon.
    let hz = length((q - vec2f(0.5 * w, 0.66 * h)) / vec2f(0.5 * w, 0.26 * h));
    let haze = pm(rgb(255.0, 110.0, 90.0), 0.45 * max(1.0 - hz, 0.0) * f32(q.y < 0.66 * h));
    c = over(c, haze);
    through *= 1.0 - haze.a;
    // Two ranges of mountains.
    let far_ridge = ridge(q, size, s, true);
    c = over(c, far_ridge);
    through *= 1.0 - far_ridge.a;
    let near_ridge = ridge(q, size, s, false);
    c = over(c, near_ridge);
    through *= 1.0 - near_ridge.a;
    // The floor, a grid in perspective.
    let fl = floor_at(q, size, s);
    c = over(c, fl);
    through *= 1.0 - fl.a;
    // Light along the horizon.
    let g = (q.y - 0.59 * h) / (0.22 * h);
    var glow = mix(pm(rgb(255.0, 120.0, 120.0), 0.4), pm(rgb(120.0, 40.0, 90.0), 0.12), clamp(g / 0.3, 0.0, 1.0));
    glow = mix(glow, vec4f(0.0), clamp((g - 0.3) / 0.7, 0.0, 1.0));
    glow *= clamp((q.y - 0.59 * h) * s + 0.5, 0.0, 1.0) * f32(g < 1.0);
    c = over(c, glow);
    through *= 1.0 - glow.a;
    return Still(c, through);
}

/// erf, to within a few thousandths.
fn erf(x: f32) -> f32 {
    let x2 = x * x;
    let k = 0.147 * x2;
    return sign(x) * sqrt(1.0 - exp(-x2 * (1.2732395 + k) / (1.0 + k)));
}

/// A disc of radius `r` blurred by a box shadow's `blur`, at `d` from its center: 1 inside, 0 far out.
fn blurred(d: f32, r: f32, blur: f32) -> f32 {
    return 0.5 - 0.5 * erf((d - r) / (blur * 0.70710678));
}

/// The mountains: their outline, in percent of a box along the horizon, and a gradient down it.
fn ridge(q: vec2f, size: vec2f, s: f32, far: bool) -> vec4f {
    var xs = array<f32, 16>(0.0, 6.0, 12.0, 19.0, 26.0, 33.0, 40.0, 47.0, 53.0, 60.0, 67.0, 74.0, 81.0, 88.0, 95.0, 100.0);
    var ys = array<f32, 16>(70.0, 48.0, 60.0, 30.0, 52.0, 40.0, 58.0, 36.0, 55.0, 22.0, 50.0, 38.0, 58.0, 34.0, 54.0, 44.0);
    var top = rgb(74.0, 42.0, 92.0);
    var bottom = rgb(42.0, 24.0, 56.0);
    var bh = 0.2;
    if !far {
        xs = array<f32, 16>(0.0, 8.0, 15.0, 23.0, 30.0, 38.0, 46.0, 54.0, 62.0, 70.0, 78.0, 86.0, 93.0, 100.0, 100.0, 100.0);
        ys = array<f32, 16>(40.0, 62.0, 30.0, 56.0, 44.0, 70.0, 50.0, 72.0, 40.0, 64.0, 36.0, 60.0, 46.0, 66.0, 66.0, 66.0);
        top = rgb(34.0, 20.0, 46.0);
        bottom = rgb(19.0, 12.0, 28.0);
        bh = 0.13;
    }
    let x0 = -0.02 * size.x;
    let bw = 1.04 * size.x;
    let y0 = (0.6 - bh) * size.y;
    let b = bh * size.y;
    // No peak rises above a fifth of the box, and none slopes steeper than one in two.
    if q.y < y0 + 0.2 * b - 2.0 || q.y >= 0.6 * size.y + 1.0 {
        return vec4f(0.0);
    }
    let px = (q.x - x0) / bw * 100.0;
    var edge = ys[15];
    var slope = 0.0;
    for (var i = 0u; i < 15u; i++) {
        if px >= xs[i] && px < xs[i + 1u] {
            let f = (px - xs[i]) / (xs[i + 1u] - xs[i]);
            edge = mix(ys[i], ys[i + 1u], f);
            slope = (ys[i + 1u] - ys[i]) * b / ((xs[i + 1u] - xs[i]) * bw);
        }
    }
    let up = (q.y - (y0 + edge * b / 100.0)) / sqrt(1.0 + slope * slope);
    let cover = clamp(up * s + 0.5, 0.0, 1.0) * f32(q.y < 0.6 * size.y + 1.0);
    return pm(mix(top, bottom, clamp((q.y - y0) / b, 0.0, 1.0)), cover);
}

/// How much of a line `x` crosses, the lines 2 wide at 58 to 60 of every 60, over a pixel `width` wide.
fn lines(x: f32, width: f32) -> f32 {
    let w = max(width, 0.001);
    return (ruled(x + 0.5 * w) - ruled(x - 0.5 * w)) / w;
}

/// How much line there is from 0 to `x`.
fn ruled(x: f32) -> f32 {
    let n = floor(x / 60.0);
    return 2.0 * n + clamp(x - 60.0 * n - 58.0, 0.0, 2.0);
}

/// The floor: a plane tipped back 64 degrees from the horizon, 420 pixels from the eye, with a grid on it.
fn floor_at(q: vec2f, size: vec2f, s: f32) -> vec4f {
    let horizon = 0.6 * size.y;
    let cover = clamp((q.y - horizon) * s + 0.5, 0.0, 1.0);
    if cover <= 0.0 {
        return vec4f(0.0);
    }
    let d = 420.0;
    let cs = 0.43837115;
    let sn = 0.89879405;
    let y = max(q.y - horizon, 0.0);
    let x = q.x - 0.5 * size.x;
    let k = d * cs + y * sn;
    let v = y * d / k;
    let u = x * (d - v * sn) / d;
    let dv = d * d * cs / (k * k);
    let du = abs((d - v * sn) / d) + abs(x * sn / d * dv);
    let depth = 0.8 * size.y;
    var c = mix(rgb(42.0, 18.0, 54.0), rgb(12.0, 8.0, 20.0), clamp(v / depth / 0.7, 0.0, 1.0));
    c = over(c, pm(rgb(255.0, 120.0, 170.0), 0.24 * lines(depth - v, dv / s)));
    c = over(c, pm(rgb(255.0, 120.0, 170.0), 0.32 * lines(u + 0.9 * size.x, du / s)));
    return pm(c, cover);
}

/// A hash of `x`, well mixed.
fn hash(x: u32) -> u32 {
    let h = x * 747796405u + 2891336453u;
    let w = ((h >> ((h >> 28u) + 4u)) ^ h) * 277803737u;
    return (w >> 22u) ^ w;
}

/// A number in [0, 1) from a hash.
fn unit(h: u32) -> f32 {
    return f32(h >> 8u) / 16777216.0;
}

/// The stars, a light added to the sky: one at most in each 34-pixel cell, kept 6 pixels in from its edges so
/// a pixel needs only its own cell's. Some twinkle.
fn stars(q: vec2f, size: vec2f, s: f32, t: f32) -> vec3f {
    let fade = 1.0 - smoothstep(0.3 * size.y, 0.56 * size.y, q.y);
    if fade <= 0.0 {
        return vec3f(0.0);
    }
    let cell = floor(q / 34.0);
    let h0 = hash(bitcast<u32>(i32(cell.x)) ^ hash(bitcast<u32>(i32(cell.y)) + 0x51u));
    let h1 = hash(h0);
    let h2 = hash(h1);
    let h3 = hash(h2);
    let h4 = hash(h3);
    if unit(h0) > 0.8 {
        return vec3f(0.0);
    }
    let at = cell * 34.0 + 6.0 + 22.0 * vec2f(unit(h1), unit(h2));
    let d = length(q - at);
    let b = unit(h3);
    let bright = 0.3 + 0.7 * b * b;
    let r = 0.5 + 0.8 * b;
    let soft = max(0.6, 1.0 / s);
    let core = clamp((r + soft - d) / soft, 0.0, 1.0);
    let halo = 0.22 * b * b * b * exp(-d * d / 5.0) * (1.0 - smoothstep(3.0, 6.0, d));
    let tw = unit(h4);
    var twinkle = 1.0;
    if tw < 0.55 {
        twinkle = 0.62 + 0.38 * sin(t * (1.3 + 4.0 * tw) + 11.4 * b);
    }
    var tint = vec3f(1.0);
    if tw > 0.82 {
        tint = rgb(200.0, 220.0, 255.0);
    } else if tw > 0.7 {
        tint = rgb(255.0, 220.0, 240.0);
    }
    return tint * (core * bright + halo) * twinkle * fade;
}

/// The rift's aura, breathing: over what's under it.
fn aura(q: vec2f, size: vec2f, t: f32) -> vec4f {
    let e = breath(t);
    let k = 0.9 + 0.2 * e;
    let d = length(q - vec2f(0.5 * size.x, 0.36 * size.y)) / k;
    if d >= 168.29 {
        return vec4f(0.0);
    }
    var c = mix(pm(rgb(255.0, 90.0, 160.0), 0.35), pm(rgb(140.0, 60.0, 255.0), 0.12), clamp(d / 108.19, 0.0, 1.0));
    c = mix(c, vec4f(0.0), clamp((d - 108.19) / 60.1, 0.0, 1.0));
    return c * (0.7 + 0.3 * e);
}

/// How far into its breath the aura is: in and out every 6.4 seconds, eased at each end.
fn breath(t: f32) -> f32 {
    let p = t / 3.2;
    var f = fract(p);
    if (i32(floor(p)) & 1) == 1 {
        f = 1.0 - f;
    }
    return f * f * (3.0 - 2.0 * f);
}

/// The rift, over its aura: three rings turning (a thin one lit along a quarter, a broken one in two colors, a
/// dashed one turning back), and a core breathing faster with a blinking eye on it. It flashes for a quarter
/// second when hit, `hit` seconds ago.
fn rift(q: vec2f, size: vec2f, s: f32, t: f32, hit: f32) -> vec4f {
    let p = q - vec2f(0.5 * size.x, 0.36 * size.y);
    let d = length(p);
    if d > 122.0 {
        return vec4f(0.0);
    }
    let a = atan2(p.y, p.x);
    let tau = 6.2831853;
    // The outer ring, 1 pixel, its top quarter lit.
    let u3 = quarter(a - tau * fract(t / 4.5));
    var c3 = pm(rgb(160.0, 140.0, 255.0), 0.35);
    if u3 < 1.0 {
        c3 = pm(rgb(255.0, 220.0, 255.0), 0.8);
    }
    var c = c3 * band(d, 119.0, 120.0, s);
    // The middle ring, 3 pixels: pink top and bottom, violet on the right, none on the left.
    let u1 = quarter(a - tau * fract(t / 7.0));
    var c1 = pm(rgb(255.0, 140.0, 210.0), 0.75);
    if u1 >= 3.0 {
        c1 = vec4f(0.0);
    } else if u1 >= 1.0 && u1 < 2.0 {
        c1 = pm(rgb(140.0, 120.0, 255.0), 0.5);
    }
    c = over4(c, c1 * band(d, 93.0, 96.0, s));
    // The inner ring, 2 pixels, dashed: dashes three widths long, as far apart, from each quarter's corner.
    let u2 = quarter(a + tau * fract(t / 11.0));
    let m = (fract(u2) * 114.668) % 12.0;
    let dash = clamp(min(m, 6.0 - m) * s + 0.5, 0.0, 1.0);
    c = over4(c, pm(rgb(255.0, 200.0, 120.0), 0.7 * dash * band(d, 72.0, 74.0, s)));
    // The core, its glow around it, faded in again after a hit.
    let k = 0.94 + 0.12 * ease(fract(t / 3.2) * 2.0);
    let dc = d / k;
    let lit = select(0.4 + 0.6 * (1.0 - (1.0 - hit / 0.25) * (1.0 - hit / 0.25)), 1.0, hit >= 0.25 || hit < 0.0);
    let inside = clamp((48.0 - dc) * k * s + 0.5, 0.0, 1.0);
    let glow = 0.45 * blurred(dc, 58.0, 40.0) * (1.0 - inside);
    c = over4(c, pm(rgb(255.0, 80.0, 180.0), glow * lit));
    let g = dc / 67.88225;
    var core = pm(rgb(255.0, 255.0, 255.0), 1.0);
    core = mix(core, pm(rgb(255.0, 214.0, 240.0), 1.0), clamp((g - 0.08) / 0.08, 0.0, 1.0));
    core = mix(core, pm(rgb(255.0, 95.0, 180.0), 1.0), clamp((g - 0.16) / 0.22, 0.0, 1.0));
    core = mix(core, pm(rgb(123.0, 44.0, 255.0), 1.0), clamp((g - 0.38) / 0.32, 0.0, 1.0));
    core = mix(core, vec4f(0.0), clamp((g - 0.7) / 0.02, 0.0, 1.0));
    c = over4(c, core * inside * lit);
    // The eye, closing for a moment every 4 seconds.
    let e = blink(t);
    let o = p / vec2f(22.0, 9.0 * e);
    let shape = clamp((1.0 - length(o)) * 9.0 * e * s + 0.5, 0.0, 1.0);
    let ge = length(o) / 1.4142135;
    var eye = mix(pm(rgb(26.0, 4.0, 32.0), 1.0), pm(rgb(255.0, 42.0, 106.0), 1.0), clamp((ge - 0.3) / 0.04, 0.0, 1.0));
    eye = mix(eye, vec4f(0.0), clamp((ge - 0.34) / 0.36, 0.0, 1.0));
    return over4(c, eye * shape);
}

/// Where angle `a` falls around a box's border, in quarters clockwise from its top-left corner: the top side is
/// 0 to 1, the right 1 to 2, the bottom 2 to 3 and the left 3 to 4.
fn quarter(a: f32) -> f32 {
    return fract((a + 2.3561945) / 6.2831853) * 4.0;
}

/// How much of a ring from `r0` to `r1` covers a pixel `d` from its center.
fn band(d: f32, r0: f32, r1: f32, s: f32) -> f32 {
    return clamp((d - r0) * s + 0.5, 0.0, 1.0) * clamp((r1 - d) * s + 0.5, 0.0, 1.0);
}

/// `top`, premultiplied, over `under`, premultiplied.
fn over4(under: vec4f, top: vec4f) -> vec4f {
    return top + under * (1.0 - top.a);
}

/// An animation going there and back, eased at each end, at `x` (0 to 2) of its two halves.
fn ease(x: f32) -> f32 {
    let f = select(x, 2.0 - x, x > 1.0);
    return f * f * (3.0 - 2.0 * f);
}

/// How open the rift's eye is, at `t`.
fn blink(t: f32) -> f32 {
    let f = fract(t / 4.0);
    if f >= 0.44 && f < 0.48 {
        return 1.0 - 0.9 * smoothstep(0.0, 1.0, (f - 0.44) / 0.04);
    }
    if f >= 0.48 && f < 0.52 {
        return 0.1 + 0.9 * smoothstep(0.0, 1.0, (f - 0.48) / 0.04);
    }
    return 1.0;
}

/// The embers rising from the floor, a light added over everything: in lanes 16 pixels wide along their path,
/// each with places for a few, so a pixel looks at the three lanes it can see an ember of.
fn embers(q: vec2f, size: vec2f, s: f32, t: f32) -> vec3f {
    let lanes = world.embers.x;
    let per = u32(world.embers.y);
    let chance = world.embers.z;
    var light = vec3f(0.0);
    if per == 0u || q.y < size.y - 548.0 {
        return light;
    }
    let along = q.x - (60.0 / 520.0) * (size.y - q.y) + 0.05 * size.x;
    let first = max(i32(floor((along - 16.0) / 16.0)), 0);
    let last = min(i32(floor((along + 16.0) / 16.0)), i32(lanes) - 1);
    for (var lane = first; lane <= last; lane++) {
        for (var k = 0u; k < per; k++) {
            light += ember(q, size, s, t, u32(lane), k, chance);
        }
    }
    return light;
}

/// Ember `k` of `lane`, if there is one, at `q`.
fn ember(q: vec2f, size: vec2f, s: f32, t: f32, lane: u32, k: u32, chance: f32) -> vec3f {
    let h0 = hash(lane * 64u + k + 0x9e37u);
    if unit(h0) >= chance {
        return vec3f(0.0);
    }
    let h1 = hash(h0);
    let h2 = hash(h1);
    let h3 = hash(h2);
    let h4 = hash(h3);
    let width = 2.0 + 3.0 * unit(h2);
    let f = fract((t + 11.0 * unit(h4)) / (5.0 + 6.0 * unit(h3)));
    let at = vec2f((f32(lane) + unit(h1)) * 16.0 - 0.05 * size.x + 60.0 * f, size.y - 0.5 * width - 520.0 * f);
    let d = length(q - at);
    let k1 = 1.0 - 0.7 * f;
    if d > (0.5 * width + 2.0) * k1 + 9.0 * k1 {
        return vec3f(0.0);
    }
    var shown = 0.8 * (1.0 - f) / 0.3;
    if f < 0.1 {
        shown = f / 0.1;
    } else if f < 0.7 {
        shown = 1.0 - 0.2 * (f - 0.1) / 0.6;
    }
    let core = clamp((0.5 * width * k1 - d) * s + 0.5, 0.0, 1.0);
    let glow = 0.55 * blurred(d, (0.5 * width + 2.0) * k1, 6.0 * k1) * (1.0 - core);
    return (rgb(255.0, 194.0, 122.0) * core + rgb(255.0, 130.0, 60.0) * glow) * shown;
}

/// The edges reddened when the player's hit, `age` seconds ago, fading over 0.7 seconds: premultiplied.
fn hurt(q: vec2f, size: vec2f, age: f32) -> vec4f {
    if age < 0.0 || age >= 0.7 {
        return vec4f(0.0);
    }
    let f = 1.0 - age / 0.7;
    let d = length((q - 0.5 * size) / (0.5 * size * 1.4142135));
    return pm(rgb(255.0, 20.0, 50.0), 0.5 * clamp((d - 0.42) / 0.58, 0.0, 1.0) * f * f);
}

/// The edges darkened: premultiplied.
fn vignette(q: vec2f, size: vec2f) -> vec4f {
    let d = length((q - vec2f(0.5 * size.x, 0.48 * size.y)) / (vec2f(0.5 * size.x, 0.52 * size.y) * 1.4142135));
    return pm(rgb(3.0, 2.0, 10.0), 0.7 * clamp((d - 0.48) / 0.52, 0.0, 1.0));
}
