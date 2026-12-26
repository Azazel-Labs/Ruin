
// Godot's bindings for Ruin's paint math (ruin::render::SHADER_CORE, which comes before this file): the
// accessors the math reads its records through, defined in RenderingDevice's binding model, and the entry points.
// shader.rs translates the two to SPIR-V with naga, for RDShaderSPIRV.
//
// RenderingDevice has no dynamic offsets and no first instance in its draws, so where wgpu binds the globals at a
// dynamic offset and steps vertex buffers from the first instance, this reads every record from storage buffers
// and takes the pass's globals and the draw's first instance from the immediate (push constant) data.

// One pass's globals, as RUIN_BUFFER_GLOBALS holds them: GLOBALS_STRIDE (256) bytes apart.
struct GlobalsSlot {
    g: Globals,
    pad: array<u32, 58>,
}

// An instance as RUIN_BUFFER_INSTANCES holds it, 32 bytes; its color is in RUIN_BUFFER_COLORS.
struct InstanceRecord {
    rect: vec4<f32>,
    head: vec4<u32>,
}

// What each draw sets: its first instance, its pass's globals (globals_offset / 256), and its first vertex: 0 for a
// quad's four, 4 for the ten of a ring around what's hollow.
struct Draw {
    first: u32,
    globals: u32,
    vertex: u32,
    pad: u32,
}

@group(0) @binding(0) var<storage, read> globals: array<GlobalsSlot>;
@group(0) @binding(1) var<storage, read> clips: array<Clip>;
@group(0) @binding(2) var<storage, read> stops: array<Stop>;
@group(0) @binding(3) var atlas: texture_2d_array<f32>;
@group(0) @binding(4) var<storage, read> xforms: array<Xform>;
@group(0) @binding(5) var<storage, read> colds: array<Cold>;
@group(0) @binding(6) var images: texture_2d<f32>;
@group(0) @binding(7) var<storage, read> instances: array<InstanceRecord>;
@group(0) @binding(8) var<storage, read> colors: array<u32>;
@group(1) @binding(0) var layer: texture_2d<f32>;
@group(1) @binding(1) var mask_layer: texture_2d<f32>;
@group(2) @binding(0) var picture: texture_2d<f32>;

var<immediate> draw: Draw;

fn ruin_globals() -> Globals {
    return globals[draw.globals].g;
}

fn ruin_clip(i: u32) -> Clip {
    return clips[i];
}

fn ruin_stop(i: u32) -> Stop {
    return stops[i];
}

fn ruin_xform(i: u32) -> Xform {
    return xforms[i];
}

fn ruin_cold(i: u32) -> Cold {
    return colds[i];
}

// 4096 rows of p.y are a layer (render::ATLAS_LAYER_ROWS).
fn ruin_atlas(p: vec2<i32>) -> f32 {
    return textureLoad(atlas, vec2(p.x, p.y & 4095), p.y >> 12u, 0).r;
}

// The picture's own texture, bound for the draw, or for 0 the image atlas.
fn ruin_image(p: vec2<i32>, source: u32) -> vec4<f32> {
    if source != 0u {
        return textureLoad(picture, p, 0);
    }
    return textureLoad(images, p, 0);
}

// The picture's texture at p, in texels, blended between the four around.
fn ruin_picture(p: vec2<f32>, source: u32) -> vec4<f32> {
    let at = floor(p - 0.5);
    let f = p - 0.5 - at;
    let i = vec2<i32>(at);
    let top = mix(ruin_image(i, source), ruin_image(i + vec2(1, 0), source), f.x);
    let bottom = mix(ruin_image(i + vec2(0, 1), source), ruin_image(i + vec2(1, 1), source), f.x);
    return mix(top, bottom, f.y);
}

fn ruin_layer(p: vec2<i32>, source: u32) -> vec4<f32> {
    return textureLoad(layer, p, 0);
}

fn ruin_mask_layer(p: vec2<i32>) -> vec4<f32> {
    return textureLoad(mask_layer, p, 0);
}

// The targets these draw into blend in sRGB.
fn ruin_linear_blend() -> bool {
    return false;
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Varyings {
    let k = draw.first + ii;
    let record = instances[k];
    var inst: Instance;
    inst.rect = record.rect;
    inst.head = record.head;
    inst.color = colors[k];
    var v = ruin_vertex(draw.vertex + vi, inst);
    // Ruin's clip space has +y up; RenderingDevice's, Vulkan's, has +y down (Godot's other drivers follow it).
    v.position.y = -v.position.y;
    return v;
}

// Each part of the paint shader is a shader of its own (src/gpu/programs.rs).

@fragment
fn fs_plain(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_plain_fragment(v);
}

@fragment
fn fs_path(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_path_fragment(v);
}

@fragment
fn fs_filter(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_filter_fragment(v);
}

@fragment
fn fs_boxes(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_boxes_fragment(v);
}

@fragment
fn fs_gradients(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_gradients_fragment(v);
}

@fragment
fn fs_pictures(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_pictures_fragment(v);
}

@fragment
fn fs_page(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_page_fragment(v);
}

@fragment
fn fs_clipped(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_clipped_fragment(v);
}

@fragment
fn fs_clipped_filter(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_clipped_filter_fragment(v);
}
