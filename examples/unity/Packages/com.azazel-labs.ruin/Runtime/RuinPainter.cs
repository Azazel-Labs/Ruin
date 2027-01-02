// Draws a page on the GPU: Ruin's render records in Unity's buffers and textures, its passes replayed with Ruin's own
// shaders (Resources/Ruin). The contract is the "records" section of ruin.h; the steps in the comments
// below are its steps. RuinOverlay makes one where the GPU can, and draws on the CPU elsewhere.
//
// It draws into a texture of its own rather than the screen: a page that didn't change costs one textured quad, Ruin
// blends in sRGB whatever the project's color space, and no render pipeline has to know about it.

using System;
using System.Collections.Generic;
using Unity.Collections;
using Unity.Collections.LowLevel.Unsafe;
using UnityEngine;
using UnityEngine.Experimental.Rendering;
using UnityEngine.Rendering;

namespace Ruin.Unity
{
    /// <summary>
    /// A page's frames on the GPU, in <see cref="Texture"/>. Call <see cref="Draw"/> after the document's update, on the
    /// main thread, and dispose it when done.
    /// </summary>
    public sealed unsafe partial class RuinPainter : IDisposable
    {
        const string ShaderName = "Ruin/RuinPage";

        // The shader's passes.
        const int PaintPass = 0, EffectPass = 1, TexelsPass = 2, CopyPass = 3, ShowPass = 4;

        // The paint pass's shaders, each for what the others can't draw or would be slower at.
        const int Plain = 0, Page = 1, Path = 2, Filter = 3, Clipped = 4, ClippedFilter = 5;
        static readonly string[] PaintKeywords =
        {
            "RUIN_PLAIN", "RUIN_PAGE", "RUIN_PATH", "RUIN_FILTER", "RUIN_CLIPPED", "RUIN_CLIPPED_FILTER",
        };

        // Textures bigger than this are more than a page needs, and more than some drivers like.
        const int MaxTexture = 16384;

        // A layer's texture is made in steps of this many pixels a side, so one that changes size a little each frame (an
        // animated blur's, say) keeps its texture; one with more than this many times the room it needs is let go of.
        const int LayerStep = 64;
        const long LayerSlack = 4;

        // An upload buffer bigger than this isn't kept for the next frame: a page's first images can take many megabytes.
        const int KeptUpload = 1 << 20;

        static readonly int[] BufferIds =
        {
            Shader.PropertyToID("_RuinInstances"), Shader.PropertyToID("_RuinColors"), Shader.PropertyToID("_RuinColds"),
            Shader.PropertyToID("_RuinClips"), Shader.PropertyToID("_RuinStops"), Shader.PropertyToID("_RuinXforms"),
            Shader.PropertyToID("_RuinGlobals"), Shader.PropertyToID("_RuinEffects"),
            Shader.PropertyToID("_RuinEffectGlobals"),
        };

        static readonly int AtlasId = Shader.PropertyToID("_RuinAtlas"), ImagesId = Shader.PropertyToID("_RuinImages"),
            LayerId = Shader.PropertyToID("_RuinLayer"), MaskId = Shader.PropertyToID("_RuinMask"),
            PictureId = Shader.PropertyToID("_RuinPicture"), PictureLevelId = Shader.PropertyToID("_RuinPictureLevel"),
            PictureLastId = Shader.PropertyToID("_RuinPictureLast"), FirstId = Shader.PropertyToID("_RuinFirst"),
            GlobalsAtId = Shader.PropertyToID("_RuinGlobalsAt"), ReachId = Shader.PropertyToID("_RuinReach"),
            ScissorId = Shader.PropertyToID("_RuinScissor"), TexelsId = Shader.PropertyToID("_RuinTexels"),
            SideId = Shader.PropertyToID("_RuinSide"), ShiftId = Shader.PropertyToID("_RuinShift"),
            SizeId = Shader.PropertyToID("_RuinSize"), ToLinearId = Shader.PropertyToID("_RuinToLinear");

        // A texture drawn into, and the size of what's drawn, from its top-left corner.
        struct Target
        {
            public RenderTexture texture;
            public int width, height;
        }

        // A picture with a texture of its own: Ruin's, or the game's by its key, read at a mip level this size.
        internal struct Picture
        {
            // A 3D view's is a render texture.
            public Texture own;
            public ulong key;
            public int width, height, level;
        }

        // One for each of the paint pass's shaders; the first draws the other passes too.
        readonly Material[] materials = new Material[PaintKeywords.Length];
        readonly CommandBuffer own = new CommandBuffer { name = "Ruin" };
        // What's drawn into now: its own, or a camera's (RuinPainter.World.cs).
        CommandBuffer commands;
        readonly GraphicsBuffer[] buffers = new GraphicsBuffer[RuinNative.RUIN_BUFFER_COUNT];
        // Strips as triangles, which Unity's procedural draws have no topology for: the quad's four vertices, and the ring's
        // around what a border or a shadow leaves clear inside.
        readonly GraphicsBuffer quad = Strip(0, RuinNative.RUIN_VERTICES_PER_INSTANCE),
            ring = Strip(RuinNative.RUIN_RING_FIRST_VERTEX, RuinNative.RUIN_RING_VERTICES);
        RuinCore* core;
        // The mask atlas is an array. One that grew is copied from as this frame's commands run, then freed.
        RenderTexture atlas, images, empty, outgrown;
        GraphicsBuffer upload;
        NativeArray<byte> staging;
        // Where the writes of each of the mask atlas's layers start among this frame's.
        int[] firsts = new int[2];
        // Target 0 is the page's texture, and target t is ruin_core_targets()[t - 1]'s.
        Target[] targets = new Target[1];
        // Targets drawn at a backdrop, not with the others.
        bool[] late = new bool[1];
        int targetCount = 1;
        // This frame's passes and their items: pass p's are items[itemsAt[p]] to items[itemsAt[p + 1]].
        RuinPass[] passes = new RuinPass[8];
        int[] itemsAt = new int[9];
        RuinPassItem[] items = new RuinPassItem[32];
        int passCount;
        // What the draws last set, to set only what changes.
        int globalsAt;
        Vector4? scissor;
        Texture layer, mask, picture;
        int pictureLevel, pictureLast;
        bool warned;
        readonly Dictionary<uint, Picture> pictures = new Dictionary<uint, Picture>();
        // What draws 3D views on the GPU, or null where it can't. It takes them over once its shader is compiled: until then
        // the core draws them.
        readonly RuinViews views;
        bool drawsViews;

