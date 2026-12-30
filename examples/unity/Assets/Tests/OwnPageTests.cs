// A page that is a class of the game's own (RuinPage): boundpage.html and BoundPage.cs beside it, and the sample's Shop.
// They run as HudTests do.

using System;
using System.Collections;
using System.IO;
using System.Text.RegularExpressions;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.TestTools;

public sealed unsafe class OwnPageTests
{
    GameObject thing;

    [TearDown]
    public void TearDown() => UnityEngine.Object.DestroyImmediate(thing);

    T Add<T>() where T : Component
    {
        thing = new GameObject(typeof(T).Name);
        return thing.AddComponent<T>();
    }

    static string Text(Document doc, string id) => Regex.Replace(doc.Element(id).Text, @"\s+", " ").Trim();

    static string All(Document doc) => doc.Body.Text;

    static float Width(Document doc, string id)
    {
        RuinRect box;
        RuinException.Check(RuinNative.ruin_document_element_rect(doc.Raw, doc.Element(id), &box), "ruin_document_element_rect");
        return box.width;
    }

    [UnityTest]
    public IEnumerator AClassIsItsPage()
    {
        var page = Add<BoundPage>();
        var overlay = thing.GetComponent<RuinOverlay>();
        Assert.IsNotNull(overlay, "a RuinPage brings a RuinOverlay");
        overlay.scale = 1;
        page.Items.Add(new BoundPage.Item { Name = "Lamp", price = 12 });
        page.Items.Add(new BoundPage.Item { Name = "Rope", price = 3 });
        yield return null;
        yield return null;
        var doc = page.Document;
        Assert.AreEqual("40g 5", Text(doc, "gold"));
        Assert.AreEqual("nobody", Text(doc, "near"));
        Assert.AreEqual("Lamp 12; BuyRope 3; Buy", Text(doc, "items"));
        Assert.AreEqual(50, Width(doc, "bar"));
        Assert.AreEqual("yes yes", Text(doc, "can"));

        page.limit = 5;
        page.Health = 0.75f;
        page.near = page.Items[1];
        page.Items[0].price = 10;
        yield return null;
        yield return null;
        Assert.AreEqual("Rope", Text(doc, "near"));
        Assert.AreEqual("Lamp 10; BuyRope 3; Buy", Text(doc, "items"));
        Assert.AreEqual(75, Width(doc, "bar"));
        Assert.AreEqual("no yes", Text(doc, "can"));

        using (var input = new VirtualInput(overlay))
        {
            input.Click("buy-Rope");
            input.Click("player");
            input.Type("!");
            yield return input.Done();
        }
        yield return null;
        Assert.AreEqual("Rope", page.bought);
        Assert.AreEqual("37g 5", Text(doc, "gold"));
        Assert.AreEqual("Lamp 10; Buy", Text(doc, "items"));
        StringAssert.Contains("!", page.player);
    }

    [UnityTest]
    public IEnumerator APanelShowsItToo()
    {
        thing = new GameObject("panel", typeof(RuinPanel));
        var page = thing.AddComponent<BoundPage>();
        yield return null;
        yield return null;
        Assert.AreSame(thing.GetComponent<RuinPanel>().Document, page.Document);
        Assert.IsFalse(thing.GetComponent<RuinOverlay>().enabled);
        Assert.AreEqual("40g 5", Text(page.Document, "gold"));
    }

    [UnityTest]
    public IEnumerator SavingThePageShowsAtOnce()
    {
        var page = Add<BoundPage>();
        yield return null;
        yield return null;
        var first = page.Document;
        var overlay = thing.GetComponent<RuinOverlay>();
        overlay.InspectorShown = true;
        bool inspected = overlay.InspectorShown; // Not in a library without it.
        string css = Path.Combine(Application.dataPath, "Tests/boundpage.css");
        var saved = File.GetLastWriteTimeUtc(css);
        try
        {
            File.SetLastWriteTimeUtc(css, DateTime.UtcNow.AddSeconds(5));
            float until = Time.realtimeSinceStartup + 5;
            while (ReferenceEquals(page.Document, first) && Time.realtimeSinceStartup < until)
            {
                yield return null;
            }
        }
        finally
        {
            File.SetLastWriteTimeUtc(css, saved);
        }
        Assert.AreNotSame(first, page.Document);
        Assert.AreEqual("40g 5", Text(page.Document, "gold"));
        Assert.AreEqual(inspected, overlay.InspectorShown, "the inspector stays open");
    }

    // Its script is with the game's, which the tests can't name.
    [UnityTest]
    public IEnumerator TheSampleShopSells()
    {
        thing = new GameObject("shop");
        var page = (RuinPage)thing.AddComponent(Type.GetType("Shop, Assembly-CSharp", true));
        var overlay = thing.GetComponent<RuinOverlay>();
        overlay.scale = 1;
        yield return null;
        yield return null;
        var doc = page.Document;
        StringAssert.Contains("25 gold", All(doc));
        using (var input = new VirtualInput(overlay))
        {
            input.Press(UnityEngine.InputSystem.Key.Tab);
            input.Press(UnityEngine.InputSystem.Key.Enter);
            yield return input.Done();
        }
        yield return null;
        StringAssert.Contains("13 gold", All(doc));
    }
}
