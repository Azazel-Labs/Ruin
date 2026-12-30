// The pages in the world, and what draws them into a camera's frame: after its scene, and before its bloom and tonemapper.
// The built-in render pipeline's cameras are here. Universal and HighDefinition beside this have the others', each compiled
// only in a project that has that pipeline.

using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Rendering;

namespace Ruin.Unity
{
    /// <summary>Draws every <see cref="RuinPanel"/>. A render pipeline of your own calls <see cref="Draw"/>.</summary>
    public static class RuinPanels
    {
        static readonly List<RuinPanel> All = new List<RuinPanel>();
        static readonly List<(float far, RuinPanel panel)> Seen = new List<(float, RuinPanel)>();
        static readonly Plane[] Sides = new Plane[6];
        // The built-in pipeline's cameras that draw panels, each with the commands it runs.
        static readonly Dictionary<Camera, CommandBuffer> Hooked = new Dictionary<Camera, CommandBuffer>();

        internal static void Add(RuinPanel panel)
        {
            if (All.Count == 0)
            {
                Camera.onPreCull += Ask;
                Camera.onPreRender += Fill;
            }
            All.Add(panel);
        }

        internal static void Remove(RuinPanel panel)
        {
            All.Remove(panel);
            if (All.Count == 0)
            {
                Camera.onPreCull -= Ask;
                Camera.onPreRender -= Fill;
                foreach (var hooked in Hooked)
                {
                    if (hooked.Key != null)
                    {
                        hooked.Key.RemoveCommandBuffer(CameraEvent.BeforeImageEffects, hooked.Value);
                    }
                    hooked.Value.Dispose();
                }
                Hooked.Clear();
            }
        }

        /// <summary>
        /// Whether a camera has a panel to draw. One with no perspective has none, and neither do an inspector's preview and a
        /// reflection probe.
        /// </summary>
        public static bool AnyIn(Camera camera)
        {
            Seen.Clear();
            if (All.Count == 0 || camera.orthographic
                || (camera.cameraType != CameraType.Game && camera.cameraType != CameraType.SceneView))
            {
                return false;
            }
            GeometryUtility.CalculateFrustumPlanes(camera, Sides);
            Vector3 from = camera.transform.position;
            foreach (RuinPanel panel in All)
            {
                if (panel.HasFrame && (camera.cullingMask & (1 << panel.gameObject.layer)) != 0
                    && GeometryUtility.TestPlanesAABB(Sides, panel.Bounds))
                {
                    Seen.Add(((panel.transform.position - from).sqrMagnitude, panel));
                }
            }
            // The farthest first: each is drawn over those behind it.
            Seen.Sort((a, b) => b.far.CompareTo(a.far));
            return Seen.Count > 0;
        }

        /// <summary>
        /// Draws the panels a camera sees into its frame, with its projection as this frame has it, jitter included (as
        /// <c>Camera.projectionMatrix</c> has it, not the GPU's).
        /// </summary>
        public static void Draw(Camera camera, in Matrix4x4 projection, CommandBuffer into, in RuinScene scene)
        {
            if (!AnyIn(camera))
            {
                return;
            }
            // A camera's texture has its bottom row first.
            Matrix4x4 toClip = Matrix4x4.Scale(new Vector3(1, -1, 1)) * projection;
            Matrix4x4 look = camera.worldToCameraMatrix;
            Vector3 eye = look.inverse.GetColumn(3);
            // From the world with the camera at its origin.
            look.SetColumn(3, new Vector4(0, 0, 0, 1));
            toClip *= look;
            float near = camera.nearClipPlane, far = camera.farClipPlane;
            // 1 / (d x + y) is how far away depth d is.
            Vector2 decode = SystemInfo.usesReversedZBuffer
                ? new Vector2(1 / near - 1 / far, 1 / far) : new Vector2(1 / far - 1 / near, 1 / near);
            foreach ((float _, RuinPanel panel) in Seen)
            {
                panel.Painter.DrawInWorld(into, scene, panel.See(toClip, eye, scene.view, near, decode));
            }
        }

        // The built-in pipeline's cameras.

        static void Ask(Camera camera)
        {
            if (AnyIn(camera))
            {
                camera.depthTextureMode |= DepthTextureMode.Depth;
                // Not the screen itself, which can't be read, and whose top row is first on some graphics APIs.
                camera.forceIntoRenderTexture = true;
            }
        }

        static void Fill(Camera camera)
        {
            bool any = AnyIn(camera);
            if (Hooked.TryGetValue(camera, out CommandBuffer commands))
            {
                commands.Clear();
            }
            else if (any)
            {
                commands = new CommandBuffer { name = "Ruin panels" };
                Hooked[camera] = commands;
                camera.AddCommandBuffer(CameraEvent.BeforeImageEffects, commands);
            }
            if (!any)
            {
                return;
            }
            var size = new RenderTextureDescriptor(camera.pixelWidth, camera.pixelHeight,
                camera.allowHDR ? RenderTextureFormat.DefaultHDR : RenderTextureFormat.Default, 0);
            Draw(camera, camera.projectionMatrix, commands, new RuinScene
            {
                color = BuiltinRenderTextureType.CameraTarget,
                depth = camera.actualRenderingPath == RenderingPath.DeferredShading
                    ? BuiltinRenderTextureType.ResolvedDepth : BuiltinRenderTextureType.Depth,
                view = new Rect(0, 0, camera.pixelWidth, camera.pixelHeight),
                copy = size,
            });
        }
    }
}
