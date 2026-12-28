// The page for screen readers, through Unity's own support for them: an AccessibilityNode for each thing on the page
// that's read. Unity hands them to Narrator on Windows, VoiceOver on macOS and iOS, and TalkBack on Android. Desktop
// readers came in 6000.3, and this needs its API: before that, the page isn't read.
//
// The C# bindings' tests (crates/ruin-capi/bindings/csharp/tests/UnityReader.cs) run it without Unity.

#if UNITY_6000_3_OR_NEWER
using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Accessibility;

namespace Ruin.Unity
{
    /// <summary>
    /// A page in Unity's accessibility hierarchy: the game's own when it has one active, else one it makes. The page's
    /// tree has all of a document's structure; Unity's readers step through nodes one by one, so this has what's worth
    /// a stop: controls, headings, pictures, a line of text whole, and the groups that have a name.
    /// </summary>
    sealed unsafe class PageReader
    {
        const uint User = 1;
        const ulong None = RuinNative.RUIN_NO_NODE;

        // What Unity is to have, in reading order, each after the one it's in.
        struct Item
        {
            public ulong Node, Parent;
            public string Label, Value, Hint;
            public AccessibilityRole Role;
            public AccessibilityState State;
            public Rect Frame;
            public uint Actions;
        }

        sealed class Entry
        {
            public AccessibilityNode Node;
            public uint Actions;
            // The pass that last wrote it.
            public int Seen;
            // How many of those in it have been placed in this pass.
            public int Placed;
        }

        AccessibilityHierarchy hierarchy;
        // Whether it was made here, not by the game or another page.
        bool made;
        Document doc;
        int pass;
        // The node the reader is on.
        ulong reading = None;
        // The node the page's focus was on when it was last looked at.
        ulong followed = None;
        readonly List<Item> items = new List<Item>();
        readonly Dictionary<ulong, Entry> entries = new Dictionary<ulong, Entry>();
        readonly HashSet<AccessibilityNode> staying = new HashSet<AccessibilityNode>();
        readonly List<ulong> gone = new List<ulong>();

        // The page's tree, during Sync.
        RuinAccessNode* nodes;
        int count;
        readonly List<int> firstChild = new List<int>();
        readonly List<int> nextSibling = new List<int>();

        public void Sync(Document page)
        {
            var active = AssistiveSupport.activeHierarchy;
            if (doc != page || hierarchy == null || (active != hierarchy && active != null))
            {
                // The first time, another page, or the game has shown readers another hierarchy.
                // The page before may be disposed already.
                Close(page);
                active = AssistiveSupport.activeHierarchy;
                doc = page;
                made = active == null;
                hierarchy = active ?? new AccessibilityHierarchy();
            }
            RuinAccessUpdate update;
            RuinException.Check(
                RuinNative.ruin_document_access_update(doc.Raw, User, &update), "ruin_document_access_update");
            bool changed = update.changed + update.removed > 0;
            if (changed)
            {
                Read();
                Write();
            }
            if (active == null)
            {
                // Once it's filled, so that the system gets it whole. Unity lets go of it when the reader is turned off.
                AssistiveSupport.activeHierarchy = hierarchy;
            }
            if (changed)
            {
                Follow(update.focus);
            }
            nuint announced;
            var said = RuinNative.ruin_document_access_announcements(doc.Raw, User, &announced);
            for (nuint i = 0; i < announced; i++)
            {
                AssistiveSupport.notificationDispatcher.SendAnnouncement(said[i].text.ToString());
            }
            nodes = null;
            count = 0;
            GC.KeepAlive(doc);
        }

        public void Close(Document page)
        {
            if (hierarchy != null)
            {
                pass++;
                staying.Clear();
                RemoveUnseen();
                if (made && AssistiveSupport.activeHierarchy == hierarchy && hierarchy.rootNodes.Count == 0)
                {
                    AssistiveSupport.activeHierarchy = null;
                }
            }
            if (doc != null && doc == page)
            {
                RuinNative.ruin_document_access_stop(doc.Raw, User);
                GC.KeepAlive(doc);
            }
            entries.Clear();
            hierarchy = null;
            doc = null;
            reading = followed = None;
        }

