// Ruin's shaders in Unity: the bindings. The math is Ruin's own: ruin_paint.hlsl and ruin_fx.hlsl, which naga writes
// from the WGSL the wgpu renderer runs, copied into Runtime/Shaders by sync.py. They read records only through the
// ruin_* functions they declare, which RuinPaint.hlsl and the effect pass define over what RuinPainter.cs binds. Unity
// compiles all of it when the game is built.
//
// Everything is drawn so that a texture's row 0 is the page's top row, and read by row with Load, on every graphics API.
// Direct3D, Metal, WebGPU and Vulkan (Unity turns its clip space over) have row 0 at the top of clip space; OpenGL has
// it at the bottom.

Shader "Hidden/Ruin/Page"
{
    Properties
    {
        // The page's texture, for the last pass: Graphics.DrawTexture sets it.
        _MainTex ("Page", 2D) = "black" {}
    }

    HLSLINCLUDE
    #pragma target 4.5
    // WebGL 2 and OpenGL ES 3.0 have no buffers a shader can read: RuinOverlay draws on the CPU there.
    #pragma exclude_renderers gles3

    // Direct3D 12 and Vulkan can take the DXC compiler, which is done with all of this in seconds. FXC, which Unity uses for
    // the other graphics APIs, takes minutes, and Unity can't make Vulkan's shaders of all that comes out of it.
    #pragma use_dxc dx12 vulkan

    #include "Packages/com.azazel-labs.ruin/Runtime/RuinDraw.hlsl"
    ENDHLSL

    SubShader
    {
        Cull Off
        ZWrite Off
        ZTest Always

        // 0: the paint pipeline, a strip per instance, premultiplied. ruin_core_runs says which of its shaders draws an
        // instance: one for them all is slower to run, and more than FXC gets through. They're keywords of the fragment
        // stage rather than passes, so the vertex stage, half a minute of FXC's time, is compiled once.
        Pass
        {
            Name "Paint"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            // Fills, text and gradients, most of a page; the rest of one but paths and filters; paths; a filter's passes; and
            // what the page's and the filter's draw, in a clip-path that curves.
            #pragma multi_compile_local_fragment RUIN_PLAIN RUIN_PAGE RUIN_PATH RUIN_FILTER RUIN_CLIPPED RUIN_CLIPPED_FILTER
            #include "Packages/com.azazel-labs.ruin/Runtime/RuinPaint.hlsl"

            float4 Fragment(Varyings v) : SV_Target0
            {
                RuinCut(v.position.xy);
            #if defined(RUIN_PAGE)
                return ruin_page_fragment(v);
            #elif defined(RUIN_PATH)
                return ruin_path_fragment(v);
            #elif defined(RUIN_FILTER)
                return ruin_filter_fragment(v);
            #elif defined(RUIN_CLIPPED)
                return ruin_clipped_fragment(v);
            #elif defined(RUIN_CLIPPED_FILTER)
                return ruin_clipped_filter_fragment(v);
            #else
                return ruin_plain_fragment(v);
            #endif
            }
            ENDHLSL
        }

        // 1: the effect pipeline, two triangles per instance, premultiplied.
        Pass
        {
            Name "Effect"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #include "Packages/com.azazel-labs.ruin/Runtime/Shaders/ruin_fx.hlsl"

            ByteAddressBuffer _RuinEffects;       // RuinFxInstance: 80 bytes
            ByteAddressBuffer _RuinEffectGlobals; // RuinFxGlobals, one per draw, 256 bytes apart
            int _RuinFirst;
            int _RuinGlobalsAt;

            Globals ruin_fx_globals()
            {
                Globals g;
                g.size = asfloat(_RuinEffectGlobals.Load2(_RuinGlobalsAt));
                g.offset = asfloat(_RuinEffectGlobals.Load2(_RuinGlobalsAt + 8));
                g.scale = asfloat(_RuinEffectGlobals.Load(_RuinGlobalsAt + 16));
                g._p0_ = g._p1_ = g._p2_ = 0;
                return g;
            }

            Vary Vertex(uint vertexId : SV_VertexID, uint instanceId : SV_InstanceID)
            {
                const uint at = ((uint)_RuinFirst + instanceId) * 80;
                Inst inst;
                inst.u = _RuinEffects.Load4(at);
                inst.ab = asfloat(_RuinEffects.Load4(at + 16));
                inst.pn = asfloat(_RuinEffects.Load4(at + 32));
                inst.rg = asfloat(_RuinEffects.Load4(at + 48));
                inst.dash = asfloat(_RuinEffects.Load4(at + 64));
                Vary v = ruin_fx_vertex(vertexId, inst);
                v.pos = RuinPlace(v.pos);
                return v;
            }

            float4 Fragment(Vary v) : SV_Target0
            {
                RuinCut(v.pos.xy);
                return ruin_fx_fragment(v);
            }
            ENDHLSL
        }

        // 2: the atlas writes, a strip per write: Unity uploads a texture only whole, so the texels go up in a buffer and
        // are drawn into the atlas. Instances blend in order, so a later write covers an earlier one.
        Pass
        {
            Name "Texels"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment

            // First a record per write, x | y << 16, width | height << 16, the byte its texels start at, the bytes in a
            // texel (1 or 4); then the texels.
            ByteAddressBuffer _RuinTexels;
            int _RuinFirst;
            // The side of the atlas.
            int _RuinSide;

            struct Texels
            {
                float4 position : SV_Position;
                // Its top left, its width, and where its texels are.
                nointerpolation uint4 from : TEXCOORD0;
                nointerpolation uint size : TEXCOORD1;
            };

            Texels Vertex(uint vertexId : SV_VertexID, uint instanceId : SV_InstanceID)
            {
                const uint4 write = _RuinTexels.Load4(((uint)_RuinFirst + instanceId) * 16);
                const uint2 at = uint2(write.x & 0xffff, write.x >> 16);
                const uint2 size = uint2(write.y & 0xffff, write.y >> 16);
                const float2 p = (at + RuinCorner(vertexId) * size) / (float)_RuinSide;
                Texels v;
                v.position = RuinPlace(float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1));
                v.from = uint4(at, size.x, write.z);
                v.size = write.w;
                return v;
            }

            float4 Fragment(Texels v) : SV_Target0
            {
                const uint2 q = (uint2)v.position.xy - v.from.xy;
                const uint at = v.from.w + (q.y * v.from.z + q.x) * v.size;
                const uint word = _RuinTexels.Load(at & ~3u);
                if (v.size == 1)
                {
                    return float4(((word >> ((at & 3) * 8)) & 0xff) / 255.0, 0, 0, 1);
                }
                return float4((word >> uint4(0, 8, 16, 24)) & 0xff) / 255.0;
            }
            ENDHLSL
        }

        // 3: a backdrop's copy, a strip over the scissor, from the texture under it.
        Pass
        {
            Name "Copy"
            Blend One Zero

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment

            Texture2D<float4> _RuinLayer;
            // From a texel drawn to the one copied to it.
            float4 _RuinShift;
            // The target's size.
            float4 _RuinSize;

            float4 Vertex(uint vertexId : SV_VertexID) : SV_Position
            {
                const float2 p = lerp(_RuinScissor.xy, _RuinScissor.zw, RuinCorner(vertexId)) / _RuinSize.xy;
                return RuinPlace(float4(p.x * 2 - 1, 1 - p.y * 2, 0, 1));
            }

            float4 Fragment(float4 position : SV_Position) : SV_Target0
            {
                return _RuinLayer.Load(int3((int2)position.xy + (int2)_RuinShift.xy, 0));
            }
            ENDHLSL
        }

        // 4: the page over the screen, with Graphics.DrawTexture, whose matrix knows which way up the screen is.
        Pass
        {
            Name "Show"
            Blend One OneMinusSrcAlpha

            HLSLPROGRAM
            #pragma vertex Vertex
            #pragma fragment Fragment
            #include "UnityCG.cginc"

            Texture2D<float4> _MainTex;
            SamplerState sampler_MainTex;
            // 1 when the screen takes linear colors and encodes them itself.
            float _RuinToLinear;

            struct Corner
            {
                float4 position : SV_Position;
                float2 uv : TEXCOORD0;
            };

            Corner Vertex(float4 position : POSITION, float2 uv : TEXCOORD0)
            {
                Corner v;
                v.position = UnityObjectToClipPos(position);
                // Unity's textures have their bottom row first; the page's has its top.
                v.uv = float2(uv.x, 1 - uv.y);
                return v;
            }

            float4 Fragment(Corner v) : SV_Target0
            {
                float4 c = _MainTex.Sample(sampler_MainTex, v.uv);
                if (_RuinToLinear > 0 && c.a > 0)
                {
                    c.rgb = GammaToLinearSpace(c.rgb / c.a) * c.a;
                }
                return c;
            }
            ENDHLSL
        }
    }
}
