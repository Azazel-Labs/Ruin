// The GPU's frames against the CPU renderer's, which every backend is checked against: each of Ruin's example pages on
// its first frame, then after changes a game or a player makes, which take the render core's incremental paths. The
// Godot sample's selftest is the same check.
//
// They need a graphics device, which a batch mode run has unless it's given -nographics: they're skipped without one.
// A frame that differs is saved beside the CPU's in the folder the failure names.

using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using Unity.Collections;
using Unity.Collections.LowLevel.Unsafe;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.TestTools;
using UnityEngine.TestTools.Constraints;
using Is = UnityEngine.TestTools.Constraints.Is;

public sealed unsafe class PainterTests
{
    const uint Width = 800, Height = 600;

    // Transitions and animations stand still at this time, the same for both renderers.
    const double Clock = 0.25;

    // Frames drawn before the first check, so images and fonts that load on the first are in.
    const int Settle = 3;

    // The page of blend modes may have this many pixels in a thousand off, where any other may have one: color-dodge and
    // saturation make many steps of one in near blacks (MAX_OFF_BLEND in crates/ruin/tests/gpu/common).
    const ulong OffBlendPerThousand = 3;

    static readonly string Examples = Path.GetFullPath(Path.Combine(Application.dataPath, "..", ".."));

    static readonly string Pictures = Path.GetFullPath(Path.Combine(Application.dataPath, "..", "Logs", "painter"));

    static IEnumerable<string> Pages()
    {
        yield return "godot/project/pages/selftest.html";
        yield return "unity/Assets/StreamingAssets/Ruin/hud.html";
        foreach (string file in Directory.GetFiles(Examples, "*.html").OrderBy(f => f, StringComparer.Ordinal))
        {
            yield return Path.GetFileName(file);
        }
    }

    RuinPainter painter;

    [UnitySetUp]
    public IEnumerator SetUp()
    {
        if (!RuinPainter.IsSupported(out string why))
        {
            Assert.Ignore($"no GPU drawing here: {why}");
        }
        painter = RuinPainter.Create();
        // The editor compiles the shaders on their first use after an import.
        yield return new WaitUntil(() => painter.IsReady);
    }

    [TearDown]
    public void TearDown() => painter?.Dispose();

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator TheGpuDrawsWhatTheCpuDoes([ValueSource(nameof(Pages))] string page)
    {
        // Pages that show what isn't supported say so; that's not what's tested here.
        LogAssert.ignoreFailingMessages = true;
        using (var doc = Document.Open(Path.Combine(Examples, page)))
        {
            var failures = new List<string>();
            for (int i = 0; i < Settle; i++)
            {
                Frame(doc);
                yield return null;
            }
            Compare(doc, page, "first", failures);

            doc.PointerMove(Width / 2, Height / 2);
            Frame(doc);
            Compare(doc, page, "hover", failures);

            doc.WheelLines(0, 3);
            Frame(doc);
            Compare(doc, page, "wheel", failures);

            doc.PointerDown(Width / 2, Height / 2);
            doc.PointerUp(Width / 2, Height / 2);
            Frame(doc);
            Compare(doc, page, "click", failures);

            // What the clock alone moves is drawn from the records, with nothing built again.
            doc.SetTime(Clock * 3);
            doc.Update(Width, Height, 1);
            Assert.IsTrue(painter.Draw(doc));
            Compare(doc, page, "later", failures);

            doc.Update(Width - 123, Height + 45, 1.25f);
            Assert.IsTrue(painter.Draw(doc));
            Compare(doc, page, "resized", failures);
            Assert.IsEmpty(failures, string.Join("\n", failures));
        }
    }