        // The page's focus has moved, by Tab or the page's own doing: the reader goes there too.
        void Follow(ulong focus)
        {
            // In an open list, it's on the option that the arrow keys are on.
            for (int i = 0; i < count; i++)
            {
                if (nodes[i].node == focus && nodes[i].active_descendant != None)
                {
                    focus = nodes[i].active_descendant;
                    break;
                }
            }
            if (focus == followed)
            {
                return;
            }
            followed = focus;
            if (focus != reading && entries.TryGetValue(focus, out var entry))
            {
                AssistiveSupport.notificationDispatcher.SendLayoutChanged(entry.Node);
            }
        }

        // The page's tree --------------------------------------------------------------------------------------------

        void Read()
        {
            nuint n;
            nodes = RuinNative.ruin_document_access_nodes(doc.Raw, User, &n);
            count = (int)n;
            firstChild.Clear();
            nextSibling.Clear();
            for (int i = 0; i < count; i++)
            {
                firstChild.Add(-1);
                nextSibling.Add(-1);
            }
            // From the last, so that each list starts with its first.
            for (int i = count - 1; i > 0; i--)
            {
                int parent = (int)nodes[i].parent_index;
                nextSibling[i] = firstChild[parent];
                firstChild[parent] = i;
            }
            items.Clear();
            if (count > 0)
            {
                AddChildren(0, None);
            }
        }

        void AddChildren(int of, ulong parent)
        {
            for (int c = firstChild[of]; c >= 0; c = nextSibling[c])
            {
                Add(c, parent);
            }
        }

        // A line of text is one stop, though parts of it are bold. What's between two links in it is one too.
        void AddLine(int of, ulong parent)
        {
            string text = "";
            // The first of the text not added yet, and where that text is.
            RuinAccessNode* from = null;
            var frame = default(Rect);
            for (int c = firstChild[of]; ; c = nextSibling[c])
            {
                bool more = c >= 0 && IsText(c);
                if (from != null && !more)
                {
                    // A full stop after a link is nothing to stop at.
                    if (HasWords(text))
                    {
                        bool whole = c < 0 && from == nodes + firstChild[of];
                        AddItem(whole ? nodes + of : from, parent, AccessibilityRole.StaticText, text.Trim());
                        if (!whole)
                        {
                            var item = items[items.Count - 1];
                            item.Frame = frame;
                            items[items.Count - 1] = item;
                        }
                    }
                    from = null;
                    text = "";
                }
                if (c < 0)
                {
                    return;
                }
                if (!more)
                {
                    Add(c, parent);
                    continue;
                }
                AddText(c, ref text);
                frame = from == null ? FrameOf(nodes + c) : Around(frame, FrameOf(nodes + c));
                from = from == null ? nodes + c : from;
            }
        }

        void Add(int i, ulong parent)
        {
            var n = nodes + i;
            var role = RoleOf(n);
            string name = n->name.ToString();
            if (role == AccessibilityRole.Dropdown || role == AccessibilityRole.TabBar)
            {
                AddItem(n, parent, role, name);
                // Unity has an open list's options, and a tab bar's tabs, right in it.
                if (role == AccessibilityRole.TabBar || n->expanded == RuinNative.RUIN_TRISTATE_TRUE)
                {
                    AddChildren(i, n->node);
                }
            }
            else if (role != AccessibilityRole.Container)
            {
                // It says what's in it: only what the user can act on in there is worth a stop of its own, after it.
                if (role != AccessibilityRole.None || name.Length > 0)
                {
                    AddItem(n, parent, role, name);
                }
                AddControls(i, parent);
            }
            else if (firstChild[i] >= 0 && IsLine(n->role))
            {
                AddLine(i, parent);
            }
            else if (firstChild[i] < 0)
            {
                if (name.Length > 0)
                {
                    AddItem(n, parent, AccessibilityRole.StaticText, name);
                }
            }
            else if (name.Length > 0 && !IsIn(i, RuinNative.RUIN_ROLE_COMBO_BOX))
            {
                AddItem(n, parent, AccessibilityRole.Container, name);
                AddChildren(i, n->node);
            }
            else
            {
                // A group with no name tells the user nothing.
                AddChildren(i, parent);
            }
        }

        void AddControls(int of, ulong parent)
        {
            const uint acts = RuinNative.RUIN_ACCESS_CAN_CLICK | RuinNative.RUIN_ACCESS_CAN_SET_VALUE
                | RuinNative.RUIN_ACCESS_CAN_INCREMENT;
            for (int c = firstChild[of]; c >= 0; c = nextSibling[c])
            {
                if ((nodes[c].actions & acts) != 0)
                {
                    Add(c, parent);
                }
                else
                {
                    AddControls(c, parent);
                }
            }
        }

