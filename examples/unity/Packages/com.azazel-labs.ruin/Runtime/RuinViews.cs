// Draws a page's 3D views on the GPU, each into the texture RuinPainter draws the page's picture of it from: ruin.h's "3D
// views on the backend's GPU", step by step. What's in a view stays in buffers here, so a camera that moves sends a few
// vectors. Without it Ruin draws each view on the CPU, and RuinPainter uploads the picture whenever it changes.

using System;
using System.Collections.Generic;
using Unity.Collections;
using Unity.Collections.LowLevel.Unsafe;
using UnityEngine;
using UnityEngine.Experimental.Rendering;
using UnityEngine.Rendering;

namespace Ruin.Unity
{
    internal sealed unsafe class RuinViews : IDisposable
    {
        const string ShaderName = "Ruin/RuinView3D";

        // The shader's passes are the C API's pipelines, by their numbers, then those of its far calls: blocks, rounds and
        // meshes.
        const int FarPass = (int)RuinNative.RUIN_PIPELINE3D_HIDDEN + 1;
        internal const int Passes = FarPass + (int)RuinNative.RUIN_PIPELINE3D_MESH + 1;

        // A call's uniforms, as vectors.
        const int CameraRows = (int)RuinNative.RUIN_UNIFORMS3D_FLOATS / 4;

        static readonly int VerticesId = Shader.PropertyToID("_RuinVertices"), PlacedId = Shader.PropertyToID("_RuinPlaced"),
            IndicesId = Shader.PropertyToID("_RuinIndices"), CameraId = Shader.PropertyToID("_RuinCamera"),
            VerticesAtId = Shader.PropertyToID("_RuinVerticesAt"), PlacedAtId = Shader.PropertyToID("_RuinPlacedAt"),
            IndexAtId = Shader.PropertyToID("_RuinIndexAt"), DepthId = Shader.PropertyToID("_RuinDepthRange"),
            ReachId = Shader.PropertyToID("_RuinReach"), FarId = Shader.PropertyToID("_RuinFarSides");

        internal readonly Material material;
        readonly Dictionary<uint, GraphicsBuffer> buffers = new Dictionary<uint, GraphicsBuffer>();
        readonly Vector4[] camera = new Vector4[CameraRows];
        // The views to draw, from Upload until Draw.
        RuinPass3d* passes;
        int passCount;

        RuinViews(Shader shader) => material = new Material(shader) { hideFlags = HideFlags.HideAndDontSave };

        /// <summary>One, or null where the GPU can't draw them.</summary>
        internal static RuinViews Create()
        {
            var shader = Resources.Load<Shader>(ShaderName);
            return shader != null && shader.isSupported ? new RuinViews(shader) : null;
        }

        public void Dispose()
        {
            foreach (GraphicsBuffer buffer in buffers.Values)
            {
                buffer.Dispose();
            }
            buffers.Clear();
            RuinPainter.Destroy(material);
        }

        /// <summary>
        /// Brings the buffers up to what's in the views to draw again: before the core's texture writes, which have no
        /// pixels for these then.
        /// </summary>
        internal void Upload(RuinCore* core)
        {
            nuint count;
            passes = RuinNative.ruin_core_passes3d(core, &count);
            passCount = (int)count;
            uint* drops = RuinNative.ruin_core_buffer_drops3d(core, &count);
            for (int i = 0; i < (int)count; i++)
            {
                if (buffers.TryGetValue(drops[i], out GraphicsBuffer had))
                {
                    had.Dispose();
                    buffers.Remove(drops[i]);
                }
            }
            RuinBufferWrite3d* writes = RuinNative.ruin_core_buffer_writes3d(core, &count);
            for (int i = 0; i < (int)count; i++)
            {
                RuinBufferWrite3d write = writes[i];
                if (!buffers.TryGetValue(write.buffer, out GraphicsBuffer buffer))
                {
                    // The shader reads indices itself where a draw starts past the first.
                    var target = write.index != 0
                        ? GraphicsBuffer.Target.Index | GraphicsBuffer.Target.Raw : GraphicsBuffer.Target.Raw;
                    buffer = new GraphicsBuffer(target, checked((int)(write.size / 4)), 4) { name = "Ruin 3D" };
                    buffers.Add(write.buffer, buffer);
                }
                int words = checked((int)(write.len / 4));
                buffer.SetData(RuinPainter.View(write.data, words), 0, checked((int)(write.offset / 4)), words);
            }
        }

        /// <summary>
        /// Draws what <see cref="Upload"/> found, each view into the texture <paramref name="pictures"/> has for its id. It's
        /// before the core forgets this frame's writes, and before the page, which shows them.
        /// </summary>
        internal void Draw(CommandBuffer commands, RuinCore* core, Dictionary<uint, RuinPainter.Picture> pictures)
        {
            if (passCount == 0)
            {
                return;
            }
            nuint count;
            RuinCall3d* calls = RuinNative.ruin_core_calls3d(core, &count);
            float* uniforms = RuinNative.ruin_core_uniforms3d(core, &count);
            commands.SetGlobalVector(ReachId, Vector2.one);
            commands.SetGlobalVector(DepthId, Depth());
            for (int p = 0; p < passCount; p++)
            {
                RuinPass3d pass = passes[p];
                if (pictures.TryGetValue(pass.texture, out RuinPainter.Picture picture) && picture.own is RenderTexture into)
                {
                    RuinCall3d* farCalls = RuinNative.ruin_core_far_calls3d(core, (nuint)p, &count);
                    RenderTexture far = DrawFar(commands, pass, farCalls, (uint)count, uniforms);
                    Draw(commands, pass, calls + pass.first_call, uniforms, into);
                    if (far != null)
                    {
                        RenderTexture.ReleaseTemporary(far);
                    }
                }
            }
            passCount = 0;
        }