        /// <summary>
        /// The page's last frame: premultiplied, sRGB encoded colors, the page's top row first. Null for a page that's drawn
        /// into the world (<see cref="InWorld"/>).
        /// </summary>
        public RenderTexture Texture => targets[0].texture;

        /// <summary>The layers of the texture that glyphs and shapes are drawn from, which grows a layer at a time.</summary>
        public int AtlasLayers => atlas == null ? 0 : atlas.volumeDepth;

        /// <summary>
        /// Whether the last frame has a texture of the game's in it that may change without the page changing, such as a
        /// render texture: then draw every frame.
        /// </summary>
        public bool IsLive { get; private set; }

        /// <summary>How many pictures have textures of their own now.</summary>
        public int Pictures => pictures.Count;

        /// <summary>
        /// Whether the GPU draws 3D views too. When not, because it can't or while the editor compiles their shader, Ruin draws
        /// each on the CPU, whenever something in it moves.
        /// </summary>
        public bool DrawsViews => drawsViews;

        /// <summary>Canvases in the last frame, which it doesn't draw yet.</summary>
        public int Skipped { get; private set; }

        /// <summary>Whether this GPU can draw pages; when not, <paramref name="why"/> says what's missing.</summary>
        public static bool IsSupported(out string why)
        {
            if (SystemInfo.graphicsDeviceType == GraphicsDeviceType.Null)
            {
                why = "there's no graphics device";
                return false;
            }
            var shader = Resources.Load<Shader>(ShaderName);
            if (shader == null)
            {
                why = "the package's RuinPage shader is missing";
            }
            else if (!shader.isSupported)
            {
                why = $"Ruin's shader doesn't run on {SystemInfo.graphicsDeviceType}, or didn't compile";
            }
            else if (SystemInfo.maxComputeBufferInputsVertex < 7 || SystemInfo.maxComputeBufferInputsFragment < 7)
            {
                why = "its shaders can't read enough buffers";
            }
            else if (!SystemInfo.SupportsRenderTextureFormat(RenderTextureFormat.R8))
            {
                why = "it can't draw into an R8 texture";
            }
            else
            {
                why = "";
                return true;
            }
            return false;
        }

        /// <summary>A painter, or null where <see cref="IsSupported"/> says no.</summary>
        public static RuinPainter Create() => IsSupported(out _) ? new RuinPainter() : null;

        RuinPainter()
        {
            commands = own;
            var shader = Resources.Load<Shader>(ShaderName);
            for (int i = 0; i < materials.Length; i++)
            {
                materials[i] = new Material(shader) { hideFlags = HideFlags.HideAndDontSave };
                materials[i].EnableKeyword(PaintKeywords[i]);
            }
            core = RuinNative.ruin_core_new((uint)Mathf.Min(SystemInfo.maxTextureSize, MaxTexture));
            if (core == null)
            {
                throw RuinException.Last("ruin_core_new");
            }
            RuinException.Check(RuinNative.ruin_core_set_reads_blocks(core, ReadsBlocks()), "ruin_core_set_reads_blocks");
            views = RuinViews.Create();
#if UNITY_EDITOR
            compiledViews = new int[RuinViews.Passes];
#endif
        }

        // Unity's objects can only go on the main thread, with Dispose; the core can go on any.
        ~RuinPainter() => FreeCore();

        void FreeCore()
        {
            RuinNative.ruin_core_free(core);
            core = null;
        }

        public void Dispose()
        {
            if (core == null)
            {
                return;
            }
            FreeCore();
            GC.SuppressFinalize(this);
            for (int t = 0; t < targetCount; t++)
            {
                Free(ref targets[t].texture);
            }
            Free(ref atlas);
            Free(ref outgrown);
            Free(ref images);
            Free(ref empty);
            foreach (Picture p in pictures.Values)
            {
                Free(p);
            }
            pictures.Clear();
            views?.Dispose();
            foreach (var buffer in buffers)
            {
                buffer?.Dispose();
            }
            quad.Dispose();
            ring.Dispose();
            FreeUpload();
            own.Dispose();
            foreach (var material in materials)
            {
                Destroy(material);
            }
            FreeWorld();
        }

        /// <summary>
        /// Whether every shader is compiled. Always, in a player. In the editor the first call starts compiling them all,
        /// which can take minutes after an import; <see cref="Draw"/> waits only for those the page needs.
        /// </summary>
        public bool IsReady
        {
            get
            {
                bool ready = PassesCompiled() & ViewsCompiled();
                for (int shader = 0; shader < materials.Length; shader++)
                {
                    ready &= Compiled(shader, PaintPass);
                }
                return ready;
            }
        }

