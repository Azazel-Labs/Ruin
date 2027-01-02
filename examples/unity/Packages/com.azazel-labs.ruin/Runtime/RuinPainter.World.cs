// A page drawn straight into a camera's frame, as a panel in its scene: the page's root pass, with the shaders of
// RuinWorld.shader, and no texture of the page between. Its other passes (blurs, masks, faded groups) are drawn into
// textures by Draw, as any page's are. Moving the camera or the panel uploads nothing. The contract is the "world" section
// of ruin.h.

using System;
using UnityEngine;
using UnityEngine.Rendering;

namespace Ruin.Unity
{
    /// <summary>A camera's frame that pages are drawn into with <see cref="RuinPainter.DrawInWorld"/>.</summary>
    public struct RuinScene
    {
        /// <summary>What the camera has drawn: linear light (in a linear project), before bloom and the tonemapper.</summary>
        public RenderTargetIdentifier color;

        /// <summary>The camera's depth texture, of one sample a pixel.</summary>
        public RenderTargetIdentifier depth;

        /// <summary>The rectangle of both that the camera draws in, in texels from their first row, which is the bottom.</summary>
        public Rect view;

        /// <summary>How to make a texture that holds a copy of <see cref="color"/>, for what a page blurs behind it.</summary>
        public RenderTextureDescriptor copy;
    }

    public sealed unsafe partial class RuinPainter
    {
        const string WorldShaderName = "Ruin/RuinWorld";

        // The world shader's passes.
        const int WorldPagePass = 0, WorldMarkPass = 1, WorldBackdropPass = 2;

        // The page pass's shaders: each for what a smaller one can't draw.
        const int WorldPlain = 0, WorldBoxes = 1, WorldGradients = 2, WorldPictures = 3, WorldPath = 4,
            WorldPlainGradients = 5, WorldWhole = 6;
        static readonly string[] WorldKeywords =
        {
            "RUIN_PLAIN", "RUIN_BOXES", "RUIN_GRADIENTS", "RUIN_PICTURES", "RUIN_PATH", "RUIN_PLAIN_GRADIENTS",
            "RUIN_WHOLE",
        };

        static readonly int WorldId = Shader.PropertyToID("_RuinWorld"), DepthId = Shader.PropertyToID("_RuinDepth"),
            ThroughId = Shader.PropertyToID("_RuinThrough"), UnderId = Shader.PropertyToID("_RuinUnder");

        Material[] worldMaterials;
        // An instance's strip, around what it draws and the hollow it leaves.
        GraphicsBuffer band;
        readonly Vector4[] record = new Vector4[RuinNative.RUIN_WORLD_FLOATS / 4];

        /// <summary>
        /// Whether the last frame's page is drawn into the world, as its document said
        /// (<c>ruin_document_set_in_world</c>): by <see cref="DrawInWorld"/>, and not into <see cref="Texture"/>.
        /// </summary>
        public bool InWorld { get; private set; }

        /// <summary>Whether the High Definition pipeline draws the project's cameras.</summary>
        static bool HighDefinition
        {
            get
            {
                RenderPipelineAsset asset = GraphicsSettings.currentRenderPipeline;
                return asset != null && asset.GetType().Name == "HDRenderPipelineAsset";
            }
        }

        void MakeWorld()
        {
            if (worldMaterials != null)
            {
                return;
            }
            var shader = Resources.Load<Shader>(WorldShaderName);
            if (shader == null)
            {
                throw new InvalidOperationException("Ruin: the package's RuinWorld shader is missing");
            }
            bool hd = HighDefinition;
            band = Strip(0, RuinNative.RUIN_WORLD_VERTICES);
            worldMaterials = new Material[WorldKeywords.Length];
            for (int i = 0; i < worldMaterials.Length; i++)
            {
                worldMaterials[i] = new Material(shader) { hideFlags = HideFlags.HideAndDontSave };
                worldMaterials[i].EnableKeyword(WorldKeywords[i]);
                if (hd)
                {
                    worldMaterials[i].EnableKeyword("RUIN_HD");
                }
            }
        }

