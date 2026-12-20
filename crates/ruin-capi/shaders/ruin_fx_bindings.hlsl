// Ruin's effect shader: the binding, for ruin_fx.hlsl (the math, which declares what this defines). Compile the
// two as one source, the math first: #include "ruin_fx.hlsl" above this, or append this to it.
//
// This binds the uniform as the wgpu renderer does (fx_wgpu.wgsl): 32 bytes at binding 0 of group 0.
//
// - ruin_fx_vertex's position has +y up, as Direct3D, Metal and wgpu want. Vulkan's clip space has +y down:
//   define RUIN_CLIP_Y_DOWN (or flip the viewport) there.
// - The vertex inputs are `Inst`'s, one per instance, at semantics LOC0 to LOC4 (Vulkan locations 0 to 4): the
//   RUIN_BUFFER_EFFECTS records. Draw 6 vertices per instance, as a triangle list.
// - The output is premultiplied, to blend One, OneMinusSrcAlpha into a target that isn't sRGB.

// Vulkan's set and binding, for dxc -spirv and Slang (dxc warns about them otherwise).
#if defined(__spirv__) || defined(__SLANG__)
#define RUIN_VK_BINDING(b, s) [[vk::binding(b, s)]]
#else
#define RUIN_VK_BINDING(b, s)
#endif

RUIN_VK_BINDING(0, 0) cbuffer RuinFxGlobals : register(b0, space0) { Globals ruin_fx_globals_record; }

Globals ruin_fx_globals() { return ruin_fx_globals_record; }

Vary vs(uint vi : SV_VertexID, Inst i)
{
    Vary v = ruin_fx_vertex(vi, i);
#ifdef RUIN_CLIP_Y_DOWN
    v.pos.y = -v.pos.y;
#endif
    return v;
}

float4 fs(Vary v) : SV_Target0
{
    return ruin_fx_fragment(v);
}
