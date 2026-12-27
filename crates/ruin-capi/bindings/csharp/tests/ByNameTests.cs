// A page whose values and handlers are an ordinary object's, by name (ByName.cs).

using System;
using System.Collections.Generic;
using Ruin;

static class ByNameTests
{
    enum Mood
    {
        Calm,
        Cross,
    }

    class Item
    {
        public string Name;
        public int Price { get; set; }
    }

    class Being
    {
        public string Name { get; set; } = "Bo";
        protected float health = 0.1f;
    }

    sealed class Enemy : Being
    {
        public int Level = 3;
    }

    class Counter
    {
        protected int gold = 40;
    }

    sealed class Shop : Counter
    {
        public readonly List<Item> Items = new List<Item>
        {
            new Item { Name = "Lamp", Price = 12 },
            new Item { Name = "Seil für 世界", Price = 3 },
        };
        public Enemy Target { get; set; }
        public IEnumerable<string> Tags => tags;
        public string[] tags = { "new", "hot" };
        public float max_health = 0.1f;
        public Mood Mood;
        public int? Limit;
        public string bought = "";
        static string Title => "Shop";

        public void Lose(int much) => gold -= much;

        void Buy(Item item, int count = 1)
        {
            gold -= item.Price * count;
            bought += item.Name;
            Items.Remove(item);
        }

        string Money(int gold) => $"{gold}g";
    }

    const string Page =
        "<p id=gold>{{title}} {{money(gold)}} {{maxHealth}} {{mood}} {{limit}}|</p>"
        + "<p id=target>{{target ? 'near' : 'far'}} {{target.name}} {{target.level}}</p>"
        + "<ul id=items><li data-for='item in items'>{{item.name}} {{item.price}};"
        + "<button data-on-activated='buy(item)'></button></li></ul><p id=empty>{{!items}}</p>"
        + "<p id=tags><b data-for='t in tags'>{{t}},</b></p>";

    static void Frame(Document doc, Model model)
    {
        model.TakeEvents();
        model.Flush();
        doc.Update(400, 300, 1);
    }

    static string Shown(Document doc, string id) => doc.TextContent(doc.Element(id));

    static void Check(bool right, string what)
    {
        if (!right)
        {
            throw new Exception(what);
        }
    }

    static void Is(string shown, string wanted) => Check(shown == wanted, $"\"{shown}\", not \"{wanted}\"");

    static void Press(Document doc, string key)
    {
        doc.Key(key, key, true);
        doc.Key(key, key, false);
    }

    public static void IsItsPage()
    {
        using var doc = Document.FromHtml(Page);
        var shop = new Shop();
        using var model = Model.Of(doc, shop);
        Frame(doc, model);
        Is(Shown(doc, "gold"), "Shop 40g 0.1 Calm |");
        Is(Shown(doc, "items"), "Lamp 12;Seil für 世界 3;");
        Is(Shown(doc, "target"), "far  ");
        Is(Shown(doc, "empty"), "false");
        Is(Shown(doc, "tags"), "new,hot,");

        shop.Lose(10);
        shop.max_health = 2.5f;
        shop.Mood = Mood.Cross;
        shop.Limit = 7;
        shop.Target = new Enemy();
        shop.Items[1].Price = 5;
        shop.tags = new[] { "new" };
        Frame(doc, model);
        Is(Shown(doc, "gold"), "Shop 30g 2.5 Cross 7|");
        Is(Shown(doc, "items"), "Lamp 12;Seil für 世界 5;");
        Is(Shown(doc, "target"), "near Bo 3");
        Is(Shown(doc, "tags"), "new,");

        // The object itself, whichever row it's in.
        Press(doc, "Tab");
        Press(doc, "Tab");
        Press(doc, "Enter");
        Frame(doc, model);
        Is(shop.bought, "Seil für 世界");
        Is(Shown(doc, "gold"), "Shop 25g 2.5 Cross 7|");
        Is(Shown(doc, "items"), "Lamp 12;");
        shop.Items.Clear();
        shop.Target = null;
        Frame(doc, model);
        Is(Shown(doc, "items"), "");
        Is(Shown(doc, "empty"), "true");
        Is(Shown(doc, "target"), "far  ");
    }

    sealed class Form
    {
        string name = "Ada";
        public string Name
        {
            get => name;
            set => name = value.Replace("?", "");
        }
        public float Price = 2;
        public bool On { get; set; }
    }

