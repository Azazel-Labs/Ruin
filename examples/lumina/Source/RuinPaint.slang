// Ruin's paint shader for Lumina: the bindings. The math is Ruin's own, from the C API: RuinBackend.h compiles
// ruin_shader_hlsl() (ruin_paint.hlsl, naga's translation of paint.wgsl) followed by this file. The math reads
// records through the ruin_* functions it declares; this file defines them in Lumina's binding model, which has
// no vertex buffers or per-draw bind groups. Draws refer to immutable root data (FRuinArgs) through the push
// constant: device addresses of Ruin's buffers and bindless heap slots of its textures. Repeated complete
// tuples can share one block within a backend Draw invocation.
//
// With RUIN_WORLD defined, RuinWorld.slang follows it: the bindings and entries of a page in a world.
//
// The bindings are Lumina's ABI, written out rather than imported (`import RHI;` needs the engine's virtual file
// system mounted, which a bare host like this one doesn't have): the push constant is FRootConstants, the sampled
// heap is set 0 binding 1.

[[vk::binding(1, 0)]] Texture2D TextureHeap[];
[[vk::binding(1, 0)]] Texture2DArray TextureArrayHeap[]; // the same heap

struct FRootConstants
{
    uint64_t Args;
    uint64_t SceneRoot;
    uint64_t SceneData;
    uint64_t Instances;
    uint64_t Lights;
};
[[vk::push_constant]] FRootConstants Root;

// One draw's root data. Mirrors PaintArgs in DrawRoots.h.
struct FRuinArgs
{
    uint64_t Instances;   // RUIN_BUFFER_INSTANCES: RuinInstance, 32 bytes each
    uint64_t Colors;      // RUIN_BUFFER_COLORS: uint each
    uint64_t Colds;       // RUIN_BUFFER_COLDS: 64-byte Cold slots; a Track occupies two slots
    uint64_t Clips;       // RUIN_BUFFER_CLIPS: Clip, 64 bytes each
    uint64_t Stops;       // RUIN_BUFFER_STOPS: Stop, 8 bytes each
    uint64_t Xforms;      // RUIN_BUFFER_XFORMS: Xform, 64 bytes each
    uint64_t Globals;     // this pass's Globals: RUIN_BUFFER_GLOBALS plus the pass's globals_offset
    uint64_t Selectors;   // optional primary texture heap slot per global instance index
    uint     Atlas;       // heap slots: the R8 mask atlas, the RGBA8 atlas of small images,
    uint     Images;
    uint     Layer;       // and the composite's layer and mask textures (a 1 by 1 texture when unused)
    uint     MaskLayer;
    uint     Picture;     // the bigger picture this draw reads, or the engine's texture
    uint     Reserved;
};

FRuinArgs* Args() { return (FRuinArgs*)Root.Args; }

// An instance as RUIN_BUFFER_INSTANCES holds it; its color is in RUIN_BUFFER_COLORS.
struct FRuinInstance
{
    float4 Rect;
    uint4 Head;
};

Globals ruin_globals() { return *((Globals*)Args().Globals); }
Stop ruin_stop(uint i) { return ((Stop*)Args().Stops)[i]; }
#ifdef RUIN_WORLD
// The world's math has ruin_xform and ruin_clip of its own, over these: what each pixel sees of a panel.
Clip ruin_clip_record(uint i) { return ((Clip*)Args().Clips)[i]; }
Xform ruin_xform_record(uint i) { return ((Xform*)Args().Xforms)[i]; }
#else
Clip ruin_clip(uint i) { return ((Clip*)Args().Clips)[i]; }
Xform ruin_xform(uint i) { return ((Xform*)Args().Xforms)[i]; }
#endif
Cold ruin_cold(uint i) { return ((Cold*)Args().Colds)[i]; }
// 4096 rows of p.y are a layer (RUIN_ATLAS_LAYER_ROWS).
float ruin_atlas(int2 p) { return TextureArrayHeap[Args().Atlas].Load(int4(p.x, p.y & 4095, p.y >> 12, 0)).r; }
float4 ruin_image(int2 p, uint source)
{
#ifdef RUIN_BINDLESS_TEXTURES
    return TextureHeap[NonUniformResourceIndex(source)].Load(int3(p, 0));
#else
    return TextureHeap[source != 0 ? Args().Picture : Args().Images].Load(int3(p, 0));
#endif
}
float4 ruin_layer(int2 p, uint source)
{
#ifdef RUIN_BINDLESS_TEXTURES
    return TextureHeap[NonUniformResourceIndex(source)].Load(int3(p, 0));
#else
    return TextureHeap[Args().Layer].Load(int3(p, 0));
#endif
}
float4 ruin_mask_layer(int2 p) { return TextureHeap[Args().MaskLayer].Load(int3(p, 0)); }

Instance RuinInstanceAt(uint ii)
{
    FRuinInstance Record = ((FRuinInstance*)Args().Instances)[ii];
    Instance inst;
    inst.rect = Record.Rect;
    inst.head = Record.Head;
    inst.color = ((uint*)Args().Colors)[ii];
    return inst;
}

#ifndef RUIN_WORLD
[shader("vertex")]
Varyings vs(uint vi : SV_VulkanVertexID, uint ii : SV_VulkanInstanceID)
{
    Instance inst = RuinInstanceAt(ii);
    Varyings v = ruin_vertex(vi, inst);
#ifdef RUIN_BINDLESS_TEXTURES
    // tail.z is reserved by the portable math. Flat interpolation carries the
    // selected primary texture to each fragment. Masks keep their per-draw bindings,
    // and distance-field glyphs always sample the image atlas.
    uint kind = inst.head.x & 0xffffu;
    bool layer = kind == LAYER || kind == BLUR || kind == HOST;
    // Without selectors, an image that names a texture of its own reads the draw's.
    uint picture = kind == IMAGE && v.tail.z != 0 ? Args().Picture : Args().Images;
    v.tail.z = (layer || kind == MASKED) ? Args().Layer : picture;
    if ((kind == IMAGE || layer) && Args().Selectors != 0)
        v.tail.z = ((uint*)Args().Selectors)[ii];
#endif
    // Ruin's clip space has +y up; Vulkan's has +y down.
    v.position.y = -v.position.y;
    return v;
}

[shader("fragment")]
float4 fs(Varyings v) : SV_Target0
{
    return ruin_fragment(v);
}
#endif