        void FreeWorld()
        {
            band?.Dispose();
            band = null;
            foreach (Material material in worldMaterials ?? Array.Empty<Material>())
            {
                Destroy(material);
            }
            worldMaterials = null;
        }

        // Whether what draws most pages into the world is compiled: the editor compiles each when it's first asked for. The shader
        // for whole pages takes the longest, and few need it.
        bool WorldCompiled()
        {
            MakeWorld();
            bool ready = true;
            for (int i = 0; i < worldMaterials.Length + 2; i++)
            {
                ready &= i == WorldWhole || WorldCompiled(i);
            }
            return ready;
        }

        // The same for one of its shaders, or, after those, the pointer's mark and what's behind a blur.
        bool WorldCompiled(int i)
        {
#if UNITY_EDITOR
            (int shader, int pass) = i < worldMaterials.Length
                ? (i, WorldPagePass) : (0, i == worldMaterials.Length ? WorldMarkPass : WorldBackdropPass);
            if (worldCompiled[i] == Done)
            {
                return true;
            }
            if (UnityEditor.ShaderUtil.IsPassCompiled(worldMaterials[shader], pass))
            {
                worldCompiled[i] = Done;
                return true;
            }
            if (worldCompiled[i] == 0)
            {
                worldCompiled[i] = Asked;
                bool allowed = UnityEditor.ShaderUtil.allowAsyncCompilation;
                UnityEditor.ShaderUtil.allowAsyncCompilation = true;
                UnityEditor.ShaderUtil.CompilePass(worldMaterials[shader], pass);
                UnityEditor.ShaderUtil.allowAsyncCompilation = allowed;
            }
            return false;
#else
            return true;
#endif
        }

#if UNITY_EDITOR
        readonly int[] worldCompiled = new int[WorldKeywords.Length + 2];
#endif

        /// <summary>
        /// Draws the last frame's page into a camera's: after the scene, and before bloom and the tonemapper. Call it for each
        /// camera that sees the panel, as often as it does, once <see cref="Draw(Document)"/> returned true.
        /// <paramref name="view"/> says where the panel is, <paramref name="into"/> is what the camera draws with, and is left
        /// drawing into the scene's color.
        /// </summary>
        public void DrawInWorld(CommandBuffer into, in RuinScene scene, RuinWorldView view)
        {
            if (!InWorld || worldMaterials == null || passCount == 0)
            {
                return;
            }
            fixed (Vector4* rows = record)
            {
                if (!RuinNative.ruin_world_record(&view, (float*)rows))
                {
                    return;
                }
            }
            commands = into;
            try
            {
                BindPage();
                commands.SetGlobalVectorArray(WorldId, record);
                commands.SetGlobalTexture(DepthId, scene.depth);
                BeginInWorld(scene);
                for (int i = itemsAt[0]; i < itemsAt[1]; i++)
                {
                    RuinPassItem item = items[i];
                    switch (item.kind)
                    {
                        case RuinNative.RUIN_ITEM_INSTANCES:
                            PaintInWorld(item);
                            break;
                        case RuinNative.RUIN_ITEM_IMAGE:
                            BindPicture(item.texture);
                            PaintInWorld(item);
                            break;
                        case RuinNative.RUIN_ITEM_LAYER:
                        case RuinNative.RUIN_ITEM_MASKED:
                            Texture content = PassTexture(item.pass, 0);
                            if (content != null)
                            {
                                Texture cut = item.kind == RuinNative.RUIN_ITEM_MASKED ? PassTexture(item.mask_pass, 0) : null;
                                SetLayers(content, cut != null ? cut : empty);
                                DrawBand(WorldPictures, item.first, item.end);
                                SetLayers(empty, empty);
                            }
                            break;
                        case RuinNative.RUIN_ITEM_BACKDROP:
                            BackdropInWorld(item.index, scene);
                            BeginInWorld(scene);
                            break;
                        default:
                            // Its canvases and effects have passes of their own.
                            break;
                    }
                }
                if (view.pointer_color[3] > 0)
                {
                    commands.DrawProcedural(quad, Matrix4x4.identity, worldMaterials[0], WorldMarkPass, MeshTopology.Triangles,
                        quad.count, 1);
                }
            }
            finally
            {
                commands = own;
            }
        }