        // Whether the passes any page may need are compiled: all but the paint pass, and quick.
        bool PassesCompiled() =>
            Compiled(0, EffectPass) & Compiled(0, TexelsPass) & Compiled(0, CopyPass) & Compiled(0, ShowPass);

        bool ViewsCompiled()
        {
            bool ready = true;
#if UNITY_EDITOR
            for (int pass = 0; views != null && pass < RuinViews.Passes; pass++)
            {
                ready &= Compiled(views.material, pass, ref compiledViews[pass]);
            }
#endif
            return ready;
        }

        // Whether a pass of a material is compiled. The editor compiles one when it's first asked for, and draws nothing
        // with it, or something else, until it's done.
#if UNITY_EDITOR
        bool Compiled(int shader, int pass) =>
            Compiled(materials[shader], pass, ref compiled[shader * (ShowPass + 1) + pass]);

        static bool Compiled(Material material, int pass, ref int state)
        {
            if (state != Done && UnityEditor.ShaderUtil.IsPassCompiled(material, pass))
            {
                state = Done;
            }
            else if (state == 0)
            {
                state = Asked;
                // Without holding the editor up, even where it's set to (a project's settings can, and batch mode does).
                bool allowed = UnityEditor.ShaderUtil.allowAsyncCompilation;
                UnityEditor.ShaderUtil.allowAsyncCompilation = true;
                UnityEditor.ShaderUtil.CompilePass(material, pass);
                UnityEditor.ShaderUtil.allowAsyncCompilation = allowed;
            }
            return state == Done;
        }

        const int Asked = 1, Done = 2;
        readonly int[] compiled = new int[PaintKeywords.Length * (ShowPass + 1)];
        readonly int[] compiledViews;
#else
        static bool Compiled(int shader, int pass) => true;
#endif

        /// <summary>
        /// Whether the GPU still holds what was drawn: a lost device empties its textures. When it doesn't, make another
        /// painter.
        /// </summary>
        public bool IsIntact =>
            (atlas == null || atlas.IsCreated()) && (images == null || images.IsCreated())
            && (Texture == null || Texture.IsCreated()) && (buffers[0] == null || buffers[0].IsValid());

        /// <summary>
        /// Draws the document's last update into <see cref="Texture"/>. False when it needs a shader the editor is still
        /// compiling, which never happens in a player: call it again next frame, and don't show the texture meanwhile.
        /// </summary>
        public bool Draw(Document doc)
        {
            bool drawn = Draw(doc.Raw);
            GC.KeepAlive(doc);
            return drawn;
        }

        /// <summary>
        /// The same for a document <see cref="RuinNative"/> lent, such as <c>ruin_document_inspector</c>'s, which has a
        /// painter of its own.
        /// </summary>
        public bool Draw(RuinDocument* doc)
        {
            if (!PassesCompiled())
            {
                return false;
            }
            if (!drawsViews && views != null && ViewsCompiled())
            {
                // One drawn on the CPU before stays as it is until something in it changes.
                RuinException.Check(RuinNative.ruin_core_set_draws_3d(core, true), "ruin_core_set_draws_3d");
                drawsViews = true;
            }
            RuinException.Check(RuinNative.ruin_core_update(core, doc), "ruin_core_update");
            InWorld = RuinNative.ruin_core_in_world(core);
            commands.Clear();
            commands.SetGlobalVector(ReachId, Vector2.one);
            Upload();
            ReadPasses();
            bool ready = PaintsCompiled();
            if (ready)
            {
                MakeTargets();
                DrawTargets();
            }
            Graphics.ExecuteCommandBuffer(commands);
            Free(ref outgrown);
            if (upload != null && upload.count * 4L > KeptUpload)
            {
                FreeUpload();
            }
            return ready;
        }

        // Whether every shader this frame's runs are drawn with is compiled.
        bool PaintsCompiled()
        {
            bool ready = !InWorld || WorldCompiled();
#if UNITY_EDITOR
            for (int i = InWorld ? itemsAt[Math.Min(1, passCount)] : 0; i < itemsAt[passCount]; i++)
            {
                RuinPassItem item = items[i];
                if (item.kind is RuinNative.RUIN_ITEM_INSTANCES or RuinNative.RUIN_ITEM_IMAGE or RuinNative.RUIN_ITEM_LAYER
                    or RuinNative.RUIN_ITEM_MASKED)
                {
                    RuinRun* runs = Runs(item, out int count);
                    for (int k = 0; k < count; k++)
                    {
                        ready &= Compiled(ShaderOf(runs[k]), PaintPass);
                    }
                }
            }
#endif
            return ready;
        }

        /// <summary>
        /// Draws <see cref="Texture"/> over the screen: call it in <c>OnGUI</c>, for a repaint. That's after everything
        /// the cameras drew, in every render pipeline.
        /// </summary>
        public void Show(Rect at)
        {
            // When the screen encodes what's drawn (a linear project), it takes linear colors; when it doesn't, the page
            // blends in sRGB there too.
            bool linear = QualitySettings.activeColorSpace == ColorSpace.Linear && GL.sRGBWrite;
            materials[0].SetFloat(ToLinearId, linear ? 1 : 0);
            Graphics.DrawTexture(at, Texture, materials[0], ShowPass);
        }

