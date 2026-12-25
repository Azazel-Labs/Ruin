
// How the wgpu renderer gives paint.wgsl its records: the bindings, the accessors the math reads them through,
// and the entry points. An engine with its own way of binding them replaces this part and keeps the math (the C
// API gives both, and the math as HLSL: ruin.h `ruin_shader_hlsl`).

@group(0) @binding(0) var<uniform> g: Globals;
@group(0) @binding(1) var<storage, read> clips: array<Clip>;
@group(0) @binding(2) var<storage, read> stops: array<Stop>;
@group(0) @binding(3) var atlas: texture_2d_array<f32>;
@group(0) @binding(4) var<storage, read> xforms: array<Xform>;
@group(0) @binding(5) var<storage, read> colds: array<Cold>;
// Icons' mip levels, premultiplied and sRGB-encoded, and glyphs' distance fields (lib.rs `ImageAtlas`).
@group(0) @binding(6) var images: texture_2d<f32>;
@group(1) @binding(0) var layer: texture_2d<f32>;
// A mask's layer, for what it masks (MASKED).
@group(1) @binding(1) var mask_layer: texture_2d<f32>;
// The picture being drawn that has a texture of its own (textures.rs).
@group(2) @binding(0) var picture: texture_2d<f32>;

fn ruin_globals() -> Globals {
    return g;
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

// The glyph and mask atlas's coverage at texel p: 4096 rows of p.y are a layer of its texture array (atlas.rs
// `ATLAS_LAYER_ROWS`).
fn ruin_atlas(p: vec2<i32>) -> f32 {
    return textureLoad(atlas, vec2(p.x, p.y & 4095), p.y >> 12u, 0).r;
}

// A texel of the picture's texture that source names, bound for the draw, or of the image atlas, which 0 names.
fn ruin_image(p: vec2<i32>, source: u32) -> vec4<f32> {
    if source != 0u {
        return textureLoad(picture, p, 0);
    }
    return textureLoad(images, p, 0);
}

// The texture of the layer or host canvas being drawn.
fn ruin_layer(p: vec2<i32>, source: u32) -> vec4<f32> {
    return textureLoad(layer, p, 0);
}

fn ruin_mask_layer(p: vec2<i32>) -> vec4<f32> {
    return textureLoad(mask_layer, p, 0);
}

@fragment
fn fs_plain(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_plain_fragment(v);
}

@vertex
fn vs(@builtin(vertex_index) vi: u32, inst: Instance) -> Varyings {
    return ruin_vertex(vi, inst);
}

// Draws anything, for hosts that make one pipeline from this shader. Ruin's own renderer makes one from each of the
// others instead.
@fragment
fn fs(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_fragment(v);
}

@fragment
fn fs_clipped(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_clipped_fragment(v);
}

@fragment
fn fs_clipped_filter(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_clipped_filter_fragment(v);
}

@fragment
fn fs_filter(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_filter_fragment(v);
}

@fragment
fn fs_page(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_page_fragment(v);
}

@fragment
fn fs_path(v: Varyings) -> @location(0) vec4<f32> {
    return ruin_path_fragment(v);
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
