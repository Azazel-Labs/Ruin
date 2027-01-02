// Ruin's C# bindings, tested against the ruin_capi library: the version, every function's export, the structs'
// sizes, and a document driven as an engine drives one (input, events, text, the CPU renderer, a callback).

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Numerics;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Threading;
using Ruin;
using static Ruin.RuinNative;

static unsafe partial class Program
{
    static int failed;

    static int Main()
    {
        string library = LibraryPath();
        Console.WriteLine($"ruin_capi: {library}");
        IntPtr loaded = NativeLibrary.Load(library);
        NativeLibrary.SetDllImportResolver(
            typeof(RuinNative).Assembly,
            (name, assembly, path) => name == RuinNative.Library ? loaded : IntPtr.Zero);

        Run("the library is the bindings' version", Versions);
        Run("every function is exported", () => Exports(loaded));
        Run("the structs are the sizes Rust asserts", Sizes);
        Run("a click on a button activates it", Click);
        Run("an element is read and set", ElementTests.ReadsAndSets);
        Run("an element has children", ElementTests.HasChildren);
        Run("an element that isn't there says what was looked for", ElementTests.SaysWhatIsMissing);
        Run("an element is its number, and an event has one", ElementTests.IsItsNumber);
        Run("a reference finds its element again", ElementTests.IsFoundAgain);
        Run("touch controls are a gamepad", Touches);
        Run("text set is read back", Text);
        Run("a page is cooked, and opened from that", Cooked);
        Run("a page's letters and boxes are shapes", Shapes);
        Run("typing edits a text field", Typing);
        Run("markup shows a model's values and lists", Markup);
        Run("markup calls C# functions and handlers", MarkupCalls);
        Run("a page is in the player's language", Translates);
        Run("a page follows a view model", FollowTests.PageFollows);
        Run("a view model gets what's typed and pressed", FollowTests.ViewModelFollows);
        Run("what's typed in an item is set on it", FollowTests.WhatIsTypedInItemsFollows);
        Run("a row that changes while it is read is shown again", FollowTests.ChangesWhileReadCount);
        Run("a page that names what a view model hasn't got says so", FollowTests.NamesNobodyHas);
        Run("an object is its page's values and handlers", ByNameTests.IsItsPage);
        Run("what a method shows follows what it reads", ByNameTests.MethodsFollowTheObject);
        Run("a method is given an item as what it is", ByNameTests.ItemsAreThemselves);
        Run("a method is given the row that was pressed, though the list has changed", ByNameTests.RowsAreThoseDrawn);
        Run("in a list with a data-key, the key alone says which item was pressed", ByNameTests.AKeySaysWhichWasPressed);
        Run("one place in a list is read, typed in and given to a method", ByNameTests.OnePlaceInAList);
        Run("a dictionary's length is how many it has, wherever the page asks", ByNameTests.HowManyADictionaryHas);
        Run("a method is given an item of a list that was empty", ByNameTests.ListsStartEmpty);
        Run("a field of a plain value in a list is said to be wrong", ByNameTests.PlainValuesHaveNoFields);
        Run("a dictionary is a list of its entries", ByNameTests.DictionariesAreLists);
        Run("what's typed is set on the object", ByNameTests.Typed);
        Run("what's typed in a list is set on its item", ByNameTests.TypedInLists);
        Run("a page that names what an object hasn't got says what to write", ByNameTests.Says);
        Run("a method is called with its optional arguments and without", ByNameTests.EachCallHasItsOwnArguments);
        Run("a value that doesn't change isn't given again", ByNameTests.Quiet);
        Run("the CPU renderer draws the page", RenderCpu);
        Run("a C# effect paints through callbacks", Effect);
        Run("the render core prepares passes", Core);
        Run("a 3D view draws models and meshes", Models);
        Run("gizmos move what they're given", Dragging);
        Run("a 3D view shows what can't be seen", Showing);
        Run("a 3D view draws charts and land", Charting);
        Run("a camera turns round what it looks at", Orbiting);
        Run("voxels are dug where a click lands", Digging);
        Run("the Unity sample's page checks clean", UnityPage);
        Run("Unity's readers find what's worth a stop", ReaderFinds);
        Run("Unity's nodes follow the page", ReaderFollows);
        Run("Unity's nodes are another page's once it takes the first one's place", ReaderReloads);
        Run("Unity's readers act on the page", ReaderActs);
        Run("a page is read beside the game's own nodes", ReaderShares);
        Run("a narrator says what a screen reader would", Narrates);

        Console.WriteLine(failed == 0 ? "all passed" : $"{failed} failed");
        return failed == 0 ? 0 : 1;
    }

    static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine($"ok   {name}");
        }
        catch (Exception e)
        {
            failed++;
            Console.WriteLine($"FAIL {name}: {e}");
        }
    }

    static void Check(bool condition, string what)
    {
        if (!condition)
        {
            throw new Exception(what);
        }
    }

    /// <summary>The repository, found from the test's own directory.</summary>
    static string RepoRoot()
    {
        for (var dir = new DirectoryInfo(AppContext.BaseDirectory); dir != null; dir = dir.Parent)
        {
            if (File.Exists(Path.Combine(dir.FullName, "crates", "ruin-capi", "Cargo.toml")))
            {
                return dir.FullName;
            }
        }
        throw new Exception("can't find the repository above " + AppContext.BaseDirectory);
    }

    /// <summary>RUIN_CAPI_LIB, or the library cargo built in the target directory's debug folder.</summary>
    static string LibraryPath()
    {
        string given = Environment.GetEnvironmentVariable("RUIN_CAPI_LIB");
        if (!string.IsNullOrEmpty(given))
        {
            return Path.GetFullPath(given);
        }
        string target = Environment.GetEnvironmentVariable("CARGO_TARGET_DIR");
        if (string.IsNullOrEmpty(target))
        {
            target = Path.Combine(RepoRoot(), "target");
        }
        string file = OperatingSystem.IsWindows() ? "ruin_capi.dll"
            : OperatingSystem.IsMacOS() ? "libruin_capi.dylib"
            : "libruin_capi.so";
        return Path.Combine(target, "debug", file);
    }

    static void Narrates()
    {
        using var page = Document.FromHtml("<html lang=en><title>Settings</title><button>Play</button><p>Ready.</p></html>");
        using var narrator = new Narrator();
        page.Update(400, 300, 1);
        var said = narrator.Update(page);
        Check(said.Count == 1 && said[0].Text == "Settings" && said[0].Interrupts && said[0].Language == "en", "the title");
        page.Update(400, 300, 1);
        Check(narrator.Update(page).Count == 0, "nothing new");
        page.SetWord("button", "Taste");
        Check(string.Join("|", narrator.ReadPage(page)).Contains("Play, Taste"), "the page's word");
        Check(Array.IndexOf(Document.Words, "Close") >= 0, "the words");
        narrator.SetWord("button", "Schaltfläche");
        string all = string.Join("|", narrator.ReadPage(page));
        Check(all == "Settings|Play, Schaltfläche|Ready.", all);
        Check(Narrator.Words.Contains("checked"), "its words");
        page.SetLanguage("de");
        page.Update(400, 300, 1);
        Check(narrator.ReadPage(page)[1].Language == "de", "the page's new language");
        try
        {
            narrator.SetWord("buton", "x");
        }
        catch (RuinException wrong) when (wrong.Status == RuinStatus.ErrorRange)
        {
            return;
        }
        throw new Exception("a word it hasn't got was taken");
    }

    static void Versions()
    {
        Document.CheckVersion();
        Check(ruin_abi_version() == RUIN_ABI_VERSION, "ABI version");
        string version = Document.Version;
        Check(version.Count(c => c == '.') == 2, $"version {version}");
        Check(ruin_last_status() == RuinStatus.Ok, "no failure yet");
    }

    static void Exports(IntPtr loaded)
    {
        var missing = typeof(RuinNative)
            .GetMethods(BindingFlags.Public | BindingFlags.Static)
            .Where(m => m.GetCustomAttribute<DllImportAttribute>() != null)
            .Select(m => m.Name)
            .Where(name => !NativeLibrary.TryGetExport(loaded, name, out _))
            .ToList();
        int count = typeof(RuinNative).GetMethods().Count(m => m.GetCustomAttribute<DllImportAttribute>() != null);
        Check(count > 300, $"only {count} functions");
        Check(missing.Count == 0, "not exported: " + string.Join(", ", missing));
    }

    static void Sizes()
    {
        var sizeOf = typeof(Unsafe).GetMethod(nameof(Unsafe.SizeOf));
        int checkedCount = 0;
        foreach (var field in typeof(RuinSizes).GetFields(BindingFlags.Public | BindingFlags.Static))
        {
            var type = typeof(RuinNative).Assembly.GetType("Ruin." + field.Name, true);
            int expected = (int)field.GetValue(null);
            int managed = (int)sizeOf.MakeGenericMethod(type).Invoke(null, null);
            int marshalled = Marshal.SizeOf(type);
            Check(managed == expected && marshalled == expected,
                $"{field.Name} is {managed} bytes ({marshalled} marshalled), not {expected}");
            checkedCount++;
        }
        Check(checkedCount > 10, $"only {checkedCount} sizes");
    }

    const string Page = @"<!doctype html>