        // Steps 1 and 2: buffers and atlases big enough, and what changed in them.
        void Upload()
        {
            for (int b = 0; b < buffers.Length; b++)
            {
                int words = Math.Max(checked((int)((RuinNative.ruin_core_capacity(core, (RuinBuffer)b) + 3) / 4)), 64);
                if (buffers[b] == null || buffers[b].count < words)
                {
                    // Its contents are written whole after any growth.
                    buffers[b]?.Dispose();
                    buffers[b] = new GraphicsBuffer(GraphicsBuffer.Target.Raw, words, 4) { name = $"Ruin {(RuinBuffer)b}" };
                }
            }
            nuint count;
            RuinBufferWrite* writes = RuinNative.ruin_core_writes(core, &count);
            for (int i = 0; i < (int)count; i++)
            {
                int words = (int)(writes[i].len / 4);
                if (words > 0)
                {
                    buffers[(int)writes[i].buffer].SetData(
                        View(writes[i].data, words), 0, (int)(writes[i].offset / 4), words);
                }
            }

            nuint maskCount, imageCount;
            RuinAtlasWrite* masks = RuinNative.ruin_core_atlas_writes(core, &maskCount);
            RuinAtlasWrite* levels = RuinNative.ruin_core_image_writes(core, &imageCount);
            MakeMasks(RuinNative.ruin_core_atlas_size(core), (int)RuinNative.ruin_core_atlas_layers(core));
            MakeAtlas(ref empty, 1, GraphicsFormat.R8G8B8A8_UNorm, "Ruin nothing");
            if (imageCount > 0 || images != null)
            {
                uint side = RuinNative.ruin_core_image_atlas_size(core);
                MakeAtlas(ref images, side, GraphicsFormat.R8G8B8A8_UNorm, "Ruin images");
            }
            UploadTexels(masks, (int)maskCount, levels, (int)imageCount);
            views?.Upload(core);
            UploadPictures();
            views?.Draw(commands, core, pictures);
            RuinException.Check(RuinNative.ruin_core_clear_writes(core), "ruin_core_clear_writes");
        }

        static bool ReadsBlocks()
        {
            // A card that reads DXT5 reads BC2 too, which TextureFormat has no name for.
            return SystemInfo.SupportsTextureFormat(TextureFormat.DXT1) && SystemInfo.SupportsTextureFormat(TextureFormat.DXT5)
                && SystemInfo.SupportsTextureFormat(TextureFormat.BC4) && SystemInfo.SupportsTextureFormat(TextureFormat.BC5)
                && SystemInfo.SupportsTextureFormat(TextureFormat.BC6H) && SystemInfo.SupportsTextureFormat(TextureFormat.BC7);
        }

        static GraphicsFormat FormatOf(uint texels) => texels switch
        {
            RuinNative.RUIN_TEXEL_BC1 => GraphicsFormat.RGBA_DXT1_UNorm,
            RuinNative.RUIN_TEXEL_BC2 => GraphicsFormat.RGBA_DXT3_UNorm,
            RuinNative.RUIN_TEXEL_BC3 => GraphicsFormat.RGBA_DXT5_UNorm,
            RuinNative.RUIN_TEXEL_BC4 => GraphicsFormat.R_BC4_UNorm,
            RuinNative.RUIN_TEXEL_BC5 => GraphicsFormat.RG_BC5_UNorm,
            RuinNative.RUIN_TEXEL_BC6H => GraphicsFormat.RGB_BC6H_UFloat,
            RuinNative.RUIN_TEXEL_BC7 => GraphicsFormat.RGBA_BC7_UNorm,
            _ => GraphicsFormat.R8G8B8A8_UNorm,
        };

        // Pictures' own textures: those nothing draws any more go, and the new ones are made. The last frame's commands have
        // run, so nothing waits for one that goes.
        void UploadPictures()
        {
            nuint count;
            uint* drops = RuinNative.ruin_core_texture_drops(core, &count);
            for (int i = 0; i < (int)count; i++)
            {
                if (pictures.TryGetValue(drops[i], out Picture had))
                {
                    Free(had);
                    pictures.Remove(drops[i]);
                }
            }
            RuinTextureWrite* writes = RuinNative.ruin_core_texture_writes(core, &count);
            for (int i = 0; i < (int)count; i++)
            {
                RuinTextureWrite write = writes[i];
                pictures.TryGetValue(write.id, out Picture had);
                if (write.pixels == null)
                {
                    // A 3D view, which RuinViews draws: into what it was drawn into before, when that's the right size.
                    RenderTexture into = had.own as RenderTexture;
                    if (into == null || into.width != write.width || into.height != write.height || !into.IsCreated())
                    {
                        Free(had);
                        into = NewTexture(
                            (int)write.width, (int)write.height, GraphicsFormat.R8G8B8A8_UNorm, "Ruin 3D view");
                    }
                    pictures[write.id] = new Picture { own = into, width = into.width, height = into.height };
                    continue;
                }
                Free(had);
                var made = new Picture { width = (int)write.width, height = (int)write.height, level = (int)write.level };
                // A 3D view has a key too, which the game never gave: its pixels are Ruin's to upload.
                if (write.key != 0 && RuinTextures.Find(write.key, out _))
                {
                    made.key = write.key;
                }
                else
                {
                    bool blocks = write.format != RuinNative.RUIN_TEXEL_RGBA8;
                    int width = blocks ? (made.width + 3) & ~3 : made.width;
                    int height = blocks ? (made.height + 3) & ~3 : made.height;
                    var still = new Texture2D(width, height, FormatOf(write.format), TextureCreationFlags.None)
                    {
                        name = "Ruin picture",
                        filterMode = FilterMode.Point,
                        hideFlags = HideFlags.HideAndDontSave,
                    };
                    still.LoadRawTextureData((IntPtr)write.pixels, checked((int)write.len));
                    // The graphics card's copy alone.
                    still.Apply(false, true);
                    made.own = still;
                }
                pictures[write.id] = made;
            }
        }

