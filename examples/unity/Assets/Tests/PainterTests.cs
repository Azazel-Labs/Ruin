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

    // The rule Ruin's own renderer is held to (crates/ruin/tests/gpu/common): a difference up to this is rounding, and
    // this many pixels in a million may differ by more, where an edge lands on the other side of a pixel's middle.
    const int Rounding = 3;
    const long PastRoundingPerMillion = 1000;

    // Frames drawn before the first check, so images and fonts that load on the first are in.
    const int Settle = 3;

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
        RuinException.Check(RuinNative.ruin_document_open_inspector(doc.Raw, true), "ruin_document_open_inspector");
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
        RuinException.Check(RuinNative.ruin_document_set_class(doc.Raw, doc.Element(id), on, 2, true),
            "ruin_document_set_class");
    }

    // On and off the button, whose colors move.
    void Hover(Document doc, int frame)
    {
        RuinRect play = doc.ElementRect(doc.Element("play"));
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

    void Compare(Document doc, string page, string phase, List<string> failures) =>
        Compare(doc.Raw, page, phase, failures);

    void Compare(RuinDocument* doc, string page, string phase, List<string> failures)
    {
        byte[] cpu = Document.RenderCpu(doc, out uint width, out uint height);
        RenderTexture texture = painter.Texture;
        if (texture.width != width || texture.height != height)
        {
            failures.Add($"{phase}: the CPU's frame is {width}x{height}, the GPU's {texture.width}x{texture.height}");
            return;
        }
        var request = AsyncGPUReadback.Request(texture);
        request.WaitForCompletion();
        Assert.IsFalse(request.hasError, "the readback failed");
        NativeArray<byte> gpu = request.GetData<byte>();
        int worst = 0;
        long past = 0;
        bool drawn = false, wanted = false;
        for (int i = 0; i < cpu.Length; i += 4)
        {
            int alpha = cpu[i + 3];
            int pixel = Math.Abs(alpha - gpu[i + 3]);
            for (int k = 0; k < 3; k++)
            {
                // The CPU's frame has straight alpha: premultiplied here, for the comparison and the picture.
                cpu[i + k] = (byte)((cpu[i + k] * alpha + 127) / 255);
                pixel = Math.Max(pixel, Math.Abs(cpu[i + k] - gpu[i + k]));
            }
            worst = Math.Max(worst, pixel);
            past += pixel > Rounding ? 1 : 0;
            drawn |= gpu[i + 3] > 0;
            wanted |= alpha > 0;
        }
        long total = (long)width * height;
        string line = $"{page} ({phase}): max difference {worst}, {past} of {total} pixels past {Rounding}"
            + (painter.Skipped > 0 ? $", {painter.Skipped} items not drawn" : "");
        Debug.Log("ruin painter: " + line);
        // A page with a canvas of the game's own isn't drawn whole by either.
        if (painter.Skipped == 0 && (drawn != wanted || past * 1000000 > total * PastRoundingPerMillion))
        {
            string stem = Path.Combine(Pictures, $"{Path.GetFileNameWithoutExtension(page)}-{phase}");
            Save(stem + "-cpu.png", cpu, width, height);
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
