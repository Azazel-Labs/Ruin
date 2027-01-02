using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using Godot;
using Ruin;

/// <summary>
/// Plays pages whose values are a class's own properties and methods, and quits with a pass or fail line and exit code.
/// It draws nothing itself, so it runs with --headless.
/// </summary>
public partial class BindingSelftest : Node
{
    private int _checks;
    private int _failures;

    public override async void _Ready()
    {
        GetWindow().Size = new Vector2I(1280, 720);
        try
        {
            await TheShop();
            await EveryKind();
            await AddChildren(new SelftestTypos());
        }
        catch (Exception e)
        {
            Check("no exception", e.ToString(), "");
        }
        GD.Print(_failures == 0
            ? $"RUIN BINDING SELFTEST PASSED: {_checks} checks"
            : $"RUIN BINDING SELFTEST FAILED: {_failures} of {_checks} checks");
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

    private async Task Frames(int n = 2)
    {
        for (int i = 0; i < n; i++)
        {
            await ToSignal(GetTree(), SceneTree.SignalName.ProcessFrame);
        }
    }

    private async Task AddChildren(Node node)
    {
        AddChild(node);
        await Frames(3);
        node.QueueFree();
        await Frames();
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

    /// <summary>Types a letter at the end of a field.</summary>
    private void Type(RuinPage page, string id, char letter)
    {
        page[id].Focus();
        foreach (var (key, typed) in new[] { (Key.End, '\0'), ((Key)char.ToUpperInvariant(letter), letter) })
        {
            GetViewport().PushInput(new InputEventKey { Keycode = key, PhysicalKeycode = key, Unicode = typed, Pressed = true });
        }
    }

    /// <summary>The sample: made with new and nothing more, it finds its page, fills the window, and sells.</summary>
    private async Task TheShop()
    {
        var shop = new Shop { Gpu = false };
        shop.Gold = 30; // Before there's a page.
        AddChild(shop);
        await Frames(3);
        Check("its page", shop.Page, "res://shop/shop.html");
        Check("its size", shop.Size, new Vector2(1280, 720));
        Check("a value from before the page", shop.GetData("gold").AsInt32(), 30);
        Check("a page without warnings", shop.GetDiagnostics(), "");
        string item = shop.Items[0].Name;
        Click(new Vector2(350, 105));
        await Frames();
        Check("bought", (item, shop.Items.Count, shop.Gold, shop.GetData("gold").AsInt32()), ("Lamp", 2, 18, 18));
        shop.QueueFree();
        await Frames();
    }

    /// <summary>The middle of a row's Buy button, by the shape of it that the page drew last.</summary>
    private static Vector2 BuyButton(RuinPage page, int row)
    {
        var letters = new List<Vector2>();
        foreach (var shape in page.GetShapes())
        {
            if (shape["id"].AsString() == "shop" && shape["kind"].AsString() == "box")
            {
                letters.Add(shape["transform"].AsTransform2D() * new Vector2(0.5f, 0.5f));
            }
        }
        return letters.Count > row ? letters[row] : Vector2.Zero;
    }

    private async Task EveryKind()
    {
        var page = new SelftestBound { Gpu = false };
        var heard = new List<string>();
        page["plain"].Pressed += () => heard.Add("plain");
        page["nothing"].Pressed += () => heard.Add("nothing");
        AddChild(page);
        await Frames(3);
        Check("a page by its name in snake case", page.Page, "res://selftest_bound.html");
        Check("values, names and a function", page["health"].Text, "100/120 120 83%");
        Check("kinds", page["kinds"].Text, "0.1 Calm 42");
        Check("a method that reads a property", page["bears"].Text, "true true true");
        Check("no record yet", page["hero"].Text, " ");
        Check("a list", page["shop"].Text, "Lamp 12BuyRope 3Buy");
        Check("a field that's an array", page["tags"].Text, "a;b;");
        Check("a query", page["cheap"].Text, "Rope;");
        Check("dictionaries", (page["stock"].Text, page["prices"].Text), ("0 b Axe 7;1 a Saw 8;", "Oil 4;Ink 9;2"));
        Check("how many each has", page["counts"].Text, "2 1 36 12 2 1");
        Check("what the game gives itself", page["given"].Text, "the game's");
        Check("places in a list", page["places"].Text, "2 Lamp b none");

        page.Health = 5;
        SelftestBound.Percents = 0;
        await Frames(4);
        Check("it follows the property", page["bears"].Text, "false false true");
        Check("a static one is asked about each health once", SelftestBound.Percents, 1);
        page.Health = 10;
        page.Mood = Mood.Angry;
        page.Speed = 2.5f;
        page.Player = new SelftestBound.Hero();
        page.Shop[1].Price = 30;
        page.Shop.Add(new SelftestBound.Thing("Map", 4));
        page.Tags[1] = "c";
        await Frames();
        Check("changed", (page["health"].Text, page["kinds"].Text), ("10/120 120 8%", "2.5 Angry 42"));
        Check("a property worked out from another", (page["low"].Text, page["low"].HasClass("on")), ("true", true));
        Check("a style", page["low"].GetAttribute("style"), "width: 5%");
        Check("a record", page["hero"].Text, "Ada 7");
        Check("in the list", (page["shop"].Text, page["cheap"].Text, page["tags"].Text),
            ("Lamp 12BuyRope 30BuyMap 4Buy", "Map;", "a;c;"));
        Check("each place as it is now", page["places"].Text, "3 Lamp c Map");

        page.Shop[0].Price = 13;
        page.Tags[0] = "z";
        await Frames();
        Check("one row", (page["shop"].Text, page["tags"].Text), ("Lamp 13BuyRope 30BuyMap 4Buy", "z;c;"));
        page.Shop.RemoveAt(0);
        await Frames();
        Check("a row fewer", page["shop"].Text, "Rope 30BuyMap 4Buy");
        Click(page["shop"].Rect.Position + new Vector2(page["shop"].Rect.Size.X, 0)); // Over nothing.
        Click(page.Get("position").AsVector2() + BuyButton(page, 1));
        await Frames();
        Check("the row that was pressed", string.Join(",", page.Calls), "buy Map 1");
        page.Calls.Clear();
        page.Health = 10;

        // What's pressed is what was drawn, though the class has changed its list since.
        page.Shop.Clear();
        page.Shop.AddRange([new("Lamp", 12), new("Rope", 3), new("Map", 4)]);
        await Frames();
        page.Shop.RemoveAt(0);
        page["drop-Rope"].Activate();
        await Frames();
        page.Shop.RemoveAt(0);
        page["drop-Rope"].Activate();
        page["take-a"].Activate();
        await Frames();
        Check("the rows and entries that were pressed", string.Join(",", page.Calls), "drop 0,take a Saw 8");
        page.Calls.Clear();

        // Another in its place that's like it doesn't get its press. A `data-key` alone says which it is.
        page.Shop.Clear();
        page.Shop.AddRange([new("Lamp", 12), new("Rope", 3)]);
        await Frames();
        page.Shop[1] = new("Rope 2", 3);
        page["drop-Rope"].Activate();
        page["keep-Rope"].Activate();
        page.Shop[1] = new("Rope", 99);
        page["drop-Rope"].Activate();
        page["keep-Rope"].Activate();
        Check("only what was pressed", string.Join(",", page.Calls), "keep Rope 99 1");
        page.Calls.Clear();
        await Frames();

        page["heal"].Activate();
        Check("a call with its optional argument and without", page["calls"].Text, "5g 5! 5 5x2");
        page["hits"].Activate();
        Check("a handler of the same name", string.Join(",", page.Calls), "hit 3 2 times");
        page.Calls.Clear();
        page["hit"].Activate();
        page["plain"].Activate();
        await Frames();
        Check("a record handed back is the object", (page.Player.Health, page["hero"].Text), (12, "Ada 12"));
        Check("a handler", string.Join(",", page.Calls), "hit 3");
        Check("Pressed", string.Join(",", heard), "plain");

        // What the user does goes into the properties.
        page.Calls.Clear();
        page["name"].Focus();
        foreach (var (key, letter) in new[] { (Key.End, 0), (Key.X, 'x') })
        {
            GetViewport().PushInput(new InputEventKey { Keycode = key, PhysicalKeycode = key, Unicode = letter, Pressed = true });
        }
        Check("typed, and there before the handler", (page.PlayerName, string.Join(",", page.Calls)), ("Nickx", "typed Nickx"));
        await Frames();
        Click(page["sound"].Rect.GetCenter());
        await Frames();
        Check("a checkbox", page.Sound, true);
        page["sound"].Activate();
        Check("one that the game clicks", page.Sound, false);
        page["volume"].Focus();
        for (int i = 0; i < 5; i++)
        {
            GetViewport().PushInput(new InputEventKey { Keycode = Key.Right, PhysicalKeycode = Key.Right, Pressed = true });
        }
        await Frames();
        Check("a setter that has its own idea", (page.Volume, page["volume"].Value.AsInt32()), (8, 8));

        // And into the object that a row or a record is, wherever the class has moved it since.
        page.Shop.Clear();
        page.Shop.AddRange([new("Lamp", 12), new("Rope", 3)]);
        await Frames();
        var rope = page.Shop[1];
        Type(page, "name-1", 'y');
        Type(page, "price-1", '4');
        Check("a field of a row", (rope.Name, rope.Price, page.Shop[0].Name), ("Ropey", 34, "Lamp"));
        await Frames();
        Check("and the rest of the page shows it", page["shop"].Text, "Lamp 12BuyRopey 34Buy");
        page.Shop.RemoveAt(0);
        Type(page, "price-1", '5');
        Check("a row that moved", (rope.Price, page.Shop.Count), (345, 1));
        Type(page, "tag-1", 'y');
        Type(page, "stock-0", '1');
        Type(page, "cost-1", '1');
        Type(page, "gem-1", '5');
        Type(page, "drawer-1", '2');
        Type(page, "number-0", '9');
        Type(page, "hero-name", 'h');
        Check("a row that's a plain value", page.Tags[1], "cy");
        Check("an entry's field, and an entry", (page.Stock["b"].Price, page.Prices["Ink"]), (71, 91));
        Check("a struct in a list", (page.Gems[0].Carats, page.Gems[1].Carats), (1.5f, 25f));
        Check("Godot's own", (page.Drawers[1]["count"].Obj, page.Numbers[0]), ((object)42L, 19));
        Check("a record's field", page.Player.Name, "Adah");
        await Frames();
        Check("all on the page", (page["hero"].Text, page["tags"].Text, page["stock"].Text),
            ("Adah 12", "z;cy;", "0 b Axe 71;1 a Saw 8;"));
        page.Player.Name = "Ada";

        Check("reload", page.Reload(), true);
        await Frames(3);
        Check("all there after a reload", (page["health"].Text, page["hero"].Text, page["name"].Value.AsString()),
            ("10/120 120 8%", "Ada 12", "Nickx"));
        heard.Clear();
        page["plain"].Activate();
        Check("Pressed after a reload", string.Join(",", heard), "plain");
        page.QueueFree();
        await Frames();
    }
}