        void AddItem(RuinAccessNode* n, ulong parent, AccessibilityRole role, string label)
        {
            items.Add(new Item
            {
                Node = n->node,
                Parent = parent,
                Label = label,
                Value = ValueOf(n),
                Hint = HintOf(n),
                Role = role,
                State = StateOf(n, role),
                Frame = FrameOf(n),
                Actions = n->actions,
            });
        }

        bool IsIn(int i, uint role)
        {
            while (i > 0)
            {
                i = (int)nodes[i].parent_index;
                if (nodes[i].role == role)
                {
                    return true;
                }
            }
            return false;
        }

        // From the top left of the screen, as Unity's readers have it.
        static Rect FrameOf(RuinAccessNode* n) => new Rect(n->x, n->y, n->width, n->height);

        static Rect Around(Rect a, Rect b)
        {
            float x = Math.Min(a.x, b.x), y = Math.Min(a.y, b.y);
            return new Rect(
                x, y, Math.Max(a.x + a.width, b.x + b.width) - x, Math.Max(a.y + a.height, b.y + b.height) - y);
        }

        // Whether what's in it reads as one line.
        static bool IsLine(uint role)
        {
            switch (role)
            {
                case RuinNative.RUIN_ROLE_PARAGRAPH:
                case RuinNative.RUIN_ROLE_LIST_ITEM:
                case RuinNative.RUIN_ROLE_CELL:
                case RuinNative.RUIN_ROLE_GRID_CELL:
                case RuinNative.RUIN_ROLE_COLUMN_HEADER:
                case RuinNative.RUIN_ROLE_ROW_HEADER:
                case RuinNative.RUIN_ROLE_DEFINITION:
                case RuinNative.RUIN_ROLE_STATUS:
                case RuinNative.RUIN_ROLE_ALERT:
                case RuinNative.RUIN_ROLE_TIMER:
                    return true;
                default:
                    return IsInline(role);
            }
        }

        static bool IsInline(uint role)
        {
            switch (role)
            {
                case RuinNative.RUIN_ROLE_STATIC_TEXT:
                case RuinNative.RUIN_ROLE_CODE:
                case RuinNative.RUIN_ROLE_EMPHASIS:
                case RuinNative.RUIN_ROLE_STRONG:
                case RuinNative.RUIN_ROLE_TERM:
                    return true;
                default:
                    return false;
            }
        }

        // Whether it's text, all of it, with nothing to press in it.
        bool IsText(int i)
        {
            if (!IsInline(nodes[i].role) || (nodes[i].actions & RuinNative.RUIN_ACCESS_CAN_CLICK) != 0)
            {
                return false;
            }
            for (int c = firstChild[i]; c >= 0; c = nextSibling[c])
            {
                if (!IsText(c))
                {
                    return false;
                }
            }
            return true;
        }

        static bool HasWords(string text)
        {
            foreach (char c in text)
            {
                if (char.IsLetterOrDigit(c) || char.IsSurrogate(c) || char.IsSymbol(c))
                {
                    return true;
                }
            }
            return false;
        }

        void AddText(int i, ref string text)
        {
            if (firstChild[i] >= 0)
            {
                for (int c = firstChild[i]; c >= 0; c = nextSibling[c])
                {
                    AddText(c, ref text);
                }
                return;
            }
            string more = nodes[i].name.ToString();
            // The space between two words may be in neither.
            bool apart = text.Length > 0 && more.Length > 0 && !char.IsWhiteSpace(text[text.Length - 1])
                && char.IsLetterOrDigit(more[0]);
            text += apart ? " " + more : more;
        }

