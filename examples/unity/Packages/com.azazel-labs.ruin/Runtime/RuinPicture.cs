// A document's frames in a texture, and that over the screen: RuinPainter draws them on the GPU, and where the GPU can't,
// Ruin's CPU renderer does. RuinOverlay has one for its page, and one for the inspector over it.

using System;
using UnityEngine;

namespace Ruin.Unity
{
    sealed unsafe class RuinPicture : IDisposable
    {
        static bool saidWhy;

        RuinPainter painter;
        bool noPainter;
        // The CPU's frame.
        Texture2D texture;
        byte[] pixels;
        bool redraw = true;

        /// <summary>Whether the last frame was drawn on the GPU.</summary>
        public bool OnGpu { get; private set; }

        /// <summary>Whether there's a frame to show.</summary>
        public bool HasFrame => OnGpu ? painter != null : texture != null;

        /// <summary>
        /// Draws the document's last update when it <paramref name="changed"/> something, or when what draws it does.
        /// </summary>
        public void Draw(RuinDocument* doc, bool changed, bool onCpu)
        {
            bool canGpu = HasPainter(onCpu);
            changed |= redraw || (painter != null && painter.IsLive);
            if (!changed && canGpu == OnGpu)
            {
                return;
            }
            // The CPU draws while the editor compiles a shader the page needs.
            bool gpu = canGpu && painter.Draw(doc);
            if (gpu)
            {
                FreeTexture();
            }
            else if (changed || OnGpu)
            {
                DrawCpu(doc);
            }
            OnGpu = gpu;
            redraw = false;
        }

        // Whether there's a painter to draw with, making one where the GPU can.
        bool HasPainter(bool onCpu)
        {
            if (painter != null && (onCpu || !painter.IsIntact))
            {
                painter.Dispose();
                painter = null;
                redraw = true;
            }
            if (onCpu || noPainter)
            {
                return false;
            }
            if (painter == null)
            {
                painter = RuinPainter.Create();
                if (painter == null)
                {
                    noPainter = true;
                    if (!saidWhy)
                    {
                        saidWhy = true;
                        RuinPainter.IsSupported(out string why);
                        Debug.Log($"Ruin draws its pages on the CPU here: {why}");
                    }
                    return false;
                }
            }
            return true;
        }

        void DrawCpu(RuinDocument* doc)
        {
            pixels = Document.RenderCpu(doc, out uint w, out uint h, pixels);
            if (texture == null || texture.width != w || texture.height != h)
            {
                if (texture != null)
                {
                    UnityEngine.Object.Destroy(texture);
                }
                // sRGB, as Ruin's colors are; straight alpha, as IMGUI blends.
                texture = new Texture2D((int)w, (int)h, TextureFormat.RGBA32, false, false)
                {
                    name = "Ruin page",
                    filterMode = FilterMode.Point,
                    wrapMode = TextureWrapMode.Clamp,
                    hideFlags = HideFlags.DontSave,
                };
            }
            texture.LoadRawTextureData(pixels);
            texture.Apply(false);
        }

        /// <summary>Draws the last frame there, in OnGUI's repaint.</summary>
        public void Show(Rect at)
        {
            if (OnGpu && painter != null)
            {
                painter.Show(at);
            }
            else if (texture != null)
            {
                // Ruin's rows run top to bottom, a texture's bottom to top: draw it flipped.
                GUI.DrawTextureWithTexCoords(at, texture, new Rect(0, 1, 1, -1), true);
            }
        }

        void FreeTexture()
        {
            if (texture != null)
            {
                UnityEngine.Object.Destroy(texture);
            }
            texture = null;
            pixels = null;
        }

        public void Dispose()
        {
            painter?.Dispose();
            painter = null;
            FreeTexture();
            OnGpu = false;
            redraw = true;
        }
    }
}
