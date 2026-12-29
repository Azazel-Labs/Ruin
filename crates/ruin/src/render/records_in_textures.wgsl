// The records out of textures, for a GPU whose shaders read no storage buffers (WebGL 2, OpenGL ES 3.0): gpu/records.rs
// binds these in place of the buffers paint_wgpu.wgsl and world_wgpu.wgsl have, and has their accessors read from here.
// A texel is 16 of a buffer's bytes, as they are, and a row has 1024 (records.rs `WIDTH`): 256 records of 64 bytes, or
// 2048 stops.

fn clip_at(i: u32) -> Clip {
    let p = vec2<i32>(vec2((i & 255u) << 2u, i >> 8u));
    let c = textureLoad(clips, p + vec2(3, 0), 0);
    return Clip(
        bitcast<vec4<f32>>(textureLoad(clips, p, 0)),
        bitcast<vec4<f32>>(textureLoad(clips, p + vec2(1, 0), 0)),
        bitcast<vec4<f32>>(textureLoad(clips, p + vec2(2, 0), 0)),
        c.x,
        c.y,
        c.z,
        c.w,
    );
}

fn stop_at(i: u32) -> Stop {
    let two = textureLoad(stops, vec2<i32>(vec2((i >> 1u) & 1023u, i >> 11u)), 0);
    let one = select(two.xy, two.zw, (i & 1u) == 1u);
    return Stop(bitcast<f32>(one.x), one.y);
}

fn xform_at(i: u32) -> Xform {
    let p = vec2<i32>(vec2((i & 255u) << 2u, i >> 8u));
    return Xform(
        bitcast<vec4<f32>>(textureLoad(xforms, p, 0)),
        bitcast<vec4<f32>>(textureLoad(xforms, p + vec2(1, 0), 0)),
        bitcast<vec4<f32>>(textureLoad(xforms, p + vec2(2, 0), 0)),
        bitcast<vec4<f32>>(textureLoad(xforms, p + vec2(3, 0), 0)),
    );
}

fn cold_at(i: u32) -> Cold {
    let p = vec2<i32>(vec2((i & 255u) << 2u, i >> 8u));
    return Cold(
        bitcast<vec4<f32>>(textureLoad(colds, p, 0)),
        bitcast<vec4<f32>>(textureLoad(colds, p + vec2(1, 0), 0)),
        textureLoad(colds, p + vec2(2, 0), 0),
        textureLoad(colds, p + vec2(3, 0), 0),
    );
}

// `pack4x8unorm`, which GLSL has from 4.0 and ES 3.1.
fn pack_color(c: vec4<f32>) -> u32 {
    let b = vec4<u32>(floor(clamp(c, vec4(0.0), vec4(1.0)) * 255.0 + 0.5));
    return b.x | (b.y << 8u) | (b.z << 16u) | (b.w << 24u);
}
