// Draws pages with the Unity package's own RuinPainter, RuinViews and RuinTextures, with no Unity: what they ask of the graphics card goes
// to a file, which player/ carries out and checks against the CPU renderer's pictures. run.py does it all.

using System;
using System.IO;
using System.Runtime.InteropServices;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.Experimental.Rendering;
using UnityEngine.Rendering;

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
            GamesTextures();
            Village();
            InWorld();
            Trace.Out.Write((byte)0);
        }
        return 0;
    }

    static void Frame(Document doc, RuinPainter painter, string what, float share)
    {
        Draw(doc, painter, what);
        Expect(painter.Texture, doc, what, share);
    }

    static void Draw(Document doc, RuinPainter painter, string what)
    {
        doc.SetTime(0.25);
        doc.Update(Width, Height, 1);
        if (!painter.Draw(doc) || painter.Skipped != 0)
        {
            throw new Exception($"{what} isn't drawn whole");
        }
    }

    static void Expect(RenderTexture drawn, Document cpu, string what, float share)
    {
        byte[] pixels = Premultiplied(cpu);
        if (drawn.width * drawn.height * 4 != pixels.Length)
        {
            throw new Exception($"{what} is the wrong size");
        }
        Trace.Expect(drawn, what, pixels, share);
    }

    static byte[] Premultiplied(Document doc)
    {
        byte[] pixels = doc.RenderCpu(out _, out _);
        for (int i = 0; i < pixels.Length; i += 4)
        {
            for (int k = 0; k < 3; k++)
            {
                pixels[i + k] = (byte)((pixels[i + k] * pixels[i + 3] + 127) / 255);
            }
        }
        return pixels;
    }

    // The game's textures as pictures on a page, drawn from in place, whose first row is their bottom or their top.
    static void GamesTextures()
    {
        const string page = @"<style>div, img { position: absolute }</style><body style='margin:0;background:#283040'>
            <img src='pic' style='left:4px;top:4px;width:128px;height:128px'>
            <img src='pic' style='left:140px;top:4px;width:200px;height:128px;object-fit:cover;border-radius:14px'>
            <div style='left:4px;top:140px;width:200px;height:90px;background:url(pic) 5px 3px / 128px 128px'></div>
            <div style='left:210px;top:140px;width:90px;height:90px;background:#ffcc33;mask-image:url(pic)'></div>
            <img src='pic' style='left:310px;top:140px;width:90px;height:90px;filter:grayscale(1) blur(2px)'>
            <img src='pic' style='left:415px;top:120px;width:90px;height:90px;opacity:0.5;transform:rotate(8deg)'></body>";
        foreach (RuinFirstRow first in new[] { RuinFirstRow.Bottom, RuinFirstRow.Top })
        {
            using var doc = Document.FromHtml(page);
            using var cpu = Document.FromHtml(page);
            using var painter = RuinPainter.Create();
            var textures = new RuinTextures();
            GivePicture(textures, doc, cpu, first);
            Draw(doc, painter, "a game's texture");
            if (painter.IsLive)
            {
                throw new Exception("the game's texture isn't there to draw");
            }
            cpu.Update(Width, Height, 1);
            Expect(painter.Texture, cpu, $"a game's texture, {first} row first", 0.002f);
            textures.Clear();
        }
    }

    // The picture "pic": the game's texture on one page, and the same pixels, Ruin's own, on the one the CPU draws.
    static void GivePicture(RuinTextures textures, Document doc, Document cpu, RuinFirstRow first)
    {
        const int side = 128;
        var pixels = new byte[side * side * 4];
        for (int i = 0; i < side * side; i++)
        {
            int x = i % side / 4, y = i / side / 4;
            (pixels[i * 4], pixels[i * 4 + 1], pixels[i * 4 + 2], pixels[i * 4 + 3]) =
                ((byte)(x * 37), (byte)(y * 53), (byte)((x ^ y) * 29), 255);
        }
        Texture2D texture = Filled(side, side, first == RuinFirstRow.Top ? pixels : UpsideDown(pixels, side));
        if (!textures.Set("pic", texture, RuinAlpha.Opaque, first))
        {
            throw new Exception("the page takes the game's texture");
        }
        textures.Update(doc);
        fixed (byte* p = pixels, name = "pic"u8)
        {
            RuinException.Check(RuinNative.ruin_document_set_image_texture_as(cpu.Raw, new RuinStr { ptr = name, len = 3 },
                side, side, 1, 1, 0, p, (nuint)pixels.Length), "ruin_document_set_image_texture_as");
        }
    }

    static Texture2D Filled(int width, int height, byte[] pixels, GraphicsFormat format = GraphicsFormat.R8G8B8A8_UNorm)
    {
        var texture = new Texture2D(width, height, format, TextureCreationFlags.None);
        fixed (byte* p = pixels)
        {
            texture.LoadRawTextureData((IntPtr)p, pixels.Length);
        }
        return texture;
    }

    static byte[] UpsideDown(byte[] pixels, int width)
    {
        var turned = new byte[pixels.Length];
        int row = width * 4;
        for (int at = 0; at < pixels.Length; at += row)
        {
            Array.Copy(pixels, at, turned, pixels.Length - row - at, row);
        }
        return turned;
    }

    // A page in a camera's frame, straight ahead and just filling its view: there it's the page drawn flat, over what the
    // camera has drawn. A wall stands in front of a part of it, and something else stands behind.
    static void InWorld()
    {
        // As far from it as the page's own perspective, so that what's lifted off it looks the same.
        const float far = 1000, nearPlane = 1, farPlane = 5000;
        // The camera draws in a part of its texture, whose first row is the bottom one.
        const int left = 40, bottom = 50, wide = 880, high = 700;
        const string ground = "linear-gradient(90deg, #264653 50%, #e9c46a 50%)";
        const string page = @"<style>div, img, p { position: absolute; margin: 0 }</style>
            <body style='margin:0;height:600px;font-family:inter;perspective:1000px;background:GROUND'>
            <div style='left:20px;top:20px;width:360px;height:180px;border-radius:24px;border:3px solid #fff;
                background:linear-gradient(135deg, #e76f51, #2a9d8f);box-shadow:0 12px 30px #0008'></div>
            <p style='left:44px;top:40px;color:white;font-size:36px'>In the world</p>
            <div style='left:60px;top:110px;width:200px;height:60px;background:#1d3557;transform:translateZ(60px)'></div>
            <div id='glass' style='left:300px;top:150px;width:240px;height:160px;border-radius:30px;background:#ffffff30;
                backdrop-filter:blur(8px)'></div>
            <div style='left:580px;top:30px;width:180px;height:180px;background:#8338ec;
                clip-path:polygon(50% 0, 100% 100%, 0 70%)'></div>
            <img src='pic' style='left:40px;top:250px;width:128px;height:128px;border-radius:20px'>
            <div style='left:580px;top:250px;width:180px;height:120px;opacity:0.6;isolation:isolate'>
                <div style='width:120px;height:80px;background:#d62828'></div>
                <div style='left:60px;top:40px;width:120px;height:80px;background:#003049'></div></div>
            <div style='left:20px;top:420px;width:760px;height:150px;background:#f1faee'></div></body>";
        using var doc = Document.FromHtml(page.Replace("GROUND", "none"));
        using var cpu = Document.FromHtml(page.Replace("GROUND", ground));
        using var painter = RuinPainter.Create();
        var textures = new RuinTextures();
        GivePicture(textures, doc, cpu, RuinFirstRow.Bottom);
        RuinException.Check(RuinNative.ruin_document_set_in_world(doc.Raw, true), "ruin_document_set_in_world");
        Draw(doc, painter, "a page in the world");
        if (!painter.InWorld)
        {
            throw new Exception("the page isn't in the world");
        }
        cpu.SetTime(0.25);
        cpu.Update(Width, Height, 1);

        // What the camera drew, how far away it is, and the picture there should be.
        byte[] under = new byte[wide * high * 4], drawn = UpsideDown(Premultiplied(cpu), (int)Width), want;
        var depths = new float[wide * high];
        bool reversed = SystemInfo.usesReversedZBuffer;
        var decode = reversed ? new Vector2(1 / nearPlane - 1 / farPlane, 1 / farPlane)
            : new Vector2(1 / farPlane - 1 / nearPlane, 1 / nearPlane);
        for (int i = 0; i < depths.Length; i++)
        {
            int x = i % wide - left, y = (int)Height - 1 - (i / wide - bottom);
            new byte[] { 0x26, 0x46, 0x53, 255 }.CopyTo(under, i * 4);
            if (x >= Width / 2)
            {
                new byte[] { 0xe9, 0xc4, 0x6a, 255 }.CopyTo(under, i * 4);
            }
            float away = Wall(x, y) ? far / 2 : Wall(x - 400, y) ? far * 1.2f : farPlane;
            depths[i] = (1 / away - decode.y) / decode.x;
        }
        want = (byte[])under.Clone();
        for (int y = 0; y < Height; y++)
        {
            for (int x = 0; x < Width; x++)
            {
                if (!Wall(x, (int)Height - 1 - y))
                {
                    Array.Copy(drawn, (y * Width + x) * 4, want, ((y + bottom) * wide + x + left) * 4, 4);
                }
            }
        }
        static bool Wall(int x, int y) => x >= 100 && x < 300 && y >= 440 && y < 540;

        var size = new RenderTextureDescriptor(wide, high, GraphicsFormat.R8G8B8A8_UNorm, 0);
        RenderTexture color = RenderTexture.GetTemporary(size);
        Texture2D depth = Filled(wide, high, MemoryMarshal.AsBytes<float>(depths).ToArray(), GraphicsFormat.R32_SFloat);
        var scene = new RuinScene
        {
            color = color, depth = new RenderTargetIdentifier(depth), view = new Rect(left, bottom, Width, Height), copy = size,
        };
        // As RuinPanel.See makes it: clip space's top is the texture's first row, which is the bottom of the view.
        RuinWorldView view = RuinNative.ruin_world_view(Width, Height);
        view.panel_to_clip[0] = 2 * far / Width;
        view.panel_to_clip[5] = 2 * far / Height;
        view.panel_to_clip[11] = -1;
        view.panel_to_clip[14] = nearPlane;
        view.panel_to_clip[15] = far;
        (view.view[0], view.view[1], view.view[2], view.view[3]) = (left, bottom, Width, Height);
        (view.depth_view[0], view.depth_view[1], view.depth_view[2], view.depth_view[3]) = (left, bottom, Width, Height);
        (view.depth_decode[0], view.depth_decode[1]) = (decode.x, decode.y);
        view.near_plane = nearPlane;
        See("a page in the world", view);
        Trace.Expect(color, "a page in the world", want, 0.01f);

        // The pointer's mark, while it's pressed.
        (view.pointer[0], view.pointer[1]) = (200, 400);
        (view.pointer_color[0], view.pointer_color[3], view.pointer_pressed) = (1, 1, 1);
        See("the pointer's mark", view);
        Trace.ExpectAt(color, "the pointer's mark", left + 200, bottom + (int)Height - 1 - 400, new byte[] { 255, 0, 0, 255 });
        textures.Clear();

        void See(string what, RuinWorldView by)
        {
            using var into = new CommandBuffer { name = what };
            into.CopyTexture(Filled(wide, high, under), color);
            painter.DrawInWorld(into, scene, by);
            Graphics.ExecuteCommandBuffer(into);
        }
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
                d.Disc(new RuinVec3(0, 9, 0), RuinLength3d.World(8), new RuinVec3(0, 1, 0));
            }
            d.Voxels(ground, RuinTransform3d.At(origin));
            for (int i = 0; i < 9; i++)
            {
                var at = new RuinVec3(i % 3 * 9 - 11, 0.4f, i / 3 * 7 - 11);
                d.Model(house, RuinTransform3d.At(at, i * 40, 0.8f + i * 0.05f), i % 2 == 0 ? opacity : 1);
            }
            d.Fill(0xb0d09030);
            d.Mesh(pond);
            d.HiddenLines(0.3f);
            d.Stroke(0xff2030ff, RuinLength3d.Px(3));
            d.Segment(new RuinVec3(-14, 1.5f, -9), new RuinVec3(14, 1.5f, 6));
            // Inside a house, where it isn't dashed: that's told from where the house ends.
            d.Segment(new RuinVec3(-3.2f, 1.3f, -4), new RuinVec3(-0.8f, 1.3f, -4));
            d.Stroke(0xffffffff, RuinLength3d.World(0.15f));
            d.Ring(new RuinVec3(0, 2, 0), RuinLength3d.World(6), new RuinVec3(0, 1, 0));
            d.Fill(0xffffffff);
            d.Text(new RuinVec3(0, 7, 0), "The village", RuinLength3d.Px(20));
            // One see-through, drawn with the lines and words rather than as a model.
            d.Fill(0x80ffffff);
            d.Sphere(new RuinVec3(-6, 3, 6), RuinLength3d.World(2));
        });

        // How many pixels may differ: the two smooth edges their own way, and see-through ones show two of them. A little more
        // than do, as a line on the wrong side of a wall is no more than a third of a percent.
        float share = SystemInfo.samples > 1 ? 0.018f : 0.006f, faded = share + 0.003f;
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
