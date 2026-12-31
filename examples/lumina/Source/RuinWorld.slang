// A page as a panel in a Lumina world, drawn straight into its frame. RuinWorldPanel.h compiles ruin_shader_hlsl() (with
// RUIN_LINEAR_BLEND 1, as a scene is in linear light), ruin_world_shader_hlsl(), RuinPaint.slang and this file, one after
// the other, with RUIN_WORLD defined. Each pixel finds what it sees of the page by itself, and compares its own depth with
// the scene's.

// One draw's root data: the paint shader's, then the world's. Mirrors FRuinWorldArgs in RuinWorldPanel.h.
struct FRuinWorldArgs
{
    FRuinArgs Paint;
    uint64_t  World;   // the 14 rows that ruin_world_record writes
    uint      Depth;   // the scene depth's heap slot
    uint      Through; // of a backdrop: the transform that the scene is seen through
};

FRuinWorldArgs* WorldArgs() { return (FRuinWorldArgs*)Root.Args; }
float4 WorldRow(uint i) { return ((float4*)WorldArgs().World)[i]; }

World ruin_world()
{
    World w;
    w.clip_x = WorldRow(0);
    w.clip_y = WorldRow(1);
    w.clip_w = WorldRow(2);
    w.eye = WorldRow(3);
    w.ray = WorldRow(4);
    w.ray_x = WorldRow(5);
    w.ray_y = WorldRow(6);
    w.page = WorldRow(7);
    w.view = WorldRow(8);
    w.depth_map = WorldRow(9);
    w.glow = WorldRow(10);
    w.wear = WorldRow(11);
    w.mark = WorldRow(12);
    w.mark_color = WorldRow(13);
    return w;
}

// How far away the scene is at a texel and its three neighbors.
float4 ruin_world_depths(int2 p)
{
    Texture2D Depth = TextureHeap[WorldArgs().Depth];
    uint Width, Height;
    Depth.GetDimensions(Width, Height);
    const int2 Last = int2(Width, Height) - 1;
    const int2 A = clamp(p, 0, Last);
    const int2 B = clamp(p + 1, 0, Last);
    const float4 D = float4(Depth.Load(int3(A, 0)).r, Depth.Load(int3(B.x, A.y, 0)).r, Depth.Load(int3(A.x, B.y, 0)).r,
                            Depth.Load(int3(B, 0)).r);
    const float4 View = WorldRow(8);
    return 1 / max(D * View.z + View.w, 1e-9);
}

// Ruin's clip space has +y up; Vulkan's has +y down.
float4 Down(float4 Position) { return float4(Position.x, -Position.y, Position.zw); }

[shader("vertex")]
Varyings world_vs(uint vi : SV_VulkanVertexID, uint ii : SV_VulkanInstanceID)
{
    Varyings v = ruin_world_vertex(vi, RuinInstanceAt(ii));
    v.position = Down(v.position);
    return v;
}

// ruin_core_world_runs says which of these draws an instance: a panel may fill the view, and most of a page is drawn by the
// smallest.
[shader("fragment")]
float4 world_plain(Varyings v) : SV_Target0 { return ruin_world_plain_fragment(v); }
[shader("fragment")]
float4 world_plain_gradients(Varyings v) : SV_Target0 { return ruin_world_plain_gradients_fragment(v); }
[shader("fragment")]
float4 world_boxes(Varyings v) : SV_Target0 { return ruin_world_boxes_fragment(v); }
[shader("fragment")]
float4 world_gradients(Varyings v) : SV_Target0 { return ruin_world_gradients_fragment(v); }
[shader("fragment")]
float4 world_pictures(Varyings v) : SV_Target0 { return ruin_world_pictures_fragment(v); }
[shader("fragment")]
float4 world_path(Varyings v) : SV_Target0 { return ruin_world_path_fragment(v); }
[shader("fragment")]
float4 world_whole(Varyings v) : SV_Target0 { return ruin_world_fragment(v); }

// The pointer's mark.
[shader("vertex")]
float4 mark_vs(uint vi : SV_VulkanVertexID) : SV_Position { return Down(ruin_world_mark_vertex(vi)); }
[shader("fragment")]
float4 mark_fs(float4 position : SV_Position) : SV_Target0 { return ruin_world_mark_fragment(position); }

// What the scene has under each texel of a backdrop filter's layer: a triangle over it, with the scene's color as the layer.
[shader("vertex")]
float4 backdrop_vs(uint vi : SV_VulkanVertexID) : SV_Position
{
    return float4(float2((vi << 1) & 2, vi & 2) * 2 - 1, 0, 1);
}

[shader("fragment")]
float4 backdrop_fs(float4 position : SV_Position) : SV_Target0
{
    const float3 At = ruin_world_backdrop_pixel(WorldArgs().Through, position.xy + ruin_globals().origin);
    if (At.z <= 0)
    {
        return 0;
    }
    Texture2D Scene = TextureHeap[Args().Layer];
    const float2 Last = WorldRow(7).zw - 1;
    const float2 P = clamp(At.xy - 0.5, 0, Last);
    const float2 F = P - floor(P);
    const int2 A = int2(floor(P) + WorldRow(8).xy);
    const int2 B = int2(min(floor(P) + 1, Last) + WorldRow(8).xy);
    const float3 Above = lerp(Scene.Load(int3(A, 0)).rgb, Scene.Load(int3(B.x, A.y, 0)).rgb, F.x);
    const float3 Below = lerp(Scene.Load(int3(A.x, B.y, 0)).rgb, Scene.Load(int3(B, 0)).rgb, F.x);
    return ruin_world_backdrop_color(lerp(Above, Below, F.y));
}
