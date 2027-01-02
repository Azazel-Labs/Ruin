// Ruin's inspector over the page, in the editor and in development builds: what each element is, where its styles come
// from, what frames cost and why, and what one draws. It has the page's input first, and it's drawn over the page. It
// needs a ruin_capi built with it, as sync.py does unless it's told not to.

using System;
using System.Collections.Generic;
using System.IO;
using UnityEngine;

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        [Tooltip("In the editor and in development builds, Ctrl+Shift+W opens Ruin's inspector over the page.")]
        public bool inspector = true;

        static readonly List<RuinOverlay> overlays = new List<RuinOverlay>();
        // The overlay whose inspector was open last, and the last frame it was: the others get no input meanwhile, nor in
        // the frame of the key that closed it.
        static RuinOverlay inspected;
        static int inspectedFrame = -2;

        bool inspectorEnabled, inputElsewhere;
        RuinPicture panel;

        /// <summary>
        /// Whether Ruin's inspector is open over the page: set it from a debug menu, say, where there's no keyboard.
        /// Opening one closes another overlay's. It stays closed in a release build, where the library has none, and
        /// where <see cref="inspector"/> is off.
        /// </summary>
        public unsafe bool InspectorShown
        {
            get
            {
                bool shown = Document != null && RuinNative.ruin_document_inspector(Document.Raw) != null;
                GC.KeepAlive(Document);
                return shown;
            }
            set
            {
                EnableInspector();
                if (!inspectorEnabled || value == InspectorShown)
                {
                    return;
                }
                if (value)
                {
                    foreach (var other in overlays)
                    {
                        if (other != this)
                        {
                            other.InspectorShown = false;
                        }
                    }
                    inspected = this;
                }
                RuinException.Check(
                    RuinNative.ruin_document_show_inspector(Document.Raw, value), "ruin_document_show_inspector");
                GC.KeepAlive(Document);
            }
        }

        void OnEnable() => overlays.Add(this);

        void OnDisable()
        {
            overlays.Remove(this);
            // Nothing is there to read until the page is shown again.
            CloseAccess();
        }

        // Lets the page open one, or not, as `inspector` says now.
        unsafe void EnableInspector()
        {
            bool enable = Document != null && inspector && Debug.isDebugBuild && RuinNative.ruin_inspector_available();
            if (Document != null && enable != inspectorEnabled)
            {
                inspectorEnabled = enable;
                RuinException.Check(
                    RuinNative.ruin_document_enable_inspector(Document.Raw, enable), "ruin_document_enable_inspector");
                GC.KeepAlive(Document);
            }
        }

        // Whether another overlay's inspector has the input.
        bool InspectedElsewhere =>
            inspected != null && inspected != this && inspectedFrame >= Time.frameCount - 1;

        // Whether the page gets this frame's input. It lets go of what it had when an inspector over another opens.
        bool HasInput(Document doc)
        {
            bool elsewhere = InspectedElsewhere;
            if (elsewhere)
            {
                if (!inputElsewhere)
                {
                    doc.Blur();
                }
                ReleaseKeys();
                PointerTaken = false;
                KeyboardTaken = false;
            }
            inputElsewhere = elsewhere;
            return !elsewhere;
        }

        // Whether the inspector over this page has the input.
        bool Inspected => inspected == this && inspectedFrame >= Time.frameCount - 1;

        // Whether a key is the one that opens the inspector.
        bool OpensInspector(string key, bool down, uint mods)
        {
            const uint chord = RuinNative.RUIN_MOD_CTRL | RuinNative.RUIN_MOD_SHIFT;
            return down && inspectorEnabled && mods == chord && string.Equals(key, "w", StringComparison.OrdinalIgnoreCase);
        }

        // Whether that's another overlay's to open: the shortcut is for the page under the mouse, or the one in front.
        bool OpensAnother(string key, bool down, uint mods)
        {
            if (!OpensInspector(key, down, mods))
            {
                return false;
            }
            var chosen = this;
            bool shown = InspectorShown, pointed = Pointed;
            foreach (var other in overlays)
            {
                if (shown || other == this || other.Document == null || !other.inspectorEnabled)
                {
                    continue;
                }
                bool there = other.Pointed;
                if (there == pointed ? other.guiDepth < chosen.guiDepth : there)
                {
                    chosen = other;
                    pointed = there;
                }
            }
            return chosen != this;
        }

        // Whether the mouse is on something of the page, and not only on its body, which is all of the screen.
        unsafe bool Pointed
        {
            get
            {
                if (float.IsNaN(lastPointer.x))
                {
                    return false;
                }
                ulong hit = RuinNative.ruin_document_hit_test(Document.Raw, lastPointer.x, lastPointer.y);
                ulong body = RuinNative.ruin_document_body(Document.Raw);
                bool on = hit != RuinNative.RUIN_NO_NODE && hit != body
                    && hit != RuinNative.ruin_document_parent(Document.Raw, body);
                GC.KeepAlive(Document);
                return on;
            }
        }

        // Draws the panel, after the page's own drawing, which it reports on.
        unsafe void DrawInspector(Document doc)
        {
            var over = RuinNative.ruin_document_inspector(doc.Raw);
            if (over == null)
            {
                panel?.Dispose();
                panel = null;
                return;
            }
            inspected = this;
            inspectedFrame = Time.frameCount;
            panel ??= new RuinPicture();
            // The document's update says whether the page changed, not whether the panel did.
            panel.Draw(over, true, drawOnCpu);
            uint line, column;
            string file = RuinNative.ruin_document_inspector_take_source(doc.Raw, &line, &column).ToString();
            GC.KeepAlive(doc);
            if (file.Length > 0)
            {
                OpenSource(file, (int)line, (int)column);
            }
        }

        // Opens a line clicked in the panel in the script editor Unity uses.
        void OpenSource(string file, int line, int column)
        {
            string path = file;
            if (!Path.IsPathRooted(path))
            {
                string beside = Path.GetDirectoryName(Path.Combine(Application.streamingAssetsPath, page)) ?? "";
                path = Path.GetFullPath(File.Exists(Path.Combine(beside, file)) ? Path.Combine(beside, file) : file);
            }
#if UNITY_EDITOR
            if (File.Exists(path))
            {
                UnityEditorInternal.InternalEditorUtility.OpenFileAtLineExternal(path, line, column);
                return;
            }
#endif
            Debug.Log($"Ruin: {path}:{line}:{column}");
        }
    }
}