        void BeginInWorld(in RuinScene scene)
        {
            layer = mask = null;
            SetLayers(empty, empty);
            commands.SetRenderTarget(scene.color, RenderBufferLoadAction.Load, RenderBufferStoreAction.Store);
            commands.SetViewport(scene.view);
            globalsAt = -1;
            scissor = null;
            SetGlobals((int)passes[0].globals_offset);
        }

        void PaintInWorld(RuinPassItem item)
        {
            nuint count;
            RuinRun* runs = RuinNative.ruin_core_world_runs(core, item.first, item.end, &count);
            if (runs == null && count > 0)
            {
                throw RuinException.Last("ruin_core_world_runs");
            }
            for (int i = 0; i < (int)count; i++)
            {
                DrawBand(WorldShaderOf(runs[i]), runs[i].first, runs[i].end);
            }
        }

        void DrawBand(int shader, uint first, uint end)
        {
            if (end > first && WorldCompiled(shader))
            {
                commands.SetGlobalInteger(FirstId, (int)first);
                commands.DrawProcedural(band, Matrix4x4.identity, worldMaterials[shader], WorldPagePass,
                    MeshTopology.Triangles, band.count, (int)(end - first));
            }
        }

        static int WorldShaderOf(RuinRun run) => run.shading switch
        {
            RuinNative.RUIN_SHADING_PLAIN => WorldPlain,
            RuinNative.RUIN_SHADING_BOXES => WorldBoxes,
            RuinNative.RUIN_SHADING_GRADIENTS => WorldGradients,
            RuinNative.RUIN_SHADING_PICTURES => WorldPictures,
            RuinNative.RUIN_SHADING_PATH => WorldPath,
            RuinNative.RUIN_SHADING_PLAIN_GRADIENTS => WorldPlainGradients,
            _ => WorldWhole,
        };

        // A backdrop filter over the scene: draws what the scene has under each of its texels into its layer, then the filter's
        // passes.
        void BackdropInWorld(uint backdrop, in RuinScene scene)
        {
            uint pass, through;
            bool sees = RuinNative.ruin_core_backdrop_in_world(core, backdrop, &pass, &through);
            if (!sees || PassTexture(pass, 0) == null)
            {
                return;
            }
            // The frame can't be read while it's drawn into, nor where it has several samples a pixel.
            commands.GetTemporaryRT(UnderId, scene.copy, FilterMode.Point);
            if (HighDefinition)
            {
                // A layer of an array.
                commands.CopyTexture(scene.color, 0, 0, UnderId, 0, 0);
            }
            else
            {
                commands.Blit(scene.color, UnderId);
            }
            int target = (int)passes[pass].target;
            Begin(target, true);
            fixed (RuinPass* p = &passes[pass])
            {
                SetScissor(Edges(p->offset[0], p->offset[1], p->size[0], p->size[1]));
                SetGlobals((int)p->globals_offset);
            }
            commands.SetGlobalTexture(LayerId, UnderId);
            layer = null;
            commands.SetGlobalInteger(ThroughId, (int)through);
            commands.DrawProcedural(Matrix4x4.identity, worldMaterials[0], WorldBackdropPass, MeshTopology.Triangles, 3, 1);
            commands.ReleaseTemporaryRT(UnderId);

            RuinBackdropCopy copy;
            RuinException.Check(RuinNative.ruin_core_backdrop_copy(core, 0, backdrop, &copy), "ruin_core_backdrop_copy");
            FilterBackdrop(copy);
        }
    }
}
