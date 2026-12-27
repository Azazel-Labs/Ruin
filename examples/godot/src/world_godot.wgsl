// What draws a page straight into Godot's 3D scene, after Ruin's paint math, its world math (ruin::render::WORLD_CORE) and
// paint_godot.wgsl's bindings and accessors, where build.rs has made of `ruin_xform` and `ruin_clip` the records that the
// world math reads.

// Where the panel stands, as `ruin::render::WorldView::record` has it. It's too big for immediate data.
@group(3) @binding(0) var<storage, read> panel: World;
// The scene's depth, one sample a pixel.
@group(3) @binding(1) var scene_depth: texture_2d<f32>;

fn ruin_world() -> World {
    return panel;
}

// How far away the scene is at texel p of its depth, and at those to its right, below it, and below that one: past the
// texture's sides, as at them.
fn ruin_world_depths(p: vec2<i32>) -> vec4<f32> {
    let last = vec2<i32>(textureDimensions(scene_depth)) - 1;
    let a = clamp(p, vec2(0), last);
    let b = clamp(p + 1, vec2(0), last);
    let d = vec4(
        textureLoad(scene_depth, a, 0).r,
        textureLoad(scene_depth, vec2(b.x, a.y), 0).r,
        textureLoad(scene_depth, vec2(a.x, b.y), 0).r,
        textureLoad(scene_depth, b, 0).r,
    );
    // Nothing is behind the far end, where the sum is 0.
    return 1.0 / max(d * panel.view.z + panel.view.w, vec4(1e-9));
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Varyings {
    let k = draw.first + ii;
    let record = instances[k];
    var inst: Instance;
    inst.rect = record.rect;
    inst.head = record.head;
    inst.color = colors[k];
    var v = ruin_world_vertex(vi, inst);
    v.position.y = -v.position.y;
    return v;
}

@vertex
fn vs_mark(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let at = ruin_world_mark_vertex(vi);
    return vec4(at.x, -at.y, at.zw);
}

// Over all of a backdrop's copy pass.
@vertex
fn vs_backdrop(@builtin(vertex_index) vi: u32) -> @builtin(position) vec4<f32> {
    let p = vec2(f32((vi << 1u) & 2u), f32(vi & 2u));
    return vec4(p * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_fragment(v);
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

@fragment
fn fs_plain(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_plain_fragment(v);
}

@fragment
fn fs_plain_gradients(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_world_plain_gradients_fragment(v);
}

@fragment
fn fs_mark(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    return ruin_world_mark_fragment(position);
}

// What the scene has under a pixel of a backdrop's copy pass. The scene's frame is bound as the layer, and the draw's `first`
// is the number of the transform that the backdrop's composite is drawn through.
@fragment
fn fs_backdrop(@builtin(position) position: vec4<f32>) -> @location(0) vec4<f32> {
    let at = ruin_world_backdrop_pixel(draw.first, position.xy + ruin_globals().origin);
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
