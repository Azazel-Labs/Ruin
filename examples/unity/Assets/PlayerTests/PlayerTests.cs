// The tests of a built game, which player_tests.py builds and starts: what only goes wrong there, as stripping, IL2CPP and
// cooked pages do. Nothing here runs unless the game is started with -playerTests <file>. It writes a line for each check
// to that file, and pictures beside it, then quits with 0 when all passed, 1 when some failed, and 2 when it hung.

using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.Text.RegularExpressions;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;

public sealed class PlayerTests : MonoBehaviour
{
    static string output;
    readonly List<string> lines = new List<string>();
    readonly List<string> errors = new List<string>();
    bool failed, finished;
    float started;

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
    static void Bootstrap()
    {
        string[] args = Environment.GetCommandLineArgs();
        int at = Array.IndexOf(args, "-playerTests");
        if (at >= 0 && at + 1 < args.Length)
        {
            output = args[at + 1];
            new GameObject("Player tests").AddComponent<PlayerTests>();
        }
    }

    void Awake()
    {
        started = Time.realtimeSinceStartup;
        Application.runInBackground = true;
        Application.logMessageReceived += Logged;
#if ENABLE_IL2CPP
        lines.Add("info backend IL2CPP");
#else
        lines.Add("info backend Mono");
#endif
        lines.Add($"info unity {Application.unityVersion}, {SystemInfo.graphicsDeviceType}, {SystemInfo.graphicsDeviceName}");
    }

    void Logged(string text, string stack, LogType type)
    {
        if (type != LogType.Log && type != LogType.Warning)
        {
            errors.Add(text.Replace('\n', ' '));
        }
    }

    void Update()
    {
        if (!finished && Time.realtimeSinceStartup - started > 60)
        {
            lines.Add("FAIL it hung: no result after 60 seconds");
            Finish(2);
        }
    }

    // A nested coroutine that throws stops its parent as well, which the 60 seconds above then report.
    IEnumerator Start()
    {
        yield return Hud();
        yield return Bound();
        yield return Shop();
        Finish(failed ? 1 : 0);
    }

    void Finish(int code)
    {
        finished = true;
        foreach (string e in errors)
        {
            lines.Add("log " + e);
        }
        File.WriteAllLines(output, lines);
        Application.Quit(code);
    }

    void Check(string what, bool passed, string got)
    {
        failed |= !passed;
        lines.Add($"{(passed ? "ok  " : "FAIL")} {what}{(passed ? "" : ": got " + got)}");
    }

    void Same(string what, string wanted, string got) => Check(what, wanted == got, $"\"{got}\", wanted \"{wanted}\"");

    static string Text(Document doc, string id) =>
        Regex.Replace(doc.TextContent(doc.Element(id)), @"\s+", " ").Trim();

    static IEnumerator Frames(int count)
    {
        for (int i = 0; i < count; i++)
        {
            yield return null;
        }
    }

    // A page with no class: events in C#, and what's typed.
    IEnumerator Hud()
    {
        yield return Frames(5);
        var overlay = FindAnyObjectByType<RuinOverlay>();
        Check("the HUD page loads", overlay != null && overlay.Document != null, "no page");
        if (overlay == null || overlay.Document == null)
        {
            yield break;
        }
        overlay.scale = 1;
        yield return null;
        using (var input = new VirtualInput(overlay))
        {
            input.Click("name");
            input.Type("Nick");
            input.Click("play");
            yield return input.Done();
        }
        yield return null;
        Same("HUD: a click and typed text arrive", "Played once, Nick", Text(overlay.Document, "clicks"));
        Check("HUD: drawn on the GPU", overlay.DrawnOnGpu, "the CPU renderer");
        Check("HUD: opened from its cooked page", overlay.Document.WasCooked, "it was parsed");
        yield return Touch(overlay);
        yield return Picture("hud", overlay);
        Destroy(overlay.gameObject);
        yield return null;
        Check("HUD: no errors", errors.Count == 0, string.Join(" | ", errors));
    }

