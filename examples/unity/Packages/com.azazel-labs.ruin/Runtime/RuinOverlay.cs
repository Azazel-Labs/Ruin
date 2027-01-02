// A Ruin page over the game: a component that owns a document loaded from StreamingAssets, sends it Unity's input,
// updates it each frame and draws it.
//
// The page is drawn into a texture, only when it changed, and the texture over the screen with IMGUI, which works in
// every render pipeline. RuinPainter draws it on the GPU; where the GPU can't, Ruin's CPU renderer does
// (RuinPicture.cs).

using System;
using UnityEngine;

namespace Ruin.Unity
{
    [DisallowMultipleComponent]
    [AddComponentMenu("Ruin/Ruin Overlay")]
    // Before the game's scripts, so they see what the page took this frame.
    [DefaultExecutionOrder(-100)]
    public sealed partial class RuinOverlay : MonoBehaviour
    {
        [Tooltip("The page: a path under StreamingAssets. Not read beside a RuinPage, which has a page of its own.")]
        public string page = "Ruin/hud.html";

        [Tooltip("Pixels per CSS pixel. 0 takes it from the screen: Screen.dpi / 96, or 1 when Unity doesn't know.")]
        public float scale = 0;

        [Tooltip("IMGUI depth of the page's texture: lower draws over higher.")]
        public int guiDepth = -1000;

        [Tooltip("Draw the page with Ruin's CPU renderer, even where the GPU can: much slower, and the reference for how it looks.")]
        public bool drawOnCpu = false;

        [Tooltip("Tell the page what the player set in their system: less motion, more contrast, the text size and the accent " +
            "color. Turn it off for a game that has settings of its own for them.")]
        public bool followUserSettings = true;

        [Tooltip("Raise Spoken with what a screen reader would say of the page, for a voice of the game's own to read it to a " +
            "player who has no reader.")]
        public bool readAloud = false;

        [Tooltip("Send a gamepad's buttons and sticks to the page.")]
        [UnityEngine.Serialization.FormerlySerializedAs("gamepadButtons")]
        public bool gamepad = true;

        [Tooltip("With the old Input Manager only: its axes for the gamepad's left stick (or d-pad), which move the focus: empty sends none. " +
            "Use axes of the joystick alone, not ones the arrow keys also drive.")]
        public string padHorizontalAxis = "";
        public string padVerticalAxis = "";

        /// <summary>The page, once it's loaded: call Ruin through it (and <c>RuinNative</c> with its <c>Raw</c>).</summary>
        public Document Document { get; private set; }

        /// <summary>
        /// What the page's markup reads (<c>{{gold}}</c>, <c>{{for item in shop}}</c>) and calls
        /// (<c>on:activated="{{buy(item.id)}}"</c>), or null until the page is open.
        /// Give it every name the page uses in the frame you first ask for it: the page is bound to it at the next update,
        /// and shows what changed at each one after.
        /// </summary>
        public Model Model
        {
            get
            {
                if (model == null && Document != null && own == null)
                {
                    model = language.NewModel(Document);
                }
                return model;
            }
        }

        /// <summary>
        /// Draws <paramref name="texture"/> wherever the page draws the picture <paramref name="src"/>: an <c>img</c>'s
        /// <c>src</c>, or a <c>url()</c> in its styles. It's drawn from as it is, never copied, so what a camera draws into a
        /// render texture shows on the page each frame, with the page's corners, fits and filters. Say
        /// <see cref="RuinAlpha.Transparent"/> for a render texture with alpha of its own. A null one takes it back. Where the
        /// CPU draws the page, there's nothing in its place.
        /// </summary>
        public void SetImageTexture(string src, Texture texture, RuinAlpha alpha = RuinAlpha.Opaque)
        {
            if (!textures.Set(src, texture, alpha))
            {
                Debug.LogError($"Ruin: {texture.name} can't be the picture {src}: it takes 2D textures of one sample a pixel");
            }
        }

