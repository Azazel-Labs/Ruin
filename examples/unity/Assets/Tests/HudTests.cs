// The sample's page, played with a mouse, a keyboard, fingers and a gamepad that aren't there (VirtualInput). They
// run in Unity's Test Runner window (Play Mode), or from a command line with no window, while the computer is in use:
//
//     Unity -batchmode -projectPath examples/unity -runTests -testPlatform PlayMode -testResults results.xml
//
// RuinDemo puts the page over the test's empty scene, as it does over any, and counts the Play button's clicks.

using System.Collections;
using System.IO;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.TestTools;

public sealed unsafe class HudTests
{
    RuinOverlay overlay;
    VirtualInput input;
    int activated;

    [UnitySetUp]
    public IEnumerator SetUp()
    {
        overlay = Object.FindAnyObjectByType<RuinOverlay>();
        Assert.IsNotNull(overlay, "RuinDemo puts a RuinOverlay in every scene that has none");
        // The whole panel fits the smallest window this way.
        overlay.scale = 1;
        yield return new WaitUntil(() => overlay.Document != null);
        overlay.PageEvent += Count;
        input = new VirtualInput(overlay);
        // The page's first frame, at this size.
        yield return null;
        yield return null;
        activated = 0;
    }

    [TearDown]
    public void TearDown()
    {
        input.Dispose();
        overlay.PageEvent -= Count;
    }

    void Count(RuinEvent e)
    {
        if (e.kind == RuinNative.RUIN_EVENT_ACTIVATED && e.node == Element("play"))
        {
            activated++;
        }
    }

    ulong Element(string id) => overlay.Document.Element(id);

    string Name => overlay.Document.Value(Element("name"));

    string Clicks => overlay.Document.TextContent(Element("clicks"));

    ulong Focused => RuinNative.ruin_document_focused(overlay.Document.Raw, 1);

    float LogScroll
    {
        get
        {
            float x, y;
            RuinException.Check(
                RuinNative.ruin_document_scroll_offset(overlay.Document.Raw, Element("log"), &x, &y),
                "ruin_document_scroll_offset");
            return y;
        }
    }

    // Empties the field, whatever an earlier test left in it.
    void ClearName()
    {
        input.Click("name");
        input.Press(Key.A, Key.LeftCtrl);
        input.Press(Key.Delete);
    }

    [UnityTest]
    public IEnumerator TheMouseClicksPlay()
    {
        ClearName();
        input.Type("Nick 6!");
        input.Click("play");
        yield return input.Done();
        Assert.AreEqual("Nick 6!", Name);
        Assert.AreEqual(1, activated);
        StringAssert.EndsWith(", Nick 6!", Clicks);
        Assert.IsTrue(overlay.PointerTaken);
    }

    [UnityTest]
    public IEnumerator AClickBesideThePanelIsTheGames()
    {
        bool gameSaw = false;
        input.Move(new Vector2(Screen.width - 5, 5));
        input.Down();
        // The game's own scripts see the virtual mouse as they'd see a real one.
        for (int i = 0; i < 6; i++)
        {
            yield return null;
            gameSaw |= Mouse.current.leftButton.isPressed;
        }
        Assert.IsTrue(gameSaw);
        Assert.IsFalse(overlay.PointerTaken);
        Assert.AreEqual(0, activated);
        input.Up();
        yield return input.Done();
    }

    [UnityTest]
    public IEnumerator AButtonLetGoElsewhereIsNotClicked()
    {
        input.Move("play");
        input.Down();
        input.Move("clicks");
        input.Up();
        yield return input.Done();
        Assert.AreEqual(0, activated);
    }

    [UnityTest]
    public IEnumerator TheKeyboardEditsTheField()
    {
        ClearName();
        input.Type("abc");
        input.Press(Key.Backspace);
        input.Press(Key.LeftArrow);
        input.Type("X");
        yield return input.Done();
        Assert.AreEqual("aXb", Name);
    }

    // As typing "nihao" in pinyin goes: the letters show as they come, Enter and the arrows are the input method's, and the
    // words that are chosen come as text.
    [UnityTest]
    public IEnumerator AnInputMethodComposesInTheField()
    {
        ClearName();
        input.Type("a");
        input.Compose("ni");
        input.Press(Key.LeftArrow);
        input.Compose("ni hao");
        input.Press(Key.Enter);
        yield return input.Done();
        Assert.AreEqual("a", Name);
        Assert.AreEqual(0, activated);
        input.Compose("");
        input.Type("\u4f60\u597d");
        input.Press(Key.Backspace);
        yield return input.Done();
        Assert.AreEqual("a\u4f60", Name);
    }