        static void Free(Picture picture)
        {
            if (picture.own is RenderTexture view)
            {
                Free(ref view);
            }
            else if (picture.own != null)
            {
                Destroy(picture.own);
            }
        }

        // The mask atlas, an array of `layers` layers `side` texels square: one of another size starts empty, and the core
        // sends every mask again; one with more layers starts with the old one's.
        void MakeMasks(uint side, int layers)
        {
            int size = Mathf.Max((int)side, 1);
            layers = Mathf.Max(layers, 1);
            if (atlas != null && atlas.width == size && atlas.volumeDepth == layers)
            {
                return;
            }
            RenderTexture old = atlas;
            atlas = NewTexture(size, size, GraphicsFormat.R8_UNorm, "Ruin masks", layers);
            int kept = old != null && old.width == size && old.volumeDepth < layers ? old.volumeDepth : 0;
            for (int layer = 0; layer < layers; layer++)
            {
                if (layer < kept)
                {
                    commands.CopyTexture(old, layer, atlas, layer);
                    continue;
                }
                commands.SetRenderTarget(new RenderTargetIdentifier(atlas, 0, CubemapFace.Unknown, layer),
                    RenderBufferLoadAction.DontCare, RenderBufferStoreAction.Store);
                commands.ClearRenderTarget(false, true, Color.clear);
            }
            Free(ref outgrown);
            outgrown = old;
        }

        // An atlas `side` texels square: a new one is cleared, and the core sends everything in it again.
        void MakeAtlas(ref RenderTexture texture, uint side, GraphicsFormat format, string name)
        {
            int size = Mathf.Max((int)side, 1);
            if (texture != null && texture.width == size)
            {
                return;
            }
            Free(ref texture);
            texture = NewTexture(size, size, format, name);
            commands.SetRenderTarget(texture, RenderBufferLoadAction.DontCare, RenderBufferStoreAction.Store);
            commands.ClearRenderTarget(false, true, Color.clear);
        }

        // The atlas writes, drawn from a buffer: a record for each, then their texels (the shader's "Texels" pass).
        void UploadTexels(RuinAtlasWrite* masks, int maskCount, RuinAtlasWrite* levels, int imageCount)
        {
            int count = maskCount + imageCount;
            if (count == 0)
            {
                return;
            }
            long bytes = count * 16L;
            for (int i = 0; i < count; i++)
            {
                bytes += Padded(i < maskCount ? masks[i].len : levels[i - maskCount].len);
            }
            int size = checked((int)bytes);
            if (upload == null || upload.count * 4L < size)
            {
                FreeUpload();
                // Rounding up a big one, which isn't kept, would be for nothing.
                int room = size > KeptUpload ? size : Mathf.NextPowerOfTwo(Mathf.Max(size, 4096));
                upload = new GraphicsBuffer(GraphicsBuffer.Target.Raw, room / 4, 4) { name = "Ruin texels" };
                staging = new NativeArray<byte>(room, Allocator.Persistent, NativeArrayOptions.UninitializedMemory);
            }
            byte* to = (byte*)staging.GetUnsafePtr();
            long at = count * 16L;
            // The masks a layer at a time, in order in each, and each layer's drawn together.
            int layers = atlas.volumeDepth, next = 0;
            if (firsts.Length <= layers)
            {
                firsts = new int[layers + 1];
            }
            for (int layer = 0; layer < layers; layer++)
            {
                firsts[layer] = next;
                for (int i = 0; i < maskCount; i++)
                {
                    if (masks[i].layer == layer)
                    {
                        Put(masks[i], 1);
                    }
                }
            }
            firsts[layers] = next;
            for (int i = 0; i < imageCount; i++)
            {
                Put(levels[i], 4);
            }

            void Put(RuinAtlasWrite write, uint texel)
            {
                uint* record = (uint*)(to + next++ * 16);
                record[0] = write.x | write.y << 16;
                record[1] = write.width | write.height << 16;
                record[2] = (uint)at;
                record[3] = texel;
                UnsafeUtility.MemCpy(to + at, write.pixels, (long)write.len);
                at += Padded(write.len);
            }
            upload.SetData(View(to, size / 4), 0, 0, size / 4);
            commands.SetGlobalBuffer(TexelsId, upload);
            for (int layer = 0; layer < layers; layer++)
            {
                DrawTexels(atlas, layer, firsts[layer], firsts[layer + 1] - firsts[layer]);
            }
            DrawTexels(images, 0, maskCount, imageCount);
        }

        static long Padded(nuint bytes) => ((long)bytes + 3) & ~3L;

        void FreeUpload()
        {
            upload?.Dispose();
            upload = null;
            if (staging.IsCreated)
            {
                staging.Dispose();
            }
        }

        void DrawTexels(RenderTexture into, int layer, int first, int count)
        {
            if (count == 0)
            {
                return;
            }
            commands.SetRenderTarget(new RenderTargetIdentifier(into, 0, CubemapFace.Unknown, layer),
                RenderBufferLoadAction.Load, RenderBufferStoreAction.Store);
            commands.SetGlobalInteger(FirstId, first);
            commands.SetGlobalInteger(SideId, into.width);
            Draw(quad, TexelsPass, count);
        }

