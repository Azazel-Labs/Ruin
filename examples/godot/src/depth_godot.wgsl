// One sample of each pixel of a scene's depth, for the Mobile renderer, which doesn't make one of its samples itself.

@group(0) @binding(0) var samples: texture_multisampled_2d<f32>;

@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(samples, vec2<i32>(at.xy), 0).r, 0.0, 0.0, 1.0);
}