    // A picture everywhere one can be: whole, cropped with round corners, at half its size, small enough to share a texture
    // with others, repeated as a background, as a mask, and through a filter and a fade.
    const string PicturePage = @"<html><head><style>
        body { margin: 0; background: #283040 }
        div, img { position: absolute }
        #whole { left: 4px; top: 4px; width: 128px; height: 128px }
        #big { left: 140px; top: 4px; width: 200px; height: 128px; object-fit: cover; border-radius: 14px }
        #half { left: 350px; top: 4px; width: 64px; height: 64px }
        #icon { left: 350px; top: 80px; width: 24px; height: 24px }
        #tiled { left: 4px; top: 140px; width: 200px; height: 90px; background: url(pic) 5px 3px / 90px 90px }
        #mask { left: 210px; top: 140px; width: 90px; height: 90px; background: #ffcc33; mask-image: url(pic) }
        #filter { left: 310px; top: 140px; width: 90px; height: 90px; filter: grayscale(1) blur(2px) }
        #fade { left: 415px; top: 120px; width: 90px; height: 90px; opacity: 0.5; transform: rotate(8deg) }
        </style></head><body><img id='whole' src='pic'><img id='big' src='pic'><img id='half' src='pic'>
        <img id='icon' src='pic'><div id='tiled'></div><div id='mask'></div><img id='filter' src='pic'>
        <img id='fade' src='pic'></body></html>";

    static readonly string Fixtures =
        Path.GetFullPath(Path.Combine(Examples, "..", "crates", "ruin-paint", "tests", "image", "fixtures"));

    static void Load(Document doc, string src, byte[] bytes)
    {
        byte[] name = Utf8.Bytes(src);
        fixed (byte* b = bytes, n = name)
        {
            RuinException.Check(
                RuinNative.ruin_document_load_image(doc.Raw, Utf8.View(n, name), b, (nuint)bytes.Length),
                "ruin_document_load_image");
        }
    }

    // Blocks stay as they are on the graphics card, whose texels are the CPU's.
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator PicturesDrawTheSameFromTexturesOfTheirOwn()
    {
        var failures = new List<string>();
        foreach (string file in new[] { "rgba.dds", "bc1.dds", "bc2.dds", "bc3.dds", "bc4.dds", "bc5.dds", "bc7.dds" })
        {
            using (var doc = Document.FromHtml(PicturePage))
            {
                Load(doc, "pic", File.ReadAllBytes(Path.Combine(Fixtures, file)));
                Frame(doc);
                // A graphics card blends the colors of BC1 to BC5 blocks with a little more precision than eight bits, or a
                // little less; the limit is that of Ruin's own test of them. BC7 says what every bit comes to.
                bool blended = file.StartsWith("bc") && file != "bc7.dds";
                Compare(doc, file, "picture", failures, blended ? 20ul : 1ul);
                // The first is as small as an icon, so it shares a texture.
                Assert.AreEqual(file != "rgba.dds", painter.Pictures > 0, file);
                yield return null;
            }
        }
        using (var doc = Document.FromHtml("<body>None</body>"))
        {
            Frame(doc);
            Assert.AreEqual(0, painter.Pictures, "nothing draws them any more, and their pages are gone");
        }
        Assert.IsEmpty(failures, string.Join("\n", failures));
    }

    // The game's textures, drawn from in place: one with mip levels, render textures of three kinds, and another page.
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator TheGamesTexturesArePictures()
    {
        const int side = 128, levels = 3;
        var failures = new List<string>();
        // The same in fours, so that a half and a quarter of the size are exact. Rows from the top, as Ruin's go.
        var pixels = new byte[side * side * 4];
        var colors = new Color32[side * side];
        for (int i = 0; i < side * side; i++)
        {
            int x = i % side / 4, y = i / side / 4;
            var color = new Color32((byte)(x * 37), (byte)(y * 53), (byte)((x ^ y) * 29), 255);
            (pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 2], pixels[i * 4 + 3]) = (color.r, color.g, color.b, 255);
            colors[(side - 1 - i / side) * side + i % side] = color;
        }
        var still = new Texture2D(side, side, TextureFormat.RGBA32, levels, false);
        still.SetPixels32(colors);
        still.Apply(true);
        Same("a texture with mip levels", still, levels, pixels);
        yield return null;

        foreach (var format in new[] { RenderTextureFormat.ARGB32, RenderTextureFormat.ARGBHalf })
        {
            foreach (var encoding in new[] { RenderTextureReadWrite.sRGB, RenderTextureReadWrite.Linear })
            {
                // In a linear project, one in 8 bits that isn't sRGB would hold linear light, too few steps of it.
                if (format == RenderTextureFormat.ARGB32 && encoding == RenderTextureReadWrite.Linear)
                {
                    continue;
                }
                var target = new RenderTexture(side, side, 0, format, encoding);
                Graphics.Blit(still, target);
                Same($"a render texture, {format} {encoding}", target, 1, pixels);
                Assert.IsTrue(painter.IsLive, "what's in it can change without the page");
                RenderTexture.active = null;
                target.Release();
                UnityEngine.Object.Destroy(target);
                yield return null;
            }
        }

        // What another page is drawn into, see-through where nothing is.
        using (var other = RuinPainter.Create())
        using (var page = Document.FromHtml("<body style='background: linear-gradient(90deg, #e76f51, #2a9d8f)'>Hello</body>"))
        {
            page.Update(side, side, 1);
            yield return new WaitUntil(() => other.Draw(page));
            Same("another page", other.Texture, 1, page.RenderCpu(out _, out _), true);
        }
        UnityEngine.Object.Destroy(still);
        Assert.IsEmpty(failures, string.Join("\n", failures));

        void Same(string what, Texture texture, int mips, byte[] same, bool page = false)
        {
            var textures = new RuinTextures();
            using (var doc = Document.FromHtml(PicturePage))
            using (var cpu = Document.FromHtml(PicturePage))
            {
                Assert.IsTrue(textures.Set("pic", texture,
                    page ? RuinAlpha.Transparent : RuinAlpha.Opaque, page ? RuinFirstRow.Top : RuinFirstRow.Bottom));
                textures.Update(doc);
                Frame(doc);
                byte[] name = Utf8.Bytes("pic");
                fixed (byte* p = same, n = name)
                {
                    RuinException.Check(RuinNative.ruin_document_set_image_texture_as(cpu.Raw,
                        Utf8.View(n, name), side, side, 1, (uint)mips, 0, p, (nuint)same.Length),
                        "ruin_document_set_image_texture_as");
                }
                cpu.SetTime(Clock);
                cpu.Update(Width, Height, 1);
                Compare(cpu, what, "game", failures);
                textures.Clear();
            }
        }
    }

