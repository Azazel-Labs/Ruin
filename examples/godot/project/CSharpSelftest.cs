using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Threading.Tasks;
using Godot;
using Ruin;

/// <summary>
/// Plays pages/api-selftest.html through RuinPage, as api_selftest.gd does through RuinView, and checks RuinPage
/// against what Godot says the extension registered. It quits with a pass or fail line and exit code, and draws
/// nothing itself, so it runs with --headless.
/// </summary>
public partial class CSharpSelftest : Node
{
    private const string TestPage = "res://pages/api-selftest.html";

    [Export] public RuinPage InScene { get; set; } = null!;

    private int _checks;
    private int _failures;

    public override async void _Ready()
    {
        // The window has no size with --headless, and Godot drops a mouse move outside it.
        GetWindow().Size = new Vector2I(1280, 720);
        try
        {
            MatchesTheExtension();
            await InAScene();
            await Inherited();
            await OnTheExtensionsNode();
            await FreedAndCollected();
        }
        catch (Exception e)
        {
            Check("no exception", e.ToString(), "");
        }
        GD.Print(_failures == 0
            ? $"RUIN C# SELFTEST PASSED: {_checks} checks"
            : $"RUIN C# SELFTEST FAILED: {_failures} of {_checks} checks");
        GetTree().Quit(_failures == 0 ? 0 : 1);
    }

    private void Check<T>(string what, T got, T want)
    {
        _checks++;
        if (!EqualityComparer<T>.Default.Equals(got, want))
        {
            _failures++;
            GD.Print($"FAILED: {what}: got {got}, want {want}");
        }
    }

    private void Same(string what, IEnumerable<string> got, IEnumerable<string> want) =>
        Check(what, string.Join("\n", got), string.Join("\n", want));

    private async Task Frames(int n = 2)
    {
        for (int i = 0; i < n; i++)
        {
            await ToSignal(GetTree(), SceneTree.SignalName.ProcessFrame);
        }
    }

    private void Click(Vector2 at)
    {
        GetViewport().PushInput(new InputEventMouseMotion { Position = at });
        foreach (bool down in new[] { true, false })
        {
            GetViewport().PushInput(
                new InputEventMouseButton { ButtonIndex = MouseButton.Left, Pressed = down, Position = at });
        }
    }

    /// <summary>Every property, signal and method of the extension's node is on RuinPage, with the same types.</summary>
    private void MatchesTheExtension()
    {
        const string native = "RuinView";
        const BindingFlags declared = BindingFlags.Public | BindingFlags.Instance | BindingFlags.DeclaredOnly;
        string Pascal(string name) => string.Concat(name.Split('_').Select(w => w[..1].ToUpperInvariant() + w[1..]));
        string Typed(Godot.Collections.Dictionary info)
        {
            var type = (Variant.Type)info["type"].AsInt32();
            bool any = ((PropertyUsageFlags)info["usage"].AsInt32()).HasFlag(PropertyUsageFlags.NilIsVariant);
            return type switch
            {
                Variant.Type.Nil => any ? "Variant" : "Void",
                Variant.Type.String => "String",
                Variant.Type.Bool => "Boolean",
                Variant.Type.Float => "Single",
                Variant.Type.Int => "Int32",
                Variant.Type.PackedStringArray => "String[]",
                Variant.Type.Object => info["class_name"].AsString() is { Length: > 0 } c ? c : info["hint_string"].AsString(),
                _ => type.ToString(),
            };
        }
        string Signature(string returns, string name, IEnumerable<string> types) =>
            $"{returns} {name}({string.Join(", ", types)})";

        var properties = ClassDB.ClassGetPropertyList(native, true)
            .Where(p => ((PropertyUsageFlags)p["usage"].AsInt32()).HasFlag(PropertyUsageFlags.Editor))
            .ToList();
        Same("properties",
            typeof(RuinPage).GetProperties(declared)
                .Where(p => p.IsDefined(typeof(ExportAttribute)))
                .Select(p => $"{(p.PropertyType.IsEnum ? "Int32" : p.PropertyType.Name)} {p.Name}").Order(StringComparer.Ordinal),
            properties.Select(p => $"{Typed(p)} {Pascal(p["name"].AsString())}").Order(StringComparer.Ordinal));

        Same("signals",
            typeof(RuinPage).GetNestedTypes(BindingFlags.Public)
                .Where(t => t.IsDefined(typeof(SignalAttribute)))
                .Select(t => Signature("Void", t.Name.Replace("EventHandler", ""),
                    t.GetMethod("Invoke")!.GetParameters().Select(p => p.ParameterType.Name)))
                .Order(StringComparer.Ordinal),
            ClassDB.ClassGetSignalList(native, true)
                .Select(s => Signature("Void", Pascal(s["name"].AsString()),
                    s["args"].AsGodotArray<Godot.Collections.Dictionary>().Select(Typed)))
                .Order(StringComparer.Ordinal));

        var accessors = properties.SelectMany(p => new[] { $"get_{p["name"]}", $"set_{p["name"]}" }).ToHashSet();
        var methods = ClassDB.ClassGetMethodList(native, true)
            // A class is its page's values by itself: only a GDScript names another object for them. Its elements are its own
            // too: page["id"] and page["list", "key"].
            .Where(m => !m["name"].AsString().StartsWith('_')
                && m["name"].AsString() is not ("bind_object" or "get_element" or "get_row")
                && !accessors.Contains(m["name"].AsString()))
            .ToList();
        Same("methods",
            typeof(RuinPage).GetMethods(declared)
                // A callback of Godot's (_HasPoint) isn't one the extension has.
                .Where(m => !m.IsSpecialName && !m.IsGenericMethod && !m.Name.StartsWith('_'))
                // An Array<Dictionary> is Array`1 by name, and an enum is an int to Godot.
                .Select(m => Signature(m.ReturnType.Name.Split('`')[0], m.Name,
                    m.GetParameters().Select(p => p.ParameterType.IsEnum ? "Int32" : p.ParameterType.Name)))
                .Order(StringComparer.Ordinal),
            methods
                .Select(m => Signature(Typed(m["return"].AsGodotDictionary()), Pascal(m["name"].AsString()),
                    m["args"].AsGodotArray<Godot.Collections.Dictionary>().Select(Typed)))
                .Order(StringComparer.Ordinal));

        // The names it calls them by, which the compiler can't check.
        Same("native names",
            typeof(RuinPage).GetNestedType("Native", BindingFlags.NonPublic)!
                .GetFields(BindingFlags.Static | BindingFlags.Public)
                .Select(f => $"{f.Name} {f.GetValue(null)}").Order(StringComparer.Ordinal),
            properties.Concat(methods).Select(m => m["name"].AsString())
                .Select(name => $"{Pascal(name)} {name}").Order(StringComparer.Ordinal));
    }

