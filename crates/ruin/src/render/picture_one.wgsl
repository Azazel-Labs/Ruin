
// The picture being drawn that has a texture of its own (textures.rs), for a GPU that binds one at a time.
@group(2) @binding(0) var picture: texture_2d<f32>;
@group(2) @binding(1) var smooth_sampler: sampler;

// The picture's texture that source names at p, in texels, blended between the texels around.
fn ruin_picture(p: vec2<f32>, source: u32) -> vec4<f32> {
    return textureSampleLevel(picture, smooth_sampler, p / vec2<f32>(textureDimensions(picture)), 0.0);
}

// A texel of the picture's texture that source names, bound for the draw, or of the image atlas, which 0 names.
fn ruin_image(p: vec2<i32>, source: u32) -> vec4<f32> {
    if source != 0u {
        return textureLoad(picture, p, 0);
    }
    return textureLoad(images, p, 0);
}
