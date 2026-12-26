// Draws pages with the Unity package's own RuinPainter and RuinViews, with no Unity: what they ask of the graphics card goes
// to a file, which player/ carries out and checks against the CPU renderer's pictures. run.py does it all.

using System;
using System.IO;
using System.Runtime.InteropServices;
using Ruin;
using Ruin.Unity;
using UnityEngine;

static unsafe class Program
{
    const uint Width = 800, Height = 600;

    static readonly RuinVec3 origin = default;

    static int Main(string[] args)
    {
        IntPtr library = NativeLibrary.Load(Environment.GetEnvironmentVariable("RUIN_CAPI_LIB"));
        NativeLibrary.SetDllImportResolver(
            typeof(RuinNative).Assembly, (name, assembly, path) => name == RuinNative.Library ? library : IntPtr.Zero);
        SystemInfo.usesReversedZBuffer = args[1] != "forward";
        SystemInfo.samples = args[1] == "plain" ? 1 : 4;
        using (Trace.Out = new BinaryWriter(File.Create(args[0])))
        {
            // Flat pages come first, as a check of the stand-in itself: they've been drawn the same in Unity.
            foreach (string page in new[] { "unity/Assets/StreamingAssets/Ruin/hud.html", "dashboard.html" })
            {
                using var doc = Document.Open(Path.Combine(args[2], page));
                using var painter = RuinPainter.Create();
                Frame(doc, painter, page, 0.002f);
            }
            Village();
            Trace.Out.Write((byte)0);
        }
        return 0;
    }

    static void Frame(Document doc, RuinPainter painter, string what, float share)
    {
        doc.SetTime(0.25);
        doc.Update(Width, Height, 1);
        if (!painter.Draw(doc) || painter.Skipped != 0)
        {
            throw new Exception($"{what} isn't drawn whole");
        }
        byte[] pixels = doc.RenderCpu(out uint width, out uint height);
        if (painter.Texture.width != width || painter.Texture.height != height)
        {
            throw new Exception($"{what} is the wrong size");
        }
        for (int i = 0; i < pixels.Length; i += 4)
        {
            for (int k = 0; k < 3; k++)
            {
                pixels[i + k] = (byte)((pixels[i + k] * pixels[i + 3] + 127) / 255);
            }
        }
        Trace.Expect(painter.Texture, what, pixels, share);
    }