    private async Task InAScene()
    {
        var page = GetNode<RuinPage>("Page");
        Check("an exported RuinPage", ReferenceEquals(page, InScene), true);
        var heard = new List<string>();
        page.Activated += id => heard.Add($"activated {id}");
        page.ValueChanged += (id, value) => heard.Add($"changed {id} {value.VariantType} {value}");
        page.Submitted += (id, value) => heard.Add($"submitted {id} {value}");
        page.ElementFocused += id => heard.Add($"focused {id}");
        page.SceneClicked += (id, node) => heard.Add($"scene {id} {node}");
        page.PageLoaded += () => heard.Add("loaded");
        await Frames(3);
        Same("PageLoaded", heard, ["loaded"]);
        Check("diagnostics", page.GetDiagnostics(), "");
        Check("its place", page["go"].Rect, new Rect2(10, 10, 200, 30));

        var picture = ImageTexture.CreateFromImage(Image.CreateEmpty(2, 2, false, Image.Format.Rgba8));
        page.SetImageTexture("picture.png", picture, RuinAlpha.Transparent);
#pragma warning disable CS0618 // As games said it before it had a name.
        page.SetImageTexture("picture.png", picture, true);
#pragma warning restore CS0618
        page.SetImageTexture("picture.png", null);

        page["count"].Text = "Typed";
        Check("text", page["count"].Text, "Typed");
        Check("text by method", page.SetElementText("nothing", "x"), false);
        var nothing = page["nothing"];
        Check("no such element", nothing.Exists, false);
        foreach (var (what, use) in new (string, Action)[]
        {
            ("set its text", () => nothing.Text = "x"),
            ("get its text", () => _ = nothing.Text),
            ("set its value", () => nothing.Checked = true),
            ("get its value", () => _ = nothing.Value),
            ("get its place", () => _ = nothing.Rect),
            ("ask for a class", () => nothing.HasClass("on")),
            ("get an attribute", () => nothing.GetAttribute("title")),
            ("take an attribute away", () => nothing.SetAttribute("title", null)),
            ("click it", () => nothing.Activate()),
        })
        {
            try
            {
                use();
                Check($"no such element: {what}", "no exception", "KeyNotFoundException");
            }
            catch (KeyNotFoundException e)
            {
                Check($"no such element: {what}", e.Message, "The page has no element with the id \"nothing\"");
            }
        }
        var (potion, seventh) = (page["list", "potion"], page["list", 7]);
        Check("no row yet", (potion.Exists, seventh.Exists), (false, false));
        page["list"].SetHtml("<div data-key=7>Rope</div><div data-key=potion>Potion</div>");
        Check("rows by their keys", (potion.Text, seventh.Text, page.GetElementText("list potion")), ("Potion", "Rope", "Potion"));
        potion.SetClass("sold");
        page["list"].SetHtml("<div data-key=potion>Potion, again</div>");
        Check("a row that's made anew", (potion.Text, potion.HasClass("sold"), seventh.Exists), ("Potion, again", false, false));
        try
        {
            seventh.Text = "x";
            Check("no such row", "no exception", "KeyNotFoundException");
        }
        catch (KeyNotFoundException e)
        {
            Check("no such row", e.Message, "The list \"list\" has no row with the key \"7\"");
        }
        page["list"].SetHtml("");
        Check("an empty text is no exception", page["list"].Text, "");
        page["count"].SetAttribute("title", "");
        Check("an empty attribute isn't null", page["count"].GetAttribute("title"), "");
        var go = page["go"];
        go.SetClass("on");
        go.SetClass("big", false);
        Check("classes", (go.HasClass("on"), go.HasClass("big")), (true, false));
        Check("attribute", page["count"].GetAttribute("data-n"), "1");
        page["count"].SetAttribute("data-n", null);
        Check("no attribute", page["count"].GetAttribute("data-n"), null);
        page["bar"].SetStyle("width", "120px");
        page["name"].Value = "Grace";
        page["sound"].Checked = true;
        page["volume"].Value = 7.5;
        Check("a field", page.GetElementValue<string>("name"), "Grace");
        Check("a checkbox", page["sound"].Checked, true);
        Check("not a checkbox", page["name"].Checked, false);
        Check("a slider", page.GetElementValue<double>("volume"), 7.5);
        Check("no value", page["count"].Value.VariantType, Variant.Type.Nil);
        var shapes = page.GetShapes();
        Check("a letter", shapes.Any(s => s["id"].AsString() == "count" && s["kind"].AsString() == "letter"), true);
        Check("its curves", page.GetShapeOutline(0)["curves"].AsGodotArray<Curve2D>().Count > 0, true);
        await Frames();
        Check("style", page["bar"].Rect.Size.X, 120f);
        page["stage"].SetScene("<scene><sphere name='ball' center='0 0 0' radius='1' fill='red'/></scene>");
        page["stage"].SetCamera(new Vector3(0, 0, 6), Vector3.Zero);
        await Frames();
        Check("a scene's node", page["stage"].GetSceneNodeAt(new Vector2(270, 60)), "ball");
        Click(page.Position + new Vector2(270, 60));
        Check("a click on it", heard.Contains("scene stage ball"), true);
        Check("its property", page["stage"].SetSceneProperty("ball", "fill", "gold"), true);
        Check("its place", page["stage"].SetSceneTransform("ball", new Transform3D(Basis.Identity, new Vector3(9, 0, 0))), true);
        Check("no such node", page["stage"].SetSceneProperty("box", "fill", "gold"), false);

        heard.Clear();
        Click(page.Position + new Vector2(20, 20));
        Check("a click", heard.Contains("activated go"), true);
        Check("Godot's focus follows it", page.HasFocus(), true);
        heard.Clear();
        Click(page.Position + new Vector2(20, 185));
        Check("a checkbox", heard.Contains("changed sound Bool false"), true);
        Check("focus", page["name"].Focus(), true);
        heard.Clear();
        foreach (var (key, letter) in new[] { (Key.End, 0), (Key.X, 'x'), (Key.Enter, 0) })
        {
            GetViewport().PushInput(new InputEventKey { Keycode = key, PhysicalKeycode = key, Unicode = letter, Pressed = true });
        }
        Same("typing and Enter", heard, ["changed name String Gracex", "submitted name Gracex"]);
        heard.Clear();
        Check("activate", go.Activate(), true);
        Same("activated", heard, ["activated go"]);

        page["list"].SetHtml("<div id=a>A</div>");
        page["list"].Append("<div id=b>B</div>");
        var a = page["a"];
        a.Remove();
        Check("html", (page["list"].Text, a.Exists, page["b"].Exists), ("B", false, true));

        // What the page's markup reads.
        page.LoadHtml("<p id=gold>{{gold}}</p><div id=shop>{{for i in shop}}<i>{{i.name}} {{i.price}};</i>{{/for}}</div>"
            + "<p id=twice>{{twice(gold)}}</p><button id=buy on:activated=\"{{buy('Lamp', gold)}}\">Buy</button>");
        page.SetData("gold", 25);
        page.SetList("shop", new[] { (Name: "Lamp", Price: 12), (Name: "Rope", Price: 3) },
            ("name", i => i.Name), ("price", i => i.Price));
        await Frames();
        Check("a list of the game's own", (page["gold"].Text, page["shop"].Text), ("25", "Lamp 12;Rope 3;"));
        Check("set a function", page.SetFunction("twice", Callable.From((double n) => n * 2)), true);
        string bought = "";
        page.SetHandler("buy", Callable.From((string item, int n) => bought = $"{item} {n}"));
        await Frames();
        page["buy"].Activate();
        Check("a function and a handler", (page["twice"].Text, bought), ("50", "Lamp 25"));
        Check("a value back", page.GetData("gold").AsInt32(), 25);
        page.Page = TestPage;
        await Frames();

        // A handler that writes to the page and opens another one while the first one's event is being told.
        void OpenAnother(string id)
        {
            page["count"].Text = id;
            page.LoadHtml("<p id=other>Other</p>");
        }
        page.Activated += OpenAnother;
        Click(page.Position + new Vector2(20, 20));
        page.Activated -= OpenAnother;
        Check("LoadHtml", page["other"].Text, "Other");
        page.Page = TestPage;
        page.Zoom = 2;
        await Frames();
        Check("Zoom", page["go"].Rect, new Rect2(20, 20, 400, 60));
        Check("nothing of Ruin's among the children", page.GetChildCount(), 0);

        // GDScript and the editor see it as any C# node.
        Check("Get", page.Get(RuinPage.PropertyName.Zoom).AsDouble(), 2);
        Check("Call", page.Call(RuinPage.MethodName.HasElement, "go").AsBool(), true);
        page.QueueFree();
        await Frames();
    }