        // This frame's passes and items, copied: a backdrop draws passes in the middle of another, and Ruin's arrays only
        // last until the next is asked for.
        void ReadPasses()
        {
            passCount = RuinNative.ruin_core_is_prepared(core) ? (int)RuinNative.ruin_core_pass_count(core) : 0;
            if (passes.Length < passCount)
            {
                passes = new RuinPass[Mathf.NextPowerOfTwo(passCount)];
                itemsAt = new int[passes.Length + 1];
            }
            int at = 0;
            for (int p = 0; p < passCount; p++)
            {
                fixed (RuinPass* pass = &passes[p])
                {
                    RuinException.Check(RuinNative.ruin_core_pass(core, (uint)p, pass), "ruin_core_pass");
                }
                nuint count;
                RuinPassItem* from = RuinNative.ruin_core_pass_items(core, (uint)p, &count);
                int n = (int)count;
                if (items.Length < at + n)
                {
                    Array.Resize(ref items, Mathf.NextPowerOfTwo(at + n));
                }
                for (int i = 0; i < n; i++)
                {
                    items[at + i] = from[i];
                }
                itemsAt[p] = at;
                at += n;
            }
            itemsAt[passCount] = at;
        }

        // Step 3: the page's texture, and one for each layer target.
        void MakeTargets()
        {
            nuint layers;
            RuinSize* sizes = RuinNative.ruin_core_targets(core, &layers);
            int count = (int)layers + 1;
            for (int t = count; t < targetCount; t++)
            {
                Free(ref targets[t].texture);
            }
            if (targets.Length < count)
            {
                Array.Resize(ref targets, Mathf.NextPowerOfTwo(count));
                late = new bool[targets.Length];
            }
            targetCount = count;

            RuinView view = RuinNative.ruin_core_view(core);
            ref Target page = ref targets[0];
            page.width = Mathf.Max((int)view.width, 1);
            page.height = Mathf.Max((int)view.height, 1);
            if (InWorld)
            {
                Free(ref page.texture);
            }
            else if (page.texture == null || page.texture.width != page.width || page.texture.height != page.height)
            {
                Free(ref page.texture);
                page.texture = NewTexture(page.width, page.height, GraphicsFormat.R8G8B8A8_UNorm, "Ruin page");
            }
            for (int t = 1; t < count; t++)
            {
                ref Target target = ref targets[t];
                target.width = Mathf.Max((int)sizes[t - 1].width, 1);
                target.height = Mathf.Max((int)sizes[t - 1].height, 1);
                int width = RoomFor(target.width), height = RoomFor(target.height);
                RenderTexture had = target.texture;
                if (had == null || had.width < target.width || had.height < target.height
                    || (long)had.width * had.height > LayerSlack * width * height)
                {
                    Free(ref target.texture);
                    target.texture = NewTexture(width, height, GraphicsFormat.R8G8B8A8_UNorm, "Ruin layer");
                }
                late[t] = false;
            }
            for (int p = 1; p < passCount; p++)
            {
                if (passes[p].composited == 2 && passes[p].target < targetCount)
                {
                    late[passes[p].target] = true;
                }
            }
        }

        static int RoomFor(int side) =>
            Mathf.Max(Mathf.Min((side + LayerStep - 1) / LayerStep * LayerStep, SystemInfo.maxTextureSize), side);

        // Step 4: each target from the last to the first, with the passes drawn into it from the last to the first.
        void DrawTargets()
        {
            BindPage();
            Skipped = 0;
            IsLive = false;
            // A page in the world has its root pass drawn by each camera.
            for (int t = targetCount - 1; t >= (InWorld ? 1 : 0); t--)
            {
                if (t > 0 && late[t])
                {
                    continue;
                }
                Begin(t, true);
                for (int p = passCount - 1; p >= 0; p--)
                {
                    bool drawn = p == 0 ? t == 0 : t > 0 && passes[p].composited == 1 && passes[p].target == t;
                    if (drawn)
                    {
                        DrawPass(p, t);
                    }
                }
            }
            if (Skipped > 0 && !warned)
            {
                warned = true;
                Debug.LogWarning("Ruin: the page has canvases, which the Unity package doesn't draw yet");
            }
        }

        // The page's buffers and atlases, for the draws to come.
        void BindPage()
        {
            for (int b = 0; b < buffers.Length; b++)
            {
                commands.SetGlobalBuffer(BufferIds[b], buffers[b]);
            }
            commands.SetGlobalTexture(AtlasId, atlas);
            commands.SetGlobalTexture(ImagesId, images != null ? images : empty);
            picture = null;
            SetPicture(empty, 0, -1);
        }

        // Turns to target `t`, cleared or keeping what it holds.
        void Begin(int t, bool clear)
        {
            Target target = targets[t];
            // Unbound first: a layer composited before may be what's drawn into now.
            layer = mask = null;
            SetLayers(empty, empty);
            commands.SetRenderTarget(target.texture, clear ? RenderBufferLoadAction.DontCare : RenderBufferLoadAction.Load,
                RenderBufferStoreAction.Store);
            if (clear)
            {
                commands.ClearRenderTarget(false, true, Color.clear);
            }
            commands.SetGlobalVector(ReachId,
                new Vector2((float)target.width / target.texture.width, (float)target.height / target.texture.height));
            globalsAt = -1;
            scissor = null;
        }

