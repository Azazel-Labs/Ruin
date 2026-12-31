// Ruin's 3D views in Unity: a pass for each of the C API's pipelines, in the order of RUIN_PIPELINE3D_*, then those of
// its far calls. RuinViews.cs draws them; RuinView3D.hlsl has their functions, over Ruin's own shader (ruin_view3d.hlsl, copied in by sync.py).
//
// Unity turns ZTest and the depth a texture is cleared to around where the near plane's depth is 1, so "Less" is nearer
// everywhere, and _RuinDepthRange has the shader's own depth follow.

Shader "Hidden/Ruin/View3D"
{
    HLSLINCLUDE
    #pragma target 4.5
    #pragma exclude_renderers gles3
    #pragma use_dxc dx12 vulkan

    #include "Packages/com.azazel-labs.ruin/Runtime/RuinDraw.hlsl"
    ENDHLSL

    SubShader
    {
        // Faces turned away are hidden by the others, or left out by the shader.
        Cull Off
        ZTest Less

        // 0: blocks, instances of a cube.
        Pass
        {
            Name "Block"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_BLOCK
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 1: spheres and capsules, instances of a capsule.
        Pass
        {
            Name "Round"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_ROUND
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 2: triangles.
        Pass
        {
            Name "Mesh"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_MESH
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 3: a faded model's blocks, over what's drawn.
        Pass
        {
            Name "FadedBlock"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_BLOCK
            #define RUIN_FADED
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 4: its spheres and capsules.
        Pass
        {
            Name "FadedRound"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_ROUND
            #define RUIN_FADED
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 5: its triangles.
        Pass
        {
            Name "FadedMesh"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_MESH
            #define RUIN_FADED
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 6: fills, lines and text.
        Pass
        {
            Name "Flat"
            Blend One OneMinusSrcAlpha
            ZWrite Off

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_FLAT
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 7: lines where solids hide them.
        Pass
        {
            Name "Hidden"
            Blend One OneMinusSrcAlpha
            ZTest Greater
            ZWrite Off

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_HIDDEN
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 8 to 10: where solids end, into depth alone, for the lines they hide: blocks' faces that are turned away.
        Pass
        {
            Name "BlockFar"
            ColorMask 0

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_BLOCK
            #define RUIN_FAR
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 9: those of spheres and capsules.
        Pass
        {
            Name "RoundFar"
            ColorMask 0

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_ROUND
            #define RUIN_FAR
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }

        // 10: triangles, but the near side of a mesh with an inside.
        Pass
        {
            Name "MeshFar"
            ColorMask 0

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #define RUIN_MESH
            #define RUIN_FAR
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinView3D.hlsl"
            ENDHLSL
        }
    }
}