    private async Task Inherited()
    {
        var hud = new SelftestHud { Gpu = false, Page = TestPage, Size = new Vector2(600, 500) };
        Check("the page before it's in the tree", hud["go"].Text, "Go now");
        string pressed = "";
        hud.Activated += id => pressed = id;
        int mine = 0;
        hud.Mine += value => mine = value;
        AddChild(hud);
        hud["count"].Text = "At once";
        await Frames(3);
        Click(new Vector2(20, 20));
        await Frames();
        // The page has no use for this key, so the script gets it.
        GetViewport().PushInput(new InputEventKey { Keycode = Key.F9, Pressed = true });
        hud.EmitSignal(SelftestHud.SignalName.Mine, 3);
        await Frames();
        Check("Ruin's signals and its own", (pressed, mine), ("go", 3));
        Check("text", hud["count"].Text, "At once");
        RemoveChild(hud);
        AddChild(hud);
        await Frames();
        pressed = "";
        Click(new Vector2(20, 20));
        Check("back in the tree", pressed, "go");
        Same("every callback of its own", hud.Calls.Order(StringComparer.Ordinal),
            ["_Draw", "_EnterTree", "_ExitTree", "_GuiInput", "_Notification", "_Process", "_Ready"]);

        var copy = (SelftestHud)hud.Duplicate();
        hud.QueueFree();
        AddChild(copy);
        await Frames(3);
        Check("a duplicate", (copy.Page, copy["count"].Text), (TestPage, "None"));
        copy.QueueFree();
        await Frames();
    }