        // Container is also for what Unity has no role for: Add decides what becomes of it.
        static AccessibilityRole RoleOf(RuinAccessNode* n)
        {
            switch (n->role)
            {
                case RuinNative.RUIN_ROLE_STATIC_TEXT:
                case RuinNative.RUIN_ROLE_LABEL:
                case RuinNative.RUIN_ROLE_MATH:
                    return AccessibilityRole.StaticText;
                case RuinNative.RUIN_ROLE_HEADING:
                    return AccessibilityRole.Header;
                case RuinNative.RUIN_ROLE_BUTTON:
                case RuinNative.RUIN_ROLE_LINK:
                case RuinNative.RUIN_ROLE_LIST_BOX_OPTION:
                case RuinNative.RUIN_ROLE_MENU_ITEM:
                    return AccessibilityRole.Button;
                case RuinNative.RUIN_ROLE_CHECK_BOX:
                case RuinNative.RUIN_ROLE_SWITCH:
                case RuinNative.RUIN_ROLE_RADIO_BUTTON:
                case RuinNative.RUIN_ROLE_MENU_ITEM_CHECK_BOX:
                case RuinNative.RUIN_ROLE_MENU_ITEM_RADIO:
                    return AccessibilityRole.Toggle;
                case RuinNative.RUIN_ROLE_SLIDER:
                    return AccessibilityRole.Slider;
                case RuinNative.RUIN_ROLE_SEARCH_INPUT:
                    return AccessibilityRole.SearchField;
                case RuinNative.RUIN_ROLE_TEXT_INPUT:
                case RuinNative.RUIN_ROLE_MULTILINE_TEXT_INPUT:
                case RuinNative.RUIN_ROLE_PASSWORD_INPUT:
                case RuinNative.RUIN_ROLE_EMAIL_INPUT:
                case RuinNative.RUIN_ROLE_URL_INPUT:
                case RuinNative.RUIN_ROLE_PHONE_NUMBER_INPUT:
                case RuinNative.RUIN_ROLE_SPIN_BUTTON:
                    return AccessibilityRole.TextField;
                case RuinNative.RUIN_ROLE_COMBO_BOX:
                    return AccessibilityRole.Dropdown;
                case RuinNative.RUIN_ROLE_TAB_LIST:
                    return AccessibilityRole.TabBar;
                case RuinNative.RUIN_ROLE_TAB:
                    return AccessibilityRole.TabButton;
                case RuinNative.RUIN_ROLE_IMAGE:
                case RuinNative.RUIN_ROLE_CANVAS:
                    // Windows never tells an image that it was pressed.
                    return (n->actions & RuinNative.RUIN_ACCESS_CAN_CLICK) != 0
                        ? AccessibilityRole.Button : AccessibilityRole.Image;
                case RuinNative.RUIN_ROLE_PROGRESS_BAR:
                case RuinNative.RUIN_ROLE_METER:
                case RuinNative.RUIN_ROLE_SCROLLBAR:
                case RuinNative.RUIN_ROLE_SEPARATOR:
                    return AccessibilityRole.None;
                default:
                    return (n->actions & RuinNative.RUIN_ACCESS_CAN_CLICK) != 0
                        ? AccessibilityRole.Button : AccessibilityRole.Container;
            }
        }

        static string ValueOf(RuinAccessNode* n)
        {
            string value = n->value.ToString();
            if (value.Length == 0 && !double.IsNaN(n->number))
            {
                value = n->number.ToString("0.###", System.Globalization.CultureInfo.InvariantCulture);
            }
            // Unity has a toggle on or off.
            return value.Length == 0 && n->@checked == RuinNative.RUIN_TRISTATE_MIXED ? "mixed" : value;
        }

        static string HintOf(RuinAccessNode* n)
        {
            string hint = n->description.ToString();
            string called = n->role_description.ToString();
            if (called.Length > 0)
            {
                hint = hint.Length > 0 ? called + ", " + hint : called;
            }
            return hint.Length > 0 || n->value.len > 0 ? hint : n->placeholder.ToString();
        }

        static AccessibilityState StateOf(RuinAccessNode* n, AccessibilityRole role)
        {
            var state = AccessibilityState.None;
            if ((n->states & RuinNative.RUIN_ACCESS_STATE_DISABLED) != 0)
            {
                state |= AccessibilityState.Disabled;
            }
            const uint yes = RuinNative.RUIN_TRISTATE_TRUE;
            if (n->@checked == yes || n->pressed == yes || n->selected == yes || n->current.len > 0)
            {
                state |= AccessibilityState.Selected;
            }
            if (role == AccessibilityRole.Dropdown && n->expanded == yes)
            {
                state |= AccessibilityState.Expanded;
            }
            return state;
        }

        // Unity's hierarchy ------------------------------------------------------------------------------------------

