// What Unity gives a screen reader of a page (PageReader.cs). The editor has no reader, but the component fills Unity's
// hierarchy for its Hierarchy Viewer, so that's what is looked at. The HUD's page may be in it too. They run as HudTests do.

#if UNITY_6000_3_OR_NEWER
using System.Collections;
using System.Collections.Generic;
using System.Linq;
using NUnit.Framework;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.Accessibility;
using UnityEngine.TestTools;

public sealed class ReaderTests
{
    GameObject thing;

    [TearDown]
    public void TearDown() => Object.DestroyImmediate(thing);

    static IEnumerable<AccessibilityNode> All(IEnumerable<AccessibilityNode> nodes) =>
        nodes.SelectMany(n => new[] { n }.Concat(All(n.children)));

    static AccessibilityNode Find(string label) =>
        All(AssistiveSupport.activeHierarchy.rootNodes).FirstOrDefault(n => n.label == label);

    [UnityTest]
    public IEnumerator AReaderFindsThePage()
    {
        thing = new GameObject("page");
        var page = thing.AddComponent<BoundPage>();
        thing.GetComponent<RuinOverlay>().scale = 1;
        page.Items.Add(new BoundPage.Item { Name = "Lamp", price = 12 });
        yield return null;
        yield return null;
        var buy = Find("Buy");
        Assert.IsNotNull(buy, string.Join(", ", All(AssistiveSupport.activeHierarchy.rootNodes).Select(n => n.label)));
        Assert.AreEqual(AccessibilityRole.Button, buy.role);
        Assert.Greater(buy.frame.width, 0);
        Assert.IsNotNull(Find("Lamp 12;"));

        // The button stays the same node while the text beside it changes.
        page.Items[0].price = 10;
        yield return null;
        yield return null;
        Assert.IsNotNull(Find("Lamp 10;"));
        Assert.AreSame(buy, Find("Buy"));

        Object.DestroyImmediate(thing);
        Assert.IsTrue(AssistiveSupport.activeHierarchy == null || Find("Buy") == null, "its nodes go with it");
    }
}
#endif