        void DrawPass(int p, int t)
        {
            Vector4 whole = PassScissor(p, t);
            int globals = (int)passes[p].globals_offset;
            for (int i = itemsAt[p]; i < itemsAt[p + 1]; i++)
            {
                RuinPassItem item = items[i];
                switch (item.kind)
                {
                    case RuinNative.RUIN_ITEM_INSTANCES:
                        SetScissor(whole);
                        Paint(item, globals, empty, empty);
                        break;
                    case RuinNative.RUIN_ITEM_IMAGE:
                        SetScissor(whole);
                        BindPicture(item.texture);
                        Paint(item, globals, empty, empty);
                        break;
                    case RuinNative.RUIN_ITEM_LAYER:
                    case RuinNative.RUIN_ITEM_MASKED:
                        Texture content = PassTexture(item.pass, t);
                        if (content != null)
                        {
                            Texture cut = item.kind == RuinNative.RUIN_ITEM_MASKED ? PassTexture(item.mask_pass, t) : null;
                            SetScissor(whole);
                            Paint(item, globals, content, cut != null ? cut : empty);
                        }
                        break;
                    case RuinNative.RUIN_ITEM_EFFECT:
                        Effect(p, item.index, t);
                        break;
                    case RuinNative.RUIN_ITEM_BACKDROP:
                        Backdrop(p, item.index, t);
                        Begin(t, false);
                        break;
                    default:
                        Skipped++;
                        break;
                }
            }
        }

        Vector4 PassScissor(int p, int t)
        {
            if (t == 0)
            {
                return new Vector4(0, 0, targets[0].width, targets[0].height);
            }
            fixed (RuinPass* pass = &passes[p])
            {
                return Edges(pass->offset[0], pass->offset[1], pass->size[0], pass->size[1]);
            }
        }

        static Vector4 Edges(uint x, uint y, uint width, uint height) =>
            new Vector4(x, y, (float)x + width, (float)y + height);

        // The texture pass `p` drew into, if it did and it isn't target `into`, which is being drawn.
        Texture PassTexture(uint p, int into)
        {
            if (p >= passCount || passes[p].composited == 0)
            {
                return null;
            }
            int t = (int)passes[p].target;
            return t == 0 || t == into || t >= targetCount ? null : targets[t].texture;
        }

        void SetScissor(Vector4 edges)
        {
            if (scissor != edges)
            {
                scissor = edges;
                commands.SetGlobalVector(ScissorId, edges);
            }
        }

        void SetGlobals(int offset)
        {
            if (globalsAt != offset)
            {
                globalsAt = offset;
                commands.SetGlobalInteger(GlobalsAtId, offset);
            }
        }

        void SetLayers(Texture content, Texture cut)
        {
            if (!ReferenceEquals(layer, content))
            {
                layer = content;
                commands.SetGlobalTexture(LayerId, content);
            }
            if (!ReferenceEquals(mask, cut))
            {
                mask = cut;
                commands.SetGlobalTexture(MaskId, cut);
            }
        }

        void SetPicture(Texture texture, int level, int last)
        {
            if (!ReferenceEquals(picture, texture))
            {
                picture = texture;
                commands.SetGlobalTexture(PictureId, texture);
            }
            else if (pictureLevel == level && pictureLast == last)
            {
                return;
            }
            (pictureLevel, pictureLast) = (level, last);
            commands.SetGlobalInteger(PictureLevelId, level);
            commands.SetGlobalInteger(PictureLastId, last);
        }

        // The texture of the picture of this id: nothing while the game's isn't there, or isn't streamed in.
        void BindPicture(uint id)
        {
            Texture texture = empty;
            int level = 0, last = -1;
            if (pictures.TryGetValue(id, out Picture p))
            {
                if (p.own != null)
                {
                    texture = p.own;
                }
                else if (RuinTextures.Find(p.key, out RuinTextures.Known game))
                {
                    IsLive |= !(game.texture is Texture2D);
                    bool there = !(game.texture is Texture2D still)
                        || !still.streamingMipmaps || still.loadedMipmapLevel <= still.activeMipmapLimit;
                    // One made again at another size is drawn once the page is told of it.
                    int left = game.texture is Texture2D cut ? cut.activeMipmapLimit : 0;
                    there &= Mathf.Max(game.texture.width >> (p.level + left), 1) == p.width
                        && Mathf.Max(game.texture.height >> (p.level + left), 1) == p.height;
                    IsLive |= !there;
                    if (there)
                    {
                        texture = game.texture;
                        level = p.level;
                        last = game.topRowFirst ? -1 : p.height - 1;
                    }
                }
            }
            SetPicture(texture, level, last);
        }

        // An item's instances, in the runs Ruin cuts them into, each with the shader that draws it.
        void Paint(RuinPassItem item, int globals, Texture content, Texture cut)
        {
            SetGlobals(globals);
            SetLayers(content, cut);
            RuinRun* runs = Runs(item, out int count);
            for (int i = 0; i < count; i++)
            {
                RuinRun run = runs[i];
                // Only a composite and a plain run have nothing to go around.
                bool filled = item.kind is RuinNative.RUIN_ITEM_LAYER or RuinNative.RUIN_ITEM_MASKED
                    || run.shading == RuinNative.RUIN_SHADING_PLAIN;
                commands.SetGlobalInteger(FirstId, (int)run.first);
                Draw(filled ? quad : ring, PaintPass, (int)(run.end - run.first), ShaderOf(run));
            }
        }

        RuinRun* Runs(RuinPassItem item, out int count)
        {
            nuint n;
            RuinRun* runs = RuinNative.ruin_core_runs(core, item.first, item.end, &n);
            if (runs == null)
            {
                throw RuinException.Last("ruin_core_runs");
            }
            count = (int)n;
            return runs;
        }

