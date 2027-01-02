// A page that follows a view model (Follow.cs): what changes in either shows in the other.

using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Runtime.CompilerServices;
using System.Threading.Tasks;
using System.Windows.Input;
using Ruin;

static class FollowTests
{
    class Notifies : INotifyPropertyChanged
    {
        public event PropertyChangedEventHandler PropertyChanged;

        public bool Heard => PropertyChanged != null;

        protected void Set<T>(ref T field, T value, [CallerMemberName] string name = null)
        {
            field = value;
            Say(name);
        }

        public void Say(string name) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(name));
    }

    sealed class Command : ICommand
    {
        public Action Run;
        public bool Can = true;

        public event EventHandler CanExecuteChanged { add { } remove { } }

        public bool CanExecute(object parameter) => Can;

        public void Execute(object parameter) => Run();
    }

    sealed class Command<T> : ICommand
    {
        public Action<T> Run;

        public event EventHandler CanExecuteChanged { add { } remove { } }

        public bool CanExecute(object parameter) => true;

        public void Execute(object parameter) => Run((T)parameter);
    }

    enum Mood
    {
        Calm,
        Cross,
    }

    sealed class Item : Notifies
    {
        int price;

        public string Name { get; set; }

        public int Price
        {
            get => price;
            set => Set(ref price, value);
        }
    }

    sealed class Hero : Notifies
    {
        int level;

        public string Name { get; set; }

        public int Level
        {
            get => level;
            set => Set(ref level, value);
        }
    }

    sealed class Shop : Notifies
    {
        string name = "Ada";
        int gold = 40;
        int? limit;
        Mood mood;
        Hero hero = new Hero { Name = "Bo", Level = 3 };
        ObservableCollection<Item> stock = new ObservableCollection<Item>
        {
            new Item { Name = "Lamp", Price = 12 },
            new Item { Name = "Seil für 世界", Price = 3 },
        };

        public string Name
        {
            get => name;
            set => Set(ref name, value.Replace("?", ""));
        }

        public int Gold
        {
            get => gold;
            set => Set(ref gold, value);
        }

        public int? Limit
        {
            get => limit;
            set => Set(ref limit, value);
        }

        public Mood Mood
        {
            get => mood;
            set => Set(ref mood, value);
        }

        public Hero Hero
        {
            get => hero;
            set => Set(ref hero, value);
        }

        public ObservableCollection<Item> Stock
        {
            get => stock;
            set => Set(ref stock, value);
        }

        public IReadOnlyList<string> Tags { get; } = new[] { "new", "old" };

        public Command<int> Buy { get; } = new Command<int>();

        public Command Close { get; } = new Command();

        /// <summary>Nothing markup can read: it's left out, and only matters to a page that names it.</summary>
        public DateTime Opened => DateTime.Now;
    }

    const string Page =
        "<p id=gold>{{money(gold)}} {{limit}} {{mood}}</p><p id=hero>{{hero.name}} {{hero.level}}</p>"
        + "<ul id=stock>{{for item, i in stock}}<li>{{item.name}} {{item.price}};"
        + "<button on:activated='{{buy(i)}}'>Buy</button></li>{{/for}}</ul><p id=tags>{{for t in tags}}<b>{{t}} </b>{{/for}}</p>"
        + "<button id=close on:activated='{{close()}}'>Close</button>"
        + "<input id=name value='{{name}}'><input id=number value='{{gold}}'>";

    static void Check(string shown, string wanted)
    {
        if (shown != wanted)
        {
            throw new Exception($"\"{shown}\", not \"{wanted}\"");
        }
    }

    static Model Follow(Document doc, Shop shop) =>
        Model.Follow(doc, shop, m => m.Function("money", 1, args => $"{args[0]} g"));

    public static void PageFollows()
    {
        using var doc = Document.FromHtml(Page);
        var shop = new Shop();
        var model = Follow(doc, shop);
        string Shown(string id) => doc.TextContent(doc.Element(id));
        Check(Shown("gold"), "40 g  Calm");
        Check(Shown("hero"), "Bo 3");
        Check(Shown("stock"), "Lamp 12;BuySeil für 世界 3;Buy");
        Check(Shown("tags"), "new old ");

        // Nothing shows until the flush, whichever thread it was changed on.
        Task.Run(() => shop.Gold = 7).Wait();
        shop.Mood = Mood.Cross;
        shop.Limit = 9;
        shop.Hero.Level = 4;
        shop.Stock[1].Price = 5;
        Check(Shown("gold"), "40 g  Calm");
        model.Flush();
        Check(Shown("gold"), "7 g 9 Cross");
        Check(Shown("hero"), "Bo 4");
        Check(Shown("stock"), "Lamp 12;BuySeil für 世界 5;Buy");

        // What's replaced isn't heard any more, and what replaces it is.
        var (hero, stock, lamp) = (shop.Hero, shop.Stock, shop.Stock[0]);
        shop.Stock.RemoveAt(0);
        shop.Hero = new Hero { Name = "Cy" };
        model.Flush();
        Check(Shown("stock"), "Seil für 世界 5;Buy");
        Check($"{hero.Heard} {lamp.Heard} {shop.Hero.Heard}", "False False True");
        shop.Stock = null;
        shop.Hero = null;
        shop.Limit = null;
        model.Flush();
        Check(Shown("stock") + Shown("hero") + Shown("gold"), " 07 g  Cross");
        shop.Stock = stock;
        // No name is every property.
        shop.Say(null);
        model.Flush();
        Check(Shown("stock"), "Seil für 世界 5;Buy");

        model.Dispose();
        Check($"{shop.Heard} {stock[0].Heard}", "False False");
        shop.Gold = 1;
        Check(Shown("gold"), "7 g  Cross");
    }

    public static void ViewModelFollows()
    {
        using var doc = Document.FromHtml(Page);
        var shop = new Shop();
        string done = "";
        shop.Buy.Run = i => done += $"buy {i};";
        shop.Close.Run = () => done += "close;";
        using var model = Follow(doc, shop);
        doc.Update(400, 400, 1);
        void Frame()
        {
            model.TakeEvents();
            model.Flush();
            doc.Update(400, 400, 1);
        }
        void Click(ulong node)
        {
            var at = doc.ElementRect(node);
            doc.PointerMove(at.x + 2, at.y + 2);
            doc.PointerDown(at.x + 2, at.y + 2);
            doc.PointerUp(at.x + 2, at.y + 2);
            Frame();
        }
        void Type(string id, string text)
        {
            Click(doc.Element(id));
            doc.Key("End", "End", RuinPress.Down);
            doc.Text(text);
            Frame();
        }

        // The first Buy button, from the keyboard.
        doc.Key("Tab", "Tab", RuinPress.Down);
        doc.Key("Enter", "Enter", RuinPress.Down);
        doc.Key("Enter", "Enter", RuinPress.Up);
        Frame();
        Click(doc.Element("close"));
        shop.Close.Can = false;
        Click(doc.Element("close"));
        Check(done, "buy 0;close;");

        Type("name", "!");
        Check(shop.Name, "Ada!");
        // The property makes something else of this, and the field shows that.
        Type("name", "?");
        Check(shop.Name + doc.Value(doc.Element("name")), "Ada!Ada!");
        Type("number", "2");
        Check($"{shop.Gold}", "402");
        // An int has no 402.5, so it's as it was, and what was typed stays.
        Type("number", ".5");
        Check($"{shop.Gold} {doc.Value(doc.Element("number"))}", "402 402.5");
    }

    sealed class Part : Notifies
    {
        float size = 2;
        string name;

        public string Name
        {
            get => name;
            set => Set(ref name, value.Replace("?", ""));
        }

        public float Size
        {
            get => size;
            set => Set(ref size, value);
        }
    }

    sealed class Kit : Notifies
    {
        float scale = 1;

        public float Scale
        {
            get => scale;
            set => Set(ref scale, value);
        }

        public ObservableCollection<Part> Parts { get; } = new ObservableCollection<Part> { new Part { Name = "Bolt" }, new Part { Name = "Nut" } };

        public ObservableCollection<string> Notes { get; } = new ObservableCollection<string> { "Shut", "Cold" };

        public Part Best { get; } = new Part { Name = "Gear" };
    }

    public static void WhatIsTypedInItemsFollows()
    {
        using var doc = Document.FromHtml(
            "<input id=scale value='{{scale}}'><input id=best value='{{best.size}}'><p id=all>{{for p in parts}}{{p.name}} {{p.size}};{{/for}}</p>"
            + "{{for p, i in parts}}<input id=\"{{'size-' + i}}\" value='{{p.size}}'><input id=\"{{'name-' + i}}\" value='{{p.name}}'>{{/for}}"
            + "{{for n, i in notes}}<input id=\"{{'note-' + i}}\" value='{{n}}'>{{/for}}");
        var kit = new Kit();
        using var model = Model.Follow(doc, kit);
        doc.SetEventLog(true);
        doc.Update(400, 400, 1);
        void Type(string id, string text, Action meanwhile = null)
        {
            doc.Element(id).Focus();
            doc.Key("a", "KeyA", RuinPress.Down, RuinNative.RUIN_MOD_CTRL);
            foreach (char c in text)
            {
                doc.Text(c.ToString());
                meanwhile?.Invoke();
                meanwhile = null;
                model.TakeEvents();
                model.Flush();
                doc.Update(400, 400, 1);
            }
        }
        string All() => doc.TextContent(doc.Element("all"));

        // A number stays as it's typed while it's half of one.
        Type("scale", "1.50");
        Check($"{kit.Scale} {doc.Value(doc.Element("scale"))}", "1.5 1.50");
        Type("best", "3.0");
        Check($"{kit.Best.Size} {doc.Value(doc.Element("best"))}", "3 3.0");
        Type("size-1", "4.50");
        Check($"{kit.Parts[1].Size} {doc.Value(doc.Element("size-1"))} {All()}", "4.5 4.50 Bolt 2;Nut 4.5;");
        kit.Parts[1].Size = 7;
        Type("name-0", "Bo?lt");
        Check($"{kit.Parts[0].Name} {doc.Value(doc.Element("name-0"))} {All()}", "Bolt Bolt Bolt 2;Nut 7;");
        // It goes to the item that it was typed in, which the app moved meanwhile.
        Type("size-0", "9", () => kit.Parts.Move(0, 1));
        Check(All(), "Nut 7;Bolt 9;");
        Type("note-1", "Warm");
        Check(string.Join(" ", kit.Notes), "Shut Warm");
    }

    sealed class Busy : System.ComponentModel.INotifyPropertyChanged
    {
        public event System.ComponentModel.PropertyChangedEventHandler PropertyChanged;
        public int AfterNext;
        int count;

        public int Count
        {
            get
            {
                int now = count;
                if (AfterNext != 0)
                {
                    (count, AfterNext) = (AfterNext, 0);
                    Say();
                }
                return now;
            }
        }

        public void Say() => PropertyChanged?.Invoke(this, new System.ComponentModel.PropertyChangedEventArgs(nameof(Count)));
    }

    sealed class Rows
    {
        public Busy[] Busies { get; } = { new Busy(), new Busy() };
    }

    /// <summary>A row that changes just as it was read, as one that another thread changes may, is shown again.</summary>
    public static void ChangesWhileReadCount()
    {
        using var doc = Document.FromHtml("<p id=p>{{for b in busies}}<i>{{b.count}} </i>{{/for}}</p>");
        var rows = new Rows();
        using var model = Model.Follow(doc, rows);
        void Frame()
        {
            model.Flush();
            doc.Update(400, 400, 1);
        }
        Frame();
        Check(doc.TextContent(doc.Element("p")).Trim(), "0 0");
        rows.Busies[1].AfterNext = 7;
        rows.Busies[1].Say();
        Frame();
        Frame();
        Check(doc.TextContent(doc.Element("p")).Trim(), "0 7");
    }

    public static void NamesNobodyHas()
    {
        using var doc = Document.FromHtml("<p>{{opened}}</p>");
        var shop = new Shop();
        try
        {
            Model.Follow(doc, shop);
        }
        catch (RuinException e)
        {
            Check($"{e.Message.Contains("opened")} {shop.Heard}", "True False");
            return;
        }
        throw new Exception("a name the view model doesn't have is bound");
    }
}
