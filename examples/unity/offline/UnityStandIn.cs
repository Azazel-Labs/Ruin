// Just enough of Unity for RuinPainter.cs and RuinViews.cs to run without it: classes of the same names that write what the
// package asks of the graphics card to a file (Trace), which player/ then carries out on a real one.

using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;

/// <summary>What was asked for, in order. player/src/main.rs reads it.</summary>
public static class Trace
{
    public static BinaryWriter Out;
    static int last;

    public static int NewId() => ++last;

    public static void Name(this BinaryWriter to, string name)
    {
        byte[] bytes = Encoding.UTF8.GetBytes(name);
        to.Write(bytes.Length);
        to.Write(bytes);
    }

    public static void Bytes(this BinaryWriter to, ReadOnlySpan<byte> bytes)
    {
        to.Write(bytes.Length);
        to.Write(bytes);
    }

    /// <summary>The player checks that the texture holds these premultiplied pixels, to within a share of them.</summary>
    public static void Expect(UnityEngine.RenderTexture texture, string what, byte[] pixels, float share)
    {
        Out.Write((byte)13);
        Out.Write(texture.id);
        Out.Name(what);
        Out.Write(share);
        Out.Bytes(pixels);
    }
}

namespace Unity.Collections
{
    public enum Allocator { None, Persistent }
    public enum NativeArrayOptions { UninitializedMemory, ClearMemory }

    public unsafe struct NativeArray<T> : IDisposable where T : unmanaged
    {
        internal T* data;
        internal int length;

        public NativeArray(int length, Allocator allocator, NativeArrayOptions options)
        {
            data = (T*)NativeMemory.Alloc((nuint)length, (nuint)sizeof(T));
            this.length = length;
        }

        public bool IsCreated => data != null;

        public void Dispose()
        {
            NativeMemory.Free(data);
            data = null;
        }
    }
}

namespace Unity.Collections.LowLevel.Unsafe
{
    public static unsafe class UnsafeUtility
    {
        public static void MemCpy(void* to, void* from, long bytes) => Buffer.MemoryCopy(from, to, bytes, bytes);
    }

    public static unsafe class NativeArrayUnsafeUtility
    {
        public static void* GetUnsafePtr<T>(this NativeArray<T> array) where T : unmanaged => array.data;

        public static NativeArray<T> ConvertExistingDataToNativeArray<T>(void* data, int length, Allocator allocator)
            where T : unmanaged => new NativeArray<T> { data = (T*)data, length = length };
    }
}

namespace UnityEngine.Experimental.Rendering
{
    public enum GraphicsFormat
    {
        R8G8B8A8_UNorm, R8_UNorm, RGBA_DXT1_UNorm, RGBA_DXT3_UNorm, RGBA_DXT5_UNorm, R_BC4_UNorm, RG_BC5_UNorm, RGBA_BC7_UNorm,
    }

    public enum TextureCreationFlags { None }
}

namespace UnityEngine
{
    using UnityEngine.Experimental.Rendering;
    using UnityEngine.Rendering;
    using Unity.Collections;

    [Flags]
    public enum HideFlags { HideAndDontSave = 61 }
    public enum FilterMode { Point }
    public enum TextureWrapMode { Clamp }
    public enum TextureFormat { DXT1, DXT5, BC4, BC5, BC7 }
    public enum RenderTextureFormat { R8 }
    public enum ColorSpace { Gamma, Linear }
    public enum CubemapFace { Unknown = -1 }
    public enum MeshTopology { Triangles }

    public struct Rect { }
    public record struct Vector2(float x, float y)
    {
        public static Vector2 one => new Vector2(1, 1);
        public static implicit operator Vector4(Vector2 v) => new Vector4(v.x, v.y, 0, 0);
    }
    public record struct Vector4(float x, float y, float z, float w);
    public record struct Color(float r, float g, float b, float a) { public static Color clear => default; }
    public struct Matrix4x4 { public static Matrix4x4 identity => default; }

