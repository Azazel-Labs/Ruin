// Pages in the world for the Universal Render Pipeline's cameras: a pass just before post-processing, given to each camera
// that sees a panel, so there's no renderer feature to add.

using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.RenderGraphModule;
using UnityEngine.Rendering.Universal;

namespace Ruin.Unity
{
    static class UniversalPanels
    {
        static readonly Pass Panels = new Pass();

#if UNITY_EDITOR
        [UnityEditor.InitializeOnLoadMethod]
#endif
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        static void Start()
        {
            RenderPipelineManager.beginCameraRendering -= Begin;
            RenderPipelineManager.beginCameraRendering += Begin;
        }

        static void Begin(ScriptableRenderContext context, Camera camera)
        {
            if (GraphicsSettings.currentRenderPipeline is UniversalRenderPipelineAsset && RuinPanels.AnyIn(camera))
            {
                camera.GetUniversalAdditionalCameraData().scriptableRenderer.EnqueuePass(Panels);
            }
        }

        sealed class Pass : ScriptableRenderPass
        {
            sealed class Data
            {
                public Camera camera;
                public Matrix4x4 projection;
                public TextureHandle color, depth;
                public Rect view;
                public RenderTextureDescriptor copy;
            }

            public Pass()
            {
                renderPassEvent = RenderPassEvent.BeforeRenderingPostProcessing;
                // Not the screen itself, which can't be read, and may have its top row first.
                requiresIntermediateTexture = true;
                ConfigureInput(ScriptableRenderPassInput.Depth);
            }

            public override void RecordRenderGraph(RenderGraph graph, ContextContainer frame)
            {
                var resources = frame.Get<UniversalResourceData>();
                var seen = frame.Get<UniversalCameraData>();
                using (var builder = graph.AddUnsafePass("Ruin panels", out Data data))
                {
                    data.camera = seen.camera;
                    data.projection = seen.GetProjectionMatrix();
                    data.color = resources.activeColorTexture;
                    data.depth = resources.cameraDepthTexture;
                    data.copy = seen.cameraTargetDescriptor;
                    data.copy.msaaSamples = 1;
                    data.copy.depthStencilFormat = UnityEngine.Experimental.Rendering.GraphicsFormat.None;
                    data.view = new Rect(0, 0, data.copy.width, data.copy.height);
                    builder.UseTexture(data.color, AccessFlags.ReadWrite);
                    builder.UseTexture(data.depth);
                    builder.AllowPassCulling(false);
                    builder.AllowGlobalStateModification(true);
                    builder.SetRenderFunc(static (Data data, UnsafeGraphContext context) =>
                        RuinPanels.Draw(data.camera, data.projection, CommandBufferHelpers.GetNativeCommandBuffer(context.cmd),
                            new RuinScene
                            {
                                color = (RenderTargetIdentifier)data.color,
                                depth = (RenderTargetIdentifier)data.depth,
                                view = data.view,
                                copy = data.copy,
                            }));
                }
            }
        }
    }
}