        [Obsolete("Say RuinAlpha.Transparent for true.")]
        public void SetImageTexture(string src, Texture texture, bool transparent) =>
            SetImageTexture(src, texture, transparent ? RuinAlpha.Transparent : RuinAlpha.Opaque);

        /// <summary>Raised for each event of the page's event log, before each update: activations, presses, keys.</summary>
        public event Action<RuinEvent> PageEvent;

        /// <summary>
        /// Raised for each line a voice is to say, while <see cref="readAloud"/> is on: what the focus comes to, what the
        /// player changes and what the page announces.
        /// </summary>
        public event Action<Spoken> Spoken;

        /// <summary>What finds those lines: it can say them in the page's language, or follow the pointer too.</summary>
        public Narrator Narrator => voice.Narrator;

        /// <summary>Says again what the player is on, for a button that asks "where am I?".</summary>
        public void ReadFocus() => RuinVoice.Say(Narrator.ReadFocus(Document), Spoken);

        /// <summary>Reads the whole page out from its top.</summary>
        public void ReadPage() => RuinVoice.Say(Narrator.ReadPage(Document), Spoken);

        /// <summary>Whether the page took the pointer's last move or press: when it did, the game leaves it alone.</summary>
        public bool PointerTaken { get; private set; }

        /// <summary>Whether the page took the last key or text: a field has the focus, or the key moved it.</summary>
        public bool KeyboardTaken { get; private set; }

        /// <summary>Whether the last frame was drawn on the GPU.</summary>
        public bool DrawnOnGpu => picture.OnGpu;

        Model model;
        /// <summary>The object's own class that is the page, if it has one: then <see cref="page"/> isn't read.</summary>
        OwnPage own;
        readonly RuinPicture picture = new RuinPicture();
        readonly RuinTextures textures = new RuinTextures();
        readonly RuinVoice voice = new RuinVoice();
        readonly RuinPageLanguage language = new RuinPageLanguage();
        uint drawnWidth, drawnHeight;
        Vector2 lastPointer = new Vector2(float.NaN, float.NaN);
        readonly float[] axes = new float[4];
        char highSurrogate;

        /// <summary>
        /// The clipboard that copying, cutting and pasting in the page use: the system's, unless a test or the game
        /// puts its own here.
        /// </summary>
        public Func<string> ReadClipboard = () => GUIUtility.systemCopyBuffer;
        public Action<string> WriteClipboard = text => GUIUtility.systemCopyBuffer = text;

        /// <summary>
        /// Whether losing the window's focus leaves the page as it was. <see cref="VirtualInput"/> sets it, since its
        /// devices go on without the focus.
        /// </summary>
        public bool IgnoreFocus { get; set; }

        void Start()
        {
            Document.CheckVersion();
            // OnGUI lays nothing out, so Unity needn't call it twice.
            useGUILayout = false;
            own = OwnPage.Of(this);
            if (own != null && GetComponent<RuinPanel>() != null)
            {
                // It's the object's panel that shows the page.
                enabled = false;
                return;
            }
            StartInput();
            Open();
            Started?.Invoke(this);
        }

        void Open()
        {
            if (own != null)
            {
                own.Open(doc => Document = doc);
            }
            else
            {
                RuinPages.Open(this, page, doc => Document = doc);
            }
        }

        void OnDestroy()
        {
            own?.Close();
            StopInput();
            RemoveTouchDevice();
            CloseKeyboard();
            CloseIme();
            CloseAccess();
            model?.Dispose();
            model = null;
            Document?.Dispose();
            Document = null;
            picture.Dispose();
            textures.Clear();
            voice.Dispose();
            panel?.Dispose();
            panel = null;
        }

        void OnApplicationFocus(bool focused)
        {
            // The system's keyboard takes the focus on some phones, and what's typed on it is for the page.
            if (!focused && !IgnoreFocus && systemKeyboard == null && Document != null)
            {
                Document.Blur();
                ReleaseKeys();
            }
        }

        double clock, lastUpdate;