        static int ShaderOf(RuinRun run) => run.shading switch
        {
            RuinNative.RUIN_SHADING_PLAIN => Plain,
            RuinNative.RUIN_SHADING_SHAPED => Plain,
            RuinNative.RUIN_SHADING_PATH => Path,
            RuinNative.RUIN_SHADING_FILTER => Filter,
            RuinNative.RUIN_SHADING_CLIPPED => Clipped,
            RuinNative.RUIN_SHADING_CLIPPED_FILTER => ClippedFilter,
            _ => Page,
        };

        void Draw(GraphicsBuffer strip, int pass, int count, int shader = 0) => commands.DrawProcedural(
            strip, Matrix4x4.identity, materials[shader], pass, MeshTopology.Triangles, strip.count, count);

        static GraphicsBuffer Strip(uint first, uint vertices)
        {
            var indices = new ushort[(vertices - 2) * 3];
            for (int i = 0; i < indices.Length; i++)
            {
                indices[i] = (ushort)(first + i / 3 + i % 3);
            }
            var buffer = new GraphicsBuffer(GraphicsBuffer.Target.Index, indices.Length, 2) { name = "Ruin strip" };
            buffer.SetData(indices);
            return buffer;
        }

        void Effect(int p, uint effect, int t)
        {
            RuinEffectPlace place;
            RuinException.Check(RuinNative.ruin_core_effect_place(core, (uint)p, effect, &place), "ruin_core_effect_place");
            if (place.visible == 0 || place.end <= place.first)
            {
                return;
            }
            SetScissor(Edges(place.scissor[0], place.scissor[1], place.scissor[2], place.scissor[3]));
            SetGlobals((int)place.globals_offset);
            commands.SetGlobalInteger(FirstId, (int)place.first);
            commands.DrawProcedural(Matrix4x4.identity, materials[0], EffectPass, MeshTopology.Triangles,
                (int)RuinNative.RUIN_FX_VERTICES_PER_INSTANCE, (int)(place.end - place.first));
        }

        // A backdrop filter: copies what target `t` holds under the box into a layer, then draws the filter's passes, each
        // into its own, for the pass to composite the last one when it goes on.
        void Backdrop(int p, uint backdrop, int t)
        {
            RuinBackdropCopy copy;
            RuinException.Check(
                RuinNative.ruin_core_backdrop_copy(core, (uint)p, backdrop, &copy), "ruin_core_backdrop_copy");
            if (PassTexture(copy.pass, t) == null)
            {
                return;
            }
            int into = (int)passes[copy.pass].target;
            Target from = targets[t], to = targets[into];
            // What the copy doesn't reach, past the target's edge, stays clear.
            Begin(into, true);
            uint width = Math.Min(copy.src[2], Math.Min(Left(from.width, copy.src[0]), Left(to.width, copy.dst[0])));
            uint height = Math.Min(copy.src[3], Math.Min(Left(from.height, copy.src[1]), Left(to.height, copy.dst[1])));
            if (width > 0 && height > 0)
            {
                SetLayers(from.texture, empty);
                SetScissor(Edges(copy.dst[0], copy.dst[1], width, height));
                commands.SetGlobalVector(ShiftId,
                    new Vector2((float)copy.src[0] - copy.dst[0], (float)copy.src[1] - copy.dst[1]));
                commands.SetGlobalVector(SizeId, new Vector2(to.width, to.height));
                Draw(quad, CopyPass, 1);
            }
            FilterBackdrop(copy);
        }

        // The filter's passes, once its copy is drawn.
        void FilterBackdrop(RuinBackdropCopy copy)
        {
            for (uint k = copy.first_pass; k < copy.end_pass && k < passCount; k++)
            {
                int target = (int)passes[k].target;
                if (passes[k].composited != 0 && target > 0 && target < targetCount)
                {
                    Begin(target, true);
                    DrawPass((int)k, target);
                }
            }
        }

        // The texels from `at` to the end of a side.
        static uint Left(int side, uint at) => at < side ? (uint)side - at : 0;

        // An array of `layers` layers, or a texture alone when there are none.
        internal static RenderTexture NewTexture(int width, int height, GraphicsFormat format, string name, int layers = 0)
        {
            // Not sRGB: Ruin's colors are encoded already, and blended as they are.
            var texture = new RenderTexture(width, height, 0, format)
            {
                name = name,
                filterMode = FilterMode.Point,
                wrapMode = TextureWrapMode.Clamp,
                useMipMap = false,
                hideFlags = HideFlags.HideAndDontSave,
            };
            if (layers > 0)
            {
                texture.dimension = TextureDimension.Tex2DArray;
                texture.volumeDepth = layers;
            }
            texture.Create();
            return texture;
        }

        static void Free(ref RenderTexture texture)
        {
            if (texture != null)
            {
                texture.Release();
                Destroy(texture);
            }
            texture = null;
        }

        internal static void Destroy(UnityEngine.Object thing)
        {
            if (Application.isPlaying)
            {
                UnityEngine.Object.Destroy(thing);
            }
            else
            {
                UnityEngine.Object.DestroyImmediate(thing);
            }
        }

        // Words of Ruin's memory as Unity takes them, without a copy: SetData copies them before it returns.
        internal static NativeArray<uint> View(byte* data, int words)
        {
            var view = NativeArrayUnsafeUtility.ConvertExistingDataToNativeArray<uint>(data, words, Allocator.None);
#if ENABLE_UNITY_COLLECTIONS_CHECKS
            NativeArrayUnsafeUtility.SetAtomicSafetyHandle(ref view, AtomicSafetyHandle.GetTempMemoryHandle());
#endif
            return view;
        }
    }
}
