// The paint shader's bindings: the ruin_* functions that ruin_paint.hlsl reads records through, over what RuinPainter.cs
// binds, and its vertex function. The fragment functions are the passes'.
//
// The buffers are ByteAddressBuffers and each record is loaded field by field, at the contract's strides (records.rs in
// ruin-capi). A draw's first instance comes as a constant, since SV_InstanceID counts from zero.

//
// With RUIN_WORLD the page is a panel in the scene (RuinWorld.shader): the math of that, ruin_world.hlsl, has a ruin_clip and
// a ruin_xform of its own, over the records.

#if defined(RUIN_WORLD) && !defined(UNITY_COLORSPACE_GAMMA)
// The scene is linear light.
#define RUIN_LINEAR_BLEND 1
#endif
#include "Packages/com.azazel-labs.ruin/Runtime/Shaders/ruin_paint.hlsl"
#if defined(RUIN_WORLD)
#include "Packages/com.azazel-labs.ruin/Runtime/Shaders/ruin_world.hlsl"
#define RUIN_CLIP ruin_clip_record
#define RUIN_XFORM ruin_xform_record
#else
#define RUIN_CLIP ruin_clip
#define RUIN_XFORM ruin_xform
#endif

ByteAddressBuffer _RuinInstances; // RuinInstance: rect (float4), head (uint4); 32 bytes
ByteAddressBuffer _RuinColors;    // one uint per instance
ByteAddressBuffer _RuinColds;     // RuinCold (or a transition's RuinTrack): 64 bytes
ByteAddressBuffer _RuinClips;     // RuinClip: 64 bytes
ByteAddressBuffer _RuinStops;     // RuinStop: 8 bytes
ByteAddressBuffer _RuinXforms;    // RuinXform: 64 bytes
ByteAddressBuffer _RuinGlobals;   // RuinGlobals, one per pass, 256 bytes apart
Texture2DArray<float4> _RuinAtlas; // R8 masks, 4096 of their rows to a layer (RUIN_ATLAS_LAYER_ROWS)
Texture2D<float4> _RuinImages;    // RGBA8, small pictures
Texture2D<float4> _RuinPicture;   // a bigger picture's own texture, or one of the game's (a small one when none)
Texture2D<float4> _RuinLayer;     // the composited pass's texture (a small transparent one when none)
Texture2D<float4> _RuinMask;      // the mask pass's texture (likewise)
int _RuinPictureLevel;            // the mip level of it to read
int _RuinPictureLast;             // the last row of that level when its first is the bottom one, else -1
int _RuinFirst;
int _RuinGlobalsAt;

Globals ruin_globals()
{
    Globals g;
    g.size = asfloat(_RuinGlobals.Load2(_RuinGlobalsAt));
    g.origin = asfloat(_RuinGlobals.Load2(_RuinGlobalsAt + 8));
    g.tracks = _RuinGlobals.Load(_RuinGlobalsAt + 16);
    g._end_pad_0 = 0;
    return g;
}

Clip RUIN_CLIP(uint i)
{
    const uint at = i * 64;
    Clip c;
    c.rect = asfloat(_RuinClips.Load4(at));
    c.radii = asfloat(_RuinClips.Load4(at + 16));
    c.bounds = asfloat(_RuinClips.Load4(at + 32));
    const uint4 tail = _RuinClips.Load4(at + 48);
    c.parent = tail.x;
    c.xform = tail.y;
    c.alpha = tail.z;
    c.flags = tail.w;
    return c;
}

Stop ruin_stop(uint i)
{
    const uint2 raw = _RuinStops.Load2(i * 8);
    Stop s;
    s.offset = asfloat(raw.x);
    s.color = raw.y;
    return s;
}

Xform RUIN_XFORM(uint i)
{
    const uint at = i * 64;
    Xform x;
    x.m = asfloat(_RuinXforms.Load4(at));
    x.t = asfloat(_RuinXforms.Load4(at + 16));
    x.im = asfloat(_RuinXforms.Load4(at + 32));
    x.it = asfloat(_RuinXforms.Load4(at + 48));
    return x;
}

Cold ruin_cold(uint i)
{
    const uint at = i * 64;
    Cold c;
    c.radii = asfloat(_RuinColds.Load4(at));
    c.aux0_ = asfloat(_RuinColds.Load4(at + 16));
    c.aux1_ = _RuinColds.Load4(at + 32);
    c.tail = _RuinColds.Load4(at + 48);
    return c;
}

float ruin_atlas(int2 p) { return _RuinAtlas.Load(int4(p.x, p.y & 4095, p.y >> 12, 0)).r; }
// Source 0 is the texture small pictures share; any other is the one picture a draw binds.
float4 ruin_image(int2 p, uint source)
{
    if (source != 0)
    {
        p.y = _RuinPictureLast >= 0 ? _RuinPictureLast - p.y : p.y;
        return _RuinPicture.Load(int3(p, _RuinPictureLevel));
    }
    return _RuinImages.Load(int3(p, 0));
}
float4 ruin_layer(int2 p, uint source) { return _RuinLayer.Load(int3(p, 0)); }
float4 ruin_mask_layer(int2 p) { return _RuinMask.Load(int3(p, 0)); }

Varyings Vertex(uint vertexId : SV_VertexID, uint instanceId : SV_InstanceID)
{
    const uint i = (uint)_RuinFirst + instanceId;
    Instance inst;
    inst.rect = asfloat(_RuinInstances.Load4(i * 32));
    inst.head = _RuinInstances.Load4(i * 32 + 16);
    inst.color = _RuinColors.Load(i * 4);
#if defined(RUIN_WORLD)
    Varyings v = ruin_world_vertex(vertexId, inst);
    v.position = RuinInView(v.position);
#else
    Varyings v = ruin_vertex(vertexId, inst);
    v.position = RuinPlace(v.position);
#endif
    return v;
}