    [UnityTest]
    public IEnumerator CopyAndPasteLeaveTheSystemsClipboardAlone()
    {
        ClearName();
        input.Type("ab");
        input.Press(Key.A, Key.LeftCtrl);
        input.Press(Key.C, Key.LeftCtrl);
        input.Press(Key.End);
        input.Press(Key.V, Key.LeftCtrl);
        yield return input.Done();
        Assert.AreEqual("ab", input.Clipboard);
        Assert.AreEqual("abab", Name);
    }

    [UnityTest]
    public IEnumerator TabAndEnterPressPlay()
    {
        input.Click("name");
        input.Press(Key.Tab, Key.LeftShift);
        yield return input.Done();
        Assert.AreEqual(Element("play"), Focused);
        input.Press(Key.Enter);
        yield return input.Done();
        Assert.AreEqual(1, activated);
        input.Press(Key.Space);
        yield return input.Done();
        Assert.AreEqual(2, activated);
    }

    [UnityTest]
    public IEnumerator AHeldKeyRepeats()
    {
        ClearName();
        input.Type("aaaaaaaa");
        input.KeyDown(Key.Backspace);
        yield return input.Done();
        Assert.AreEqual(7, Name.Length);
        yield return new WaitForSecondsRealtime(1);
        input.KeyUp(Key.Backspace);
        yield return input.Done();
        Assert.Less(Name.Length, 6);
    }

    [UnityTest]
    public IEnumerator TheWheelScrollsTheLog()
    {
        input.Move("log");
        input.Wheel(-20);
        yield return Settle();
        Assert.AreEqual(0, LogScroll, 0.5f);
        input.Wheel(1);
        yield return Settle();
        Assert.Greater(LogScroll, 10);
    }

    [UnityTest]
    public IEnumerator AFingerTapsPlay()
    {
        input.Tap("play");
        yield return input.Done();
        Assert.AreEqual(1, activated);
    }

    [UnityTest]
    public IEnumerator AFingerDragsTheLog()
    {
        input.Move("log");
        input.Wheel(-20);
        yield return Settle();
        Vector2 at = input.PointOf("log");
        input.Swipe(at + new Vector2(0, -40), at + new Vector2(0, 40));
        yield return Settle();
        Assert.Greater(LogScroll, 20);
    }

    [UnityTest]
    public IEnumerator AGamepadPressesPlay()
    {
        input.Click("name");
        input.PadPress(GamepadButton.LeftShoulder);
        yield return input.Done();
        Assert.AreEqual(Element("play"), Focused, "the left bumper goes back in the Tab order");
        input.PadPress(GamepadButton.South);
        yield return input.Done();
        Assert.AreEqual(1, activated);
        input.PadPress(GamepadButton.DpadDown);
        yield return input.Done();
        Assert.AreEqual(Element("name"), Focused, "the d-pad moves to the field below");
    }

    [UnityTest]
    public IEnumerator ThePageKnowsWhatIsPlayedWith()
    {
        input.PadPress(GamepadButton.LeftShoulder);
        yield return input.Done();
        Assert.AreNotEqual(RuinNative.RUIN_PAD_NONE, overlay.Document.PlayingWith(1));
        input.Press(Key.Tab);
        yield return input.Done();
        Assert.AreEqual(RuinNative.RUIN_PAD_NONE, overlay.Document.PlayingWith(1), "a key was pressed");
    }

    [UnityTest]
    public IEnumerator AStickMovesTheFocus()
    {
        input.Click("name");
        input.Press(Key.Tab, Key.LeftShift);
        input.Sticks(new Vector2(0, -1));
        input.Sticks(Vector2.zero);
        yield return input.Done();
        Assert.AreEqual(Element("name"), Focused);
    }

    // A phone's keyboard, as Unity shows it: it has all of the field's text, and sends no keys.
    sealed class PhoneKeyboard : ISystemKeyboard
    {
        public string Text { get; set; }
        public TouchScreenKeyboard.Status Status { get; set; } = TouchScreenKeyboard.Status.Visible;
        public bool Closed;
        public void Close() => Closed = true;
    }

    [UnityTest]
    public IEnumerator AFieldOpensThePhonesKeyboard()
    {
        ClearName();
        input.Click("play");
        yield return input.Done();
        var opened = new System.Collections.Generic.List<PhoneKeyboard>();
        var system = overlay.OpenKeyboard;
        overlay.OpenKeyboard = (text, hints) =>
        {
            Assert.AreEqual(RuinNative.RUIN_INPUT_MODE_TEXT, hints.mode);
            opened.Add(new PhoneKeyboard { Text = text });
            return opened[opened.Count - 1];
        };
        try
        {
            input.Tap("name");
            yield return input.Done();
            Assert.AreEqual(1, opened.Count);
            Assert.AreEqual("", opened[0].Text);
            opened[0].Text = "Ada";
            // Some phones send the keys too: they aren't typed twice.
            input.Type("a");
            yield return input.Done();
            Assert.AreEqual("Ada", Name);
            // Put away by the user, it stays so until they tap the field again.
            opened[0].Status = TouchScreenKeyboard.Status.Canceled;
            opened[0].Text = "";
            yield return null;
            yield return null;
            Assert.AreEqual(1, opened.Count);
            Assert.AreEqual("Ada", Name);
            input.Tap("name");
            yield return input.Done();
            Assert.AreEqual(2, opened.Count);
            Assert.AreEqual("Ada", opened[1].Text);
            input.Tap("play");
            yield return input.Done();
            Assert.IsTrue(opened[1].Closed);
        }
        finally
        {
            overlay.OpenKeyboard = system;
        }
    }

