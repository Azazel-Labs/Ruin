// The Unity sample's page for screen readers (PageReader.cs), over the real library and a stand-in for Unity.

using System;
using System.Collections.Generic;
using System.Linq;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.Accessibility;
using static Ruin.RuinNative;

static unsafe partial class Program
{
    const string Settings = @"<title>Settings</title><body>
<h1 id=""title"">Sound <b>and</b> picture</h1>
<p id=""help"">Press <b>Tab</b> to move, <a href=""#x"" id=""more"">or read more</a>.</p>
<p>All of <b>this</b> is one line.</p>
<div><div><button id=""save"" aria-describedby=""said""><img alt=""""><span>Save</span></button></div></div>
<label>Name <input id=""name"" placeholder=""Ann""></label>
<input id=""volume"" type=""range"" aria-label=""Volume"" min=""0"" max=""10"" value=""4"">
<input id=""mute"" type=""checkbox"" aria-label=""Mute"" checked>
<select id=""size"" aria-label=""Size""><option>Small<option selected>Large</select>
<ul id=""list"" aria-label=""Players""><li id=""ann"">Ann</li><li id=""bo"">Bo</li><li id=""cy"">Cy</li></ul>
<div role=""tablist"" aria-label=""Pages""><button role=""tab"" aria-selected=""true"">One</button><button role=""tab"">Two</button></div>
<progress aria-label=""Loading"" value=""0.5""></progress>
<p id=""said"" role=""status"">Idle</p>
</body>";

    // Each node on a line of its own, those in it further in.
    static string Written(IEnumerable<AccessibilityNode> nodes, string indent = "") => string.Concat(nodes.Select(n =>
        $"{indent}{n.role} \"{n.label}\"" + (string.IsNullOrEmpty(n.value) ? "" : $" = {n.value}")
        + (string.IsNullOrEmpty(n.hint) ? "" : $" ({n.hint})")
        + (n.state == AccessibilityState.None ? "" : $" [{n.state}]") + "\n" + Written(n.children, indent + "  ")));

    static AccessibilityNode Find(IEnumerable<AccessibilityNode> nodes, string label) =>
        nodes.Select(n => n.label == label ? n : Find(n.children, label)).FirstOrDefault(n => n != null);

    static void Same(string found, string expected)
    {
        expected = expected.Replace("\r", "");
        Check(found == expected, $"found\n{found}\nnot\n{expected}");
    }

    static void Read(string html, Action<Document, PageReader, Action> test)
    {
        Application.isMobilePlatform = false;
        AssistiveSupport.notificationDispatcher.Said.Clear();
        AssistiveSupport.notificationDispatcher.Sent = null;
        using var doc = Document.FromHtml(html);
        var reader = new PageReader();
        void Frame()
        {
            doc.Update(640, 960, 1);
            reader.Sync(doc);
        }
        try
        {
            Frame();
            test(doc, reader, Frame);
            reader.Close(doc);
        }
        finally
        {
            AssistiveSupport.activeHierarchy = null;
        }
    }

    static void ReaderFinds() => Read(Settings, (doc, reader, frame) =>
    {
        var nodes = AssistiveSupport.activeHierarchy.rootNodes;
        Same(Written(nodes), @"Header ""Sound and picture""
StaticText ""Press Tab to move,""
Button ""or read more""
StaticText ""All of this is one line.""
Button ""Save"" (Idle)
StaticText ""Name""
TextField ""Name"" (Ann)
Slider ""Volume"" = 4
Toggle ""Mute"" [Selected]
Dropdown ""Size"" = Large
Container ""Players""
  StaticText ""Ann""
  StaticText ""Bo""
  StaticText ""Cy""
TabBar ""Pages""
  TabButton ""One"" [Selected]
  TabButton ""Two""
None ""Loading"" = 0.5
StaticText ""Idle""
");
        var save = Find(nodes, "Save");
        var at = doc.ElementRect(doc.Element("save"));
        Check(Math.Abs(save.frame.x - at.x) + Math.Abs(save.frame.y - at.y) < 0.1 && Math.Abs(save.frame.width - at.width) < 0.1,
            $"Save is at {save.frame}, not {at.x} {at.y} {at.width} {at.height}");
    });

    static void ReaderFollows() => Read(Settings, (doc, reader, frame) =>
    {
        var hierarchy = AssistiveSupport.activeHierarchy;
        var bo = Find(hierarchy.rootNodes, "Bo");
        int before = hierarchy.Changes;
        frame();
        doc.SetText(doc.Element("said"), "Saved");
        frame();
        Check(hierarchy.Changes == before, "no node moves for a text that changed");
        Check(AssistiveSupport.notificationDispatcher.Said.SequenceEqual(new[] { "Saved" }), "the status is announced");
        Check(Find(hierarchy.rootNodes, "Saved") != null, "and is read");

        doc.SetAttribute(doc.Element("ann"), "hidden", "");
        frame();
        Check(hierarchy.Changes == before + 1, $"{hierarchy.Changes - before} changes, for one that went");
        var players = Find(hierarchy.rootNodes, "Players");
        Check(Written(players.children) == "StaticText \"Bo\"\nStaticText \"Cy\"\n", Written(players.children));
        Check(players.children[0] == bo, "the others are the same nodes");

        // The group loses its name, and those in it come out in its place; then it has one again.
        string whole = Written(hierarchy.rootNodes);
        doc.SetAttribute(doc.Element("list"), "aria-label", "");
        frame();
        Check(Find(hierarchy.rootNodes, "Players") == null && hierarchy.rootNodes.Contains(bo), "out of the group");
        doc.SetAttribute(doc.Element("list"), "aria-label", "Players");
        frame();
        Same(Written(hierarchy.rootNodes), whole);

        reader.Close(doc);
        Check(AssistiveSupport.activeHierarchy == null && hierarchy.rootNodes.Count == 0, "nothing is left");
        frame();
        Same(Written(AssistiveSupport.activeHierarchy.rootNodes), whole);
    });

    // As when a page is saved while the game runs: the one before is disposed by then.
    static void ReaderReloads()
    {
        var reader = new PageReader();
        try
        {
            using (var before = Document.FromHtml("<button>Before</button>"))
            {
                before.Update(640, 960, 1);
                reader.Sync(before);
            }
            using var after = Document.FromHtml("<button>After</button>");
            after.Update(640, 960, 1);
            reader.Sync(after);
            Same(Written(AssistiveSupport.activeHierarchy.rootNodes), "Button \"After\"\n");
            reader.Close(after);
        }
        finally
        {
            AssistiveSupport.activeHierarchy = null;
        }
    }

    static void ReaderActs() => Read(Settings, (doc, reader, frame) =>
    {
        var nodes = AssistiveSupport.activeHierarchy.rootNodes;
        var sent = AssistiveSupport.notificationDispatcher;
        doc.SetEventLog(true);
        ulong save = doc.Element("save");
        Check(Find(nodes, "Save").Invoke(), "Save takes a press");
        Check(doc.Events().Any(e => e.node == save && e.kind == RUIN_EVENT_ACTIVATED), "and is activated");
        Find(nodes, "Volume").Increment();
        Find(nodes, "Mute").Invoke();
        frame();
        Check(Find(nodes, "Volume").value == "5", Find(nodes, "Volume").value);
        Check(Find(nodes, "Mute").state == AccessibilityState.None, "Mute is off");

        // Reading a field gives it the keyboard, and the reader isn't told to go where it is.
        sent.Sent = null;
        var name = nodes.First(n => n.role == AccessibilityRole.TextField);
        name.Focus(true);
        frame();
        doc.Text("Bo");
        frame();
        Check(name.value == "Bo", $"the field has {name.value}");
        Check(sent.Sent == null, "the reader stays");
        // Tab moves the reader.
        doc.Key("Tab", "Tab", RuinPress.Down);
        frame();
        Check(sent.Sent == Find(nodes, "Volume"), $"the reader goes to {sent.Sent?.label}");

        // A select's list opens, and its options are in it.
        var size = Find(nodes, "Size");
        size.Invoke();
        frame();
        Check((size.state & AccessibilityState.Expanded) != 0, "open");
        Same(Written(size.children), "Button \"Small\"\nButton \"Large\" [Selected]\n");
        ruin_document_focus(doc.Raw, 1, doc.Element("size"));
        doc.Key("ArrowUp", "ArrowUp", RuinPress.Down);
        frame();
        Check(sent.Sent == Find(size.children, "Small"), $"the arrow keys take the reader to {sent.Sent?.label}");
        Find(size.children, "Small").Invoke();
        frame();
        Check(size.value == "Small" && size.children.Count == 0, Written(new[] { size }));

        // A phone taps as well, so the node leaves the press to that, and a field passed over opens no keyboard.
        Application.isMobilePlatform = true;
        doc.Blur();
        doc.Events();
        Check(Find(nodes, "Save").Invoke() && !doc.Events().Any(e => e.kind == RUIN_EVENT_ACTIVATED), "one press, not two");
        name.Focus(true);
        RuinTextInput input;
        Check(!ruin_document_text_input(doc.Raw, &input), "no keyboard");
    });

    static void ReaderShares()
    {
        var game = new AccessibilityHierarchy();
        game.AddNode("Before");
        AssistiveSupport.activeHierarchy = game;
        Read("<h1>Top</h1><p id=x>One</p>", (doc, reader, frame) =>
        {
            const string both = "None \"Before\"\nHeader \"Top\"\nStaticText \"One\"\nNone \"After\"\n";
            game.AddNode("After");
            Same(Written(game.rootNodes), both);
            doc.SetAttribute(doc.Element("x"), "hidden", "");
            frame();
            Same(Written(game.rootNodes), both.Replace("StaticText \"One\"\n", ""));

            // The game shows another screen.
            var other = new AccessibilityHierarchy();
            AssistiveSupport.activeHierarchy = other;
            frame();
            Same(Written(game.rootNodes), "None \"Before\"\nNone \"After\"\n");
            Same(Written(other.rootNodes), "Header \"Top\"\n");
            reader.Close(doc);
            Check(AssistiveSupport.activeHierarchy == other && other.rootNodes.Count == 0, "the game's stays");
        });
    }
}
