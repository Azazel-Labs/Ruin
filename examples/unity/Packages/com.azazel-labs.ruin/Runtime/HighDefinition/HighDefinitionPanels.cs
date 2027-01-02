// Pages in the world for the High Definition Render Pipeline's cameras: a custom pass before post-processing, for every
// camera, so there's no volume to add. The camera's frame settings have custom passes on, as they are at first.

using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.Rendering.HighDefinition;

namespace Ruin.Unity
{
    sealed class HighDefinitionPanels : CustomPass
    {
        static HighDefinitionPanels panels;

#if UNITY_EDITOR
        [UnityEditor.InitializeOnLoadMethod]
#endif
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        static void Start()
        {
            panels ??= new HighDefinitionPanels
            {
                name = "Ruin panels",
                targetColorBuffer = TargetBuffer.None,
                targetDepthBuffer = TargetBuffer.None,
            };
            // The pipeline forgets its passes as play starts, after the editor's call and before the player's.
            CustomPassVolume.RegisterUniqueGlobalCustomPass(CustomPassInjectionPoint.BeforePostProcess, panels);
        }

        protected override void Execute(CustomPassContext context)
        {
            HDCamera seen = context.hdCamera;
            if (!RuinPanels.AnyIn(seen.camera))
            {
                return;
            }
            RenderTextureDescriptor copy = context.cameraColorBuffer.rt.descriptor;
            copy.dimension = TextureDimension.Tex2D;
            copy.volumeDepth = 1;
            copy.enableRandomWrite = false;
            RuinPanels.Draw(seen.camera, seen.camera.projectionMatrix, context.cmd, new RuinScene
            {
                color = new RenderTargetIdentifier(context.cameraColorBuffer, 0, CubemapFace.Unknown, 0),
                depth = context.cameraDepthBuffer,
                view = new Rect(0, 0, seen.actualWidth, seen.actualHeight),
                copy = copy,
            });
        }
    }
}