        // Where the solids of a view end, as a depth texture, and bound for the lines they hide: null when nothing asks for it.
        RenderTexture DrawFar(CommandBuffer commands, RuinPass3d pass, RuinCall3d* calls, uint count, float* uniforms)
        {
            if (count == 0)
            {
                // Bound even when it isn't read, as buffers are.
                commands.SetGlobalTexture(FarId, Texture2D.blackTexture);
                return null;
            }
            RenderTexture far = RenderTexture.GetTemporary(new RenderTextureDescriptor(
                (int)pass.width, (int)pass.height, GraphicsFormat.None, GraphicsFormat.D32_SFloat));
            commands.SetRenderTarget(far, RenderBufferLoadAction.DontCare, RenderBufferStoreAction.DontCare,
                RenderBufferLoadAction.DontCare, RenderBufferStoreAction.Store);
            commands.ClearRenderTarget(true, false, Color.clear, 1);
            Replay(commands, calls, count, uniforms, FarPass);
            commands.SetGlobalTexture(FarId, far, RenderTextureSubElement.Depth);
            return far;
        }

        void Draw(CommandBuffer commands, RuinPass3d pass, RuinCall3d* calls, float* uniforms, RenderTexture into)
        {
            var size = new RenderTextureDescriptor((int)pass.width, (int)pass.height, GraphicsFormat.R8G8B8A8_UNorm, 32)
            {
                msaaSamples = SystemInfo.supportsMultisampledTextures != 0 ? (int)pass.samples : 1,
            };
            size.msaaSamples = Mathf.Max(SystemInfo.GetRenderTextureSupportedMSAASampleCount(size), 1);
            // Resolved below, by hand, straight into the view's texture.
            size.bindMS = size.msaaSamples > 1;
            RenderTexture scratch = RenderTexture.GetTemporary(size);
            commands.SetRenderTarget(scratch, RenderBufferLoadAction.DontCare, RenderBufferStoreAction.Store,
                RenderBufferLoadAction.DontCare, RenderBufferStoreAction.DontCare);
            commands.ClearRenderTarget(true, true, Color.clear, 1);
            Replay(commands, calls, pass.call_count, uniforms, 0);
            if (size.msaaSamples > 1)
            {
                commands.ResolveAntiAliasedSurface(scratch, into);
            }
            else
            {
                commands.CopyTexture(scratch, into);
            }
            // For the next view, or the next frame: these commands run before anything else could draw into it.
            RenderTexture.ReleaseTemporary(scratch);
        }

        // Draws `calls`, whose pipelines are the shader's passes from `firstPass` on.
        void Replay(CommandBuffer commands, RuinCall3d* calls, uint count, float* uniforms, int firstPass)
        {
            uint uniformsSet = uint.MaxValue;
            for (uint c = 0; c < count; c++)
            {
                RuinCall3d call = calls[c];
                if (uniformsSet != call.uniforms)
                {
                    uniformsSet = call.uniforms;
                    fixed (Vector4* rows = camera)
                    {
                        long bytes = CameraRows * sizeof(Vector4);
                        UnsafeUtility.MemCpy(rows, uniforms + call.uniforms * RuinNative.RUIN_UNIFORMS3D_FLOATS, bytes);
                    }
                    commands.SetGlobalVectorArray(CameraId, camera);
                }
                Draw(commands, call, firstPass + (int)call.pipeline);
            }
        }

        void Draw(CommandBuffer commands, RuinCall3d call, int shaderPass)
        {
            GraphicsBuffer indices = buffers[call.index_buffer];
            commands.SetGlobalBuffer(VerticesId, buffers[call.vertex_buffer]);
            commands.SetGlobalInteger(VerticesAtId, checked((int)call.vertex_offset));
            // Bound even when it isn't read: some graphics APIs leave out a draw that something is missing for.
            commands.SetGlobalBuffer(IndicesId, indices);
            if (call.instance_buffer != 0)
            {
                commands.SetGlobalBuffer(PlacedId, buffers[call.instance_buffer]);
                commands.SetGlobalInteger(PlacedAtId, checked((int)call.instance_offset));
            }
            int count = (int)call.index_count, instances = (int)call.instance_count;
            if (call.first_index == 0)
            {
                // The GPU works out a vertex once for the triangles that share it.
                commands.SetGlobalInteger(IndexAtId, -1);
                commands.DrawProcedural(
                    indices, Matrix4x4.identity, material, shaderPass, MeshTopology.Triangles, count, instances);
            }
            else
            {
                // Unity's draws of an index buffer start at its first.
                commands.SetGlobalInteger(IndexAtId, (int)call.first_index);
                commands.DrawProcedural(
                    Matrix4x4.identity, material, shaderPass, MeshTopology.Triangles, count, instances);
            }
        }

        // From the shader's depth, 1 at the near plane and 0 far away, to the graphics API's.
        static Vector2 Depth()
        {
            if (SystemInfo.usesReversedZBuffer)
            {
                return new Vector2(1, 0);
            }
            // Near is 0 and far 1, but for OpenGL, whose near is -1.
            return SystemInfo.graphicsDeviceType == GraphicsDeviceType.OpenGLCore ? new Vector2(-2, 1) : new Vector2(-1, 1);
        }
    }
}