        float Scale => scale > 0 ? scale : Screen.dpi > 0 ? Screen.dpi / 96f : 1f;

        // What comes before the frame's input.
        void BeginFrame()
        {
            if (own != null)
            {
                var before = Document;
                Document = own.Frame(before, ref model, language);
                if (Document != before)
                {
                    textures.Forget();
                }
            }
            var doc = Document;
            if (doc == null)
            {
                return;
            }
            TellPage(doc);
            // Real time, so that a page over a paused game still moves. A recording has its own.
            var now = Time.realtimeSinceStartupAsDouble;
            clock += Time.captureDeltaTime > 0 ? Time.captureDeltaTime : now - lastUpdate;
            lastUpdate = now;
            doc.SetTime(clock);
            ChooseKeyboard(doc);
            EnableInspector();
        }

        unsafe void Update()
        {
            ReadPages();
            var doc = Document;
            // One that was made in this frame has its first in the next.
            if (doc == null || doc != told)
            {
                return;
            }
            uint width = (uint)Mathf.Max(Screen.width, 1);
            uint height = (uint)Mathf.Max(Screen.height, 1);
            PlayTouch(doc);

            SyncKeyboard(doc);
            SyncIme(doc);

            // What the input did, before the update, which empties the log: what the game changes in answer is in this
            // frame.
            RuinPages.TakeEvents(model, this);
            foreach (var e in doc.Events())
            {
                PageEvent?.Invoke(e);
                own?.Page.Raise(e);
            }
            language.Follow(doc, ref model);
            RuinPages.Flush(model, page);
            textures.Update(doc);
            if (followUserSettings)
            {
                doc.FollowUserSettings();
            }
            var damage = doc.Update(width, height, Scale);
            voice.Follow(doc, readAloud, Spoken);
            // A running transition can move with the clock alone.
            bool changed = damage != RuinDamage.None || doc.MovesEachFrame || width != drawnWidth || height != drawnHeight;
            picture.Draw(doc.Raw, changed, drawOnCpu);
            drawnWidth = width;
            drawnHeight = height;
            DrawInspector(doc);
            SyncAccess(doc);
        }

        void OnGUI()
        {
            Event e = Event.current;
            if (e.type == EventType.KeyDown || e.type == EventType.KeyUp)
            {
                ReadKeyOnPages(e);
            }
            else if (e.type == EventType.Repaint && Document != null)
            {
                GUI.depth = guiDepth;
                var screen = new Rect(0, 0, Screen.width, Screen.height);
                picture.Show(screen);
                panel?.Show(screen);
            }
        }

        // What both of Unity's input systems send, once each has read it its own way. RuinOverlay.InputSystem.cs and
        // RuinOverlay.InputManager.cs hold the two.

        void Axis(Document doc, int index, float value)
        {
            if (value != axes[index])
            {
                axes[index] = value;
                doc.PadAxis((uint)index, value);
            }
        }

        // The mouse at `at`, from the bottom left as Unity has it. Ruin's positions are from the top left.
        Vector2 MouseAt(Document doc, Vector2 at, uint height)
        {
            // What a page has pressed, it has until it's let go.
            bool elsewhere = mouseDown == 0 && IsBehindAt(at);
            at.y = height - at.y;
            if (elsewhere)
            {
                if (!mouseElsewhere)
                {
                    doc.PointerLeave();
                }
                PointerTaken = false;
                lastPointer = new Vector2(float.NaN, float.NaN);
            }
            else if (at != lastPointer)
            {
                lastPointer = at;
                PointerTaken = doc.PointerMove(at.x, at.y).taken != 0;
            }
            mouseElsewhere = elsewhere;
            return at;
        }