    public static class Mathf
    {
        public static int Min(int a, int b) => Math.Min(a, b);
        public static int Max(int a, int b) => Math.Max(a, b);
        public static int NextPowerOfTwo(int v) => (int)System.Numerics.BitOperations.RoundUpToPowerOf2((uint)v);
    }

    public static class Debug { public static void LogWarning(string what) => Console.WriteLine("warning: " + what); }
    public static class Application { public static bool isPlaying => true; }
    public static class QualitySettings { public static ColorSpace activeColorSpace => ColorSpace.Gamma; }
    public static class GL { public static bool sRGBWrite => false; }

    public static class SystemInfo
    {
        // Set by Program: some of what a graphics API may be like.
        public static bool usesReversedZBuffer = true;
        public static int samples = 4;

        public static GraphicsDeviceType graphicsDeviceType => GraphicsDeviceType.Direct3D12;
        public static int maxTextureSize => 8192;
        public static int maxComputeBufferInputsVertex => 8;
        public static int maxComputeBufferInputsFragment => 8;
        public static int supportsMultisampledTextures => samples > 1 ? 1 : 0;
        public static bool SupportsRenderTextureFormat(RenderTextureFormat format) => true;
        public static bool SupportsTextureFormat(TextureFormat format) => false;
        public static int GetRenderTextureSupportedMSAASampleCount(RenderTextureDescriptor of) =>
            Math.Min(of.msaaSamples, samples);
    }

    public class Object
    {
        public string name;
        public HideFlags hideFlags;
        public static void Destroy(Object thing) { }
        public static void DestroyImmediate(Object thing) { }
    }

    public sealed class Shader : Object
    {
        static readonly List<string> names = new List<string>();
        internal string path;
        public bool isSupported => true;
        internal static string NameOf(int id) => names[id];

        public static int PropertyToID(string name)
        {
            int at = names.IndexOf(name);
            if (at < 0)
            {
                at = names.Count;
                names.Add(name);
            }
            return at;
        }
    }

    public static class Resources
    {
        public static T Load<T>(string path) where T : Object => (T)(Object)new Shader { path = path };
    }

    public sealed class Material : Object
    {
        internal readonly string shader;
        internal string keyword = "";
        public Material(Shader shader) => this.shader = shader.path;
        public void EnableKeyword(string name) => keyword = name;
        public void SetFloat(int name, float value) { }
    }

    public abstract class Texture : Object
    {
        internal readonly int id = Trace.NewId();
        public int width, height;
        public FilterMode filterMode;
        public TextureWrapMode wrapMode;
        public TextureDimension dimension;

        internal void Write(GraphicsFormat format, int layers, int samples, bool depth)
        {
            Trace.Out.Write((byte)3);
            Trace.Out.Write(id);
            Trace.Out.Write(width);
            Trace.Out.Write(height);
            Trace.Out.Write(layers);
            Trace.Out.Write((int)format);
            Trace.Out.Write(samples);
            Trace.Out.Write(depth);
        }
    }

    public sealed unsafe class Texture2D : Texture
    {
        public Texture2D(int width, int height, GraphicsFormat format, TextureCreationFlags flags)
        {
            (this.width, this.height) = (width, height);
            Write(format, 1, 1, false);
        }

        public bool streamingMipmaps => false;
        public int loadedMipmapLevel => 0;
        public int activeMipmapLimit => 0;

        public void LoadRawTextureData(IntPtr data, int size)
        {
            Trace.Out.Write((byte)4);
            Trace.Out.Write(id);
            Trace.Out.Bytes(new ReadOnlySpan<byte>((void*)data, size));
        }

        public void Apply(bool mips, bool unreadable) { }
    }

    public struct RenderTextureDescriptor
    {
        public int width, height, depth, msaaSamples;
        public GraphicsFormat format;
        public bool bindMS;

        public RenderTextureDescriptor(int width, int height, GraphicsFormat format, int depth) : this() =>
            (this.width, this.height, this.format, this.depth, msaaSamples) = (width, height, format, depth, 1);
    }