    // 3D views, whose edges the two smooth each their own way: every pipeline, a camera that moves, and shapes that change.
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator ViewsInThreeDimensionsAreDrawnTheSame([Values(1u, 4u)] uint samples)
    {
        const string page = @"<body style='margin:0;background:#9cc4e4;font-family:inter'><div id='stage'
            style='position:absolute;left:20px;top:20px;width:700px;height:500px;border-radius:24px'></div></body>";
        const ulong offPerThousand = 30;
        var failures = new List<string>();
        var points = new[] { new RuinVec3(-3, 0, 3), new RuinVec3(3, 0, 3), new RuinVec3(3, 0, 6), new RuinVec3(-3, 0, 6) };
        using (var doc = Document.FromHtml(page))
        using (var mesh = new Mesh3D(points, new uint[] { 0, 1, 2, 0, 2, 3 }))
        {
            var view = new View3D(doc, doc.Element("stage"), Eye(0));
            view.SetSamples(samples);
            using (Model3D house = view.Record(House))
            {
                Shapes(view, doc, house, mesh, 1);
                Frame(doc);
                Compare(doc, "a 3D view", $"first-{samples}", failures, offPerThousand);
                Assert.IsTrue(painter.DrawsViews, "the GPU draws it");
                yield return null;
                view.SetCamera(Eye(0.6f));
                Frame(doc);
                Compare(doc, "a 3D view", $"moved-{samples}", failures, offPerThousand);
                yield return null;
                Shapes(view, doc, house, mesh, 0.4f);
                Frame(doc);
                Compare(doc, "a 3D view", $"faded-{samples}", failures, offPerThousand);
                yield return null;
                doc.Element("stage").SetAttribute("style", "width:300px;height:400px");
                Frame(doc);
                Compare(doc, "a 3D view", $"resized-{samples}", failures, offPerThousand);
            }
        }
        Assert.IsEmpty(failures, string.Join("\n", failures));
    }

    static RuinCamera Eye(float turn) =>
        View3D.LookAt(new RuinVec3(Mathf.Sin(turn) * 14, 8, Mathf.Cos(turn) * 14), default);