    // Every pipeline: houses with outlines, trees, ground to dig, a pond, and lines, words and rings over them.
    static void Village()
    {
        const string page = @"<body style='margin:0;background:#9cc4e4;font-family:inter'>
            <div id='stage' style='position:absolute;left:20px;top:20px;width:760px;height:500px;border-radius:24px'></div>
            <div id='small' style='position:absolute;left:560px;top:380px;width:220px;height:200px;background:#0005'></div>
            <p style='position:absolute;left:44px;top:30px;color:white;font-size:24px'>A village</p></body>";
        using var doc = Document.FromHtml(page);
        using var painter = RuinPainter.Create();
        var view = new View3D(doc, doc.Element("stage"), Camera(0));
        var small = new View3D(doc, doc.Element("small"), Camera(2));
        // Ruin draws one a pixel unless it's told to: smooth edges are drawn into a texture of several, then resolved.
        view.SetSamples((uint)SystemInfo.samples);
        small.SetSamples((uint)SystemInfo.samples);
        var house = view.Record(d =>
        {
            Outlined(d, 0xffb8d4e4, 0);
            d.Block(new RuinVec3(0, 0.9f, 0), new RuinVec3(3, 1.8f, 2.2f));
            Outlined(d, 0xff3c55b4, 1.5f);
            d.Block(new RuinVec3(0, 2.4f, 0), new RuinVec3(3.5f, 1.2f, 2.6f), 1);
            d.Fill(0xff50b070);
            d.Sphere(new RuinVec3(2.6f, 1.6f, 0.4f), RuinLength3d.World(0.9f));
            d.Capsule(new RuinVec3(2.6f, 0, 0.4f), new RuinVec3(2.6f, 1.2f, 0.4f), RuinLength3d.World(0.2f));
        });
        RuinVec3[] points = { new(4, 0.3f, 4), new(11, 0.3f, 5), new(10, 0.3f, 11), new(3, 0.3f, 10) };
        using var pond = new Mesh3D(points, new uint[] { 0, 2, 1, 0, 3, 2 });
        using var ground = Ground();

        void Draw(View3D to, float opacity, bool cloud = false) => to.Draw(d =>
        {
            if (cloud)
            {
                // Drawn first and kept last, so what draws it starts well into the buffer of indices.
                d.Fill(0x60ffffff);
                var disc = new RuinRound3d
                {
                    kind = RuinNative.RUIN_ROUND3D_DISC, center = new RuinVec3(0, 9, 0), radius = RuinLength3d.World(8),
                    orient = RuinNative.RUIN_ORIENT3D_NORMAL, normal = new RuinVec3(0, 1, 0),
                };
                RuinException.Check(RuinNative.ruin_view3d_round(doc.Raw, disc), "ruin_view3d_round");
            }
            d.Voxels(ground, RuinTransform3d.At(origin));
            for (int i = 0; i < 9; i++)
            {
                var at = new RuinVec3(i % 3 * 9 - 11, 0.4f, i / 3 * 7 - 11);
                d.Model(house, RuinTransform3d.At(at, i * 40, 0.8f + i * 0.05f), i % 2 == 0 ? opacity : 1);
            }
            d.Fill(0xb0d09030);
            d.Mesh(pond);
            RuinException.Check(RuinNative.ruin_view3d_hidden_lines(doc.Raw, 0.3f), "ruin_view3d_hidden_lines");
            d.Stroke(0xff2030ff, RuinLength3d.Px(3));
            d.Segment(new RuinVec3(-14, 1.5f, -9), new RuinVec3(14, 1.5f, 6));
            var ring = new RuinRound3d
            {
                kind = RuinNative.RUIN_ROUND3D_RING, center = new RuinVec3(0, 2, 0), radius = RuinLength3d.World(6),
                orient = RuinNative.RUIN_ORIENT3D_NORMAL, normal = new RuinVec3(0, 1, 0),
            };
            d.Stroke(0xffffffff, RuinLength3d.World(0.15f));
            RuinException.Check(RuinNative.ruin_view3d_round(doc.Raw, ring), "ruin_view3d_round");
            d.Fill(0xffffffff);
            fixed (byte* words = "The village"u8)
            {
                RuinException.Check(RuinNative.ruin_view3d_text(doc.Raw, new RuinVec3(0, 7, 0), words, 11,
                    RuinLength3d.Px(20), default, default), "ruin_view3d_text");
            }
            // One see-through, drawn with the lines and words rather than as a model.
            d.Fill(0x80ffffff);
            d.Sphere(new RuinVec3(-6, 3, 6), RuinLength3d.World(2));
        });

        // How many pixels may differ: the two smooth edges their own way, and see-through ones show two of them. A little more
        // than do, as a line on the wrong side of a wall is no more than a third of a percent.
        float share = SystemInfo.samples > 1 ? 0.0155f : 0.006f, faded = share + 0.003f;
        Draw(view, 1);
        Draw(small, 1);
        Frame(doc, painter, "village", share);
        view.SetCamera(Camera(0.4f));
        Frame(doc, painter, "village, moved", share);
        ground.Dig(new RuinVec3(2, 0.5f, 9), 3);
        Draw(view, 1);
        Frame(doc, painter, "village, dug", share);
        Draw(view, 0.4f);
        Frame(doc, painter, "village, faded", faded);
        doc.SetAttribute(doc.Element("stage"), "style",
            "position:absolute;left:20px;top:80px;width:500px;height:400px;border-radius:24px");
        Frame(doc, painter, "village, smaller", share);
        Draw(view, 0.4f, cloud: true);
        Frame(doc, painter, "village, under a cloud", faded);
        doc.SetAttribute(doc.Element("small"), "style", "display:none");
        Frame(doc, painter, "village, alone", share);
        house.Dispose();
    }

    static RuinCamera Camera(float turn) =>
        View3D.LookAt(new RuinVec3(MathF.Sin(turn) * 30, 20, MathF.Cos(turn) * 30), origin, 45, 0.5f);

    static void Outlined(Drawing3D d, uint fill, float line) => d.Style(new RuinStyle3d
    {
        fill_on = 1, fill = fill, stroke_on = (byte)(line > 0 ? 1 : 0), stroke = 0xff202830, width = RuinLength3d.Px(line),
    });

    static Voxels Ground()
    {
        var ground = new Voxels(64, 20, 64, 0.5f, new RuinVec3(-16, -7, -16), walls: true);
        var depths = new float[65 * 21 * 65];
        var colors = new uint[depths.Length];
        for (int i = 0; i < depths.Length; i++)
        {
            float x = i % 65 * 0.5f, y = i / 65 % 21 * 0.5f, z = i / (65 * 21) * 0.5f;
            depths[i] = MathF.Sin(x * 0.5f) * 0.5f + MathF.Cos(z * 0.4f) * 0.4f - (y - 7);
            colors[i] = depths[i] < 0.6f ? 0xff4a9f6f : 0xff3f6186;
        }
        ground.Write(ground.All, depths, colors);
        return ground;
    }
}
