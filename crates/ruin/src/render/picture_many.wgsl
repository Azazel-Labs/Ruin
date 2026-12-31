
// The pictures with textures of their own (textures.rs), 128 at a time (textures.rs `PAGE`), for a GPU whose shaders
// choose among bound textures (bindless).
@group(2) @binding(0) var pictures: binding_array<texture_2d<f32>, 128>;
@group(2) @binding(1) var smooth_sampler: sampler;

// The picture's texture that source names at p, in texels, blended between the texels around.
fn ruin_picture(p: vec2<f32>, source: u32) -> vec4<f32> {
    let slot = ((source & 262143u) - 1u) % 128u;
    return textureSampleLevel(pictures[slot], smooth_sampler, p / vec2<f32>(textureDimensions(pictures[slot])), 0.0);
}

// A texel of the picture's texture that source names, among those bound for the draw, or of the image atlas, which 0
// names. The low bits of a texture's id are its slot (textures.rs `SLOT_BITS`).
fn ruin_image(p: vec2<i32>, source: u32) -> vec4<f32> {
    if source != 0u {
        return textureLoad(pictures[((source & 262143u) - 1u) % 128u], p, 0);
    }
    return textureLoad(images, p, 0);
}
