// A Ruin page over the game: a component that owns a document loaded from StreamingAssets, sends it Unity's input,
// updates it each frame and draws it.
//
// The page is drawn into a texture, only when it changed, and the texture over the screen with IMGUI, which works in
// every render pipeline. RuinPainter draws it on the GPU; where the GPU can't, Ruin's CPU renderer does.

using System;
using System.Collections;
using System.IO;
using UnityEngine;
using UnityEngine.Networking;

namespace Ruin.Unity
{
    [DisallowMultipleComponent]
    [AddComponentMenu("Ruin/Ruin Overlay")]
    // Before the game's scripts, so they see what the page took this frame.
    [DefaultExecutionOrder(-100)]
    public sealed partial class RuinOverlay : MonoBehaviour
    {
        [Tooltip("The page: a path under StreamingAssets.")]
        public string page = "Ruin/hud.html";

        [Tooltip("Pixels per CSS pixel. 0 takes it from the screen: Screen.dpi / 96, or 1 when Unity doesn't know.")]
        public float scale = 0;

        [Tooltip("IMGUI depth of the page's texture: lower draws over higher.")]
        public int guiDepth = -1000;

        [Tooltip("Draw the page with Ruin's CPU renderer, even where the GPU can: much slower, and the reference for how it looks.")]
        public bool drawOnCpu = false;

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
        /// What the page's markup reads (<c>{{gold}}</c>, <c>data-for="item in shop"</c>) and calls
        /// (<c>data-on-activated="buy(item.id)"</c>), or null until the page is open.
        /// Give it every name the page uses in the frame you first ask for it: the page is bound to it at the next update,
        /// and shows what changed at each one after.
        /// </summary>
        public Model Model
        {
            get
            {
                if (model == null && Document != null)
                {
                    model = new Model(Document);
                }
                return model;
            }
        }

        /// <summary>Raised for each event of the page's event log, before each update: activations, presses, keys.</summary>
        public event Action<RuinEvent> PageEvent;

        /// <summary>Whether the page took the pointer's last move or press: when it did, the game leaves it alone.</summary>
        public bool PointerTaken { get; private set; }

        /// <summary>Whether the page took the last key or text: a field has the focus, or the key moved it.</summary>
        public bool KeyboardTaken { get; private set; }

        /// <summary>Whether the last frame was drawn on the GPU.</summary>
        public bool DrawnOnGpu { get; private set; }

        Model model;
        RuinPainter painter;
        bool noPainter;
        // The CPU's frame.
        Texture2D texture;
        byte[] pixels;
        bool redraw;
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
            StartInput();
            string path = Path.Combine(Application.streamingAssetsPath, page);
            if (path.Contains("://"))
            {
                // Android and WebGL keep StreamingAssets in the package, not as files: read the page's text. Style
                // sheets it links aren't read from there; keep its style in its own <style> elements.
                StartCoroutine(LoadText(path));
            }
            else
            {
                Opened(Document.Open(path));
            }
        }

        IEnumerator LoadText(string url)
        {
            using (var request = UnityWebRequest.Get(url))
            {
                yield return request.SendWebRequest();
                if (request.result != UnityWebRequest.Result.Success)
                {
                    Debug.LogError($"Ruin: can't read {url}: {request.error}");
                    yield break;
                }
                Opened(Document.FromHtml(request.downloadHandler.text));
            }
        }

        void Opened(Document doc)
        {
            Document = doc;
            string diagnostics = doc.Diagnostics;
            if (diagnostics.Length > 0)
            {
                Debug.LogWarning("Ruin: " + page + "\n" + diagnostics);
            }
            doc.SetEventLog(true);
            redraw = true;
        }

        void OnDestroy()
        {
            StopInput();
            CloseKeyboard();
            model?.Dispose();
            model = null;
            Document?.Dispose();
            Document = null;
            painter?.Dispose();
            painter = null;
            FreeTexture();
        }