    public static void Typed()
    {
        using var doc = Document.FromHtml(
            "<input id=name data-value=name><input id=price data-value=price><input id=on type=checkbox data-checked=on>");
        var form = new Form();
        using var model = Model.Of(doc, form);
        doc.SetEventLog(true);
        Frame(doc, model);
        void Type(string text)
        {
            foreach (char c in text)
            {
                doc.Text(c.ToString());
                Frame(doc, model);
            }
        }
        Press(doc, "Tab");
        Press(doc, "End");
        Type("!?!");
        Is(form.Name, "Ada!!");
        Is(doc.Value(doc.Element("name")), "Ada!!");

        // A number stays as it's typed, half of one too, and the object has what it is so far.
        Press(doc, "Tab");
        Press(doc, "End");
        Press(doc, "Backspace");
        Frame(doc, model);
        Is(doc.Value(doc.Element("price")), "");
        Check(form.Price == 2, $"{form.Price}");
        Type("1.50");
        Is(doc.Value(doc.Element("price")), "1.50");
        Check(form.Price == 1.5f, $"{form.Price}");
        form.Price = 9;
        Frame(doc, model);
        Is(doc.Value(doc.Element("price")), "9");

        Press(doc, "Tab");
        Press(doc, " ");
        Frame(doc, model);
        Check(form.On, "the box isn't on");
    }

    sealed class Wrong
    {
        public int Gold = 1;
        public int Left => throw new InvalidOperationException("no level is loaded");
        public List<(string Name, int Price)> Pairs = new List<(string, int)> { ("Lamp", 12) };
        public List<Item> Items = new List<Item> { new Item() };
        public string Fixed => "";
        void Buy(int i) { }
    }

    public static void Says()
    {
        const string page = "<p id=gold>{{gold}} {{glod}} {{lives}}</p>\n<p>{{cost(gold)}}</p>"
            + "<button data-on-activated='buy(1, 2)'></button><i data-for='p in pairs'>{{p.name}}</i>"
            + "<i data-for='i in items'>{{i.prise}}</i><input data-value=fixed>{{left}}";
        using var doc = Document.FromHtml(page);
        string[] wanted =
        {
            "`glod`: Wrong has no Glod. Did you mean Gold?",
            "`lives`: Wrong has no Lives. It would be: public int Lives;",
            "`cost()`: Wrong has no method Cost. It would be: string Cost(int a) { }",
            "`buy()`: it's given 2 values here, and Wrong.Buy(int i) takes 1",
            "`.name`: C# forgets the names in a tuple",
            "`.prise`: Item has no Prise. Did you mean Price?",
            "`fixed`: Wrong.Fixed can't be set",
            "`left`: reading Wrong.Left failed: InvalidOperationException: no level is loaded",
        };
        string thrown = "";
        try
        {
            Model.Of(doc, new Wrong()).Dispose();
        }
        catch (ArgumentException e)
        {
            thrown = e.Message;
        }
        foreach (string w in wanted)
        {
            Check(thrown.Contains(w), $"{w}\nisn't in\n{thrown}");
        }

        // With somewhere to say it, the rest works, and each is said once.
        using var again = Document.FromHtml(page);
        var said = new List<string>();
        using var model = Model.Of(again, new Wrong(), said.Add);
        Frame(again, model);
        Frame(again, model);
        Check(said.Count == wanted.Length, string.Join("\n", said));
        Is(Shown(again, "gold").Trim(), "1");
    }

    sealed class Counted
    {
        public int Asked;
        public int Gold = 1;
        public List<Item> Items = new List<Item>();

        string Money(int gold)
        {
            Asked++;
            return $"{gold}";
        }
    }

    public static void Quiet()
    {
        using var doc = Document.FromHtml("<p>{{money(gold)}}</p><i data-for='i in items'>{{i.name}} {{i.price}}</i>");
        var game = new Counted();
        for (int i = 0; i < 100; i++)
        {
            game.Items.Add(new Item { Name = "Lamp", Price = i });
        }
        using var model = Model.Of(doc, game);
        Frame(doc, model);
        for (int i = 0; i < 10; i++)
        {
            Frame(doc, model);
        }
        Check(game.Asked == 1, $"asked {game.Asked} times");
        long before = GC.GetAllocatedBytesForCurrentThread();
        for (int i = 0; i < 100; i++)
        {
            model.Flush();
        }
        long bytes = (GC.GetAllocatedBytesForCurrentThread() - before) / 100;
        Console.WriteLine($"  {bytes} bytes of garbage a frame for 101 numbers and 100 strings");
    }
}
