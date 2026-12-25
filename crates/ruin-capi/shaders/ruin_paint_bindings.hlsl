// Ruin's paint shader: the bindings, for ruin_paint.hlsl (the math, which declares what this defines). Compile
// the two as one source, the math first: #include "ruin_paint.hlsl" above this, or append this to it.
//
// These bind the records as the wgpu renderer does (paint_wgpu.wgsl): a register's number and [[vk::binding]] are
// the binding, and its space the bind group (the descriptor set). An engine that fetches records
// its own way (bindless, buffer addresses, push constants) writes its own accessors and keeps the math.
//
// - ruin_vertex's position has +y up, as Direct3D, Metal and wgpu want. Vulkan's clip space has +y down: define
//   RUIN_CLIP_Y_DOWN (or flip the viewport) there.
// - The vertex inputs are `Instance`'s, one per instance, at semantics LOC0 to LOC2 (Vulkan locations 0 to 2):
//   ruin.h's RUIN_BUFFER_INSTANCES and RUIN_BUFFER_COLORS records. Draw 4 vertices per instance, as a strip.
// - The output is premultiplied, to blend One, OneMinusSrcAlpha into a target that isn't sRGB.

// Vulkan's set and binding, for dxc -spirv and Slang (dxc warns about them otherwise).
#if defined(__spirv__) || defined(__SLANG__)
#define RUIN_VK_BINDING(b, s) [[vk::binding(b, s)]]
#else
#define RUIN_VK_BINDING(b, s)
#endif

RUIN_VK_BINDING(0, 0) cbuffer RuinGlobals : register(b0, space0) { Globals ruin_globals_record; }
RUIN_VK_BINDING(1, 0) StructuredBuffer<Clip> ruin_clips : register(t1, space0);
RUIN_VK_BINDING(2, 0) StructuredBuffer<Stop> ruin_stops : register(t2, space0);
RUIN_VK_BINDING(3, 0) Texture2DArray<float4> ruin_atlas_texture : register(t3, space0);
RUIN_VK_BINDING(4, 0) StructuredBuffer<Xform> ruin_xforms : register(t4, space0);
RUIN_VK_BINDING(5, 0) StructuredBuffer<Cold> ruin_colds : register(t5, space0);
RUIN_VK_BINDING(6, 0) Texture2D<float4> ruin_image_texture : register(t6, space0);
#if RUIN_HDR
// The colors past white: RUIN_BINDING_LIGHTS.
RUIN_VK_BINDING(7, 0) Texture2D<float4> ruin_lights_texture : register(t7, space0);
#endif
RUIN_VK_BINDING(0, 1) Texture2D<float4> ruin_layer_texture : register(t0, space1);
RUIN_VK_BINDING(1, 1) Texture2D<float4> ruin_mask_texture : register(t1, space1);
// The one picture a draw's IMAGE instances read when they aren't the atlas's: RUIN_GROUP_PICTURE.
RUIN_VK_BINDING(0, 2) Texture2D<float4> ruin_picture_texture : register(t0, space2);
// Filters linearly and clamps at the edges.
RUIN_VK_BINDING(1, 2) SamplerState ruin_picture_sampler : register(s1, space2);

Globals ruin_globals() { return ruin_globals_record; }
Clip ruin_clip(uint i) { return ruin_clips[i]; }
Stop ruin_stop(uint i) { return ruin_stops[i]; }
Xform ruin_xform(uint i) { return ruin_xforms[i]; }
Cold ruin_cold(uint i) { return ruin_colds[i]; }
// 4096 rows of p.y are a layer (RUIN_ATLAS_LAYER_ROWS).
float ruin_atlas(int2 p) { return ruin_atlas_texture.Load(int4(p.x, p.y & 4095, p.y >> 12, 0)).r; }
// Source 0 is the image atlas, and any other the picture this draw has bound (RUIN_ITEM_IMAGE's texture).
float4 ruin_image(int2 p, uint source)
{
    if (source != 0)
    {
        return ruin_picture_texture.Load(int3(p, 0));
    }
    return ruin_image_texture.Load(int3(p, 0));
}
// The picture at p, in texels, blended between those around. With RUIN_PICTURE defined above both files, the GPU does it in
// one read; without, the math has its own, of ruin_image.
#ifdef RUIN_PICTURE
float4 ruin_picture(float2 p, uint source)
{
    float2 size;
    ruin_picture_texture.GetDimensions(size.x, size.y);
    return ruin_picture_texture.SampleLevel(ruin_picture_sampler, p / size, 0);
}
}
#endif

#if RUIN_HDR
// 256 colors to a row (RUIN_LIGHTS_WIDTH).
float4 ruin_light(uint i) { return ruin_lights_texture.Load(int3(i & 255, i >> 8, 0)); }
#endif
float4 ruin_layer(int2 p, uint source) { return ruin_layer_texture.Load(int3(p, 0)); }
float4 ruin_mask_layer(int2 p) { return ruin_mask_texture.Load(int3(p, 0)); }

Varyings vs(uint vi : SV_VertexID, Instance inst)
{
    Varyings v = ruin_vertex(vi, inst);
#ifdef RUIN_CLIP_Y_DOWN
    v.position.y = -v.position.y;
#endif
    return v;
}

float4 fs(Varyings v) : SV_Target0
{
    return ruin_fragment(v);
}