    static void House(Drawing3D d)
    {
        d.Fill(0xffb8d4e4);
        d.Block(new RuinVec3(0, 0.9f, 0), new RuinVec3(3, 1.8f, 2.2f));
        d.Style(new RuinStyle3d
        {
            fill_on = 1, fill = 0xff3c55b4, stroke_on = 1, stroke = 0xff202830, width = RuinLength3d.Px(1.5f),
        });
        d.Block(new RuinVec3(0, 2.4f, 0), new RuinVec3(3.5f, 1.2f, 2.6f), 1);
        d.Fill(0xff50b070);
        d.Sphere(new RuinVec3(2.6f, 1.6f, 0.4f), RuinLength3d.World(0.9f));
        d.Capsule(new RuinVec3(2.6f, 0, 0.4f), new RuinVec3(2.6f, 1.2f, 0.4f), RuinLength3d.World(0.2f));
    }

    static void Shapes(View3D view, Document doc, Model3D house, Mesh3D mesh, float opacity) => view.Draw(d =>
    {
        d.Fill(0xff308050);
        d.Block(new RuinVec3(0, -0.5f, 0), new RuinVec3(14, 1, 14));
        d.Model(house, RuinTransform3d.At(new RuinVec3(-3, 0, 0), 30), opacity);
        d.Model(house, RuinTransform3d.At(new RuinVec3(2, 0, -3), 110));
        d.Fill(0xb0d09030);
        d.Mesh(mesh);
        // Fainter where the houses hide it.
        RuinException.Check(RuinNative.ruin_view3d_hidden_lines(doc.Raw, 0.3f), "ruin_view3d_hidden_lines");
        d.Stroke(0xff2030ff, RuinLength3d.Px(3));
        d.Segment(new RuinVec3(-6, 1, -5), new RuinVec3(6, 1, 4));
        // Inside a house, where it isn't dashed.
        d.Segment(new RuinVec3(-4.2f, 0.9f, 0), new RuinVec3(-1.8f, 0.9f, 0));
    });

    // A layer more keeps what the others hold: the text and the first shape, drawn before.
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator TheAtlasGrowsALayerAtATime()
    {
        const string page = "godot/project/pages/atlas-layers.html";
        using (var doc = Document.Open(Path.Combine(Examples, page)))
        {
            var failures = new List<string>();
            for (int i = 0; i < Settle; i++)
            {
                Frame(doc);
                yield return null;
            }
            Compare(doc, page, "first", failures);
            Assert.AreEqual(1, painter.AtlasLayers);
            TurnOn(doc, "toggle");
            Frame(doc);
            Compare(doc, page, "grown", failures);
            Assert.Greater(painter.AtlasLayers, 1);
            yield return null;
            Frame(doc);
            Compare(doc, page, "after", failures);
            Assert.IsEmpty(failures, string.Join("\n", failures));
        }
    }

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator TheInspectorIsDrawnTheSame()
    {
        if (!RuinNative.ruin_inspector_available())
        {
            Assert.Ignore("the library was built without the inspector");
        }
        using (var doc = Document.Open(Path.Combine(Examples, "unity/Assets/StreamingAssets/Ruin/hud.html")))
        {
            var failures = new List<string>();
            OpenInspector(doc);
            for (int i = 0; i < Settle; i++)
            {
                doc.SetTime(Clock);
                doc.Update(Width, Height, 1);
                yield return null;
            }
            CompareInspector(doc, "opened", failures);
            // It opens picking: what's under the pointer is outlined on the page.
            doc.PointerMove(60, 120);
            doc.Update(Width, Height, 1);
            CompareInspector(doc, "picking", failures);
            doc.Update(Width + 200, Height + 100, 1.25f);
            CompareInspector(doc, "resized", failures);
            Assert.IsEmpty(failures, string.Join("\n", failures));
        }
    }

    static void OpenInspector(Document doc)
    {
        RuinException.Check(RuinNative.ruin_document_enable_inspector(doc.Raw, true), "ruin_document_enable_inspector");
        RuinException.Check(RuinNative.ruin_document_show_inspector(doc.Raw, true), "ruin_document_show_inspector");
    }

