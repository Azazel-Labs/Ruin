// Ruin's inspector over the sample's page, opened, used and closed with VirtualInput. They're skipped when sync.py left
// the inspector out of the library.

using System.Collections;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.TestTools;

public sealed unsafe class InspectorTests
{
    RuinOverlay overlay;
    VirtualInput input;

    [UnitySetUp]
    public IEnumerator SetUp()
    {
        if (!RuinNative.ruin_inspector_available())
        {
            Assert.Ignore("the library was built without the inspector");
        }
        overlay = Object.FindAnyObjectByType<RuinOverlay>();
        overlay.scale = 1;
        yield return new WaitUntil(() => overlay.Document != null);
        input = new VirtualInput(overlay);
        yield return null;
        yield return null;
    }

    [TearDown]
    public void TearDown()
    {
        if (overlay != null)
        {
            overlay.InspectorShown = false;
        }
        input?.Dispose();
        input = null;
    }

    ulong Inspected => RuinNative.ruin_document_inspected_node(overlay.Document.Raw);

    static string Text(RuinDocument* doc, ulong node) => RuinNative.ruin_document_text_content(doc, node).ToString();

    // The middle of the panel's button that says exactly this, on the screen.
    Vector2 ButtonAt(string label)
    {
        var panel = RuinNative.ruin_document_inspector(overlay.Document.Raw);
        Assert.IsTrue(panel != null, "the inspector is open");
        ulong found = Find(panel, RuinNative.ruin_document_body(panel), label);
        Assert.AreNotEqual(RuinNative.RUIN_NO_NODE, found, $"the inspector has a {label} button");
        RuinRect r;
        RuinException.Check(RuinNative.ruin_document_element_rect(panel, found, &r), "ruin_document_element_rect");
        return new Vector2(r.x + r.width / 2, Screen.height - r.y - r.height / 2);
    }

    static ulong Find(RuinDocument* doc, ulong node, string label)
    {
        if (RuinNative.ruin_document_tag(doc, node).ToString() == "button" && Text(doc, node).Trim() == label)
        {
            return node;
        }
        for (ulong child = RuinNative.ruin_document_first_child(doc, node); child != RuinNative.RUIN_NO_NODE;
            child = RuinNative.ruin_document_next_sibling(doc, child))
        {
            ulong found = Find(doc, child, label);
            if (found != RuinNative.RUIN_NO_NODE)
            {
                return found;
            }
        }
        return RuinNative.RUIN_NO_NODE;
    }

    string PanelText()
    {
        var panel = RuinNative.ruin_document_inspector(overlay.Document.Raw);
        return Text(panel, RuinNative.ruin_document_body(panel));
    }

    IEnumerator ClickPanel(string label)
    {
        input.Click(ButtonAt(label));
        yield return input.Done();
        yield return null;
    }

    [UnityTest]
    public IEnumerator ItOpensRecordsCapturesAndCloses()
    {
        var doc = overlay.Document;
        string clicks = doc.TextContent(doc.Element("clicks"));
        input.Move("play");
        input.Press(Key.W, Key.LeftCtrl, Key.LeftShift);
        yield return input.Done();
        Assert.IsTrue(overlay.InspectorShown);

        // It opens picking: the first click names an element, and isn't the page's.
        input.Click("play");
        yield return input.Done();
        Assert.AreEqual(doc.Element("play"), Inspected);
        Assert.AreEqual(clicks, doc.TextContent(doc.Element("clicks")));
        Assert.IsTrue(overlay.PointerTaken);

        yield return ClickPanel("Cost");
        yield return ClickPanel("Record");
        for (int i = 0; i < 5; i++)
        {
            doc.SetText(doc.Element("play"), $"Play {i}");
            yield return null;
        }
        StringAssert.Contains("frames kept", PanelText());
        yield return ClickPanel("Stop");
        yield return ClickPanel("Draw");
        yield return ClickPanel("Capture frame");
        yield return null;
        yield return null;
        StringAssert.Contains(" draws, ", PanelText());

        doc.SetText(doc.Element("play"), "Play");
        yield return ClickPanel("Close");
        Assert.IsFalse(overlay.InspectorShown);
        input.Click("play");
        yield return input.Done();
        Assert.AreNotEqual(clicks, doc.TextContent(doc.Element("clicks")), "the page has its input back");
    }

    [UnityTest]
    public IEnumerator OneOfTwoOverlaysHasIt()
    {
        // In front of the other, with nothing under the mouse on either.
        var second = new GameObject("Second page").AddComponent<RuinOverlay>();
        try
        {
            second.scale = 1;
            second.guiDepth = overlay.guiDepth - 1;
            yield return new WaitUntil(() => second.Document != null);
            input.Move(new Vector2(Screen.width - 5, 5));
            input.Press(Key.W, Key.LeftCtrl, Key.LeftShift);
            yield return input.Done();
            Assert.IsTrue(second.InspectorShown);
            Assert.IsFalse(overlay.InspectorShown);
            input.Press(Key.W, Key.LeftCtrl, Key.LeftShift);
            yield return input.Done();
            Assert.IsFalse(second.InspectorShown || overlay.InspectorShown);

            // A game's own menu opens one, which closes the other.
            second.InspectorShown = true;
            yield return null;
            overlay.InspectorShown = true;
            yield return null;
            Assert.IsTrue(overlay.InspectorShown);
            Assert.IsFalse(second.InspectorShown);
            input.Press(Key.Escape);
            input.Press(Key.Escape);
            yield return input.Done();
            Assert.IsFalse(overlay.InspectorShown, "the first Escape stops picking, the second closes it");
        }
        finally
        {
            Object.Destroy(second.gameObject);
        }
        yield return null;
    }

    [UnityTest]
    public IEnumerator TheSettingKeepsItShut()
    {
        overlay.inspector = false;
        try
        {
            yield return null;
            input.Press(Key.W, Key.LeftCtrl, Key.LeftShift);
            yield return input.Done();
            Assert.IsFalse(overlay.InspectorShown);
            overlay.InspectorShown = true;
            Assert.IsFalse(overlay.InspectorShown);
        }
        finally
        {
            overlay.inspector = true;
        }
    }
}