        void FreeTexture()
        {
            if (texture != null)
            {
                Destroy(texture);
            }
            texture = null;
            pixels = null;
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

        void Update()
        {
            var doc = Document;
            if (doc == null)
            {
                return;
            }
            uint width = (uint)Mathf.Max(Screen.width, 1);
            uint height = (uint)Mathf.Max(Screen.height, 1);
            // Real time, so that a page over a paused game still moves. A recording has its own.
            var now = Time.realtimeSinceStartupAsDouble;
            clock += Time.captureDeltaTime > 0 ? Time.captureDeltaTime : now - lastUpdate;
            lastUpdate = now;
            doc.SetTime(clock);
            ChooseKeyboard(doc);
            ReadInput(doc, height);

            SyncKeyboard(doc);

            // What the input did, before the update, which empties the log: what the game changes in answer is in this
            // frame.
            if (model != null && model.IsBound)
            {
                model.TakeEvents();
            }
            foreach (var e in doc.Events())
            {
                PageEvent?.Invoke(e);
            }
            FlushModel();
            var damage = doc.Update(width, height, Scale);
            bool canGpu = HasPainter();
            // A running transition can move with the clock alone.
            bool changed = damage != RuinDamage.None || doc.IsAnimating || redraw
                || width != drawnWidth || height != drawnHeight;
            if (changed || canGpu != DrawnOnGpu)
            {
                // The CPU draws while the editor compiles a shader the page needs.
                bool gpu = canGpu && painter.Draw(doc);
                if (gpu)
                {
                    FreeTexture();
                }
                else if (changed || DrawnOnGpu)
                {
                    DrawCpu(doc);
                }
                DrawnOnGpu = gpu;
                drawnWidth = width;
                drawnHeight = height;
                redraw = false;
            }
        }

        // Writes the model's changes to the page, binding it to the page the first time.
        void FlushModel()
        {
            if (model == null)
            {
                return;
            }
            if (model.IsBound)
            {
                model.Flush();
            }
            else
            {
                try
                {
                    model.Bind();
                }
                catch (RuinException e)
                {
                    // The rest of the page is bound.
                    Debug.LogError($"Ruin: {page}: {e.Message}");
                }
            }
            string problems = model.TakeProblems();
            if (problems.Length > 0)
            {
                Debug.LogError($"Ruin: {problems}");
            }
        }

        // Whether there's a painter to draw with, making one where the GPU can.
        bool HasPainter()
        {
            if (painter != null && (drawOnCpu || !painter.IsIntact))
            {
                painter.Dispose();
                painter = null;
                redraw = true;
            }
            if (drawOnCpu || noPainter)
            {
                return false;
            }
            if (painter == null)
            {
                painter = RuinPainter.Create();
                if (painter == null)
                {
                    noPainter = true;
                    RuinPainter.IsSupported(out string why);
                    Debug.Log($"Ruin draws its pages on the CPU here: {why}");
                    return false;
                }
            }
            return true;
        }

        void DrawCpu(Document doc)
        {
            pixels = doc.RenderCpu(out uint w, out uint h, pixels);
            if (texture == null || texture.width != w || texture.height != h)
            {
                if (texture != null)
                {
                    Destroy(texture);
                }
                // sRGB, as Ruin's colors are; straight alpha, as IMGUI blends.
                texture = new Texture2D((int)w, (int)h, TextureFormat.RGBA32, false, false)
                {
                    name = "Ruin page",
                    filterMode = FilterMode.Point,
                    wrapMode = TextureWrapMode.Clamp,
                    hideFlags = HideFlags.DontSave,
                };
            }
            texture.LoadRawTextureData(pixels);
            texture.Apply(false);
        }

        void OnGUI()
        {
            var doc = Document;
            if (doc == null)
            {
                return;
            }
            Event e = Event.current;
            if (e.type == EventType.KeyDown || e.type == EventType.KeyUp)
            {
                ReadKey(doc, e);
            }
            else if (e.type == EventType.Repaint)
            {
                GUI.depth = guiDepth;
                var screen = new Rect(0, 0, Screen.width, Screen.height);
                if (DrawnOnGpu && painter != null)
                {
                    painter.Show(screen);
                }
                else if (texture != null)
                {
                    // Ruin's rows run top to bottom, a texture's bottom to top: draw it flipped.
                    GUI.DrawTextureWithTexCoords(screen, texture, new Rect(0, 1, 1, -1), true);
                }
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
            at.y = height - at.y;
            if (at != lastPointer)
            {
                lastPointer = at;
                PointerTaken = doc.PointerMove(at.x, at.y).taken != 0;
            }
            return at;
        }

        void MouseButton(Document doc, Vector2 at, uint button, bool pressed, bool released)
        {
            // Both in one frame are a quick click.
            if (pressed)
            {
                PointerTaken = doc.PointerDown(at.x, at.y, button).taken != 0;
            }
            if (released)
            {
                PointerTaken = doc.PointerUp(at.x, at.y, button).taken != 0;
                tapped = true;
            }
        }

        // A wheel's notches: Unity counts one up as positive; Ruin scrolls down for positive.
        static void Wheel(Document doc, Vector2 notches)
        {
            if (notches != Vector2.zero)
            {
                doc.WheelLines(notches.x, -notches.y);
            }
        }

        unsafe void TouchAt(Document doc, uint phase, int finger, Vector2 at, float pressure, uint height)
        {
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

        bool SendKey(Document doc, string key, string code, bool down, bool repeat, uint mods)
        {
            if (systemKeyboard != null)
            {
                // Its text comes whole (SyncKeyboard), and some systems send its keys too.
                return false;
            }
            var response = doc.Key(key, code, down, repeat, mods);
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
            if (c == '\0' || char.IsControl(c) || command || systemKeyboard != null)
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
