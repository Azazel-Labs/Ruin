// As much of Unity's accessibility API as the Unity sample's PageReader.cs uses, with the rules Unity's has, so that it
// compiles and runs without Unity: what's an error in the console there is an exception here.

using System;
using System.Collections.Generic;

namespace UnityEngine
{
    public record struct Rect(float x, float y, float width, float height);

    public static class Application
    {
        public static bool isMobilePlatform;
    }
}

namespace UnityEngine.Accessibility
{
    public enum AccessibilityRole : byte
    {
        None, Button, Image, StaticText, SearchField, KeyboardKey, Header, TabBar, Slider, Toggle, Container, TextField,
        Dropdown, TabButton, ScrollView,
    }

    [Flags]
    public enum AccessibilityState : byte
    {
        None = 0, Disabled = 1, Selected = 2, Expanded = 4,
    }

    public sealed class AccessibilityNode
    {
        internal readonly List<AccessibilityNode> list = new();

        public string label, value, hint;
        public AccessibilityRole role;
        public AccessibilityState state;
        public Rect frame;
        public AccessibilityNode parent { get; internal set; }
        public IReadOnlyList<AccessibilityNode> children => list;

        public event Func<bool> invoked;
        public event Action incremented, decremented;
        public event Action<AccessibilityNode, bool> focusChanged;

        // What a reader does.
        public bool Invoke() => invoked();
        public void Increment() => incremented();
        public void Decrement() => decremented();
        public void Focus(bool on) => focusChanged(this, on);
    }

    public sealed class AccessibilityHierarchy
    {
        readonly List<AccessibilityNode> roots = new();
        readonly HashSet<AccessibilityNode> all = new();

        // How many times a node was added, moved or removed: what costs.
        public int Changes;

        public IReadOnlyList<AccessibilityNode> rootNodes => roots;

        public bool ContainsNode(AccessibilityNode node) => all.Contains(node);

        List<AccessibilityNode> In(AccessibilityNode parent)
        {
            if (parent != null && !all.Contains(parent))
            {
                throw new Exception("the parent isn't in the hierarchy");
            }
            return parent?.list ?? roots;
        }

        public AccessibilityNode AddNode(string label = null, AccessibilityNode parent = null) =>
            InsertNode(-1, label, parent);

        public AccessibilityNode InsertNode(int childIndex, string label = null, AccessibilityNode parent = null)
        {
            var node = new AccessibilityNode { label = label };
            Place(node, parent, childIndex);
            all.Add(node);
            return node;
        }

        void Place(AccessibilityNode node, AccessibilityNode parent, int index)
        {
            var list = In(parent);
            list.Insert(index < 0 || index > list.Count ? list.Count : index, node);
            node.parent = parent;
            Changes++;
        }

        public bool MoveNode(AccessibilityNode node, AccessibilityNode newParent, int newChildIndex = -1)
        {
            for (var up = newParent; up != null; up = up.parent)
            {
                if (up == node)
                {
                    throw new Exception("a node would be in itself");
                }
            }
            if (!In(node.parent).Remove(node))
            {
                throw new Exception("the node isn't in the hierarchy");
            }
            Place(node, newParent, newChildIndex);
            return true;
        }

        public void RemoveNode(AccessibilityNode node, bool removeChildren = true)
        {
            if (!removeChildren || !In(node.parent).Remove(node))
            {
                throw new Exception("the node isn't in the hierarchy");
            }
            Changes++;
            Forget(node);
        }

        void Forget(AccessibilityNode node)
        {
            all.Remove(node);
            node.list.ForEach(Forget);
        }
    }

    public sealed class NotificationDispatcher
    {
        public readonly List<string> Said = new();
        public AccessibilityNode Sent;

        public void SendAnnouncement(string announcement) => Said.Add(announcement);
        public void SendLayoutChanged(AccessibilityNode nodeToFocus = null) => Sent = nodeToFocus;
    }

    public static class AssistiveSupport
    {
        public static AccessibilityHierarchy activeHierarchy { get; set; }
        public static NotificationDispatcher notificationDispatcher { get; } = new();
    }
}