    /// <summary>A C# script on a RuinView someone added for GDScript.</summary>
    private async Task OnTheExtensionsNode()
    {
        var hud = GetNode<SelftestHud>("OnRuinView");
        Check("its class", hud.GetClass(), "RuinView");
        Check("its properties", (hud.Page, hud.Gpu), (TestPage, false));
        Check("its page", hud["count"].Text, "None");
        string pressed = "";
        hud.Activated += id => pressed += id;
        hud["go"].Activate();
        Check("its signal, once", pressed, "go");
        hud.QueueFree();
        await Frames();
    }

    private async Task FreedAndCollected()
    {
        double before = Performance.GetMonitor(Performance.Monitor.ObjectNodeCount);
        double orphans = Performance.GetMonitor(Performance.Monitor.ObjectOrphanNodeCount);
        for (int i = 0; i < 20; i++)
        {
            var page = new RuinPage { Gpu = false, Page = TestPage };
            if (i % 2 == 0)
            {
                AddChild(page);
                await Frames(1);
            }
            page.Free();
            Check("freed", IsInstanceValid(page), false);
            try
            {
                page.SetElementText("count", "x");
                Check("a freed page", "no exception", "ObjectDisposedException");
            }
            catch (ObjectDisposedException)
            {
            }
        }
        GC.Collect();
        GC.WaitForPendingFinalizers();
        await Frames();
        Check("nodes left", Performance.GetMonitor(Performance.Monitor.ObjectNodeCount) - before, 0);
        Check("orphans left", Performance.GetMonitor(Performance.Monitor.ObjectOrphanNodeCount) - orphans, 0);
    }
}