    // Touch controls are a gamepad of the Input System's.
    IEnumerator Touch(RuinOverlay overlay)
    {
        var doc = overlay.Document;
        doc.SetAttribute(doc.Element("play"), "touch-control", "south");
        yield return null;
        using (var input = new VirtualInput(overlay))
        {
            Vector2 play = input.PointOf("play");
            input.TouchDown(1, play);
            yield return input.Done();
            yield return null;
            var pad = InputSystem.GetDevice("Ruin touch controls") as Gamepad;
            Check("touch controls: a touch presses the gamepad's button", pad != null && pad.buttonSouth.isPressed,
                pad == null ? "no gamepad" : "not pressed");
            input.TouchUp(1, play);
            yield return input.Done();
            yield return null;
            Check("touch controls: lifting the finger lets it go", pad != null && !pad.buttonSouth.isPressed, "still pressed");
        }
        doc.SetAttribute(doc.Element("play"), "touch-control", null);
        yield return null;
    }

    // A 3D view, drawn with its own shader on the GPU: the box is orange over a blue sky.
    IEnumerator View(Document doc)
    {
        var shader = Resources.Load<Shader>("Ruin/RuinView3D");
        Check("3D view: its shader is in the build and runs here", shader != null && shader.isSupported,
            shader == null ? "no shader" : "not supported");
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), default));
        view.Draw(d =>
        {
            d.Fill(0xff2070d0); // red in the low byte
            d.Block(new RuinVec3(0, 0, 0), new RuinVec3(4, 4, 4));
        });
        yield return Frames(3);
        yield return new WaitForEndOfFrame();
        var stage = doc.ElementRect(doc.Element("stage"));
        var pixel = new Texture2D(1, 1, TextureFormat.RGB24, false);
        pixel.ReadPixels(new Rect(stage.x + stage.width / 2, Screen.height - (stage.y + stage.height / 2), 1, 1), 0, 0);
        pixel.Apply();
        Color32 c = pixel.GetPixel(0, 0);
        Destroy(pixel);
        Check("3D view: the box is drawn", c.r > c.b + 40, c.ToString());
    }

    // A page bound by name.
    IEnumerator Bound()
    {
        int before = errors.Count;
        var thing = new GameObject("page");
        var page = thing.AddComponent<PlayerTestPage>();
        var overlay = thing.GetComponent<RuinOverlay>();
        overlay.scale = 1;
        yield return Frames(5);
        var doc = page.Document;
        Check("a class's page is in the build and loads", doc != null, "no page");
        if (doc == null)
        {
            yield break;
        }
        Same("a private field", "40", Text(doc, "field"));
        Same("a private property", "3", Text(doc, "property"));
        Same("a method, with an optional argument left out", "40g", Text(doc, "method"));
        Same("a method asked about each row", "3g;5g;8g;", Text(doc, "each"));
        Same("the same method, without it and with it", "40g 40!", Text(doc, "optional"));
        Same("an enum's name", "Angry", Text(doc, "enum"));
        Same("a nullable that's null", "[]", Text(doc, "nullable"));
        Same("a List<int>", "3;5;8;", Text(doc, "numbers"));
        Same("a struct's members", "7,9", Text(doc, "struct"));
        Same("an array of structs", "a=1;b=2;", Text(doc, "structs"));
        Same("a base class's private property", "from the base", Text(doc, "inherited"));
        Same("a derived type that no member names", "Sting:12;", Text(doc, "derived"));
        Same("what implements an interface, in a list of those", "5;", Text(doc, "marks"));
        Same("what derives from a generic class, in a list of those", "2:9;", Text(doc, "boxes"));
        Same("a dictionary of numbers", "lamp=12;rope=3;", Text(doc, "prices"));
        Same("a dictionary of objects, a field of each", "bell=7;", Text(doc, "stock"));
        Check("a class's page is opened from its cooked page", doc.WasCooked, "it was parsed");
        Same("a list of objects", "Lamp 12; BuyRope 3; Buy", Text(doc, "items"));
        Check("a style from a value", Mathf.Approximately(doc.ElementRect(doc.Element("bar")).width, 50),
            doc.ElementRect(doc.Element("bar")).width.ToString());

        // The native library holds a pointer to a C# function: it has to outlive a collection.
        GC.Collect();
        GC.WaitForPendingFinalizers();
        GC.Collect();
        page.Health = 0.75f;
        page.Items[0].price = 10;
        yield return Frames(3);
        Same("a change after a garbage collection", "Lamp 10; BuyRope 3; Buy", Text(doc, "items"));
        Check("a style's change", Mathf.Approximately(doc.ElementRect(doc.Element("bar")).width, 75),
            doc.ElementRect(doc.Element("bar")).width.ToString());

        using (var input = new VirtualInput(overlay))
        {
            input.Click("buy-Rope");
            input.Click("calm");
            input.Click("drop-awl");
            input.Click("player");
            input.Type("x");
            input.Click("boom");
            yield return input.Done();
        }
        yield return Frames(3);
        Same("a handler is given the item", "Rope", page.bought);
        Same("the page shows what a handler changed", "37g", Text(doc, "method"));
        Same("a handler takes an enum", "Calm", Text(doc, "enum"));
        Same("a handler is given the row", "saw,file", string.Join(",", page.tools));
        Check("typed text is set on a field", page.player.Contains("x"), page.player);
        Check("an exception in a function is reported", Said("test function", before), "nothing logged");
        Check("an exception in a handler is reported", Said("test handler", before), "nothing logged");
        var other = errors.GetRange(before, errors.Count - before)
            .FindAll(e => !e.Contains("test function") && !e.Contains("test handler"));
        Check("no other errors", other.Count == 0, string.Join(" | ", other));
        yield return View(doc);
        yield return Picture("page", overlay);
        Destroy(thing);
        yield return null;
    }

    bool Said(string what, int from) => errors.FindIndex(from, e => e.Contains(what)) >= 0;

    // The sample's own page, by the keyboard.
    IEnumerator Shop()
    {
        int before = errors.Count;
        var thing = new GameObject("shop");
        var page = thing.AddComponent<Shop>();
        var overlay = thing.GetComponent<RuinOverlay>();
        overlay.scale = 1;
        yield return Frames(5);
        Check("the shop page loads", page.Document != null, "no page");
        if (page.Document == null)
        {
            yield break;
        }
        Check("the shop page is opened from its cooked page", page.Document.WasCooked, "it was parsed");
        yield return Picture("shop", overlay);
        using (var input = new VirtualInput(overlay))
        {
            input.Press(Key.Tab);
            input.Press(Key.Enter);
            yield return input.Done();
        }
        yield return Frames(3);
        Check("the shop sells by keyboard", page.gold == 13 && page.items.Count == 2, $"{page.gold} gold, {page.items.Count} items");
        Check("the shop: no errors", errors.Count == before, string.Join(" | ", errors.GetRange(before, errors.Count - before)));
    }

    IEnumerator Picture(string name, RuinOverlay overlay)
    {
        // Unity's own splash fades out over the first pictures.
        while (!UnityEngine.Rendering.SplashScreen.isFinished)
        {
            yield return null;
        }
        // A mouse of the test's own, in an empty corner: the person's could be over a button, and light it up.
        using (var input = new VirtualInput(overlay))
        {
            input.Move(Vector2.one);
            yield return input.Done();
            // A picture halfway through a transition is never the same twice.
            yield return new WaitForSecondsRealtime(0.5f);
            yield return new WaitForEndOfFrame();
            var shot = new Texture2D(Screen.width, Screen.height, TextureFormat.RGB24, false);
            shot.ReadPixels(new Rect(0, 0, Screen.width, Screen.height), 0, 0);
            shot.Apply();
            File.WriteAllBytes(Path.ChangeExtension(output, null) + "-" + name + ".png", shot.EncodeToPNG());
            Destroy(shot);
        }
    }
}
