
// How the wgpu renderer gives world.wgsl its records, after paint.wgsl and paths.wgsl: paint_wgpu.wgsl's bindings, with the
// panel's place in the view and the scene's depth in a group of their own.

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> clips: array<Clip>;
@group(0) @binding(2) var<storage, read> stops: array<Stop>;
@group(0) @binding(3) var atlas: texture_2d_array<f32>;
@group(0) @binding(4) var<storage, read> xforms: array<Xform>;
@group(0) @binding(5) var<storage, read> colds: array<Cold>;
@group(0) @binding(6) var images: texture_2d<f32>;
@group(1) @binding(0) var layer: texture_2d<f32>;
@group(1) @binding(1) var mask_layer: texture_2d<f32>;
// Group 2 has the pictures with textures of their own (picture_one.wgsl, picture_many.wgsl).
@group(3) @binding(0) var<uniform> panel: World;
// The scene's depth, or the second when it has several samples: the one not used is a texel big.
@group(3) @binding(1) var scene_depth: texture_depth_2d;
@group(3) @binding(2) var scene_depths: texture_depth_multisampled_2d;

fn ruin_globals() -> Globals {
    return g;
}

fn ruin_clip_record(i: u32) -> Clip {
    return clips[i];
}

fn ruin_stop(i: u32) -> Stop {
    return stops[i];
}

fn ruin_xform_record(i: u32) -> Xform {
    return xforms[i];
}

fn ruin_cold(i: u32) -> Cold {
    return colds[i];
}

fn ruin_atlas(p: vec2<i32>) -> f32 {
    return textureLoad(atlas, vec2(p.x, p.y & 4095), p.y >> 12u, 0).r;
}

fn ruin_layer(p: vec2<i32>, source: u32) -> vec4<f32> {
    return textureLoad(layer, p, 0);
}

fn ruin_mask_layer(p: vec2<i32>) -> vec4<f32> {
    return textureLoad(mask_layer, p, 0);
}

fn ruin_world() -> World {
    return panel;
}

// How far away the scene is at texel p of its depth, and at those to its right, below it, and below that one: past the
// texture's sides, as at them.
fn ruin_world_depths(p: vec2<i32>) -> vec4<f32> {
    let one = vec2<i32>(textureDimensions(scene_depth)) - 1;
    let last = max(one, vec2<i32>(textureDimensions(scene_depths)) - 1);
    let a = clamp(p, vec2(0), last);
    let b = clamp(p + 1, vec2(0), last);
    var d = vec4(0.0);
    if all(one == last) {
        d = vec4(
            textureLoad(scene_depth, a, 0),
            textureLoad(scene_depth, vec2(b.x, a.y), 0),
            textureLoad(scene_depth, vec2(a.x, b.y), 0),
            textureLoad(scene_depth, b, 0),
        );
    } else {
        d = vec4(
            textureLoad(scene_depths, a, 0),
            textureLoad(scene_depths, vec2(b.x, a.y), 0),
            textureLoad(scene_depths, vec2(a.x, b.y), 0),
            textureLoad(scene_depths, b, 0),
        );
    }
    // Nothing is behind the far end, where the sum is 0.
    return 1.0 / max(d * panel.view.z + panel.view.w, vec4(1e-9));
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, inst: Instance) -> Varyings {
    return ruin_world_vertex(vi, inst);
}

@vertex
fn vs_mark(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    return ruin_world_mark_vertex(vi);
}

@fragment
fn fs_mark(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return ruin_world_mark_fragment(position);
}

struct Backdrop {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) through: u32,
}

// Over all of a backdrop's copy pass. The instance is the number of the transform that the backdrop's composite is drawn
// through.
@vertex
fn vs_backdrop(@builtin(vertex_index) vi: u32, @builtin(instance_index) through: u32) -> Backdrop {
    let p = vec2(f32((vi << 1u) & 2u), f32(vi & 2u));
    return Backdrop(vec4(p * 2.0 - 1.0, 0.0, 1.0), through);
}

// The scene's frame is bound as the layer.
@fragment
fn fs_backdrop(v: Backdrop) -> @location(0) vec4<f32> {
    let at = ruin_world_backdrop_pixel(v.through, v.position.xy + g.origin);
    if at.z <= 0.0 {
        return vec4(0.0);
    }
    let last = panel.page.zw - 1.0;
    let p = clamp(at.xy - 0.5, vec2(0.0), last);
    let i = floor(p);
    let f = p - i;
    let a = vec2<i32>(i + panel.view.xy);
    let b = vec2<i32>(min(i + 1.0, last) + panel.view.xy);
    let above = mix(textureLoad(layer, a, 0).rgb, textureLoad(layer, vec2(b.x, a.y), 0).rgb, f.x);
    let below = mix(textureLoad(layer, vec2(a.x, b.y), 0).rgb, textureLoad(layer, b, 0).rgb, f.x);
    return ruin_world_backdrop_color(mix(above, below, f.y));
}

@fragment
fn fs(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_fragment(v);
}

@fragment
fn fs_plain(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_plain_fragment(v);
}

@fragment
fn fs_plain_gradients(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_plain_gradients_fragment(v);
}

@fragment
fn fs_boxes(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_boxes_fragment(v);
}

@fragment
fn fs_gradients(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_gradients_fragment(v);
}

@fragment
fn fs_pictures(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_pictures_fragment(v);
}

@fragment
fn fs_path(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_path_fragment(v);
}
