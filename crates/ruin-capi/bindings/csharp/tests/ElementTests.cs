// An element of a page as a value (Element.cs, and Element.g.cs, which is made of the C API's description).

using System;
using System.Collections.Generic;
using System.Linq;
using Ruin;
using static Ruin.RuinNative;

static unsafe class ElementTests
{
    const string Page = @"<html><head><style>
body { margin: 0; font: 16px/20px sans-serif }
#bar { width: 100px; height: 20px; --full: 0.25 }
#bar.low { height: 10px }
</style></head><body>
<ul id=""list"">
  <li class=""row"">Potion</li>
  <li class=""row"">Rope</li>
  <li class=""row"">Lamp</li>
</ul>
<button id=""buy""><b>Buy</b></button>
<div id=""bar""></div>
<input id=""name"" value=""Ada"">
<input id=""sound"" type=""checkbox"" checked>
<select id=""size""><option id=""s"">Small</option><option id=""l"">Large</option></select>
<dialog id=""sure""><p>Sure?</p></dialog>
</body></html>";

    static Document Open()
    {
        var doc = Document.FromHtml(Page);
        Check(doc.Diagnostics == "", "diagnostics: " + doc.Diagnostics);
        doc.Update(400, 300, 1.0f);
        return doc;
    }

    /// <summary>A name that's kept, in a page that's loaded again and changed.</summary>
    public static void IsFoundAgain()
    {
        ElementRef buy = ElementRef.Id("buy"), rope = ElementRef.Row("list", "rope"), seven = ElementRef.Row("list", 7);
        using (var doc = Open())
        {
            Is(buy.In(doc), doc.Element("buy"));
            Is(buy.In(doc).Text, "Buy");
            Is(rope.In(doc).Exists, false);
            Is(rope.In(doc).ToString(), "there's no row `rope` in the list `list`");
            Says(() => rope.In(doc).Text = "x", "there's no row `rope` in the list `list`");
            doc.Element("list").AddHtml("<li data-key=rope>Rope<li data-key=7>Seven<li data-key=''>None");
            Is(rope.In(doc).Text, "Rope");
            Is(seven.In(doc).Text, "Seven");
            Is(ElementRef.Row("list", "").In(doc).Text, "None");
        }

        // The page again, with something before them.
        using var again = Document.FromHtml("<button id=sell>Sell</button><button id=buy>Buy</button>");
        buy.In(again).Text = "Take";
        Is(again.Element("buy").Text, "Take");
        Is(again.Element("sell").Text, "Sell");
        Says(() => ElementRef.Id("by").In(again).Remove(), "no element has the id `by`");

        Is(buy, ElementRef.Id("buy"));
        Is(seven == ElementRef.Row("list", "7"), true);
        Is(buy != rope, true);
        Is((buy.ToString(), rope.ToString()), ("#buy", "row `rope` in the list `list`"));
    }

    /// <summary>What's read of an element, and set.</summary>
    public static void ReadsAndSets()
    {
        using var doc = Open();
        var buy = doc.Element("buy");
        Is(buy.Text, "Buy");
        Is(buy.Tag, "button");
        Is(buy.Id, "buy");
        Is(buy.FirstChild.ClosestId, "buy");
        Is(buy.FirstChild.Id, null);
        Is(buy.ToString(), "button#buy");
        Is(buy.FirstChild.ToString(), "b");
        Is(buy.FirstChild.FirstChild.ToString(), "\"Buy\"");

        var name = doc.Element("name");
        Is(name.Value, "Ada");
        name.Value = "Zoë";
        Is(name.Value, "Zoë");
        var sound = doc.Element("sound");
        Is(sound.Checked, true);
        sound.Checked = false;
        Is(sound.Checked, false);
        Is(doc.Element("size").SelectedOption, doc.Element("s"));
        Is(doc.Element("l").Select(), true);
        Is(doc.Element("l").Select(), false);
        Is(doc.Element("size").SelectedOption.Text, "Large");
        Is(name.InputHints.HasValue, true);
        Is(buy.InputHints.HasValue, false);

        var bar = doc.Element("bar");
        Is(bar.Rect.width, 100f);
        Is(bar.SetStyle("width", "40px"), true);
        Is(bar.SetStyle("width", "40px"), false);
        Is(bar.SetClass("low", true), true);
        Is(bar.SetClass("low", true), false);
        Is(bar.HasClass("low"), true);
        Is(bar.HasClass("high"), false);
        doc.Update(400, 300, 1.0f);
        Is((bar.Rect.width, bar.Rect.height), (40f, 10f));
        Is(bar.CustomNumber("--full"), 0.25f);
        Is(bar.CustomNumber("--empty"), null);
        Is(bar.CustomProperty("--empty"), null);
        Is(bar.ScrollOffset, (0f, 0f));
        Is(bar.Attribute("title"), null);
        Is(bar.SetAttribute("title", ""), true);
        Is(bar.Attribute("title"), "");
        Is(bar.SetAttribute("title", null), true);
        Is(bar.Attribute("title"), null);

        Is(name.Focus(), true);
        Is(name.Focus(), false);
        var sure = doc.Element("sure");
        Is(sure.IsModal, false);
        Is(sure.ShowModal(), true);
        Is(sure.IsModal, true);
        sure.CloseDialog("yes");
        Is(sure.DialogReturnValue, "yes");
    }

