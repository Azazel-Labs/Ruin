// Pages over one another and over Unity's own UI: whose a click is, and which page hears a key. They run as HudTests do.

using System.Collections;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.EventSystems;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.InputSystem.UI;
using UnityEngine.TestTools;
using UnityEngine.UI;

public sealed class PagesTests
{
    RuinOverlay demo;
    GameObject events, canvas;
    MapPiece map;
    BagPiece bag;
    VirtualInput input;
    int behind;

    static T Add<T>() where T : RuinPage
    {
        var page = new GameObject(typeof(T).Name).AddComponent<T>();
        page.GetComponent<RuinOverlay>().scale = 1;
        return page;
    }

    [UnitySetUp]
    public IEnumerator SetUp()
    {
        // The sample's own page, which is over every scene.
        demo = Object.FindAnyObjectByType<RuinOverlay>();
        if (demo != null)
        {
            demo.enabled = false;
        }
        events = new GameObject("events", typeof(EventSystem), typeof(InputSystemUIInputModule));
        canvas = new GameObject("canvas", typeof(Canvas), typeof(GraphicRaycaster));
        canvas.GetComponent<Canvas>().renderMode = RenderMode.ScreenSpaceOverlay;
        var button = new GameObject("button", typeof(Image), typeof(Button));
        button.transform.SetParent(canvas.transform, false);
        var all = button.GetComponent<RectTransform>();
        (all.anchorMin, all.anchorMax, all.offsetMin, all.offsetMax) = (Vector2.zero, Vector2.one, Vector2.zero, Vector2.zero);
        button.GetComponent<Button>().onClick.AddListener(() => behind++);
        behind = 0;
        map = Add<MapPiece>();
        yield return null;
        bag = Add<BagPiece>();
        yield return null;
        yield return null;
        input = new VirtualInput(bag.GetComponent<RuinOverlay>());
        yield return null;
    }

    [TearDown]
    public void TearDown()
    {
        input.Dispose();
        Object.DestroyImmediate(map.gameObject);
        Object.DestroyImmediate(bag.gameObject);
        Object.DestroyImmediate(canvas);
        Object.DestroyImmediate(events);
        if (demo != null)
        {
            demo.enabled = true;
        }
    }

    RuinTakes Takes
    {
        set => bag.GetComponent<RuinOverlay>().takesInput = value;
    }

    // At a page's x and y.
    void ClickAt(float x, float y) => input.Click(new Vector2(x, Screen.height - y));

    IEnumerator Played()
    {
        yield return input.Done();
        yield return null;
        yield return null;
    }

    [UnityTest]
    public IEnumerator AClickIsForWhatShowsThere()
    {
        ClickAt(140, 30);
        yield return Played();
        Assert.AreEqual((1, 0, 0), (bag.opened, map.opened, behind), "on the bag");
        ClickAt(80, 30);
        yield return Played();
        Assert.AreEqual((2, 0, 0), (bag.opened, map.opened, behind), "on both: the bag is in front");
        ClickAt(30, 30);
        yield return Played();
        Assert.AreEqual((2, 1, 0), (bag.opened, map.opened, behind), "on the map alone, through the bag's page");
        Assert.IsTrue(RuinOverlay.AnyPointerTaken);
        ClickAt(300, 200);
        yield return Played();
        Assert.AreEqual((2, 1, 1), (bag.opened, map.opened, behind), "beside both: Unity's own button");
        Assert.IsFalse(RuinOverlay.AnyPointerTaken);
    }

    [UnityTest]
    public IEnumerator AWindowKeepsEveryClickAndKey()
    {
        Takes = RuinTakes.Everywhere;
        yield return null;
        ClickAt(300, 200);
        ClickAt(30, 30);
        input.Press(Key.M);
        input.PadPress(GamepadButton.Select);
        yield return Played();
        Assert.AreEqual((0, 0), (map.opened, behind));
        Takes = RuinTakes.Shown;
        yield return null;
        ClickAt(300, 200);
        yield return Played();
        Assert.AreEqual(1, behind, "it's no window anymore");
    }

    [UnityTest]
    public IEnumerator APageThatWatchesKeepsNothing()
    {
        Takes = RuinTakes.Nothing;
        yield return null;
        ClickAt(140, 30);
        yield return Played();
        Assert.AreEqual((1, 0, 1), (bag.opened, map.opened, behind), "it saw the click, and so did what's behind");
        ClickAt(80, 30);
        yield return Played();
        Assert.AreEqual((2, 1, 1), (bag.opened, map.opened, behind), "the map, behind it, keeps its own");
    }

    [UnityTest]
    public IEnumerator EveryPageHearsItsKeys()
    {
        input.Press(Key.I);
        input.Press(Key.M);
        input.PadPress(GamepadButton.North);
        input.PadPress(GamepadButton.Select);
        yield return Played();
        Assert.AreEqual((2, 2), (bag.opened, map.opened));
        // Whichever page has the focus.
        ClickAt(30, 30);
        input.Press(Key.I);
        input.Press(Key.M);
        yield return Played();
        Assert.AreEqual((3, 4), (bag.opened, map.opened));
    }

    [UnityTest]
    public IEnumerator TypingIsNotAKey()
    {
        ClickAt(80, 75);
        input.Type("mimi");
        yield return Played();
        Assert.AreEqual("mimi", bag.note);
        Assert.AreEqual((0, 0), (bag.opened, map.opened));
    }

    [UnityTest]
    public IEnumerator APageKeepsItsPressWhileItIsHeld()
    {
        input.Move(new Vector2(30, Screen.height - 30));
        input.Down();
        input.Move(new Vector2(140, Screen.height - 30));
        input.Up();
        yield return Played();
        Assert.AreEqual((0, 0, 0), (bag.opened, map.opened, behind), "a drag off a button is no click of the other");
        ClickAt(140, 30);
        yield return Played();
        Assert.AreEqual(1, bag.opened);
    }

    [UnityTest]
    public IEnumerator AMissingPageSaysWhatToDo()
    {
        LogAssert.Expect(LogType.Error, new System.Text.RegularExpressions.Regex("nobody has no page to show.*RuinPage"));
        var nobody = new GameObject("nobody");
        nobody.AddComponent<RuinOverlay>().page = "Ruin/nothing.html";
        yield return null;
        yield return null;
        Object.DestroyImmediate(nobody);
    }
}
