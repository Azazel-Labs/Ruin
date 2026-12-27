// Pages in the world: what a camera sees of a RuinPanel, in whichever render pipeline the project has. Each frame is saved
// in Logs/panels, to look at.

using System.Collections;
using System.IO;
using NUnit.Framework;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.Rendering;
using UnityEngine.TestTools;

public sealed class PanelTests
{
    const int Width = 960, Height = 540;

    // Red, green and blue where they can be told apart whichever way up or round the page is, a bar lifted off it, a blur of
    // what's behind it, and a button.
    const string Page = @"<!doctype html><style>
        body { margin: 0; perspective: 1000px; font: 40px sans-serif; color: white }
        main { position: absolute; inset: 0; transform-style: preserve-3d }
        main > * { position: absolute; width: 200px; height: 100px }
        #a { left: 0; top: 0; background: #ff0000 }
        #b { right: 0; top: 0; background: #00ff00 }
        #c { left: 0; bottom: 0; background: #0000ff }
        #up { left: 300px; top: 100px; background: #ffff00; transform: translateZ(100px) }
        #glass { left: 300px; top: 220px; backdrop-filter: blur(4px); background: rgb(255 255 255 / 0.25) }
        #fin { right: 0; top: 160px; background: #ff8000; clip-path: path('M 0 0 H 200 V 100 Q 0 100 0 0 Z') }
        #go { right: 0; bottom: 0; border: 0; border-radius: 20px; background: #ff00ff }
        #film { left: 300px; bottom: 0; width: 100px; height: 60px; display: none }
        #film.on { display: block }
        </style><body><main><img id='film' src='panel-test.gif'><div id='a'></div><div id='b'></div><div id='c'>Berth</div><div id='up'></div><div id='glass'></div><div id='fin'></div>
        <button id='go'>Go</button></main></body>";

    // Eight texels a side, red for half a second and then green (0, 170, 0) for good.
    const string Film = "R0lGODlhCAAIAPYAAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqAP8AAACqACH5BAAyAAAALAAAAAAIAAgAAAdCgAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACBACH5BAAyAAAALAAAAAAIAAgAAAdCgAEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQGBADs=";

    static readonly string Pictures = Path.GetFullPath(Path.Combine(Application.dataPath, "..", "Logs", "panels"));

    GameObject stage;
    Camera camera;
    RuinPanel panel;
    RenderTexture target;
    Texture2D seen;

    [UnitySetUp]
    public IEnumerator SetUp()
    {
        if (!RuinPainter.IsSupported(out string why))
        {
            Assert.Ignore($"no GPU drawing here: {why}");
        }
        string file = Path.Combine(Application.streamingAssetsPath, "Ruin", "panel-test.html");
        File.WriteAllText(file, Page);
        File.WriteAllBytes(Path.ChangeExtension(file, ".gif"), System.Convert.FromBase64String(Film));
        stage = new GameObject("Stage");
        target = new RenderTexture(Width, Height, 24, RenderTextureFormat.ARGB32, RenderTextureReadWrite.sRGB);
        camera = new GameObject("Camera").AddComponent<Camera>();
        camera.transform.SetParent(stage.transform);
        camera.transform.position = new Vector3(100, 1, -2);
        camera.clearFlags = CameraClearFlags.SolidColor;
        camera.backgroundColor = Color.black;
        camera.allowHDR = false;
        camera.allowMSAA = false;
        camera.nearClipPlane = 0.1f;
        camera.farClipPlane = 50;
        // The panel, 1.6 wide and 0.9 high, 2 away, fills the view exactly.
        camera.fieldOfView = 2 * Mathf.Atan(0.45f / 2) * Mathf.Rad2Deg;
        camera.targetTexture = target;
        panel = new GameObject("Panel").AddComponent<RuinPanel>();
        panel.transform.SetParent(stage.transform);
        panel.transform.position = new Vector3(100, 1, 0);
        panel.page = "Ruin/panel-test.html";
        panel.pageSize = new Vector2Int(800, 450);
        panel.width = 1.6f;
        // The editor compiles the shaders on their first use after an import.
        yield return new WaitUntil(() => panel.HasFrame);
    }

    [TearDown]
    public void TearDown()
    {
        Object.Destroy(stage);
        Object.Destroy(target);
        Object.Destroy(seen);
        string file = Path.Combine(Application.streamingAssetsPath, "Ruin", "panel-test.html");
        File.Delete(file);
        File.Delete(Path.ChangeExtension(file, ".gif"));
    }

    IEnumerator See(string name)
    {
        // The panel's place is this frame's, its page's frame the last update's.
        yield return null;
        yield return null;
        // Unity has no end of the frame to wait for in batch mode, so the camera draws when it's told to.
        camera.Render();
        if (seen == null)
        {
            seen = new Texture2D(Width, Height, TextureFormat.RGBA32, false);
        }
        RenderTexture.active = target;
        seen.ReadPixels(new Rect(0, 0, Width, Height), 0, 0);
        seen.Apply();
        RenderTexture.active = null;
        Directory.CreateDirectory(Pictures);
        File.WriteAllBytes(Path.Combine(Pictures, name + ".png"), seen.EncodeToPNG());
    }

    // Until a point has a color: some shaders compile once a page first needs them.
    IEnumerator Until(string name, Color wanted, float x, float y)
    {
        double end = Time.realtimeSinceStartupAsDouble + 600;
        do
        {
            yield return See(name);
        }
        while (Off(wanted, x, y) >= 0.12f && Time.realtimeSinceStartupAsDouble < end);
    }