<html><head><style>
body { margin: 0; background: #202830; color: white; font-size: 16px; }
button { width: 120px; height: 40px; }
input { width: 200px; }
.wide { width: 321px; }
</style></head>
<body>
<button id=""go"">Go</button>
<p id=""label"">Hello</p>
<input id=""name"" value="""">
</body></html>";

    static (float x, float y) Center(Document doc, ulong node)
    {
        var r = doc.ElementRect(node);
        return (r.x + r.width / 2, r.y + r.height / 2);
    }

    static void Click()
    {
        using var doc = Document.FromHtml(Page);
        Check(doc.Diagnostics == "", "diagnostics: " + doc.Diagnostics);
        Check(doc.Update(400, 300, 1.0f) == RuinDamage.Full, "the first update draws everything");
        doc.SetEventLog(true);
        ulong go = doc.Element("go");
        Check(go != RUIN_NO_NODE, "no #go");
        var (x, y) = Center(doc, go);
        Check(doc.PointerMove(x, y).taken == 1, "the button takes the pointer");
        doc.PointerDown(x, y);
        var up = doc.PointerUp(x, y);
        Check(up.taken == 1, "the release is taken");
        Check(up.outcome == RUIN_OUTCOME_ACTIVATED, $"outcome {up.outcome}");
        Check(up.node == go, $"node {up.node}, not #go's {go}");
        var activated = doc.Events().Where(e => e.kind == RUIN_EVENT_ACTIVATED).ToList();
        Check(activated.Count == 1 && activated[0].node == go && activated[0].user == 1,
            $"{activated.Count} activations");
        doc.Update(400, 300, 1.0f);
        Check(doc.Events().Length == 0, "the log empties at the update");
        Check(doc.PointerDown(390, 290).taken == 1, "a page with a background takes a press anywhere on it");

        using var hud = Document.FromHtml(Page.Replace("background: #202830; ", ""));
        hud.Update(400, 300, 1.0f);
        (x, y) = Center(hud, hud.Element("go"));
        Check(hud.PointerDown(x, y).taken == 1 && hud.PointerUp(x, y).taken == 1, "the button still takes one");
        Check(hud.PointerDown(390, 290).taken == 0, "without a background, a press beside its elements goes through");
    }

    static void Touches()
    {
        using var doc = Document.FromHtml("<body style=\"margin: 0\">"
            + "<div touch-control=\"left-stick\" touch-dead-zone=\"0\" style=\"width: 100px; height: 100px\"></div>"
            + "<div touch-control=\"south look\" style=\"width: 100px; height: 100px\"></div>");
        doc.Update(400, 300, 2);
        void Finger(uint phase, ulong id, float x, float y)
        {
            var e = new RuinPointerEvent { phase = phase, kind = RUIN_POINTER_TOUCH, id = id, x = x, y = y, time = -1 };
            ruin_document_pointer_event(doc.Raw, &e);
        }
        Finger(RUIN_PHASE_DOWN, 1, 100, 100);
        Finger(RUIN_PHASE_MOVE, 1, 150, 100);
        Check(!doc.TakeTouchTick(), "a stick is no press");
        Finger(RUIN_PHASE_DOWN, 2, 100, 250);
        Finger(RUIN_PHASE_MOVE, 2, 110, 246);
        var pad = doc.TouchPad(1);
        Check(pad.buttons == 1 && pad.left_x == 0.5f && pad.left_y == 0, "the stick and the button");
        Check(doc.TakeLook(1) == (10, -4), "looking around");
        Check(doc.TakeTouchTick() && !doc.TakeTouchTick(), "one tick");
        Finger(RUIN_PHASE_UP, 1, 0, 0);
        Finger(RUIN_PHASE_UP, 2, 0, 0);
        Check(!doc.TouchAway, "shown");
        doc.SetPlayingWith(1, RUIN_PAD_XBOX);
        Check(doc.TouchAway, "put away for a gamepad");
    }

    static void Cooked()
    {
        using var made = Document.FromHtml(Page);
        Check(!made.WasCooked, "made from its text");
        byte[] cooked = made.Cook();
        using var read = Document.FromCooked(Page, cooked);
        Check(read.WasCooked && read.Cook().AsSpan().SequenceEqual(cooked), "read from what was cooked");
        using var changed = Document.FromCooked(Page + "<p>More</p>", cooked);
        Check(!changed.WasCooked, "another text is parsed");
        using var without = Document.FromCooked(Page, null);
        Check(!without.WasCooked && Document.CookBuild.Length == 32, "nothing cooked is fine too");
    }

    static void Shapes()
    {
        using var doc = Document.FromHtml(
            "<div id=box style='width: 40px; height: 20px; background: #00f; color: #f00'>o</div>");
        Check(doc.Shapes().Length == 0, "nothing is drawn before the first update");
        doc.Update(200, 100, 2);
        var shapes = doc.Shapes();
        Check(shapes.Length == 2, $"{shapes.Length} shapes");
        var (box, o) = (shapes[0], shapes[1]);
        Check(box.kind == RuinNative.RUIN_SHAPE_BOX && o.kind == RuinNative.RUIN_SHAPE_LETTER, $"{box.kind}, {o.kind}");
        Check(box.element == doc.Element("box") && box.clipped == 0, "the box is the div's");
        Check(box.Color == new Vector4(0, 0, 1, 1) && o.Color == new Vector4(1, 0, 0, 1), $"{box.Color}, {o.Color}");
        var rect = doc.ElementRect(box.element);
        var end = Vector2.Transform(new Vector2(40, 20), box.ToTarget);
        Check(end == new Vector2(rect.x + rect.width, rect.y + rect.height), $"{end}");
        var square = doc.Outline(0);
        Check(square.Contours.Length == 1 && square.Contours[0].Closed && square.Stroke == 0 && !square.EvenOdd, "one line");
        Check(square.Contours[0].Points.Length == 13, "four sides, each a curve");
        Check(doc.Outline(1).Contours.Length == 2, "around the o, and around its hole");
        var solid = square.Solid(1);
        Check(solid.Places.Length == solid.Normals.Length && solid.Triangles.Length % 3 == 0, "a solid box");
        float right = 0, front = 0;
        foreach (int i in solid.Triangles)
        {
            right = Math.Max(right, solid.Places[i].X);
            front = Math.Max(front, solid.Places[i].Z);
        }
        Check(right == 40 && front == 1, $"as wide as it was, and with a front: {right}, {front}");
        try
        {
            doc.Outline(2);
            Check(false, "there's no third shape");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorRange, e.Message);
        }
    }

    static void Text()
    {
        using var doc = Document.FromHtml(Page);
        doc.Update(400, 300, 1.0f);
        ulong label = doc.Element("label");
        Check(doc.TextContent(label) == "Hello", doc.TextContent(label));
        const string text = "Grüße, 世界 ✓";
        doc.SetText(label, text);
        Check(doc.TextContent(label) == text, doc.TextContent(label));
        Check(doc.Update(400, 300, 1.0f) != RuinDamage.None, "setting text redraws");
        Check(doc.TextContent(label) == text, doc.TextContent(label));
        doc.SetClass(label, "wide", true);
        doc.Update(400, 300, 1.0f);
        Check(doc.ElementRect(label).width == 321, "a class styles the element");
        doc.SetClass(label, "wide", false);
        doc.SetAttribute(label, "style", "width: 123px");
        doc.Update(400, 300, 1.0f);
        Check(doc.ElementRect(label).width == 123, "the style attribute styles the element");
        doc.SetAttribute(label, "style", null);
        doc.Update(400, 300, 1.0f);
        Check(doc.ElementRect(label).width != 123, "the attribute is gone");
        doc.SetStyle(label, "height", "50px");
        doc.SetStyle(label, "width", "124px");
        doc.Update(400, 300, 1.0f);
        var styled = doc.ElementRect(label);
        Check(styled.width == 124 && styled.height == 50, "each property set styles the element");
        doc.SetStyle(label, "width", null);
        doc.Update(400, 300, 1.0f);
        styled = doc.ElementRect(label);
        Check(styled.width != 124 && styled.height == 50, "only the one taken away is gone");
        try
        {
            doc.SetStyle(label, "widht", "1px");
            throw new Exception("a property that isn't one is set");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorFormat, e.ToString());
        }
        try
        {
            doc.SetText(ulong.MaxValue, "x");
            throw new Exception("a node that isn't there is set");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorRange, e.ToString());
        }
    }

    static void Typing()
    {
        using var doc = Document.FromHtml(Page);
        doc.Update(400, 300, 1.0f);
        ulong field = doc.Element("name");
        var (x, y) = Center(doc, field);
        doc.PointerDown(x, y);
        doc.PointerUp(x, y);
        var typed = doc.Text("héllo");
        Check(typed.taken == 1 && typed.outcome == RUIN_OUTCOME_EDITED, $"outcome {typed.outcome}");
        doc.Key("Backspace", "Backspace", RuinPress.Down);
        doc.Key("Backspace", "Backspace", RuinPress.Up);
        Check(doc.Value(field) == "héll", doc.Value(field));
        Check(doc.Compose("ni").taken == 1 && doc.Value(field) == "héll", doc.Value(field));
        doc.Text("你");
        Check(doc.Value(field) == "héll你", doc.Value(field));
        doc.Update(400, 300, 1.0f);
    }

    sealed class Item
    {
        public string Name;
        public int Price;
        public bool Sold;
    }

    static void Translates()
    {
        using var doc = Document.FromHtml(
            "<p id=title>{{t('title', 'Repair')}}</p><p id=crew>{{t('crew', '{count} hand', plural: '{count} hands', count: n)}}</p>"
            + "<input placeholder=\"{{t_attr('find', 'placeholder', 'Find')}}\"><p id=bad>{{t('bad', 'As it was')}}</p>");
        using var model = new Model(doc);
        var asked = model.FindMessages();
        string List() => string.Join(";", asked.Select(
            m => $"{m.Name}={m.Source}/{m.Plural ?? "-"}({string.Join(",", m.Args)})"));
        Check(List() == "title=Repair/-();crew={count} hand/{count} hands(count);find.placeholder=Find/-();bad=As it was/-()", List());
        string[] french = { "Réparer", "{count} marin sur { count } {x} {" };
        model.Set("n", 2);
        model.Translate(m => m.Name switch
        {
            "title" => french[0],
            "crew" => m.Fill(french[1]),
            "bad" => throw new FormatException("no"),
            _ => null,
        });
        model.Bind();
        GC.Collect();
        string Shown(string id) => doc.TextContent(doc.Element(id));
        Check(Shown("title") == "Réparer" && Shown("bad") == "As it was", Shown("title") + Shown("bad"));
        Check(Shown("crew") == "2 marin sur 2 {x} {", Shown("crew"));
        string problems = model.TakeProblems();
        Check(problems == "translating `bad` failed: FormatException: no", problems);
        Check(model.TakeProblems() == "", "they're taken");

        french[0] = "Réparez";
        model.LocaleChanged();
        model.Flush();
        Check(Shown("title") == "Réparez", Shown("title"));
        // What the page says by itself is what C# would say for it.
        string said = "";
        model.Translate(m => { said += m.Fallback() + ";"; return null; });
        model.Flush();
        Check(said.Contains("2 hands;") && Shown("crew") == "2 hands", said + Shown("crew"));
        model.Translate(null);
        model.Set("n", 1);
        model.Flush();
        Check(Shown("title") == "Repair" && Shown("crew") == "1 hand", Shown("title") + Shown("crew"));
    }

    static void MarkupCalls()
    {
        using var doc = Document.FromHtml(
            "<p id=gold>{{money(gold)}}</p><p id=bad>{{money(name)}}</p>{{if dear(gold, 5)}}<p id=dear>Dear</p>{{/if}}"
            + "<button id=buy on:activated='{{buy(name, gold - 1)}}'>Buy</button>");
        using var model = new Model(doc);
        int asked = 0;
        string sign = "g";
        model.Set("gold", 40);
        model.Set("name", "Seil");
        model.Function("money", 1, args =>
        {
            asked++;
            return double.IsNaN(args[0].Number) ? throw new FormatException($"{args[0]}?") : $"{args[0]}{sign}";
        });
        model.Function("dear", 2, args => args[0].Number > args[1].Number);
        string bought = "";
        model.Handler("buy", 2, args =>
        {
            bought += $"{args[0]} {args[1]};";
            model.Set("gold", args[1]);
        });
        model.Bind();
        string Shown(string id) => doc.TextContent(doc.Element(id));
        // A collection moves nothing Ruin has the address of.
        GC.Collect();
        Check(Shown("gold") == "40g" && Shown("bad") == "", Shown("gold") + Shown("bad"));
        string problems = model.TakeProblems();
        Check(problems.Contains("FormatException: Seil?") && problems.Contains("`money`"), problems);

        doc.Update(400, 300, 1);
        for (int i = 0; i < 2; i++)
        {
            var at = doc.ElementRect(doc.Element("buy"));
            doc.PointerMove(at.x + 2, at.y + 2);
            doc.PointerDown(at.x + 2, at.y + 2);
            doc.PointerUp(at.x + 2, at.y + 2);
            model.TakeEvents();
            model.Flush();
            doc.Update(400, 300, 1);
        }
        Check(bought == "Seil 39;Seil 38;", bought);
        Check(Shown("gold") == "38g", Shown("gold"));
        Check(asked == 4, $"asked {asked} times");
        sign = "s";
        model.FunctionChanged("money");
        model.Flush();
        Check(Shown("gold") == "38s", Shown("gold"));
    }

    static void Markup()
    {
        using var doc = Document.FromHtml(
            "<p id=gold>{{gold}} {{hero.name}}</p><ul id=shop>{{for item, i in shop}}<li class:sold='{{item.sold}}'>"
            + "{{i + 1}} {{item.name}} {{item.price}};</li>{{/for}}</ul><p id=tags>{{for t in tags}}<b>{{t}} </b>{{/for}}</p>"
            + "<input id=name value='{{name}}'>");
        using var model = new Model(doc);
        var shop = new System.Collections.Generic.List<Item>
        {
            new Item { Name = "Lamp", Price = 12 },
            new Item { Name = "Seil für 世界", Price = 3, Sold = true },
        };
        void Give() =>
            model.SetList("shop", shop, ("name", i => i.Name), ("price", i => i.Price), ("sold", i => i.Sold));
        model.Set("gold", 40);
        model.Set("name", "Ada");
        model.SetRecord("hero", ("name", "Bo"), ("level", 3));
        model.SetList("tags", new ModelValue[] { "new", 2, true });
        Give();
        model.Bind();
        string Shown(string id) => doc.TextContent(doc.Element(id));
        Check(Shown("gold") == "40 Bo", Shown("gold"));
        Check(Shown("shop") == "1 Lamp 12;2 Seil für 世界 3;", Shown("shop"));
        Check(Shown("tags") == "new 2 true ", Shown("tags"));

        for (int i = 0; i < 40; i++)
        {
            shop.Add(new Item { Name = new string('x', i), Price = i });
        }
        Give();
        model.SetListValue("tags", 1, null, 7.5);
        model.Flush();
        Check(Shown("shop").EndsWith("42 " + new string('x', 39) + " 39;"), Shown("shop"));
        Check(Shown("tags") == "new 7.5 true ", Shown("tags"));
        shop.Clear();
        Give();
        model.Flush();
        Check(Shown("shop") == "", Shown("shop"));

        doc.SetEventLog(true);
        doc.Update(400, 300, 1.0f);
        ulong field = doc.Element("name");
        var (x, y) = Center(doc, field);
        doc.PointerDown(x, y);
        doc.PointerUp(x, y);
        doc.Key("End", "End", RuinPress.Down);
        doc.Text("!");
        model.TakeEvents();
        Check(model.Get("name").ToString() == "Ada!", model.Get("name").ToString());

        using var wrong = Document.FromHtml("<p>{{gold}}</p>\n<p>{{glod}}</p>");
        using var other = new Model(wrong);
        other.Set("gold", 1);
        try
        {
            other.Bind();
            throw new Exception("a name nobody gave is bound");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorFormat && e.Message.Contains("glod") && e.Message.Contains(":2:"), e.Message);
        }
    }

    static void RenderCpu()
    {
        using var doc = Document.FromHtml(Page);
        doc.Update(200, 100, 2.0f);
        var pixels = doc.RenderCpu(out uint width, out uint height);
        Check(width == 200 && height == 100 && pixels.Length == 200 * 100 * 4, $"{width} by {height}");
        // The body's background, #202830, far from the button.
        int i = (90 * 200 + 190) * 4;
        Check(pixels[i] == 0x20 && pixels[i + 1] == 0x28 && pixels[i + 2] == 0x30 && pixels[i + 3] == 255,
            $"{pixels[i]} {pixels[i + 1]} {pixels[i + 2]} {pixels[i + 3]}");
        var again = doc.RenderCpu(out _, out _, pixels);
        Check(ReferenceEquals(again, pixels), "the array is reused");
        fixed (byte* p = pixels)
        {
            var same = Drawing.Compare(doc, p, width, height, RUIN_PIXELS_RGBA);
            Check(same.matches != 0 && same.worst == 0, $"{same.off} pixels of its own drawing are off");
            pixels[i] += 90;
            var off = Drawing.Compare(doc, p, width, height, RUIN_PIXELS_RGBA);
            Check(off.off == 1 && off.worst == 90 && off.x == 190 && off.y == 90 && off.drawn[0] == 0x20 + 90,
                $"{off.off} off, by {off.worst} at {off.x}, {off.y}");
        }
    }

    static int paints;
    static int releases;

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    static float Reach(RuinEffectValue* inputs, nuint count, void* data) => MathF.Max(inputs[0].number, 0) + 4;

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    static RuinStatus Paint(RuinFx* fx, RuinEffectFrame* frame, void* data)
    {
        Interlocked.Increment(ref paints);
        var center = new RuinFxPoint
        {
            x = frame->rect.x + frame->rect.width / 2,
            y = frame->rect.y + frame->rect.height / 2,
        };
        var fill = new RuinFxPaint { color = frame->inputs[1].color };
        return ruin_fx_disc(fx, center, MathF.Max(frame->inputs[0].number, 0), fill);
    }

    [UnmanagedCallersOnly(CallConvs = new[] { typeof(CallConvCdecl) })]
    static void Release(void* data) => Interlocked.Increment(ref releases);

    static void Effect()
    {
        var doc = Document.FromHtml(
            "<body style='margin:0;background:#101020'><div id='dot' " +
            "style='width:100px;height:80px;effect:pulse;--pulse-radius:9px;--pulse-color:gold'></div></body>");
        var radius = Utf8.Bytes("radius");
        var color = Utf8.Bytes("color");
        var name = Utf8.Bytes("pulse");
        fixed (byte* r = radius)
        fixed (byte* c = color)
        fixed (byte* n = name)
        {
            var parameters = stackalloc RuinEffectParam[2];
            parameters[0] = new RuinEffectParam
            {
                name = Utf8.View(r, radius),
                kind = RUIN_EFFECT_LENGTH,
                default_value = new RuinEffectValue { number = 5 },
            };
            parameters[1] = new RuinEffectParam
            {
                name = Utf8.View(c, color),
                kind = RUIN_EFFECT_COLOR,
                default_value = new RuinEffectValue { color = 0xffffffff },
            };
            var status = ruin_document_register_effect(
                doc.Raw,
                Utf8.View(n, name),
                parameters,
                2,
                (IntPtr)(delegate* unmanaged[Cdecl]<RuinEffectValue*, nuint, void*, float>)&Reach,
                (IntPtr)(delegate* unmanaged[Cdecl]<RuinFx*, RuinEffectFrame*, void*, RuinStatus>)&Paint,
                (IntPtr)(delegate* unmanaged[Cdecl]<void*, void>)&Release,
                null);
            RuinException.Check(status, "ruin_document_register_effect");
        }
        doc.Update(100, 80, 1.0f);
        var pixels = doc.RenderCpu(out _, out _);
        Check(paints > 0, "the paint callback ran");
        int i = (40 * 100 + 50) * 4;
        Check(pixels[i] > 200 && pixels[i + 1] > 150 && pixels[i + 2] < 80,
            $"the disc's middle is {pixels[i]} {pixels[i + 1]} {pixels[i + 2]}, not gold");
        int corner = (2 * 100 + 98) * 4;
        Check(pixels[corner] == 0x10 && pixels[corner + 2] == 0x20, "the background stays");
        doc.Dispose();
        Check(releases == 1, $"released {releases} times");
    }

    static void Core()
    {
        using var doc = Document.FromHtml(Page);
        doc.Update(400, 300, 1.0f);
        RuinCore* core = ruin_core_new(4096);
        Check(core != null, "ruin_core_new");
        try
        {
            RuinException.Check(ruin_core_update(core, doc.Raw), "ruin_core_update");
            nuint count;
            RuinBufferWrite* writes = ruin_core_writes(core, &count);
            Check(count > 0, "the first update writes the buffers");
            for (nuint w = 0; w < count; w++)
            {
                Check(writes[w].offset + writes[w].len <= ruin_core_capacity(core, writes[w].buffer),
                    $"write {w} fits its buffer");
            }
            Check(ruin_core_pass_count(core) >= 1, "pass 0");
            RuinPass pass;
            RuinException.Check(ruin_core_pass(core, 0, &pass), "ruin_core_pass");
            Check(pass.target == 0 && pass.frame_size[0] == 400 && pass.frame_size[1] == 300,
                $"pass 0 is {pass.frame_size[0]} by {pass.frame_size[1]} in target {pass.target}");
            nuint items;
            RuinPassItem* first = ruin_core_pass_items(core, 0, &items);
            Check(items > 0 && first[0].kind == RUIN_ITEM_INSTANCES, "pass 0 draws instances");
            RuinException.Check(ruin_core_clear_writes(core), "ruin_core_clear_writes");
            ruin_core_writes(core, &count);
            Check(count == 0, "the writes are cleared");
        }
        finally
        {
            ruin_core_free(core);
        }
    }

    const string Stage = "<body style='margin:0'><div id=stage style='width:200px;height:200px'></div></body>";

    /// <summary>The color of a pixel, with alpha in the high byte.</summary>
    static uint Pixel(Document doc, uint x, uint y)
    {
        doc.Update(200, 200, 1);
        byte[] pixels = doc.RenderCpu(out uint width, out _);
        return BitConverter.ToUInt32(pixels, (int)((y * width + x) * 4));
    }

    static void Models()
    {
        using var doc = Document.FromHtml(Stage);
        var origin = new RuinVec3(0, 0, 0);
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), origin));
        RuinVec3[] points = { new RuinVec3(-1, -1, 0), new RuinVec3(1, -1, 0), new RuinVec3(0, 2, 0) };
        // No normals, so its colors are drawn as they are.
        using var mesh = new Mesh3D(points, new uint[] { 0, 1, 2 }, new[] { 0xff0000ffu, 0xff0000ffu, 0xff0000ffu });
        var model = view.Record(d =>
        {
            d.Fill(0xffffffff);
            d.Mesh(mesh);
        });
        Check(model.Info.min.y == -1 && model.Info.max.y == 2, "the model's box");
        bool Frame() => view.Draw(d =>
        {
            d.Fill(0, 5);
            d.Model(model, RuinTransform3d.At(origin));
            d.Model(model, RuinTransform3d.At(new RuinVec3(3, 0, 0), 90));
        });
        Check(Frame() && !Frame(), "the same frame twice changes the view once");
        Check(Pixel(doc, 100, 100) == 0xff0000ff, $"the middle is {Pixel(doc, 100, 100):x}");
        Check(Pixel(doc, 155, 115) == 0 && Pixel(doc, 172, 115) != 0, "turned to its side, it's narrow");
        Check(view.Pick(100, 100) == 5, "it's picked whole");
        model.Dispose();
        doc.SetAttribute(doc.Element("stage"), "style", "width:200px;height:200px;background:#0000ff");
        Check(Pixel(doc, 100, 100) == 0xff0000ff, "the view keeps a model that's disposed");
        try
        {
            Frame();
            throw new Exception("a disposed model drew");
        }
        catch (ObjectDisposedException)
        {
        }
        try
        {
            new Mesh3D(points, new uint[] { 0, 1, 3 }).Dispose();
            throw new Exception("an index past the last point made a mesh");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorRange, e.Message);
        }
    }

    static void Dragging()
    {
        using var doc = Document.FromHtml(Stage);
        // A scene unit is 10 pixels where the origin is, in the middle.
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), default, 90));
        doc.Update(200, 200, 1);
        using var gizmos = new Gizmos3D();
        var crate = RuinTransform3d.At(default);
        float reach = 4;
        RuinGizmoInput input = view.GizmoInput();
        Check(input.over == 0 && input.width == 200, "the page's pointer isn't over the view");
        input.over = 1;
        RuinEdit Frame(float x, bool down, bool radius = false)
        {
            (input.x, input.y, input.down) = (x, 100, down ? (byte)1 : (byte)0);
            RuinEdit edit = default;
            gizmos.Draw(view, input, d =>
            {
                d.Stroke(0xffffffff, RuinLength3d.Px(1));
                d.Segment(new RuinVec3(-1, 0, 0), new RuinVec3(1, 0, 0));
                edit = radius ? gizmos.Radius(2, default, ref reach, out _) : gizmos.Transform(1, ref crate);
            });
            return edit;
        }
        Frame(160, false);
        Check(!Frame(160, false).Dragging && gizmos.Hovered == 1, $"hovered {gizmos.Hovered}");
        Check(Frame(160, true).Dragging && gizmos.Busy, "pressed");
        Check(Frame(180, true).Changed && Math.Abs(crate.translate.x - 2) < 0.01f, $"dragged to {crate.translate}");
        Check(Frame(180, false).Ended && !gizmos.Busy, "let go");
        Check(gizmos.Before().Length == 1 && gizmos.Before()[0].translate.x == 0, "what it was is kept");
        Frame(140, false, radius: true);
        Frame(140, true, radius: true);
        Frame(150, true, radius: true);
        Check(Math.Abs(reach - 5) < 0.01f, $"the radius is {reach}");
        Check(gizmos.Cancel(), "called off");
        Frame(150, true, radius: true);
        Check(reach == 4, $"put back to {reach}");
        var lamp = new RuinLightCone3d { way = new RuinVec3(1, 0, 0), range = 4, angle_deg = 120 };
        void Lamp(float x, bool down)
        {
            (input.x, input.y, input.down) = (x, 100, down ? (byte)1 : (byte)0);
            gizmos.Draw(view, input, d => gizmos.LightCone(3, ref lamp, out _));
        }
        Lamp(150, false);
        Lamp(140, false);
        Lamp(140, true);
        Lamp(160, true);
        Lamp(160, false);
        Check(Math.Abs(lamp.range - 6) < 0.01f, $"the light reaches {lamp.range}");
        var camp = new List<RuinVec3> { new(-4, -4, 0), new(4, -4, 0), new(4, 4, 0), new(-4, 4, 0) };
        float high = 1;
        var forward = new RuinVec3(0, 0, 1);
        RuinEdit Camp(float x, float y, bool down, uint off = 0)
        {
            (input.x, input.y, input.down) = (x, y, down ? (byte)1 : (byte)0);
            RuinEdit edit = default;
            var gizmo = new RuinPrismGizmo { off = off };
            gizmos.Draw(view, input, d => edit = gizmos.Prism(5, RuinTransform3d.At(default), camp, forward, ref high, gizmo));
            return edit;
        }
        const uint flat = RuinNative.RUIN_PRISM_NO_TOP | RuinNative.RUIN_PRISM_NO_BOTTOM | RuinNative.RUIN_PRISM_NO_WALLS;
        Camp(120, 140, false, flat);
        Camp(120, 140, false, flat);
        Camp(120, 140, true, flat);
        Camp(120, 170, true, flat);
        Check(Camp(120, 170, false, flat).Ended && camp.Count == 5, $"an edge's drag adds a corner: {camp.Count}");
        Check(Math.Abs(camp[1].x - 2) < 0.02f && Math.Abs(camp[1].y + 7) < 0.02f, $"where it's let go: {camp[1]}");
        Check(gizmos.PrismBefore(out float was).Length == 4 && was == 1, "the outline it was is kept");
        Check(gizmos.PickedCorner(5) == 1 && gizmos.PickedCorner(6) == null, $"picked {gizmos.PickedCorner(5)}");
        gizmos.PickCorner(5, null);
        Check(gizmos.PickedCorner(5) == null, "let go of");
        Check(!Gizmos3D.OutlineCrosses(camp.ToArray(), forward), "it doesn't cross itself");
        RuinVec3[] bow = { new(0, 0, 0), new(4, 4, 0), new(4, 0, 0), new(0, 4, 0) };
        Check(Gizmos3D.OutlineCrosses(bow, forward), "a bow tie does");
        var there = Axes.Flip(Axes.FromUnity(1, 2, 3, 0.5f, 0.5f, 0.5f, 0.5f, 1, 1, 1));
        Check(there.translate.z == 3 && there.rotate[0] == 0.5f && there.rotate[2] == 0.5f, "Unity's axes and back");
        try
        {
            gizmos.Transform(1, ref crate);
            throw new Exception("a gizmo drew outside a frame");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorState, e.Message);
        }
    }

    static void Showing()
    {
        using var doc = Document.FromHtml(Stage);
        // A scene unit is 10 pixels where the origin is, in the middle.
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), default, 90));
        var heat = new ColorScale(0, 100);
        uint cold = heat.Of(0), hot = heat.Of(100);
        uint Light(uint c) => (c & 0xff) + (c >> 8 & 0xff) + (c >> 16 & 0xff);
        Check(Light(cold) < Light(heat.Of(50)) && Light(heat.Of(50)) < Light(hot), $"hotter is brighter: {cold:x} to {hot:x}");
        Check(heat.Ticks(5).Length > 2 && heat.Ticks(5)[0] == 0, "a scale's ticks");
        heat.Colors = new[] { 0xff000000u, 0xff0000ffu };
        Check(heat.Of(100) == 0xff0000ff, "an app's own colors");
        heat.Colors = null;

        using var trail = new Trail3D(5);
        for (int i = 0; i <= 10; i++)
        {
            trail.Add(i * 0.1f, RuinTransform3d.At(new RuinVec3(i - 5, 0, 0)));
        }
        Check(trail.At(0.25f, out var then) && Math.Abs(then.translate.x + 2.5f) < 0.01f, $"it was at {then.translate}");
        RuinKnot3d[] road = { new RuinKnot3d(new RuinVec3(-5, 0, 0), new RuinVec3(3, 0, 0)), new RuinKnot3d(new RuinVec3(5, 0, 0), new RuinVec3(3, 0, 0)) };
        Check(Math.Abs(Curve.At(road, 0.5f, out var way).x) < 0.01f && way.x > 0.99f, "halfway along a curve");
        RuinVec3[] by = { new RuinVec3(-4, 0, 0), new RuinVec3(0, 3, 0), new RuinVec3(4, 0, 0) };
        Check(Curve.Fit(by, RuinSplineFit3d.Centripetal)[1].at.Equals(by[1]), "a curve through points");
        Check(Math.Abs(Curve.Fit(by, RuinSplineFit3d.BSpline, closed: true)[1].at.y - 2) < 0.01f, "one past them");
        Check(Curve.Fit(by, RuinSplineFit3d.Tcb(1, 0, 0))[1].after.Equals(default(RuinVec3)), "one pulled tight");
        Check(Math.Abs(Curve.Hermite(by, by)[2].after.x - 4 / 3f) < 0.01f, "one with speeds");
        Check(Math.Abs(Curve.At(Curve.Quadratic(by), 0.5f, out _).y - 1.5f) < 0.01f, "one bent by a point");
        var thrown = Curve.Thrown(default, new RuinVec3(2, 10, 0), new RuinVec3(0, -10, 0), 2);
        Check(Math.Abs(Curve.At(thrown, 0.5f, out _).y - 5) < 0.01f, "a throw's highest");
        var spring = Curve.Helix(default, new RuinVec3(0, 1, 0), 0.5f, 3, new RuinVec3(1, 0, 0));
        Check(spring.Length > 3 && Math.Abs(spring[0].at.x - 0.5f) < 0.01f, "a spring");

        RuinVec3 V(float x, float y, float z) => new RuinVec3(x, y, z);
        RuinVec3[] corners = { V(-5, -5, 0), V(5, -5, 0), V(0, 5, 0) };
        using var mesh = new Mesh3D(corners, new uint[] { 0, 1, 2 });
        var speed = ColorScale.Lines(0, 10);
        var lamp = new RuinLightCone3d { at = V(0, 4, 0), way = V(0, -1, 0), range = 8, angle_deg = 50, inner_deg = 20 };
        var seen = new RuinFrustum3d { camera = View3D.LookAt(V(-4, 0, 0), default, 40, 1), aspect = 1.5f, far_plane = 8 };
        var dial = new RuinDial3d { center = default, axis = V(0, 0, 1), zero = V(1, 0, 0), radius = 4, turn_deg = 120 };
        var hip = new RuinJoint3d(default, V(0, -1, 0), V(1, 0, 0), 4, 30, 50);
        var plinth = new RuinCutPyramid3d(V(0, -3, 0), 5, 4, V(0, 3, 0), 3, 2, V(1, 0, 0));
        var sees = RuinWedge3d.Ball(V(-4, 0, 0), V(1, 0, 0), 8, 60, 40);
        Check(sees.Holds(V(0, 0, 0)) && !sees.Holds(V(-5, 0, 0)), "a wedge holds what's ahead of it");
        Check(RuinWedge3d.Cylinder(default, V(1, 0, 0), 8, 60, 4).Holds(V(1, 1.9f, 0)), "a slice of a cylinder is as high near it");
        var bend = new RuinTorus3d(default, V(0, 0, 1), 3, 0.5f, V(1, 0, 0), 120);
        var egg = new RuinTransform3d(default, 0, 0, 0, 1, V(4, 2, 1));
        RuinVec3[] floor = { V(-4, -2, 2), V(4, -2, 2), V(0, -2, -3) };
        var cut = new RuinSlice3d { min = V(-4, -4, -4), max = V(4, 4, 4), axis = 2, at = 0 };
        var shapes = new (string, Action<Drawing3D>)[]
        {
            ("a wire block", d => d.WireBlock(RuinTransform3d.At(default), V(4, 4, 4))),
            ("a wire sphere", d => d.WireSphere(default, 4)),
            ("a wire capsule", d => d.WireCapsule(V(-3, 0, 0), V(3, 0, 0), 2)),
            ("a wire cylinder", d => d.WireCylinder(V(-3, 0, 0), V(3, 0, 0), 2)),
            ("a wire cone", d => d.WireCone(V(-3, 0, 0), V(3, 0, 0), 2)),
            ("a cut cone's edges", d => d.WireCutCone(V(-3, 0, 0), V(3, 0, 0), 2, 1)),
            ("a cut pyramid's edges", d => d.WireCutPyramid(plinth)),
            ("a cut cone", d => { d.Fill(0xffffffff); d.CutCone(V(-3, 0, 0), V(3, 0, 0), 2, 1); }),
            ("a cut pyramid", d => { d.Fill(0xffffffff); d.CutPyramid(plinth); }),
            ("a wedge", d => { d.Fill(0xffffffff); d.Wedge(sees); }),
            ("a wedge's edges", d => d.WireWedge(sees)),
            ("part of a donut", d => { d.Fill(0xffffffff); d.Torus(bend); }),
            ("a donut's lines", d => d.WireTorus(new RuinTorus3d(default, V(0, 0, 1), 3, 0.5f))),
            ("an egg", d => { d.Fill(0xffffffff); d.Ellipsoid(egg); }),
            ("an egg's rings", d => d.WireEllipsoid(egg)),
            ("a dome", d => { d.Fill(0xffffffff); d.HalfSphere(default, V(0, 1, 0), 4); }),
            ("a dome's lines", d => d.WireHalfSphere(default, V(0, 1, 0), 4)),
            ("a solid arrow", d => { d.Fill(0xffffffff); d.SolidArrow(V(-3, 0, 0), V(3, 0, 0), 0.5f); }),
            ("a solid arrow's edges", d => d.WireArrow(V(-3, 0, 0), V(3, 0, 0), 0.5f)),
            ("a room", d => { d.Fill(0xffffffff); d.Prism(floor, V(0, 4, 0)); }),
            ("a room's edges", d => d.WirePrism(floor, V(0, 4, 0))),
            ("a mesh's edges", d => d.WireMesh(mesh, RuinTransform3d.At(default))),
            ("a polyline", d => d.Polyline(corners)),
            ("a polygon", d => { d.Fill(0xffffffff); d.Polygon(corners); }),
            ("a ring", d => d.Ring(default, RuinLength3d.World(4), V(0, 0, 1))),
            ("an arrow", d => d.Arrow(V(-3, 0, 0), V(3, 0, 0), RuinLength3d.Px(10))),
            ("a label", d => { d.Fill(0xffffffff); d.Label(default, "hello"); }),
            ("a light's cone", d => d.LightCone(lamp)),
            ("a camera's view", d => d.Frustum(seen)),
            ("a dial", d => d.Dial(dial)),
            ("a joint", d => d.Joint(hip, new RuinJointPose3d { way = V(0.2f, -1, 0) })),
            ("a skeleton", d => d.Skeleton(corners, new[] { -1, 0, 1 })),
            ("axes", d => d.Axes(RuinTransform3d.At(default), 3)),
            ("a field", d => d.Field(new[] { new RuinSample3d(default, V(4, 0, 0)) }, speed, 3)),
            ("a force", d => d.Force(default, V(0, 5, 0), speed, 1)),
            ("a contact", d => d.Contact(default, V(0, 1, 0), 5, speed, 1)),
            ("a ray", d => d.Cast(V(-4, 0, 0), V(4, 0, 0), new RuinSample3d(default, V(-1, 0, 0)))),
            ("a sweep", d => d.Sweep(V(-4, 0, 0), V(4, 0, 0), 1, 0.5f)),
            ("a measure", d => d.Measure(V(-3, 0, 0), V(3, 0, 0), "6 m")),
            ("an angle", d => d.MeasureAngle(V(3, 0, 0), default, V(0, 3, 0), 2)),
            ("a probe", d => d.Probe(default, V(0, 1, 0), 3, "42")),
            ("the ground", d => d.Ground(V(0, -1, 0), 1)),
            ("a slice", d => d.Slice(cut, heat, at => at.x * 10 + 50)),
            ("contours", d => d.Contours(mesh, new float[] { 0, 10, 5 }, new float[] { 3, 6 })),
            ("a curve", d => d.Spline(road)),
            ("ribs", d => d.Ribs(road, 2, 1)),
            ("a trail", d => d.Trail(trail, 0.2f, speed)),
        };
        foreach (var (name, shape) in shapes)
        {
            view.Draw(d => { });
            doc.Update(200, 200, 1);
            Check(view.Draw(d => { d.Stroke(0xffffffff, RuinLength3d.Px(1)); shape(d); }), $"{name} draws nothing");
        }
        try
        {
            view.Draw(d => d.Slice(cut, heat, at => throw new InvalidOperationException("no such place")));
            throw new Exception("what a callback threw was lost");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "no such place", e.Message);
        }

        // Behind a wall, and over it.
        void Wall(bool over) => view.Draw(d =>
        {
            d.Fill(0xffffffff, 1);
            d.Block(V(0, 0, 2), V(8, 8, 1));
            d.OnTop(over);
            d.Fill(0xffffffff, 2);
            d.Sphere(default, RuinLength3d.World(2));
        });
        Wall(false);
        doc.Update(200, 200, 1);
        ulong behind = view.Pick(100, 100);
        Wall(true);
        doc.Update(200, 200, 1);
        Check(behind == 1 && view.Pick(100, 100) == 2, $"picked {behind}, then {view.Pick(100, 100)}");
        Check(view.Project(V(2, 1, 0), out float x, out float y) && Math.Abs(x - 120) < 0.1f && Math.Abs(y - 90) < 0.1f, $"it's at {x}, {y}");
        Check(!view.Project(V(0, 0, 20), out _, out _), "what's behind the camera isn't on the page");
    }

    static void Charting()
    {
        using var doc = Document.FromHtml(Stage);
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), default, 90));
        RuinVec3 V(float x, float y, float z) => new RuinVec3(x, y, z);
        var places = new RuinVec3[300];
        for (int i = 0; i < places.Length; i++)
        {
            // Three times as wide as high.
            double a = i * 2.4, far = Math.Sqrt(i / 300.0);
            places[i] = V((float)(3 * far * Math.Cos(a)), (float)(far * Math.Sin(a)), (float)Math.Sin(i * 1.7) * 0.5f);
        }
        var speed = ColorScale.Lines(0, 10);
        using var shells = Model3D.Shells(places, new[] { 0.5f, 0.9f });
        using var ball = Mesh3D.Shell(V(-2, -2, -2), V(2, 2, 2), 16, 16, 16, 1.5f, p => 3 - (float)Math.Sqrt(p.x * p.x + p.y * p.y + p.z * p.z));
        using var pipe = Mesh3D.Tube(new[] { V(-3, 0, 0), V(3, 0, 0) }, 0.5f);
        using var stream = Mesh3D.Stream(V(-4, 0, 0), V(-5, -5, -5), V(5, 5, 5), 0.2f, speed, p => V(2, 0.2f * p.x, 0));
        Check(RuinSpread3d.Of(places, out var spread) && Math.Abs(spread.longest.x) > 1.2f, "the cloud is wide");
        Check(spread.Holds(spread.middle, 0.1f) && !spread.Holds(V(9, 0, 0), 0.95f), "its middle is in it");
        Check(!RuinSpread3d.Of(places.AsSpan(0, 1), out _), "one point has no spread");

        var heights = new float[32 * 24];
        for (int i = 0; i < heights.Length; i++)
        {
            heights[i] = 1.5f * (float)Math.Sin(i % 32 * 0.4) * (float)Math.Cos(i / 32 * 0.3);
        }
        var hills = new Terrain3D(heights, 32, -4, -3, 4, 3) { Water = -0.5f, Lines = 0.25f, Sun = V(1, 1, 0) };
        using var land = Model3D.Terrain(hills);
        Check(land.Info.max.x == 4 && land.Info.min.z == -3, "the land is where it was put");
        hills.Colors = new uint[] { 0xff808080, 0xffffffff };
        try
        {
            Model3D.Terrain(hills);
            throw new Exception("two colors covered 768 heights");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorRange, e.Message);
        }

        var rulers = Rulers3D.Over(new[] { V(1, 12, 0.1f), V(9, 88, 0.9f) }, V(-4, -4, -2), V(4, 4, 2));
        (rulers.NameX, rulers.NameY) = ("Range", "Damage");
        Check(rulers.Least.x == 0 && rulers.Most.x == 10, $"round ends, not {rulers.Least.x} and {rulers.Most.x}");
        Check(Math.Abs(rulers.At(V(5, 50, 0.5f)).y) < 0.01f, "halfway up");

        var towers = Towers3D.Count(places, V(-4, 0, -1), V(4, 3, 1), 8, 2);
        Check(towers.Amounts.Length == 16 && towers.SquaresZ == 2, "a number for each square");
        int most = Array.IndexOf(towers.Amounts, towers.Amounts.Max());
        Check(towers.Top(most % 8, most / 8).y == 3, "the most reaches the top");
        Check(towers.Hit(V(towers.Top(most % 8, most / 8).x, 9, -0.5f + most / 8), V(0, -1, 0), out int hitX, out _) && hitX == most % 8, "from above");

        var shapes = new (string, Action<Drawing3D>)[]
        {
            ("shells", d => d.Model(shells, RuinTransform3d.At(default))),
            ("a shell", d => d.Mesh(ball)),
            ("a tube", d => d.Mesh(pipe)),
            ("a stream", d => d.Mesh(stream)),
            ("a spread", d => d.Spread(spread, 0.95f)),
            ("land", d => d.Model(land, RuinTransform3d.At(default))),
            ("rulers", d => d.Rulers(rulers)),
            ("shadows", d => d.Shadows(rulers, new[] { V(5, 50, 0.5f) }, 0.1f)),
            ("towers", d => d.Towers(towers)),
            ("towers in the app's colors", d => d.Towers(towers, speed)),
        };
        foreach (var (name, shape) in shapes)
        {
            view.Draw(d => { });
            doc.Update(200, 200, 1);
            Check(view.Draw(d => { d.Stroke(0xffffffff, RuinLength3d.Px(1)); d.Fill(0xffffffff); shape(d); }), $"{name} draws nothing");
        }
        try
        {
            Mesh3D.Stream(default, V(-5, -5, -5), V(5, 5, 5), 0.2f, speed, p => throw new InvalidOperationException("no such place"));
            throw new Exception("what a callback threw was lost");
        }
        catch (InvalidOperationException e)
        {
            Check(e.Message == "no such place", e.Message);
        }
    }

    static void Orbiting()
    {
        using var doc = Document.FromHtml(Stage);
        var orbit = new RuinOrbit3d(default, 0, 0, 10);
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 0, 10), default));
        doc.Update(200, 200, 1);
        Check(!view.Orbit(ref orbit).Clicked, "nobody clicked");
        Check(Math.Abs(view.Camera.eye.z - 10) < 0.01f, $"it looks from {view.Camera.eye}");
        var top = new RuinVec3(0, 1, 0);
        Check(orbit.LookFrom(top, float.PositiveInfinity) && !orbit.LookFrom(top, 1), "at the top");
        view.Orbit(ref orbit);
        Check(view.Camera.eye.y > 9.9f, $"it looks down from {view.Camera.eye}");
        view.LeaveOrbit();
        var cube = new RuinGizmoInput { camera = ViewCube.Camera(view.Camera), width = 100, height = 100, x = 50, y = 50, over = 1 };
        Check(ViewCube.Side(cube, out var side) && side.y == 1, $"the cube's top is in its middle, not {side}");
        cube.x = 1;
        Check(!ViewCube.Side(cube, out _), "beside the cube");
        try
        {
            orbit.LookFrom(default, 1);
            throw new Exception("a side of no direction was looked from");
        }
        catch (RuinException e)
        {
            Check(e.Status == RuinStatus.ErrorRange, e.Message);
        }
    }

    static void Digging()
    {
        using var doc = Document.FromHtml(Stage);
        var view = new View3D(doc, doc.Element("stage"), View3D.LookAt(new RuinVec3(0, 12, 0.01f), default));
        using var ground = new Voxels(16, 8, 16, 0.5f, new RuinVec3(-4, -4, -4), walls: true);
        var depths = new float[17 * 9 * 17];
        var colors = new uint[depths.Length];
        for (int i = 0; i < depths.Length; i++)
        {
            float y = -4 + i / 17 % 9 * 0.5f;
            depths[i] = -1.25f - y;
            colors[i] = 0xff00ff00;
        }
        ground.Write(ground.All, depths, colors);
        void Frame() => view.Draw(d => d.Voxels(ground, RuinTransform3d.At(default)));
        Frame();
        doc.Update(200, 200, 1);
        view.Ray(100, 100, out var from, out var way);
        Check(ground.Hit(from, way, out var hit) && Math.Abs(hit.at.y + 1.25f) < 0.01f, $"the ground is at {hit.at}");
        uint before = Pixel(doc, 100, 100);
        ground.Dig(hit.at, 1.5f);
        Check(ground.Hit(from, way, out var under) && under.at.y < -2.5f, $"dug down to {under.at}");
        Frame();
        Check(Pixel(doc, 112, 100) != before, "the hole's side is lit as it slopes");
        var back = new float[depths.Length];
        ground.Read(ground.All, back);
        Check(!back.AsSpan().SequenceEqual(depths), "the depths read out are the dug ground's");
        using var model = ground.Model();
        Check(model.Info.bytes > 0, "the ground as a model");
    }

    static void UnityPage()
    {
        string page = Path.Combine(RepoRoot(), "examples", "unity", "Assets", "StreamingAssets", "Ruin", "hud.html");
        using var doc = Document.Open(page);
        doc.Update(1280, 720, 1.0f);
        Check(doc.Diagnostics == "", "diagnostics: " + doc.Diagnostics);
        Check(doc.Element("play") != RUIN_NO_NODE, "no #play");
    }
}