    /// <summary>What's in an element, added to it, moved and taken out.</summary>
    public static void HasChildren()
    {
        using var doc = Open();
        var list = doc.Element("list");
        Is(string.Join(" ", list.Children.Select(row => row.Text)), "Potion Rope Lamp");
        Check(list.ChildNodes.Length > 3, "the text between them is a child node too");
        Is(list.Children[1].Parent, list);
        Is(list.Children[2].NextSibling.Exists && list.Children[2].NextSibling.Tag != "", false);

        var coin = list.AddElement("li", list.FirstChild, new[] { ("class", "row new"), ("title", "é") });
        Is(coin, list.Children[0]);
        Is((coin.HasClass("new"), coin.Attribute("title")), (true, "é"));
        coin.AddText("Coin");
        Is(list.AddElement("li").Text, "");
        var made = list.AddHtml("<li>Map</li>and<li>Key</li>", coin.NextSibling);
        Is(string.Join("|", made.Select(m => m.Text)), "Map|and|Key");
        Is(list.AddHtml("").Length, 0);
        Is(string.Join(" ", list.Children.Select(row => row.Text)), "Coin Map Key Potion Rope Lamp ");
        coin.MoveInto(list);
        Is(list.Children.Last(), coin);
        Is(coin.CloneInto(list, list.FirstChild).Text, "Coin");

        // They can go while they're gone through.
        foreach (var row in list.Children)
        {
            row.Remove();
            Is(row.Exists, false);
        }
        Is(list.Children.Length, 0);
        Is(doc.Body.Children[0], list);
    }

    /// <summary>What isn't there says what was looked for, and only when it's asked for something.</summary>
    public static void SaysWhatIsMissing()
    {
        using var doc = Open();
        var typo = doc.Element("sadi");
        Is(typo.Exists, false);
        Is(typo.Node, RUIN_NO_NODE);
        Is(typo == default(Element), true);
        Says(() => typo.Text = "x", "no element has the id `sadi`");
        Says(() => _ = typo.Children, "no element has the id `sadi`");
        Is(typo.ToString(), "no element has the id `sadi`");
        Says(() => _ = default(Element).Text, "this is no element");
        Says(() => _ = doc.Element("bar").FirstChild.Text, "there's no element here: FirstChild found none");

        // One that a call can do without is only left out on purpose.
        var list = doc.Element("list");
        Says(() => list.AddElement("li", before: typo), "no element has the id `sadi`");
        Says(() => list.MoveInto(typo), "no element has the id `sadi`");
        list.AddElement("li", before: list.ChildNodes.Last().NextSibling);

        // What Ruin says of a call is what's thrown, from one whose answer could be meant too.
        Says(() => _ = list.Checked, "ruin_document_checked");
        Says(() => list.SetStyle("widht", "1px"), "widht");
        // A failure before doesn't make the next answer one.
        Is(ruin_document_checked(doc.Raw, 12345), false);
        Is(doc.Element("bar").FirstChild.Exists, false);
        Is(doc.Element("bar").Text, "");

        var buy = doc.Element("buy");
        buy.Remove();
        Is(buy.Exists, false);
        Is(buy.ToString(), "an element that was removed");
        Says(() => _ = buy.Text, "removed");

        using var other = Open();
        Is(other.Element("list") != list, true);
        Is(other.Element(list.Node).Exists, false);
        try
        {
            list.MoveInto(other.Element("bar"));
            Check(false, "an element was moved into another page's");
        }
        catch (ArgumentException e)
        {
            Is(e.Message, "div#bar is an element of another page");
        }
        other.Dispose();
        Is(other.Element(1).ToString(), "an element of a page that was disposed");
    }

    /// <summary>It's a number wherever one is asked for, and an event has the element it happened to.</summary>
    public static void IsItsNumber()
    {
        using var doc = Open();
        ulong number = doc.Element("name");
        Is(doc.Element(number), doc.Element("name"));
        Is(doc.Element("name") == number && number == doc.Element("name") && doc.Element("name") != RUIN_NO_NODE, true);
        Is(doc.Value(doc.Element("name")), "Ada");
        Is(ruin_document_focus(doc.Raw, 1, doc.Element("name")), RuinChange.Changed);
        Is(new HashSet<Element> { doc.Element("name"), doc.Element("name"), doc.Element("bar") }.Count, 2);

        doc.Update(400, 300, 1.0f);
        var at = doc.Element("buy").Rect;
        doc.PointerMove(at.x + 5, at.y + 5);
        doc.PointerDown(at.x + 5, at.y + 5);
        doc.PointerUp(at.x + 5, at.y + 5);
        var e = doc.Events().Single(e => e.kind == RUIN_EVENT_ACTIVATED);
        Is(e.Element, doc.Element("buy"));
        Is(e.Element.Text, "Buy");
        Is(e.id.ToString(), "buy");
        RuinEvent plain = e;
        Is((plain.node, plain.kind, plain.user), (e.node, e.kind, e.user));
    }

    static void Says(Action does, string what)
    {
        try
        {
            does();
        }
        catch (RuinException e)
        {
            Check(e.Message.Contains(what), $"it says {e.Message}, not {what}");
            return;
        }
        Check(false, $"it doesn't say {what}");
    }

    static void Is<T>(T got, T expected) =>
        Check(EqualityComparer<T>.Default.Equals(got, expected), $"{got}, not {expected}");

    static void Check(bool condition, string what)
    {
        if (!condition)
        {
            throw new Exception(what);
        }
    }
}
