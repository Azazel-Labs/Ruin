// A page whose values and handlers are an ordinary object's, by name (ByName.cs).

using System;
using System.Collections.Generic;
using System.Collections.Immutable;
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
        + "<ul id=items>{{for item in items}}<li>{{item.name}} {{item.price}};"
        + "<button on:activated='{{buy(item)}}'></button></li>{{/for}}</ul><p id=empty>{{!items}}</p>"
        + "<p id=tags>{{for t in tags}}<b>{{t}},</b>{{/for}}</p>";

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
        doc.Key(key, key, RuinPress.Down);
        doc.Key(key, key, RuinPress.Up);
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

    /// <summary>Lists and dictionaries, and methods that take what's in them.</summary>
    sealed class Bag
    {
        public List<Item> Items = new List<Item>
        {
            new Item { Name = "Lamp", Price = 12 },
            new Item { Name = "Rope", Price = 3 },
            new Item { Name = "Map", Price = 40 },
        };
        public int[] Numbers = { 70, 80, 90 };
        public string[] Words = { "a", "b", "c" };
        public Dictionary<string, int> Prices = new Dictionary<string, int> { ["Oil"] = 4, ["Ink"] = 9, ["Nut"] = 1 };
        public Dictionary<int, Item> Stock = new Dictionary<int, Item>
        {
            [30] = new Item { Name = "Axe", Price = 7 },
            [4] = new Item { Name = "Saw", Price = 8 },
            [12] = new Item { Name = "Jug", Price = 2 },
        };
        public Item Held = new Item { Name = "Bow" };
        public Item Missing = null;
        /// <summary>New objects each time.</summary>
        public IEnumerable<Item> Made
        {
            get
            {
                foreach (var i in Items)
                {
                    yield return new Item { Name = i.Name, Price = i.Price };
                }
            }
        }
        public string Got = "";

        void Number(int n) => Got = $"number {n}";
        void Word(string w) => Got = $"word {w}";
        void Look(Item item) => Got = $"looked at {item?.Name ?? "none"}";
        void Entry(KeyValuePair<string, int> e) => Got = $"{e.Key} is {e.Value}";
        void Drop(int row) => Got = $"dropped {row}";
        string IdOf(Item item) => item.Name;
    }

    /// <summary>
    /// What pressing the second row of a list calls, with <paramref name="change"/> made after it was drawn, and
    /// <paramref name="first"/> before.
    /// </summary>
    static string Pressed(string list, string call, Action<Bag> change = null, Action<Bag> first = null, string key = null)
    {
        string by = key == null ? "" : $" key {key}", row = list.StartsWith("item") ? "{{item.name}} {{item.price}}" : "";
        using var doc = Document.FromHtml($"{{{{for {list}{by}}}}}<i>{row}<button on:activated='{{{{{call}}}}}'>Press</button></i>{{{{/for}}}}");
        var bag = new Bag();
        first?.Invoke(bag);
        var said = new List<string>();
        using var model = Model.Of(doc, bag, said.Add);
        Frame(doc, model);
        change?.Invoke(bag);
        Press(doc, "Tab");
        Press(doc, "Tab");
        Press(doc, "Enter");
        model.TakeEvents();
        return bag.Got + string.Join("\n", said);
    }

    /// <summary><c>item</c> is always the item, in its own type, whatever the list is of.</summary>
    public static void ItemsAreThemselves()
    {
        Is(Pressed("n in numbers", "number(n)"), "number 80");
        Is(Pressed("n, row in numbers", "number(row)"), "number 1");
        Is(Pressed("w in words", "word(w)"), "word b");
        Is(Pressed("item in items", "look(item)"), "looked at Rope");
        Is(Pressed("item in items", "look(held)"), "looked at Bow");
        Is(Pressed("item in items", "look(missing)"), "looked at none");
        Is(Pressed("e in stock", "look(e.value)", null, bag => bag.Stock[4] = null), "looked at none");
        Is(Pressed("e in prices", "word(e.key)"), "word Ink");
        Is(Pressed("e in prices", "number(e.value)"), "number 9");
        Is(Pressed("e in prices", "entry(e)"), "Ink is 9");
        Is(Pressed("e in stock", "number(e.key)"), "number 4");
        Is(Pressed("e in stock", "look(e.value)"), "looked at Saw");
        Is(Pressed("e in stock", "number(e.value.price)"), "number 8");
        Is(Pressed("item in items", "number(item)"), "`number()`: was given Item, and Bag.Number(int n) takes a int. "
            + "For its row, name it, {{for item, row in items}}, and give it row");
    }

    /// <summary><c>items[1]</c> is the second item, and <c>items.length</c> how many there are.</summary>
    public static void OnePlaceInAList()
    {
        using var doc = Document.FromHtml("<button on:activated='{{look(items[1])}}'>Look</button><input id=i value='{{items[1].price}}'>"
            + "<p id=p>{{items.length}} {{items[1].name}} {{items[1].price}} {{items[3].name ?? 'none'}} {{words[0]}} {{words.length}}</p>");
        var bag = new Bag();
        var said = new List<string>();
        using var model = Model.Of(doc, bag, said.Add);
        Frame(doc, model);
        Is(Shown(doc, "p"), "3 Rope 3 none a 3");
        Press(doc, "Tab");
        Press(doc, "Enter");
        model.TakeEvents();
        Is(bag.Got, "looked at Rope");
        doc.Element("i").Focus();
        doc.Key("a", "KeyA", RuinPress.Down, RuinNative.RUIN_MOD_CTRL);
        doc.Text("5");
        Frame(doc, model);
        bag.Items.Add(new Item { Name = "Axe", Price = 7 });
        Frame(doc, model);
        Is(Shown(doc, "p"), "4 Rope 5 Axe a 3");
        Check(bag.Items[1].Price == 5, "what's typed wasn't set");
        bag.Items.RemoveRange(1, 3);
        Frame(doc, model);
        Is(Shown(doc, "p"), "1   none a 3");
        Check(said.Count == 0, string.Join("\n", said));
    }

    sealed class Ledger
    {
        public Dictionary<string, int> Prices = new Dictionary<string, int> { ["Oil"] = 4, ["Ink"] = 9 };
        public Dictionary<int, string> Names = new Dictionary<int, string> { [7] = "a" };
        public Dictionary<string, int> Rope = new Dictionary<string, int> { ["length"] = 12 };
        public ImmutableDictionary<int, string> Fixed = ImmutableDictionary<int, string>.Empty.Add(7, "a");
        public ImmutableDictionary<string, int> Few = ImmutableDictionary<string, int>.Empty.Add("Oil", 4);
        public object Words = new List<string> { "a", "b", "c" };
        public int Got;
        public void Take(int n) => Got = n;
    }

    /// <summary><c>prices.length</c> is how many a dictionary has, wherever the page asks.</summary>
    public static void HowManyADictionaryHas()
    {
        const string loop = "{{for e in prices}}<i>{{e.key}} {{e.value}};</i>{{/for}}";
        foreach (var (html, first, then) in new[]
        {
            ("{{prices.length}}: " + loop, "2: Oil 4;Ink 9;", "3: Oil 4;Ink 9;Nut 1;"),
            (loop + " {{prices.length}}", "Oil 4;Ink 9; 2", "Oil 4;Ink 9;Nut 1; 3"),
            ("{{prices.length}}", "2", "3"),
            ("{{prices.length}} {{prices.Ink}}", "2 9", "3 9"),
            ("{{prices.Ink}} {{prices.length}}", "9 2", "9 3"),
            ("{{names.length}} {{rope.length}}", "1 12", "1 12"),
            // An entry called "length" is only the dictionary's own where the page doesn't go through it.
            ("{{rope.length}} {{for e in rope}}{{e.value}}{{/for}}", "1 12", "1 12"),
            // These throw for a key that they can't have, or haven't.
            ("{{fixed.length}}", "1", "1"),
            ("{{fixed.length}} {{for e in fixed}}{{e.value}}{{/for}}", "1 a", "1 a"),
            ("{{few.length}} {{few.Oil}}{{few.Ink}}{{fixed.Oil}}", "1 4", "1 4"),
            ("{{words.length}}: {{for w in words}}{{w}}{{/for}}", "3: abc", "3: abc"),
        })
        {
            using var doc = Document.FromHtml($"<p id=p>{html}</p>");
            var game = new Ledger();
            var said = new List<string>();
            using var model = Model.Of(doc, game, said.Add);
            Frame(doc, model);
            Is(Shown(doc, "p"), first);
            game.Prices["Nut"] = 1;
            Frame(doc, model);
            Is(Shown(doc, "p"), then);
            Check(said.Count == 0, string.Join("\n", said));
        }

        using var typed = Document.FromHtml("<input id=i value='{{prices.length}}'><button id=b on:activated='{{take(prices.length)}}'>Take</button>");
        var own = new Ledger();
        var wrong = new List<string>();
        using var of = Model.Of(typed, own, wrong.Add);
        Frame(typed, of);
        typed.Element("b").Focus();
        Press(typed, "Enter");
        of.TakeEvents();
        Is($"{own.Got}", "2");
        typed.Element("i").Focus();
        typed.Text("5");
        Frame(typed, of);
        Check(own.Prices.Count == 2, "a count was set as an entry");
        Check(wrong.Count == 1 && wrong[0].Contains("how many a dictionary has can't be set"), string.Join("\n", wrong));

        foreach (var (html, says) in new[]
        {
            ("<input id=i value='{{few.Oil}}'>", "the dictionary is read-only"),
            ("{{for e in few}}<input id=i value='{{e.value}}'>{{/for}}", "the dictionary is read-only"),
            ("<input id=i value='{{names.Ink}}'>", "the dictionary's keys aren't text"),
        })
        {
            using var page = Document.FromHtml(html);
            var problems = new List<string>();
            using var bound = Model.Of(page, new Ledger(), problems.Add);
            Frame(page, bound);
            page.Element("i").Focus();
            page.Text("5");
            Frame(page, bound);
            Check(problems.Count == 1 && problems[0].Contains(says), $"{html}: {string.Join("\n", problems)}");
        }
    }

    sealed class Mixed
    {
        public List<Item> Items = new List<Item>();
        public List<int> Numbers = new List<int> { 1, 2 };
        public List<object> Things = new List<object> { new Item { Name = "Lamp" }, "text", new Item { Name = "Rope" } };
        public int Gold = 5;

        string Label(Item item) => "a " + item.Name;
    }

    /// <summary>A method gets the item itself too when the list had none at first, or had none for a while.</summary>
    public static void ListsStartEmpty()
    {
        using var doc = Document.FromHtml("<p id=p>{{for item in items}}<i>{{label(item)}} </i>{{/for}}</p>");
        var bag = new Mixed();
        var said = new List<string>();
        using var model = Model.Of(doc, bag, said.Add);
        Frame(doc, model);
        for (int i = 0; i < 2; i++)
        {
            bag.Items.Add(new Item { Name = "Lamp" });
            Frame(doc, model);
            Is(Shown(doc, "p").Trim(), "a Lamp");
            bag.Items.Add(new Item { Name = "Rope" });
            Frame(doc, model);
            Is(Shown(doc, "p").Trim(), "a Lamp a Rope");
            bag.Items.Clear();
            Frame(doc, model);
            Is(Shown(doc, "p").Trim(), "");
        }
        Check(said.Count == 0, string.Join("\n", said));
    }

    /// <summary>A field of a number or a text in a list is a problem that's said, and the rest is shown.</summary>
    public static void PlainValuesHaveNoFields()
    {
        using var doc = Document.FromHtml("<p id=g>{{gold}}</p>{{for n in numbers}}<i>{{n.price}}</i>{{/for}}"
            + "<p id=t>{{for t in things}}<i>{{t.name}},</i>{{/for}}</p>");
        var said = new List<string>();
        using var model = Model.Of(doc, new Mixed(), said.Add);
        Frame(doc, model);
        Frame(doc, model);
        Is(Shown(doc, "g"), "5");
        Is(Shown(doc, "t"), "Lamp,,Rope,");
        Check(said.Count == 2, string.Join("\n", said));
        Check(said[0].Contains("`.price`: an item of numbers is int, which has no fields"), said[0]);
        Check(said[1].Contains("`.name`: an item of things is string, which has no fields"), said[1]);
    }

    /// <summary>What's pressed is what was drawn, though the game has changed its list since.</summary>
    public static void RowsAreThoseDrawn()
    {
        string bell = "Bell";
        foreach (string list in new[] { "items", "made" })
        {
            string Drop(Action<Bag> change) => Pressed($"item, row in {list}", "drop(row)", change);
            Is(Drop(null), "dropped 1");
            Is(Drop(b => b.Items.RemoveAt(0)), "dropped 0");
            Is(Drop(b => b.Items.Insert(0, new Item { Name = bell })), "dropped 2");
            Is(Drop(b => b.Items.RemoveAt(1)), "");
            Is(Drop(b => b.Items.RemoveRange(1, 2)), "");
            Is(Drop(b => b.Items[1] = new Item { Name = bell }), "");
            Is(Drop(b => b.Items[1].Price = 2), "dropped 1");
            // Another object among those that were drawn is another item, and in a list that's made anew it may be the same one.
            Is(Drop(b => b.Items[1] = new Item { Name = "Rope", Price = 2 }), list == "items" ? "" : "dropped 1");
            Is(Pressed($"item in {list}", "look(item)", b => b.Items.RemoveAt(1)), "");
        }
        Is(Pressed("w, row in words", "drop(row)", b => b.Words = new[] { "c", "b" }), "dropped 1");
        Is(Pressed("w, row in words", "drop(row)", b => b.Words = new[] { "b", "c" }), "dropped 0");
        Is(Pressed("w, row in words", "drop(row)", b => b.Words = new[] { "a", "c" }), "");
    }

    /// <summary>In a list with a <c>data-key</c>, the key alone says which item was pressed.</summary>
    public static void AKeySaysWhichWasPressed()
    {
        foreach (string list in new[] { "items", "made" })
        {
            string Drop(Action<Bag> change) => Pressed($"item, row in {list}", "drop(row)", change, null, "item.name");
            string Look(Action<Bag> change) => Pressed($"item in {list}", "look(item)", change, null, "item.name");
            // The same item, with nothing else as it was, in another place.
            Action<Bag> moved = b => b.Items = new List<Item> { new Item { Name = "Bell" }, new Item { Name = "Saw" }, new Item { Name = "Rope", Price = 99 } };
            Is(Drop(moved), "dropped 2");
            Is(Look(moved), "looked at Rope");
            // Another in its row, as like it as can be, and also in a list of one.
            Action<Bag> replaced = b => b.Items[1] = new Item { Name = "Rope 2", Price = b.Items[1].Price };
            Is(Drop(replaced), "");
            Is(Look(replaced), "");
            Is(Drop(b => b.Items = new List<Item> { new Item { Name = "Rope 2", Price = b.Items[1].Price } }), "");
            // An object that's used again for another.
            Is(Drop(b => b.Items[1].Name = "Rope 2"), "");
        }
        Item other = new Item { Name = "Rope", Price = 1 };
        var bag = Pressed("item in items", "look(item)", b => b.Items[1] = other, null, "item.name");
        Is(bag, "looked at Rope");
        Is(Pressed("w, row in words", "drop(row)", b => b.Words = new[] { "c", "b" }, null, "w"), "dropped 1");
        Is(Pressed("w, row in words", "drop(row)", b => b.Words = new[] { "a", "c" }, null, "w"), "");
        // One that a method makes of the whole object goes by the object, or by one that shows the same.
        foreach (string list in new[] { "items", "made" })
        {
            string Drop(Action<Bag> change) => Pressed($"item, row in {list}", "drop(row)", change, null, "id_of(item)");
            Is(Drop(b => b.Items.RemoveAt(0)), "dropped 0");
            Is(Drop(b => b.Items[1].Price = 99), list == "items" ? "dropped 1" : "");
            Is(Drop(b => b.Items[1] = new Item { Name = "Rope 2", Price = b.Items[1].Price }), "");
            Is(Drop(b => b.Items = new List<Item> { new Item(), new Item { Name = "Rope 2", Price = b.Items[1].Price } }), "");
            Is(Drop(b => b.Items = new List<Item> { new Item { Name = "Rope", Price = b.Items[1].Price } }), "dropped 0");
        }
        // A plain value of the item that was drawn is the same, whatever the method says of the list as it is now.
        foreach (string list in new[] { "items", "made" })
        {
            string Word(Action<Bag> change) => Pressed($"item in {list}", "word(item.name)", change, null, "id_of(item)");
            Is(Word(b => { }), "word Rope");
            Is(Word(b => b.Items.RemoveAt(0)), "word Rope");
            Is(Word(b => b.Items.Reverse()), "word Rope");
            Is(Word(b => b.Items.Insert(0, new Item { Name = "Bell" })), "word Rope");
            Is(Word(b => b.Items[1] = new Item { Name = "Cord", Price = 1 }), "word Rope");
        }
        // Without one, an object is itself, whatever changed in it.
        Is(Pressed("item in items", "look(item)", b => (b.Items[1].Name, b.Items[1].Price) = ("Saw", 99)), "looked at Saw");
    }

    public static void DictionariesAreLists()
    {
        using var doc = Document.FromHtml("<p id=all>{{prices}}: {{for e, i in prices}}<i>{{i}} {{e.key}} {{e.value}};</i>{{/for}}</p>"
            + "<p id=stock>{{for e in stock}}<i>{{e.key}} {{e.value.name}} {{e.value.price}};</i>{{/for}}</p>");
        var bag = new Bag();
        using var model = Model.Of(doc, bag);
        Frame(doc, model);
        Is(Shown(doc, "all"), "3: 0 Oil 4;1 Ink 9;2 Nut 1;");
        Is(Shown(doc, "stock"), "30 Axe 7;4 Saw 8;12 Jug 2;");
        bag.Prices.Remove("Ink");
        bag.Prices["Oil"] = 5;
        bag.Stock[4].Price = 6;
        Frame(doc, model);
        Is(Shown(doc, "all"), "2: 0 Oil 5;1 Nut 1;");
        Is(Shown(doc, "stock"), "30 Axe 7;4 Saw 6;12 Jug 2;");

        using var wrong = Document.FromHtml("{{for e in stock}}<i>{{e.value.prise}} {{e.valeu.price}}</i>{{/for}}");
        var said = new List<string>();
        using var of = Model.Of(wrong, bag, said.Add);
        Is(string.Join("\n", said.ConvertAll(s => s.Substring(s.IndexOf('`')))), "`.value.prise`: Item has no Prise. Did you mean Price?\n"
            + "`.valeu.price`: KeyValuePair`2 has no Valeu. Did you mean Value?");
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
            "<input id=name value='{{name}}'><input id=price value='{{price}}'><input id=on type=checkbox checked='{{on}}'>");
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

    struct Spot
    {
        public int X;
        public string Name { get; set; }
    }

    sealed class Holder
    {
        public Spot Spot;
        public Spot Fixed { get; } = new Spot { X = 1 };
    }

    sealed class Lists
    {
        public List<Item> Items = new List<Item> { new Item { Name = "Lamp", Price = 12 }, new Item { Name = "Map", Price = 4 }, new Item { Name = "Rope", Price = 5 } };
        public Spot[] Spots = { new Spot { X = 1, Name = "a" }, new Spot { X = 2, Name = "b" } };
        public IEnumerable<Spot> Copies => new List<Spot>(Spots);
        public List<string> Notes = new List<string> { "Shut" };
        public Dictionary<string, int> Prices = new Dictionary<string, int> { ["Ink"] = 3, ["Oil"] = 5 };
        public Dictionary<string, Spot> Places = new Dictionary<string, Spot> { ["den"] = new Spot { X = 7 } };
        public List<Dictionary<string, object>> Bags = new List<Dictionary<string, object>> { new Dictionary<string, object> { ["count"] = 1 } };
        public Item Best = new Item { Name = "Crown", Price = 90 };
        public Spot Home { get; set; } = new Spot { X = 8 };
        public List<Holder> Holders = new List<Holder> { new Holder { Spot = new Spot { X = 2 } } };
    }

    /// <summary>What's typed in a list goes to the item that it's typed in, wherever the game has that by then.</summary>
    public static void TypedInLists()
    {
        using var doc = Document.FromHtml(
            "{{for item in items key item.name}}<input id='{{item.name}}' value='{{item.price}}'>{{/for}}"
            + "{{for item, i in items key item.name}}<input id=\"{{'name-' + i}}\" value='{{item.name}}'>{{/for}}"
            + "{{for s, i in spots}}<input id=\"{{'spot-' + i}}\" value='{{s.x}}'>{{/for}}"
            + "{{for s, i in copies}}<input id=\"{{'copy-' + i}}\" value='{{s.x}}'>{{/for}}"
            + "{{for n in notes}}<input id=note value='{{n}}'>{{/for}}"
            + "{{for e in prices}}<input id='{{e.key}}' value='{{e.value}}'><input id=\"{{'key-' + e.key}}\" value='{{e.key}}'>{{/for}}"
            + "{{for e in places}}<input id='{{e.key}}' value='{{e.value.x}}'>{{/for}}"
            + "{{for b in bags}}<input id=bag value='{{b.count}}'>{{/for}}"
            + "{{for h in holders}}<input id=held value='{{h.spot.x}}'><input id=fixed value='{{h.fixed.x}}'>{{/for}}"
            + "<input id=best value='{{best.price}}'><input id=home value='{{home.x}}'>"
            + "<p id=all>{{for item in items}}{{item.name}} {{item.price}};{{/for}}</p>");
        var game = new Lists();
        var said = new List<string>();
        using var model = Model.Of(doc, game, said.Add);
        doc.SetEventLog(true);
        Frame(doc, model);
        void Type(string id, string text, Action meanwhile = null)
        {
            doc.Element(id).Focus();
            doc.Key("a", "KeyA", RuinPress.Down, RuinNative.RUIN_MOD_CTRL);
            doc.Text(text);
            meanwhile?.Invoke();
            Frame(doc, model);
        }
        string Items() => string.Concat(game.Items.ConvertAll(i => $"{i.Name} {i.Price};"));

        Type("Map", "44");
        Is(Items(), "Lamp 12;Map 44;Rope 5;");
        Is(Shown(doc, "all"), "Lamp 12;Map 44;Rope 5;");
        Type("Lamp", "13", () => game.Items.Reverse());
        Is(Items(), "Rope 5;Map 44;Lamp 13;");
        Type("Rope", "99", () => game.Items.RemoveAt(0));
        Is(Items(), "Map 44;Lamp 13;");
        Is(Shown(doc, "all"), "Map 44;Lamp 13;");
        Type("name-1", "Lantern");
        Type("Lantern", "14");
        Is(Items(), "Map 44;Lantern 14;");

        Type("spot-1", "20");
        Is($"{game.Spots[0].X} {game.Spots[1].X} {game.Spots[1].Name}", "1 20 b");
        Type("note", "Open");
        Is(game.Notes[0], "Open");
        Type("Oil", "6");
        Is($"{game.Prices["Ink"]} {game.Prices["Oil"]}", "3 6");
        Type("den", "70");
        Is($"{game.Places["den"].X}", "70");
        Type("bag", "2");
        Is($"{game.Bags[0]["count"]} {game.Bags[0]["count"].GetType().Name}", "2 Int32");
        Type("held", "3");
        Is($"{game.Holders[0].Spot.X}", "3");
        Type("best", "91");
        Is($"{game.Best.Price}", "91");
        Type("home", "9");
        Is($"{game.Home.X}", "9");
        // Half of a number is the field's alone.
        Type("home", "-");
        Is($"{game.Home.X} {doc.Value(doc.Element("home"))}", "9 -");
        Is(string.Join("; ", said), "");

        Type("key-Oil", "Tar");
        Type("fixed", "2");
        Type("copy-0", "2");
        string all = string.Join("; ", said);
        Check(all.Contains("`prices.key`: a dictionary's key can't be set"), all);
        Check(all.Contains("`holders.fixed.x`: Holder.Fixed can't be set"), all);
        Check(all.Contains("`copies.x`: Spot is a struct, and this is a copy of it"), all);
        Check(said.Count == 3, all);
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
            + "<button on:activated='{{buy(1, 2)}}'></button>{{for p in pairs}}<i>{{p.name}}</i>{{/for}}"
            + "{{for i in items}}<i>{{i.prise}}</i>{{/for}}<input value='{{fixed}}'>{{left}}";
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

        static string Money(int gold)
        {
            Money_++;
            return $"{gold}";
        }

        public static int Money_;

        bool CanBuy(int price)
        {
            Asked++;
            return price <= Gold;
        }
    }

    /// <summary>A method that reads the object is asked again each frame, so a button follows what the page never names.</summary>
    public static void MethodsFollowTheObject()
    {
        using var doc = Document.FromHtml(
            "<p id=one>{{canBuy(5)}}</p><p id=all>{{for i in items}}<i>{{i.name}} {{canBuy(i.price)}};</i>{{/for}}</p>");
        var game = new Counted { Items = { new Item { Name = "Lamp", Price = 12 }, new Item { Name = "Rope", Price = 3 } } };
        using var model = Model.Of(doc, game);
        Frame(doc, model);
        Is(Shown(doc, "one") + " " + Shown(doc, "all"), "false Lamp false;Rope false;");
        game.Gold = 5;
        Frame(doc, model);
        Is(Shown(doc, "one") + " " + Shown(doc, "all"), "true Lamp false;Rope true;");
        game.Asked = 0;
        Frame(doc, model);
        Check(game.Asked == 3, $"asked {game.Asked} times");
    }

    sealed class Till
    {
        public int Gold = 5;
        public List<Item> Items = new List<Item> { new Item { Name = "Lamp", Price = 12 } };
        public string Did = "";

        string Money(int n, string after = "g") => $"{n}{after}";
        static string Cost(int n) => $"{n}";
        static string Cost(int n, int count) => $"{n}x{count}";
        void Buy(Item item, int count = 1) => Did += $"{item.Name}{count};";
        void Drop(int row) => Did += $"row {row};";
        void Drop(Item item, int row) => Did += $"{item.Name} {row};";
    }

    /// <summary>A page may call a method with its optional arguments in one place and without them in another, and each of two
    /// methods with one name.</summary>
    public static void EachCallHasItsOwnArguments()
    {
        foreach (string calls in new[]
        {
            "{{money(gold)}} {{money(gold, '!')}} {{cost(gold)}} {{cost(gold, 2)}}",
            "{{cost(gold, 2)}} {{cost(gold)}} {{money(gold, '!')}} {{money(gold)}}",
        })
        {
            using var doc = Document.FromHtml($"<p id=all>{calls}</p>{{{{for item, row in items}}}}<i>"
                + "<button on:activated='{{buy(item)}}'></button><button on:activated='{{buy(item, 2)}}'></button>"
                + "<button on:activated='{{drop(row)}}'></button><button on:activated='{{drop(item, row)}}'></button></i>{{/for}}");
            var till = new Till();
            using var model = Model.Of(doc, till);
            Frame(doc, model);
            Is(Shown(doc, "all"), calls.StartsWith("{{money") ? "5g 5! 5 5x2" : "5x2 5 5! 5g");
            for (int i = 0; i < 4; i++)
            {
                Press(doc, "Tab");
                Press(doc, "Enter");
            }
            Frame(doc, model);
            Is(till.Did, "Lamp1;Lamp2;row 0;Lamp 0;");
        }

        // One that's wrong is said, and the others go on.
        using var mixed = Document.FromHtml("<p id=all>{{cost(gold)}} {{cost(gold, 2, 3)}} {{money(gold)}} {{money()}}</p>");
        var said = new List<string>();
        using var bound = Model.Of(mixed, new Till(), said.Add);
        Frame(mixed, bound);
        Is(Shown(mixed, "all"), "5  5g ");
        Check(said.Count == 2, string.Join("\n", said));

        // The same by hand.
        using var page = Document.FromHtml("<p id=all>{{sum(1)}} {{sum(1, 2)}}</p>"
            + "<button on:activated='{{add(1)}}'></button><button on:activated='{{add(1, 2)}}'></button>");
        using var hand = new Model(page);
        string added = "";
        hand.Function("sum", 1, a => "one");
        hand.Function("sum", 2, a => "two");
        hand.Handler("add", 1, a => added += "one;");
        hand.Handler("add", 2, a => added += "two;");
        hand.Bind();
        Frame(page, hand);
        Is(Shown(page, "all"), "one two");
        Press(page, "Tab");
        Press(page, "Enter");
        Press(page, "Tab");
        Press(page, "Enter");
        Frame(page, hand);
        Is(added, "one;two;");
    }

    public static void Quiet()
    {
        using var doc = Document.FromHtml("<p>{{money(gold)}}</p>{{for i in items}}<i>{{i.name}} {{i.price}}</i>{{/for}}");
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
        Check(Counted.Money_ == 1, $"asked {Counted.Money_} times, and a static method goes by its arguments alone");
        long before = GC.GetAllocatedBytesForCurrentThread();
        for (int i = 0; i < 100; i++)
        {
            model.Flush();
        }
        long bytes = (GC.GetAllocatedBytesForCurrentThread() - before) / 100;
        Console.WriteLine($"  {bytes} bytes of garbage a frame for 101 numbers and 100 strings");

        // A method is asked for each row each frame, and only .NET's own way of calling it makes garbage: what it returns.
        using var asks = Document.FromHtml("{{for i in items}}<i>{{can_buy(i.price)}}</i>{{/for}}");
        using var asking = Model.Of(asks, game);
        for (int i = 0; i < 10; i++)
        {
            Frame(asks, asking);
        }
        before = GC.GetAllocatedBytesForCurrentThread();
        for (int i = 0; i < 100; i++)
        {
            asking.Flush();
        }
        bytes = (GC.GetAllocatedBytesForCurrentThread() - before) / 100;
        Console.WriteLine($"  {bytes} bytes of garbage a frame for 100 numbers and a method asked about each");
        Check(bytes < 100 * 72, $"{bytes} bytes of garbage a frame for 100 rows");
    }
}