    public sealed class RenderTexture : Texture
    {
        readonly GraphicsFormat format;
        readonly int samples = 1, depth;
        bool created;
        internal readonly bool bindMS;
        public int volumeDepth = 1;
        public bool useMipMap;

        public RenderTexture(int width, int height, int depth, GraphicsFormat format)
        {
            (this.width, this.height, this.depth, this.format) = (width, height, depth, format);
        }

        internal RenderTexture(RenderTextureDescriptor of) : this(of.width, of.height, of.depth, of.format)
        {
            (samples, bindMS) = (of.msaaSamples, of.bindMS);
            Create();
        }

        internal int Samples => samples;

        public bool Create()
        {
            created = true;
            Write(format, volumeDepth, samples, depth > 0);
            return true;
        }

        public bool IsCreated() => created;
        public void Release() => created = false;

        static readonly Dictionary<RenderTextureDescriptor, RenderTexture> pool =
            new Dictionary<RenderTextureDescriptor, RenderTexture>();

        public static RenderTexture GetTemporary(RenderTextureDescriptor of) =>
            pool.Remove(of, out RenderTexture had) ? had : new RenderTexture(of) { lent = of };

        RenderTextureDescriptor lent;
        public static void ReleaseTemporary(RenderTexture texture) => pool.Add(texture.lent, texture);
    }

    public sealed unsafe class GraphicsBuffer : IDisposable
    {
        [Flags]
        public enum Target { Index = 2, Raw = 32 }

        internal readonly int id = Trace.NewId();
        public readonly int count, stride;
        public string name;
        bool valid = true;

        public GraphicsBuffer(Target target, int count, int stride)
        {
            (this.count, this.stride) = (count, stride);
            Trace.Out.Write((byte)1);
            Trace.Out.Write(id);
            Trace.Out.Write(count * stride);
            Trace.Out.Write((target & Target.Index) != 0 ? stride : 0);
            Trace.Out.Write((target & Target.Raw) != 0);
        }

        public bool IsValid() => valid;
        public void Dispose() => valid = false;

        void Data(int at, ReadOnlySpan<byte> bytes)
        {
            if (!valid || at + bytes.Length > count * stride)
            {
                throw new InvalidOperationException($"{name}: {bytes.Length} bytes at {at} of {count * stride}");
            }
            Trace.Out.Write((byte)2);
            Trace.Out.Write(id);
            Trace.Out.Write(at);
            Trace.Out.Bytes(bytes);
        }

        public void SetData(ushort[] data) => Data(0, MemoryMarshal.AsBytes<ushort>(data));

        public void SetData<T>(NativeArray<T> data, int from, int to, int count) where T : unmanaged =>
            Data(to * stride, new ReadOnlySpan<byte>(data.data + from, count * sizeof(T)));
    }

    public static class Graphics
    {
        public static void ExecuteCommandBuffer(CommandBuffer commands) => commands.Run();
        public static void DrawTexture(Rect at, Texture texture, Material material, int pass) { }
    }
}

namespace UnityEngine.Rendering
{
    using UnityEngine;

    public enum GraphicsDeviceType { Null, Direct3D12, OpenGLCore }
    public enum TextureDimension { Tex2D, Tex2DArray }
    public enum RenderBufferLoadAction { Load, DontCare }
    public enum RenderBufferStoreAction { Store, DontCare }

    public struct RenderTargetIdentifier
    {
        internal RenderTexture texture;
        internal int layer;

        public RenderTargetIdentifier(RenderTexture texture, int level, CubemapFace face, int layer) =>
            (this.texture, this.layer) = (texture, layer);

        public static implicit operator RenderTargetIdentifier(RenderTexture texture) =>
            new RenderTargetIdentifier(texture, 0, CubemapFace.Unknown, 0);
    }

    public sealed unsafe class CommandBuffer : IDisposable
    {
        readonly MemoryStream stream = new MemoryStream();
        readonly BinaryWriter to;
        public string name;