    void CompareInspector(Document doc, string phase, List<string> failures)
    {
        var panel = RuinNative.ruin_document_inspector(doc.Raw);
        Assert.IsTrue(panel != null);
        Assert.IsTrue(painter.Draw(panel));
        Compare(panel, "inspector", phase, failures);
        GC.KeepAlive(doc);
    }

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator AFrameMakesNoGarbage()
    {
        using (var doc = Document.Open(Path.Combine(Examples, "unity/Assets/StreamingAssets/Ruin/hud.html")))
        {
            Frame(doc);
            for (int i = 0; i < 8; i++)
            {
                Hover(doc, i);
                painter.Draw(doc);
                yield return null;
            }
            for (int i = 0; i < 4; i++)
            {
                Hover(doc, i);
                Assert.That(() => { painter.Draw(doc); }, Is.Not.AllocatingGCMemory());
            }
        }
    }

    static void TurnOn(Document doc, string id)
    {
        byte* on = stackalloc byte[] { (byte)'o', (byte)'n' };
        var name = new RuinStr { ptr = on, len = 2 };
        RuinException.Check(RuinNative.ruin_document_set_class(doc.Raw, doc.Element(id), name, true),
            "ruin_document_set_class");
    }

    // On and off the button, whose colors move.
    void Hover(Document doc, int frame)
    {
        RuinRect play = doc.Element("play").Rect;
        doc.PointerMove(play.x + 5, frame % 2 == 0 ? play.y + 5 : Height - 5);
        doc.SetTime(Clock + frame * 0.02);
        doc.Update(Width, Height, 1);
    }

    void Frame(Document doc)
    {
        doc.SetTime(Clock);
        doc.Update(Width, Height, 1);
        Assert.IsTrue(painter.Draw(doc));
    }

    void Compare(Document doc, string page, string phase, List<string> failures, ulong offPerThousand = 1) =>
        Compare(doc.Raw, page, phase, failures, offPerThousand);

    void Compare(RuinDocument* doc, string page, string phase, List<string> failures,
        ulong offPerThousand = 1)
    {
        RenderTexture texture = painter.Texture;
        uint width = (uint)texture.width, height = (uint)texture.height;
        var request = AsyncGPUReadback.Request(texture);
        request.WaitForCompletion();
        Assert.IsFalse(request.hasError, "the readback failed");
        NativeArray<byte> gpu = request.GetData<byte>();
        RuinComparison compared = Drawing.Compare(doc, (byte*)gpu.GetUnsafeReadOnlyPtr(), width, height);
        ulong may = page == "blend.html" ? OffBlendPerThousand : offPerThousand;
        bool same = compared.matches != 0
            || (may > 1 && compared.off * 1000 <= (ulong)width * height * may);
        string line = $"{page} ({phase}): max difference {compared.worst}, {compared.off} of {(long)width * height} pixels off"
            + (same ? "" : $", the most at {compared.x}, {compared.y}")
            + (painter.Skipped > 0 ? $", {painter.Skipped} items not drawn" : "");
        Debug.Log("ruin painter: " + line);
        // A page with a canvas of the game's own isn't drawn whole by either.
        if (painter.Skipped == 0 && !same)
        {
            byte[] cpu = Document.RenderCpu(doc, out uint cpuWidth, out uint cpuHeight);
            string stem = Path.Combine(Pictures, $"{Path.GetFileNameWithoutExtension(page)}-{phase}");
            Save(stem + "-cpu.png", cpu, cpuWidth, cpuHeight);
            Save(stem + "-gpu.png", gpu.ToArray(), width, height);
            failures.Add($"{line}: {stem}-gpu.png");
        }
    }

    static void Save(string path, byte[] pixels, uint width, uint height)
    {
        // A picture's rows, as Unity has them, go up from the bottom.
        int row = (int)width * 4;
        var flipped = new byte[pixels.Length];
        for (int y = 0; y < height; y++)
        {
            Buffer.BlockCopy(pixels, y * row, flipped, ((int)height - 1 - y) * row, row);
        }
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        File.WriteAllBytes(path, ImageConversion.EncodeArrayToPNG(
            flipped, UnityEngine.Experimental.Rendering.GraphicsFormat.R8G8B8A8_UNorm, width, height));
    }
}