    unsafe uint KeyboardMode => RuinNative.ruin_document_keyboard_mode(overlay.Document.Raw, 1);

    [UnityTest]
    public IEnumerator TouchControlsAreAGamepad()
    {
        var doc = overlay.Document;
        doc.SetAttribute(Element("play"), "touch-control", "south");
        yield return null;
        var play = input.PointOf("play");
        input.TouchDown(1, play);
        yield return input.Done();
        yield return null;
        var pad = InputSystem.GetDevice("Ruin touch controls") as Gamepad;
        Assert.IsNotNull(pad, "the first touch adds it");
        Assert.IsTrue(pad.buttonSouth.isPressed);
        Assert.AreEqual(RuinNative.RUIN_PAD_NONE, doc.PlayingWith(1), "it's no gamepad to the page");
        input.TouchUp(1, play);
        yield return input.Done();
        yield return null;
        Assert.IsFalse(pad.buttonSouth.isPressed);
        // The page is the next test's too.
        doc.SetAttribute(Element("play"), "touch-control", null);
    }

    [UnityTest]
    public IEnumerator AGamepadTypesOnRuinsKeyboard()
    {
        ClearName();
        input.Click("play");
        overlay.keyboard = OverlayKeyboard.Ruin;
        try
        {
            yield return null;
            input.PadPress(GamepadButton.DpadDown);
            input.PadPress(GamepadButton.South);
            yield return input.Done();
            Assert.AreEqual(RuinNative.RUIN_KEYBOARD_ON_SCREEN, KeyboardMode);
            input.PadPress(GamepadButton.South);
            yield return input.Done();
            Assert.AreEqual(1, Name.Length, "the first key typed");
        }
        finally
        {
            overlay.keyboard = OverlayKeyboard.Automatic;
        }
        yield return null;
        yield return null;
        Assert.AreEqual(RuinNative.RUIN_KEYBOARD_HOST, KeyboardMode);
    }

    [UnityTest]
    public IEnumerator AnElementThatIsNotThereIsAnError()
    {
        LogAssert.Expect(LogType.Error, new System.Text.RegularExpressions.Regex("no element with the id \"quit\""));
        input.Click("quit");
        yield return input.Done();
    }

    // A page over the sample's, whose markup reads the overlay's Model and calls it.
    [UnityTest]
    public IEnumerator APageShowsTheGamesValuesAndCallsIt()
    {
        string file = Path.Combine(Application.temporaryCachePath, "ruin-values.html");
        File.WriteAllText(file,
            "<p id=gold>{{money(gold)}}</p><p data-for='item in shop'>{{item.name}}</p>"
            + "<button id=buy data-on-activated='buy(shop, 5)'>Buy</button>");
        var shop = new GameObject("Shop");
        var over = shop.AddComponent<RuinOverlay>();
        over.page = file;
        over.scale = 1;
        VirtualInput hand = null;
        try
        {
            yield return new WaitUntil(() => over.Model != null);
            int gold = 40;
            over.Model.Set("gold", gold);
            over.Model.SetList("shop", new[] { "Lamp", "Rope" }, ("name", name => name));
            over.Model.Function("money", 1, args => $"{args[0]} g");
            over.Model.Handler("buy", 2, args =>
            {
                Assert.AreEqual(2, args[0].Number);
                gold -= (int)args[1].Number;
                over.Model.Set("gold", gold);
            });
            yield return null;
            yield return null;
            string Gold() => over.Document.TextContent(over.Document.Element("gold"));
            Assert.AreEqual("40 g", Gold());
            hand = new VirtualInput(over);
            hand.Click("buy");
            yield return hand.Done();
            yield return null;
            Assert.AreEqual("35 g", Gold());
        }
        finally
        {
            hand?.Dispose();
            // At once: the next test looks for the sample's overlay.
            Object.DestroyImmediate(shop);
            File.Delete(file);
        }
    }

    // Everything asked for has reached the page, and nothing on it moves any more. A swipe flings on after the finger
    // lifts, and a tap meanwhile would only catch it.
    IEnumerator Settle()
    {
        yield return input.Done();
        float end = Time.realtimeSinceStartup + 10;
        yield return new WaitUntil(() => !overlay.Document.IsAnimating || Time.realtimeSinceStartup > end);
        Assert.IsFalse(overlay.Document.IsAnimating, "the page still moves after 10 seconds");
    }
}
