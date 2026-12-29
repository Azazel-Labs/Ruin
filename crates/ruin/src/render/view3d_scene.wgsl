// What a 3D view over a game's scene adds to view3d.wgsl: the scene's own depth, which fades what it hides
// and dashes the lines among it.

struct SceneDepth {
    // Where the view's content box is in the depth texture, in its texels: x, y, width, height.
    view: vec4f,
    // What makes a depth a share of a distance: 1 / (depth * decode.x + decode.y) is how far away it is. In an
    // orthographic view it's the distance itself.
    decode: vec2f,
    // How much still shows of what the scene hides.
    hidden: f32,
    // The samples in each of the depth texture's texels.
    samples: f32,
}

@group(1) @binding(0) var<uniform> scene: SceneDepth;
@group(1) @binding(1) var scene_depth: texture_depth_2d;
@group(1) @binding(2) var scene_depth_samples: texture_depth_multisampled_2d;

// What's this much farther than the scene, as a share of its distance (or of an orthographic view's height), is hidden, and between the two it fades: a line
// drawn on a surface is on it, however the depth is rounded.
const ON_SURFACE: f32 = 1e-3;
const BEHIND: f32 = 3e-3;

// How much of what's at `distance` shows in front of a scene whose depth there is `depth`.
fn in_front(distance: f32, depth: f32) -> f32 {
    let decoded = depth * scene.decode.x + scene.decode.y;
    // A share, and not a difference: a sky is infinitely far.
    var share = distance * decoded;
    if even() {
        share = 1.0 + (distance - decoded) * cam.right.w / cam.up.w;
    }
    return 1.0 - smoothstep(1.0 + ON_SURFACE, 1.0 + BEHIND, share);
}

// How much shows of what's drawn at `position` of the image, its depth reversed, where `hidden` does of what the scene hides.
fn shown(position: vec4f, hidden: f32) -> f32 {
    // Kept from infinity, which times a sky's share, nothing, isn't a number.
    var distance = cam.eye.w / max(position.z, 1e-20);
    if even() {
        distance = cam.eye.w + (1.0 - position.z) * cam.rise.w;
    }
    // The image may be a part of the view, or bigger or smaller than the game's.
    let middle = scene.view.xy + scene.view.zw * 0.5;
    let at = middle + (position.xy - cam.image.xy) * scene.view.w / cam.up.w;
    let first = vec2i(floor(scene.view.xy + 0.5));
    let last = vec2i(floor(scene.view.xy + scene.view.zw + 0.5)) - 1;
    var front = 0.0;
    let samples = i32(scene.samples);
    if samples > 1 {
        let most = vec2i(textureDimensions(scene_depth_samples)) - 1;
        let texel = clamp(vec2i(floor(at)), max(first, vec2i(0)), min(last, most));
        for (var k = 0; k < samples; k++) {
            front += in_front(distance, textureLoad(scene_depth_samples, texel, k)) / scene.samples;
        }
    } else {
        // Between the four texels round it, so that a scene drawn smaller than the page has no steps.
        let most = vec2i(textureDimensions(scene_depth)) - 1;
        let corner = floor(at - 0.5);
        let part = at - 0.5 - corner;
        for (var k = 0; k < 4; k++) {
            let step = vec2i(k & 1, k >> 1u);
            let weight = mix(1.0 - part, part, vec2f(step));
            let share = weight.x * weight.y;
            if share > 0.0 {
                let texel = clamp(vec2i(corner) + step, max(first, vec2i(0)), min(last, most));
                front += share * in_front(distance, textureLoad(scene_depth, texel, 0));
            }
        }
    }
    return mix(hidden, 1.0, front);
}

// What a flat shape shows: a line that fades behind the scene is dashed there. What's inside the scene's own shapes can't be
// told from what's behind them, whose far sides its depth doesn't have.
fn flat_shown(in: Flat) -> f32 {
    let mode = in.flags & 15u;
    let gap = (mode == LINE || mode == OUTLINE) && scene.hidden < 1.0 && in_gap(in);
    return shown(in.position, select(scene.hidden, 0.0, gap));
}

@fragment
fn fs_lit_in_scene(in: Lit) -> @location(0) vec4f {
    return lit(in) * shown(in.position, scene.hidden);
}

@fragment
fn fs_flat_in_scene(in: Flat) -> @location(0) vec4f {
    return inked(in) * flat_shown(in);
}

@fragment
fn fs_hidden_in_scene(in: Flat) -> @location(0) vec4f {
    return inked(whole_inside(in)) * flat_shown(in);
}