    // The color at a point of the view, from its top left at (0, 0) to (1, 1).
    Color At(float x, float y) => seen.GetPixel((int)(x * Width), Height - 1 - (int)(y * Height));

    float Off(Color wanted, float x, float y)
    {
        Color is_ = At(x, y);
        return Mathf.Max(Mathf.Abs(is_.r - wanted.r), Mathf.Abs(is_.g - wanted.g), Mathf.Abs(is_.b - wanted.b));
    }

    void Shows(string what, Color wanted, float x, float y) =>
        Assert.Less(Off(wanted, x, y), 0.12f, $"{what} at ({x}, {y}) is {At(x, y)}, not {wanted}: see {Pictures}");

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator ItStandsInTheCamerasView()
    {
        var orange = new Color(1, 128 / 255f, 0);
        yield return Until("front", orange, 0.95f, 0.4f);
        Shows("a box in a curved clip path", orange, 0.95f, 0.4f);
        Shows("what the clip path leaves out", Color.black, 0.77f, 0.56f);
        Shows("the page's top left", Color.red, 0.05f, 0.05f);
        Shows("its top right", Color.green, 0.95f, 0.05f);
        Shows("its bottom left", Color.blue, 0.02f, 0.97f);
        Shows("a button", Color.magenta, 0.8f, 0.9f);
        Shows("what's between", Color.black, 0.3f, 0.7f);
        // 100 px is 0.2 off the page, so it's nearer by a tenth, and as much bigger about the middle.
        Shows("the lifted bar", Color.yellow, 0.5f + (0.375f - 0.5f) / 0.9f + 0.01f, 0.3f);
        // From behind there's nothing, until it's asked for.
        camera.transform.position = new Vector3(100, 1, 2);
        camera.transform.rotation = Quaternion.Euler(0, 180, 0);
        yield return See("behind-hidden");
        Shows("the back of the page", Color.black, 0.95f, 0.05f);
        panel.behind = 1;
        yield return See("behind");
        Shows("the back of the page, mirrored", Color.red, 0.95f, 0.05f);
    }

    // Nothing else on the page changes, so the panel draws again only because the picture's next frame is due.
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator AGifPlays()
    {
        const float x = 350 / 800f, y = 420 / 450f;
        yield return Until("before-film", Color.red, 0.05f, 0.05f);
        Shows("a GIF that isn't shown yet", Color.black, x, y);
        // A picture's clock starts when it's first seen.
        panel.Document.SetClass(panel.Document.Element("film"), "on", true);
        yield return Until("film", Color.red, x, y);
        Shows("the GIF's first frame", Color.red, x, y);
        yield return Until("film-later", new Color(0, 170 / 255f, 0), x, y);
        Shows("its second", new Color(0, 170 / 255f, 0), x, y);
    }

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator WhatStandsInFrontHidesIt()
    {
        var box = GameObject.CreatePrimitive(PrimitiveType.Cube);
        box.transform.SetParent(stage.transform);
        box.transform.position = new Vector3(99.3f, 1.4f, -0.2f);
        box.transform.localScale = new Vector3(0.3f, 0.3f, 0.1f);
        box.GetComponent<Renderer>().enabled = true;
        yield return See("hidden");
        Assert.Less(At(0.03f, 0.05f).r - At(0.03f, 0.05f).g, 0.5f, $"the box is over the page's red: see {Pictures}");
        Shows("the page beside it", Color.green, 0.95f, 0.05f);
        // Behind the page, it's covered.
        box.transform.position = new Vector3(99.3f, 1.4f, 0.4f);
        yield return See("covered");
        Shows("the page over the box", Color.red, 0.05f, 0.05f);
    }

    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator ARayFindsThePageAndPressesIt()
    {
        bool pressed = false;
        panel.PageEvent += e => pressed |= e.kind == Ruin.RuinNative.RUIN_EVENT_ACTIVATED;
        foreach (float curve in new[] { 0f, 70f, -70f })
        {
            panel.curve = curve;
            pressed = false;
            yield return See($"curve{curve}");
            foreach (var at in new[] { new Vector2(20, 20), new Vector2(400, 225), new Vector2(700, 400) })
            {
                Vector3 there = panel.PointInWorld(at);
                Vector3 from = camera.transform.position;
                Assert.IsTrue(panel.Trace(new Ray(from, (there - from).normalized), out Vector2 point, out float far), $"{at}, {curve}");
                Assert.Less((point - at).magnitude, 0.1f, $"{at}, {curve}: {point}");
                Assert.AreEqual((there - from).magnitude, far, 1e-3f);
            }
            // What the math finds at a place is what's drawn there.
            Vector3 view = camera.WorldToViewportPoint(panel.PointInWorld(new Vector2(190, 90)));
            Shows($"the red of a page bent {curve}", Color.red, view.x, 1 - view.y);
            view = camera.WorldToViewportPoint(panel.PointInWorld(new Vector2(190, 110)));
            Shows($"what's under the red of a page bent {curve}", Color.black, view.x, 1 - view.y);
            panel.PointerMove(new Vector2(700, 380));
            panel.PointerButton(true);
            yield return null;
            panel.PointerButton(false);
            yield return null;
            yield return null;
            Assert.IsTrue(pressed, $"the button, bent {curve}");
            panel.PointerLeave();
        }
        Assert.IsFalse(panel.Trace(new Ray(new Vector3(100, 1, 2), Vector3.back), out _, out _), "it's met only from the front");
    }
}