        void MouseButton(Document doc, Vector2 at, uint button, bool pressed, bool released)
        {
            // Both in one frame are a quick click.
            if (pressed && !mouseElsewhere)
            {
                mouseDown |= 1u << (int)button;
                PointerTaken = doc.PointerDown(at.x, at.y, button).taken != 0;
            }
            if (released && (mouseDown & 1u << (int)button) != 0)
            {
                mouseDown &= ~(1u << (int)button);
                PointerTaken = doc.PointerUp(at.x, at.y, button).taken != 0;
                tapped = true;
            }
        }

        // A wheel's notches: Unity counts one up as positive; Ruin scrolls down for positive.
        void Wheel(Document doc, Vector2 notches)
        {
            if (notches != Vector2.zero && !mouseElsewhere)
            {
                doc.WheelLines(notches.x, -notches.y);
            }
        }

        unsafe void TouchAt(Document doc, uint phase, int finger, Vector2 at, float pressure, uint height)
        {
            if (phase == RuinNative.RUIN_PHASE_DOWN && IsBehindAt(at))
            {
                fingersElsewhere.Add(finger);
            }
            if (fingersElsewhere.Contains(finger))
            {
                PointerTaken = false;
                if (phase == RuinNative.RUIN_PHASE_UP || phase == RuinNative.RUIN_PHASE_CANCEL)
                {
                    fingersElsewhere.Remove(finger);
                }
                return;
            }
            var e = new RuinPointerEvent
            {
                phase = phase,
                kind = RuinNative.RUIN_POINTER_TOUCH,
                button = RuinNative.RUIN_BUTTON_PRIMARY,
                id = (ulong)finger + 1,
                x = at.x,
                y = height - at.y,
                pressure = pressure > 0 ? Mathf.Clamp01(pressure) : 0.5f,
                time = -1,
            };
            PointerTaken = RuinNative.ruin_document_pointer_event(doc.Raw, &e).taken != 0;
            tapped |= phase == RuinNative.RUIN_PHASE_UP;
            GC.KeepAlive(doc);
        }

        bool SendKey(Document doc, int place, string key, string code, RuinPress press, uint mods)
        {
            if (systemKeyboard != null)
            {
                // Its text comes whole (SyncKeyboard), and some systems send its keys too.
                return false;
            }
            if (OpensAnother(key, press != RuinPress.Up, mods))
            {
                return false;
            }
            var response = KeyIn(doc, place, key, code, press, mods);
            KeyboardTaken = response.taken != 0;
            Clipboard(doc, response);
            return KeyboardTaken;
        }

        // A typed character. Control characters are keys Ruin has already had: Enter, Tab, Backspace. So is a letter
        // typed with Control or Command; Control with Alt is AltGr, which types.
        bool SendCharacter(Document doc, char c, uint mods)
        {
            bool command = (mods & RuinNative.RUIN_MOD_META) != 0
                || (mods & (RuinNative.RUIN_MOD_CTRL | RuinNative.RUIN_MOD_ALT)) == RuinNative.RUIN_MOD_CTRL;
            if (c == '\0' || char.IsControl(c) || command || systemKeyboard != null || !HearsAll)
            {
                return false;
            }
            if (char.IsHighSurrogate(c))
            {
                // The first half of a character outside the BMP, an emoji say: its other half comes next.
                highSurrogate = c;
                return true;
            }
            string text = c.ToString();
            if (char.IsLowSurrogate(c))
            {
                if (highSurrogate == '\0')
                {
                    return false;
                }
                text = new string(new[] { highSurrogate, c });
            }
            highSurrogate = '\0';
            KeyboardTaken = doc.Text(text).taken != 0;
            return KeyboardTaken;
        }

        unsafe void Clipboard(Document doc, RuinResponse response)
        {
            if (response.outcome == RuinNative.RUIN_OUTCOME_COPIED || response.outcome == RuinNative.RUIN_OUTCOME_CUT)
            {
                WriteClipboard(RuinNative.ruin_document_copied(doc.Raw).ToString());
                GC.KeepAlive(doc);
            }
            else if (response.outcome == RuinNative.RUIN_OUTCOME_PASTE)
            {
                doc.Text(ReadClipboard() ?? "");
            }
        }
    }
}
