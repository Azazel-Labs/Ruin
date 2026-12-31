// A page as a panel in the scene, drawn straight into a camera's frame: Ruin's own math (ruin_world.hlsl) over what
// RuinPainter.World.cs binds. Each pixel finds what it sees of the page by itself, and compares its own depth with the
// scene's, so there's no depth test here.
//
// A camera's texture has its bottom row first, on every graphics API. RuinPainter.World.cs gives the math a view that's
// upside down to match.

Shader "Hidden/Ruin/World"
{
    HLSLINCLUDE
    #pragma target 4.5
    #pragma exclude_renderers gles3
    #pragma use_dxc dx12 vulkan
    // The High Definition pipeline's depth is an array.
    #pragma multi_compile_local_fragment _ RUIN_HD
    #define RUIN_WORLD 1

    #include "Packages/com.azazel-labs.ruin/Runtime/RuinDraw.hlsl"
    #include "Packages/com.azazel-labs.ruin/Runtime/RuinPaint.hlsl"

    float4 _RuinWorld[14];
    #if defined(RUIN_HD)
    Texture2DArray<float> _RuinDepth;
    #else
    Texture2D<float> _RuinDepth;
    #endif

    World ruin_world()
    {
        World w;
        w.clip_x = _RuinWorld[0];
        w.clip_y = _RuinWorld[1];
        w.clip_w = _RuinWorld[2];
        w.eye = _RuinWorld[3];
        w.ray = _RuinWorld[4];
        w.ray_x = _RuinWorld[5];
        w.ray_y = _RuinWorld[6];
        w.page = _RuinWorld[7];
        w.view = _RuinWorld[8];
        w.depth_map = _RuinWorld[9];
        w.glow = _RuinWorld[10];
        w.wear = _RuinWorld[11];
        w.mark = _RuinWorld[12];
        w.mark_color = _RuinWorld[13];
        return w;
    }

    // One texel of the camera's depth. Past the texture's edge there's nothing in front.
    float RuinDepth(int2 p)
    {
        #if defined(RUIN_HD)
        return _RuinDepth.Load(int4(p, 0, 0));
        #else
        return _RuinDepth.Load(int3(p, 0));
        #endif
    }

    float4 ruin_world_depths(int2 p)
    {
        const float4 depth = float4(
            RuinDepth(p), RuinDepth(p + int2(1, 0)), RuinDepth(p + int2(0, 1)), RuinDepth(p + int2(1, 1)));
        return 1 / max(depth * _RuinWorld[8].z + _RuinWorld[8].w, 1e-9);
    }
    ENDHLSL

    SubShader
    {
        Cull Off
        ZWrite Off
        ZTest Always

        // 0: the page's root pass, a strip around each instance, premultiplied. ruin_core_world_runs says which of its shaders
        // draws an instance: a panel may fill the view, and most of a page is drawn by the smallest.
        Pass
        {
            Name "Page"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #pragma multi_compile_local_fragment RUIN_PLAIN RUIN_BOXES RUIN_GRADIENTS RUIN_PICTURES RUIN_PATH RUIN_PLAIN_GRADIENTS RUIN_WHOLE

            float4 Fragment(Varyings v) : SV_Target0
            {
            #if defined(RUIN_PLAIN)
                return ruin_world_plain_fragment(v);
            #elif defined(RUIN_PLAIN_GRADIENTS)
                return ruin_world_plain_gradients_fragment(v);
            #elif defined(RUIN_BOXES)
                return ruin_world_boxes_fragment(v);
            #elif defined(RUIN_GRADIENTS)
                return ruin_world_gradients_fragment(v);
            #elif defined(RUIN_PICTURES)
                return ruin_world_pictures_fragment(v);
            #elif defined(RUIN_PATH)
                return ruin_world_path_fragment(v);
            #else
                return ruin_world_fragment(v);
            #endif
            }
            ENDHLSL
        }

        // 1: the pointer's mark.
        Pass
        {
            Name "Mark"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex MarkVertex
            #pragma fragment MarkFragment

            float4 MarkVertex(uint vertexId : SV_VertexID) : SV_Position
            {
                return RuinInView(ruin_world_mark_vertex(vertexId));
            }

            float4 MarkFragment(float4 position : SV_Position) : SV_Target0
            {
                return ruin_world_mark_fragment(position);
            }
            ENDHLSL
        }

        // 2: what the scene has under each texel of a backdrop filter's layer: a triangle over it, reading a copy of the
        // camera's frame bound as the layer.
        Pass
        {
            Name "Backdrop"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex CopyVertex
            #pragma fragment CopyFragment

            int _RuinThrough;

            float4 CopyVertex(uint vertexId : SV_VertexID) : SV_Position
            {
                return float4(float2((vertexId << 1) & 2, vertexId & 2) * 2 - 1, 0, 1);
            }

            float4 CopyFragment(float4 position : SV_Position) : SV_Target0
            {
                RuinCut(position.xy);
                const float3 at = ruin_world_backdrop_pixel((uint)_RuinThrough, position.xy + ruin_globals().origin);
                if (at.z <= 0)
                {
                    return 0;
                }
                const float2 last = _RuinWorld[7].zw - 1;
                const float2 p = clamp(at.xy - 0.5, 0, last);
                const float2 f = p - floor(p);
                const int2 a = int2(floor(p) + _RuinWorld[8].xy);
                const int2 b = int2(min(floor(p) + 1, last) + _RuinWorld[8].xy);
                const float3 above = lerp(_RuinLayer.Load(int3(a, 0)).rgb, _RuinLayer.Load(int3(b.x, a.y, 0)).rgb, f.x);
                const float3 below = lerp(_RuinLayer.Load(int3(a.x, b.y, 0)).rgb, _RuinLayer.Load(int3(b, 0)).rgb, f.x);
                return ruin_world_backdrop_color(lerp(above, below, f.y));
            }
            ENDHLSL
        }
    }
}