        public CommandBuffer() => to = new BinaryWriter(stream);
        public void Dispose() { }
        public void Clear() => stream.SetLength(0);

        internal void Run()
        {
            to.Flush();
            stream.WriteTo(Trace.Out.BaseStream);
        }

        public void SetRenderTarget(RenderTargetIdentifier to, RenderBufferLoadAction load, RenderBufferStoreAction store) =>
            SetRenderTarget(to, load, store, load, store);

        public void SetRenderTarget(RenderTargetIdentifier target, RenderBufferLoadAction load, RenderBufferStoreAction store,
            RenderBufferLoadAction depthLoad, RenderBufferStoreAction depthStore)
        {
            to.Write((byte)5);
            to.Write(target.texture.id);
            to.Write(target.layer);
            to.Write(load == RenderBufferLoadAction.Load);
        }

        public void ClearRenderTarget(bool depth, bool color, Color to, float depthTo = 1)
        {
            this.to.Write((byte)6);
            this.to.Write(depth);
            this.to.Write(color);
            // Unity's far is 1 everywhere, and it turns that around itself.
            this.to.Write(SystemInfo.usesReversedZBuffer ? 1 - depthTo : depthTo);
        }

        void Set(int name, ReadOnlySpan<byte> value)
        {
            to.Write((byte)7);
            to.Name(Shader.NameOf(name));
            to.Bytes(value);
        }

        public void SetGlobalInteger(int name, int value) => Set(name, new ReadOnlySpan<byte>(&value, 4));
        public void SetGlobalVector(int name, Vector4 value) => Set(name, new ReadOnlySpan<byte>(&value, 16));
        public void SetGlobalVectorArray(int name, Vector4[] values) => Set(name, MemoryMarshal.AsBytes<Vector4>(values));

        public void SetGlobalBuffer(int name, GraphicsBuffer buffer)
        {
            to.Write((byte)8);
            to.Name(Shader.NameOf(name));
            to.Write(buffer.id);
        }

        public void SetGlobalTexture(int name, Texture texture)
        {
            to.Write((byte)9);
            to.Name(Shader.NameOf(name));
            to.Write(texture.id);
        }

        public void DrawProcedural(GraphicsBuffer indices, Matrix4x4 at, Material material, int pass, MeshTopology topology,
            int count, int instances) => Draw(indices.id, material, pass, count, instances);

        public void DrawProcedural(Matrix4x4 at, Material material, int pass, MeshTopology topology, int count,
            int instances) => Draw(0, material, pass, count, instances);

        void Draw(int indices, Material material, int pass, int count, int instances)
        {
            to.Write((byte)10);
            to.Name(material.shader);
            to.Write(pass);
            to.Name(material.keyword);
            to.Write(indices);
            to.Write(count);
            to.Write(instances);
            to.Write(SystemInfo.usesReversedZBuffer);
        }

        public void CopyTexture(RenderTexture from, RenderTexture into) => CopyTexture(from, 0, into, 0);

        public void CopyTexture(RenderTexture from, int layer, RenderTexture into, int intoLayer)
        {
            to.Write((byte)11);
            to.Write(from.id);
            to.Write(layer);
            to.Write(into.id);
            to.Write(intoLayer);
        }

        public void ResolveAntiAliasedSurface(RenderTexture from, RenderTexture into)
        {
            if (!from.bindMS || from.Samples < 2 || into.Samples != 1 || (from.width, from.height) != (into.width, into.height))
            {
                throw new InvalidOperationException("that can't be resolved");
            }
            to.Write((byte)12);
            to.Write(from.id);
            to.Write(into.id);
        }
    }
}

namespace Ruin.Unity
{
    /// <summary>No game, so no textures of its.</summary>
    static class RuinTextures
    {
        internal struct Known
        {
            public UnityEngine.Texture texture;
            public bool topRowFirst;
        }

        internal static bool Find(ulong key, out Known found)
        {
            found = default;
            return false;
        }
    }
}
