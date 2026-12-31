// Drawing.cs: what a renderer of your own drew, compared with what Ruin's CPU renderer does (`ruin_image_compare`).

using System;

namespace Ruin
{
    /// <summary>A renderer's drawing of a page, compared with Ruin's CPU renderer's.</summary>
    public static unsafe class Drawing
    {
        /// <summary>
        /// Compares a drawing of <paramref name="page"/>'s last frame with the CPU renderer's, by the rule Ruin's own GPU renderer
        /// is held to: <paramref name="width"/> by <paramref name="height"/> pixels at <paramref name="pixels"/>, 4 bytes each,
        /// rows top to bottom, laid out as <paramref name="format"/> says (one of the <c>RUIN_PIXELS_*</c>).
        /// </summary>
        public static RuinComparison Compare(Document page, byte* pixels, uint width, uint height,
            uint format = RuinNative.RUIN_PIXELS_RGBA_PREMULTIPLIED)
        {
            var compared = Compare(page.Raw, pixels, width, height, format);
            GC.KeepAlive(page);
            return compared;
        }

        /// <summary>
        /// The same for a document <see cref="RuinNative"/> lent, such as <c>ruin_document_inspector</c>'s.
        /// </summary>
        public static RuinComparison Compare(RuinDocument* page, byte* pixels, uint width, uint height,
            uint format = RuinNative.RUIN_PIXELS_RGBA_PREMULTIPLIED)
        {
            RuinImage cpu;
            RuinException.Check(RuinNative.ruin_document_render_cpu(page, &cpu), "ruin_document_render_cpu");
            try
            {
                RuinComparison compared;
                RuinException.Check(RuinNative.ruin_image_compare(&cpu, pixels, (nuint)width * height * 4, width, height,
                    format, &compared), "ruin_image_compare");
                return compared;
            }
            finally
            {
                RuinNative.ruin_image_free(&cpu);
            }
        }
    }
}
