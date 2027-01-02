// Several pages over the game: which of them an input is for, and what's left for the game and the controls behind them.
//
// The pointer is the page's in front that covers it. Keys and the gamepad go to one page, the one the player is on, and what it
// has no use for presses the others' buttons that have an `accesskey`: a HUD made of three pages hears its keys as one.

using System;
using System.Collections.Generic;
using UnityEngine;

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        [Tooltip("What the page keeps from what's behind it: the game, Unity's own UI and other pages. Shown: clicks on what it " +
            "shows, and everywhere when its body has a background. Everywhere: all of them, as a window does. Nothing: none, " +
            "for a page that only watches.")]
        public RuinTakes takesInput = RuinTakes.Shown;

        /// <summary>Whether any page over the screen took the pointer's last move or press.</summary>
        public static bool AnyPointerTaken => overlays.Exists(o => o.PointerTaken);

        /// <summary>Whether any page over the screen took the last key or text.</summary>
        public static bool AnyKeyboardTaken => overlays.Exists(o => o.KeyboardTaken);

        /// <summary>
        /// Whether the page would keep a click at <paramref name="screen"/>, in pixels from the bottom left as Unity's mouse is,
        /// or lets it by to what's behind it. Unity's own UI is asked by itself: a page keeps its clicks from it.
        /// </summary>
        public bool Covers(Vector2 screen) =>
            isActiveAndEnabled && Document != null && Document.Covers(screen.x, Screen.height - screen.y);

        /// <summary>What to do as a page's component starts: the part of the package for Unity's own UI, where that's installed.</summary>
        internal static Action<RuinOverlay> Started;

        static readonly List<RuinOverlay> order = new List<RuinOverlay>();
        // The keys that a page took this frame, by their places from the end of what each page has of them, and the buttons.
        static readonly HashSet<int> takenKeys = new HashSet<int>();
        static readonly HashSet<(int device, uint button)> takenButtons = new HashSet<(int, uint)>();
        static unsafe RuinFocusDomain* focus;
        static int readFrame = -1, keysRead;

        Document told;
        RuinTakes toldTakes;
        // Whether this page has the keyboard and the gamepad, and whether a page that's a window is in front of it.
        bool hasKeyboard, behindWindow;
        // The mouse is another page's, and the buttons that went down on this one.
        bool mouseElsewhere;
        uint mouseDown;
        readonly HashSet<int> fingersElsewhere = new HashSet<int>();

        // A page that only watches has all of the input, whoever it's for.
        bool Watches => takesInput == RuinTakes.Nothing;

        bool HearsAll => hasKeyboard || Watches;

        // Reads this frame's input for every page, once: the page that has the keyboard first, so that the others know what's
        // left of it.
        static void ReadPages()
        {
            if (readFrame == Time.frameCount)
            {
                return;
            }
            readFrame = Time.frameCount;
            takenKeys.Clear();
            takenButtons.Clear();
            order.Clear();
            order.AddRange(overlays);
            foreach (var page in order)
            {
                try
                {
                    page.BeginFrame();
                }
                catch (Exception e)
                {
                    // One page's. The others go on.
                    Debug.LogException(e, page);
                }
            }
            order.RemoveAll(o => o.Document == null);
            order.Sort((a, b) => a == b ? 0 : a.InFrontOf(b) ? -1 : 1);
            RuinOverlay keyboard = ChooseKeyboardPage();
            if (keyboard != null)
            {
                order.Remove(keyboard);
                order.Insert(0, keyboard);
            }
            uint height = (uint)Mathf.Max(Screen.height, 1);
            foreach (var page in order.ToArray())
            {
                if (page != null && page.Document != null && page.HasInput(page.Document))
                {
                    page.ReadInput(page.Document, height);
                }
            }
        }

        // A key as IMGUI has it, which every page is called with, in no order of theirs: the first of them hands it to all.
        void ReadKeyOnPages(Event e)
        {
            if (overlays[0] != this)
            {
                return;
            }
            bool taken = false;
            keysRead++;
            foreach (var page in order.ToArray())
            {
                if (page != null && page.isActiveAndEnabled && page.Document != null && !page.InspectedElsewhere)
                {
                    taken |= page.ReadKey(page.Document, e, keysRead);
                }
            }
            if (taken)
            {
                // The game's own IMGUI doesn't have it as well.
                e.Use();
            }
        }

        // The page the player is on: the one in front that's a window, or has their focus, or else the one in front.
        static unsafe RuinOverlay ChooseKeyboardPage()
        {
            RuinOverlay chosen = null, front = null;
            bool behind = false;
            foreach (var page in order)
            {
                page.hasKeyboard = false;
                page.behindWindow = behind;
                if (page.Watches)
                {
                    continue;
                }
                front ??= page;
                if (page.Inspected)
                {
                    chosen = page;
                }
                bool window = page.takesInput == RuinTakes.Everywhere;
                if (!behind && chosen == null
                    && (window || RuinNative.ruin_document_focused(page.Document.Raw, 1) != RuinNative.RUIN_NO_NODE))
                {
                    chosen = page;
                }
                behind |= window;
            }
            chosen ??= front;
            if (chosen != null)
            {
                chosen.hasKeyboard = true;
            }
            return chosen;
        }

        // A lower guiDepth is drawn over a higher, and of two alike, the one that came later.
        bool InFrontOf(RuinOverlay other) =>
            guiDepth != other.guiDepth ? guiDepth < other.guiDepth : overlays.IndexOf(this) > overlays.IndexOf(other);

        bool IsBehindAt(Vector2 screen) =>
            !Watches && !Inspected && overlays.Exists(o => o != this && o.InFrontOf(this) && o.Covers(screen));

        // Tells a page that has just opened of its place among the others, and any what it keeps.
        unsafe void TellPage(Document doc)
        {
            if (doc != told)
            {
                if (focus == null)
                {
                    focus = RuinNative.ruin_focus_domain_new();
                }
                // One of the pages has the player's focus, as one of a page's elements does.
                RuinException.Check(
                    RuinNative.ruin_document_join_focus_domain(doc.Raw, focus), "ruin_document_join_focus_domain");
                GC.KeepAlive(doc);
                doc.SetTakes(takesInput);
            }
            else if (toldTakes != takesInput)
            {
                doc.SetTakes(takesInput);
            }
            (told, toldTakes) = (doc, takesInput);
        }

        // A key of the keyboard went down, `place` from the end of what this frame had. Returns what the page did with it.
        RuinResponse KeyIn(Document doc, int place, string key, string code, RuinPress press, uint keyMods)
        {
            if (HearsAll || OpensInspector(key, press == RuinPress.Down, keyMods))
            {
                var response = doc.Key(key, code, press, keyMods);
                if (response.taken != 0)
                {
                    takenKeys.Add(place);
                }
                return response;
            }
            if (press == RuinPress.Down && !behindWindow && !takenKeys.Contains(place))
            {
                var response = doc.AccessKey(key, code, keyMods);
                if (response.taken != 0)
                {
                    takenKeys.Add(place);
                }
                return response;
            }
            // One that went down while the page had the keyboard comes up on it.
            return press == RuinPress.Up ? doc.Key(key, code, press, keyMods) : default;
        }

        void ButtonIn(Document doc, int device, uint button, RuinPress press)
        {
            if (press == RuinPress.Up || (HearsAll && gamepad))
            {
                if (doc.PadButton(button, press).taken != 0)
                {
                    takenButtons.Add((device, button));
                }
            }
            else if (!behindWindow && !takenButtons.Contains((device, button)) && doc.AccessPadButton(button).taken != 0)
            {
                takenButtons.Add((device, button));
            }
        }
    }
}