        void Write()
        {
            pass++;
            staying.Clear();
            foreach (var item in items)
            {
                if (entries.TryGetValue(item.Node, out var entry))
                {
                    entry.Seen = pass;
                    staying.Add(entry.Node);
                }
            }
            // Before the rest, so that nothing has to move to let them go; but for a group that others are to come out of.
            RemoveUnseen();
            // The page's nodes stay together among the game's.
            int first = hierarchy.rootNodes.Count;
            for (int i = 0; i < hierarchy.rootNodes.Count; i++)
            {
                if (HasStaying(hierarchy.rootNodes[i]))
                {
                    first = i;
                    break;
                }
            }
            int placed = first;
            foreach (var item in items)
            {
                Entry parent = null;
                if (item.Parent != None)
                {
                    parent = entries[item.Parent];
                }
                int at = parent != null ? parent.Placed++ : placed++;
                var siblings = parent != null ? parent.Node.children : hierarchy.rootNodes;
                if (!entries.TryGetValue(item.Node, out var entry))
                {
                    entry = new Entry { Node = hierarchy.InsertNode(at, item.Label, parent?.Node) };
                    entries.Add(item.Node, entry);
                    staying.Add(entry.Node);
                    Listen(entry, item.Node);
                }
                else if (at >= siblings.Count || siblings[at] != entry.Node)
                {
                    hierarchy.MoveNode(entry.Node, parent?.Node, at);
                }
                entry.Seen = pass;
                entry.Placed = 0;
                entry.Actions = item.Actions;
                // Unity passes on only what differs.
                var node = entry.Node;
                node.label = item.Label;
                node.value = item.Value;
                node.hint = item.Hint;
                node.role = item.Role;
                node.state = item.State;
                node.frame = item.Frame;
            }
            RemoveUnseen();
        }

        // Whether it, or one in it, is still on the page.
        bool HasStaying(AccessibilityNode node)
        {
            if (staying.Contains(node))
            {
                return true;
            }
            foreach (var child in node.children)
            {
                if (HasStaying(child))
                {
                    return true;
                }
            }
            return false;
        }

        void RemoveUnseen()
        {
            gone.Clear();
            foreach (var pair in entries)
            {
                if (pair.Value.Seen != pass)
                {
                    gone.Add(pair.Key);
                }
            }
            foreach (ulong node in gone)
            {
                var entry = entries[node];
                if (HasStaying(entry.Node))
                {
                    continue;
                }
                entries.Remove(node);
                // What was in one that's gone went with it.
                if (hierarchy.ContainsNode(entry.Node))
                {
                    hierarchy.RemoveNode(entry.Node);
                }
            }
        }

        // What the reader asks for -----------------------------------------------------------------------------------

        void Listen(Entry entry, ulong node)
        {
            entry.Node.invoked += () =>
            {
                bool click = (entry.Actions & RuinNative.RUIN_ACCESS_CAN_CLICK) != 0;
                // A phone also taps the middle of the node, which the page takes as any other tap.
                return Application.isMobilePlatform
                    || Act(node, click ? RuinNative.RUIN_ACCESS_ACTION_CLICK : RuinNative.RUIN_ACCESS_ACTION_FOCUS);
            };
            entry.Node.incremented += () => Act(node, RuinNative.RUIN_ACCESS_ACTION_INCREMENT);
            entry.Node.decremented += () => Act(node, RuinNative.RUIN_ACCESS_ACTION_DECREMENT);
            entry.Node.focusChanged += (_, on) =>
            {
                if (!on)
                {
                    reading = reading == node ? None : reading;
                    return;
                }
                reading = node;
                Act(node, RuinNative.RUIN_ACCESS_ACTION_SCROLL_INTO_VIEW);
                // On a computer, keys go to what's being read, so it has the page's focus. On a phone that would open
                // the keyboard over each field the user passes.
                if (!Application.isMobilePlatform && (entry.Actions & RuinNative.RUIN_ACCESS_CAN_FOCUS) != 0)
                {
                    Act(node, RuinNative.RUIN_ACCESS_ACTION_FOCUS);
                }
            };
        }

        bool Act(ulong node, uint action)
        {
            if (doc == null)
            {
                return false;
            }
            uint outcome = RuinNative.ruin_document_access_action(doc.Raw, User, node, action, null, 0);
            GC.KeepAlive(doc);
            return outcome != RuinNative.RUIN_OUTCOME_IGNORED;
        }
    }
}
#endif
