
// Colors brighter than white (lights.rs): what an HDR renderer's paint shader has beside the rest. A color whose alpha
// is a 255th names one of these: straight, sRGB-encoded, going on past 1 along its curve.
@group(0) @binding(7) var lights: texture_2d<f32>;

fn ruin_light(c: u32) -> vec4<f32> {
    if (c >> 24u) == 1u {
        return textureLoad(lights, vec2<i32>(vec2(c & 0xffu, (c >> 8u) & 0xffffu)), 0);
    }
    return unpack4x8unorm(c);
}
