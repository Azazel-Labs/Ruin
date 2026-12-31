// The 3D views' shader in Unity: what ruin_view3d.hlsl's entry points take, read from what RuinViews.cs binds, and the
// vertex and fragment functions of RuinView3D.shader's passes.
//
// Unity's procedural draws have no vertex buffers, so a vertex and its instance are loaded from ByteAddressBuffers, at the
// strides of ruin.h's "3D views on the backend's GPU".

#define RUIN_OWN_UNIFORMS
#define far_sides _RuinFarSides
#include "Packages/com.azazel-labs.ruin/Runtime/Shaders/ruin_view3d.hlsl"

ByteAddressBuffer _RuinVertices;
ByteAddressBuffer _RuinPlaced;    // the instances
ByteAddressBuffer _RuinIndices;   // 32 bits each
float4 _RuinCamera[10];           // a call's uniforms
int _RuinVerticesAt;              // the byte that vertex 0 starts at
int _RuinPlacedAt;                // and instance 0
int _RuinIndexAt;                 // the first index, when the draw has no index buffer; else -1
// From the depth the shader gives, 1 at the near plane and 0 far away, to this graphics API's: times x, and y of w.
float4 _RuinDepthRange;

void RuinSetCamera()
{
    cam.eye = _RuinCamera[0];
    cam.right = _RuinCamera[1];
    cam.up = _RuinCamera[2];
    cam.forward = _RuinCamera[3];
    cam.image = _RuinCamera[4];
    cam.at = _RuinCamera[5];
    cam.across = _RuinCamera[6];
    cam.rise = _RuinCamera[7];
    cam.deep = _RuinCamera[8];
    cam.turn = _RuinCamera[9];
}

// Where vertex `id` of a draw starts, when each takes `stride` bytes.
uint RuinVertexAt(uint id, uint stride)
{
    const uint i = _RuinIndexAt < 0 ? id : _RuinIndices.Load(((uint)_RuinIndexAt + id) * 4);
    return (uint)_RuinVerticesAt + i * stride;
}

float4 RuinPlaced(uint instance, uint stride, uint row)
{
    return asfloat(_RuinPlaced.Load4((uint)_RuinPlacedAt + instance * stride + row * 16));
}

float4 RuinPlace3D(float4 position)
{
    position.z = position.z * _RuinDepthRange.x + position.w * _RuinDepthRange.y;
    return RuinPlace(position);
}

float4 RuinUnorm(uint c)
{
    return ((c >> uint4(0, 8, 16, 24)) & 0xff) / 255.0;
}

float4 RuinSnorm(uint c)
{
    return max((int4)(c << uint4(24, 16, 8, 0)) >> 24, -127) / 127.0;
}

// Whether the triangle at `world`, whose outside is where `normal` points, is turned to the eye. Which way round one is drawn
// depends on the graphics API and on what's drawn into, so the way it faces is worked out from its normal instead.
bool RuinNear(float3 world, float3 normal)
{
    float3 out_of = cross(ddx(world), ddy(world));
    out_of = dot(out_of, normal) < 0 ? -out_of : out_of;
    return dot(out_of, toward_eye(world)) > 0;
}

#if defined(RUIN_BLOCK) && defined(RUIN_FAR)

// The faces turned away, which the shader leaves alone of the others.
float4 Vertex(uint id : SV_VertexID, uint instance : SV_InstanceID) : SV_Position
{
    RuinSetCamera();
    const uint at = RuinVertexAt(id, 24);
    return RuinPlace3D(vs_block_far(asfloat(_RuinVertices.Load3(at)), asfloat(_RuinVertices.Load3(at + 12)),
        RuinPlaced(instance, 96, 0), RuinPlaced(instance, 96, 1), RuinPlaced(instance, 96, 2),
        RuinPlaced(instance, 96, 3), RuinPlaced(instance, 96, 4), RuinPlaced(instance, 96, 5)).position_7);
}

void Fragment()
{
}

#elif defined(RUIN_MESH) && defined(RUIN_FAR)

struct RuinEnd
{
    float4 position : SV_Position;
    float3 world : TEXCOORD0;
    float3 normal : TEXCOORD1;
    // 1 for a mesh with an inside, whose near side isn't where it ends.
    nointerpolation float closed : TEXCOORD2;
};

RuinEnd Vertex(uint id : SV_VertexID)
{
    RuinSetCamera();
    const uint at = RuinVertexAt(id, 24);
    const uint3 packed = _RuinVertices.Load3(at + 12);
    VertexOutput_vs_mesh v = vs_mesh(
        asfloat(_RuinVertices.Load3(at)), RuinUnorm(packed.x), RuinSnorm(packed.y), RuinSnorm(packed.z));
    RuinEnd end;
    end.position = RuinPlace3D(v.position_2);
    end.world = v.world_2;
    end.normal = v.normal_4;
    end.closed = RuinSnorm(packed.y).w;
    return end;
}

