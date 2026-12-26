// The game's own textures as pictures on a page: a camera's render texture, a video, any 2D texture. The page draws from the
// texture as it is, in place, so it's never copied, and what changes in it shows without the page being laid out again.

using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Experimental.Rendering;
using UnityEngine.Rendering;

namespace Ruin.Unity
{
    /// <summary>
    /// One page's pictures that are the game's textures. <see cref="RuinOverlay"/> has one; with a <see cref="Document"/> of
    /// your own, make one for it, and call <see cref="Update"/> before each of its updates.
    /// </summary>
    public sealed class RuinTextures
    {
        internal struct Known
        {
            public Texture texture;
            public bool topRowFirst;
        }

        sealed class Given
        {
            public Texture texture;
            public ulong key;
            public bool transparent;
            // What the page was told.
            public int width, height, levels;
            public uint flags;
        }

        // Every texture given to a page, by the key its painter asks for it by.
        static readonly Dictionary<ulong, Known> known = new Dictionary<ulong, Known>();
        static ulong lastKey;

        readonly Dictionary<string, Given> given = new Dictionary<string, Given>();
        readonly List<string> gone = new List<string>();

        /// <summary>
        /// Draws <paramref name="texture"/> wherever the page draws the picture <paramref name="src"/>: an <c>img</c>'s
        /// <c>src</c>, or a <c>url()</c> in its styles. A null one takes it back.
        /// </summary>
        /// <param name="transparent">
        /// For a render texture with alpha of its own, which is premultiplied, as what's blended over a clear one is.
        /// </param>
        /// <param name="topRowFirst">
        /// For a texture whose first row is its top one, as <see cref="RuinPainter.Texture"/>'s is. Unity's have the bottom one
        /// first.
        /// </param>
        /// <returns>False for a texture that isn't 2D, or that has more than one sample a pixel.</returns>
        public bool Set(string src, Texture texture, bool transparent = false, bool topRowFirst = false)
        {
            if (given.TryGetValue(src, out Given had))
            {
                Known was = known[had.key];
                if (texture != null && ReferenceEquals(had.texture, texture) && had.transparent == transparent
                    && was.topRowFirst == topRowFirst)
                {
                    return true;
                }
                known.Remove(had.key);
                given.Remove(src);
            }
            if (texture == null)
            {
                gone.Add(src);
                return true;
            }
            if (texture.dimension != TextureDimension.Tex2D || texture is RenderTexture { bindTextureMS: true })
            {
                return false;
            }
            if (texture is Texture2D still && still.streamingMipmaps)
            {
                // The page reads one mip level, which Unity can't tell.
                still.requestedMipmapLevel = 0;
            }
            gone.Remove(src);
            given[src] = new Given { texture = texture, key = ++lastKey, transparent = transparent };
            known[lastKey] = new Known { texture = texture, topRowFirst = topRowFirst };
            return true;
        }

        /// <summary>Tells the page of the textures that are new, gone or another size.</summary>
        public void Update(Document doc)
        {
            foreach (string src in gone)
            {
                doc.RemoveImage(src);
            }
            gone.Clear();
            foreach (KeyValuePair<string, Given> entry in given)
            {
                Given g = entry.Value;
                if (g.texture == null)
                {
                    continue;
                }
                // A lower quality setting leaves out the biggest mip levels of some textures.
                int without = g.texture is Texture2D still ? still.activeMipmapLimit : 0;
                int width = Mathf.Max(g.texture.width >> without, 1), height = Mathf.Max(g.texture.height >> without, 1);
                int levels = Mathf.Max(g.texture.mipmapCount - without, 1);
                uint flags = Flags(g);
                if (width == g.width && height == g.height && levels == g.levels && flags == g.flags)
                {
                    continue;
                }
                (g.width, g.height, g.levels, g.flags) = (width, height, levels, flags);
                doc.SetImageTexture(entry.Key, (uint)width, (uint)height, g.key, (uint)levels, flags);
            }
        }

        /// <summary>Tells a page that was just opened of all of them, at the next <see cref="Update"/>.</summary>
        public void Forget()
        {
            gone.Clear();
            foreach (Given g in given.Values)
            {
                g.width = 0;
            }
        }

        /// <summary>Takes them all back.</summary>
        public void Clear()
        {
            foreach (KeyValuePair<string, Given> entry in given)
            {
                known.Remove(entry.Value.key);
                gone.Add(entry.Key);
            }
            given.Clear();
        }

        // What a shader reads from it.
        static uint Flags(Given g)
        {
            GraphicsFormat format = g.texture.graphicsFormat;
            bool drawn = g.texture is RenderTexture;
            uint flags = 0;
            // In a gamma project nothing is decoded, and what's drawn is in sRGB whatever holds it.
            if (QualitySettings.activeColorSpace == ColorSpace.Linear
                && (GraphicsFormatUtility.IsSRGBFormat(format) || GraphicsFormatUtility.IsHDRFormat(format)))
            {
                flags |= RuinNative.RUIN_TEXTURE_LINEAR;
            }
            if (!drawn)
            {
                flags |= RuinNative.RUIN_TEXTURE_STRAIGHT;
            }
            if (!g.transparent && (drawn || !GraphicsFormatUtility.HasAlphaChannel(format)))
            {
                flags |= RuinNative.RUIN_TEXTURE_OPAQUE;
            }
            return flags;
        }

        /// <summary>The texture of a key, when a page was given it and it's still around.</summary>
        internal static bool Find(ulong key, out Known found) => known.TryGetValue(key, out found) && found.texture != null;
    }
}