void Fragment(RuinEnd v)
{
    RuinSetCamera();
    if (v.closed > 0.5 && RuinNear(v.world, v.normal))
    {
        discard;
    }
}

#elif defined(RUIN_BLOCK)

VertexOutput_vs_block Vertex(uint id : SV_VertexID, uint instance : SV_InstanceID)
{
    RuinSetCamera();
    const uint at = RuinVertexAt(id, 24);
    VertexOutput_vs_block v = vs_block(asfloat(_RuinVertices.Load3(at)), asfloat(_RuinVertices.Load3(at + 12)),
        RuinPlaced(instance, 96, 0), RuinPlaced(instance, 96, 1), RuinPlaced(instance, 96, 2),
        RuinPlaced(instance, 96, 3), RuinPlaced(instance, 96, 4), RuinPlaced(instance, 96, 5));
    v.position_1 = RuinPlace3D(v.position_1);
    return v;
}

#elif defined(RUIN_ROUND)

VertexOutput_vs_round Vertex(uint id : SV_VertexID, uint instance : SV_InstanceID)
{
    RuinSetCamera();
    VertexOutput_vs_round v = vs_round(asfloat(_RuinVertices.Load4(RuinVertexAt(id, 16))),
        RuinPlaced(instance, 64, 0), RuinPlaced(instance, 64, 1), RuinPlaced(instance, 64, 2),
        RuinPlaced(instance, 64, 3));
    v.position = RuinPlace3D(v.position);
    return v;
}

#elif defined(RUIN_MESH)

VertexOutput_vs_mesh Vertex(uint id : SV_VertexID)
{
    RuinSetCamera();
    const uint at = RuinVertexAt(id, 24);
    const uint3 packed = _RuinVertices.Load3(at + 12);
    VertexOutput_vs_mesh v = vs_mesh(
        asfloat(_RuinVertices.Load3(at)), RuinUnorm(packed.x), RuinSnorm(packed.y), RuinSnorm(packed.z));
    v.position_2 = RuinPlace3D(v.position_2);
    return v;
}

#else

FlatIn RuinFlat(uint id)
{
    const uint at = RuinVertexAt(id, 160);
    FlatIn f;
    f.a_s = asfloat(_RuinVertices.Load4(at));
    f.u_unit = asfloat(_RuinVertices.Load4(at + 16));
    f.v_width = asfloat(_RuinVertices.Load4(at + 32));
    f.c_unit = asfloat(_RuinVertices.Load4(at + 48));
    f.other_at = asfloat(_RuinVertices.Load4(at + 64));
    f.beyond_total = asfloat(_RuinVertices.Load4(at + 80));
    f.dash_side_hidden = asfloat(_RuinVertices.Load4(at + 96));
    f.mid = asfloat(_RuinVertices.Load4(at + 112));
    f.second_normal = asfloat(_RuinVertices.Load4(at + 128));
    f.words = _RuinVertices.Load4(at + 144);
    return f;
}

#if defined(RUIN_HIDDEN)
VertexOutput_vs_hidden Vertex(uint id : SV_VertexID)
{
    RuinSetCamera();
    VertexOutput_vs_hidden v = vs_hidden(RuinFlat(id));
    v.position_5 = RuinPlace3D(v.position_5);
    return v;
}
#else
VertexOutput_vs_flat Vertex(uint id : SV_VertexID)
{
    RuinSetCamera();
    VertexOutput_vs_flat v = vs_flat(RuinFlat(id));
    v.position_4 = RuinPlace3D(v.position_4);
    return v;
}
#endif

#if defined(RUIN_HIDDEN) && !defined(SHADER_API_GLCORE)
float4 Fragment(FragmentInput_fs_hidden v) : SV_Target0
{
    RuinSetCamera();
    return fs_hidden(v);
}
#else
// OpenGL's depth goes the other way, so there a hidden line is dashed inside a solid too.
float4 Fragment(FragmentInput_fs_flat v) : SV_Target0
{
    RuinSetCamera();
    return fs_flat(v);
}
#endif

#endif

#if defined(RUIN_ROUND) && defined(RUIN_FAR)
void Fragment(FragmentInput_fs_lit v)
{
    RuinSetCamera();
    if (RuinNear(v.world_3, v.normal_5))
    {
        discard;
    }
}
#elif !defined(RUIN_FAR) && (defined(RUIN_BLOCK) || defined(RUIN_ROUND) || defined(RUIN_MESH))
float4 Fragment(FragmentInput_fs_lit v) : SV_Target0
{
    RuinSetCamera();
#if defined(RUIN_ROUND) && defined(RUIN_FADED)
    // The faces turned from the eye, which would show through the others.
    if (!RuinNear(v.world_3, v.normal_5))
    {
        discard;
    }
#endif
    return fs_lit(v);
}
#endif
