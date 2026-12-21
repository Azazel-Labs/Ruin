// A Ruin page over the game: a component that owns a document loaded from StreamingAssets, sends it Unity's input,
// updates it each frame and draws it. Untested: this machine has no Unity; see the sample's README.
//
// It draws with Ruin's CPU renderer into a Texture2D, redrawn only when the page changed, and shows the texture over
// the screen with IMGUI. That's the first step that works in every render pipeline; the README lays out the GPU path.

using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using UnityEngine;
using UnityEngine.Networking;

namespace Ruin.Unity
{
    [DisallowMultipleComponent]
    [AddComponentMenu("Ruin/Ruin Overlay")]
    // Before the game's scripts, so they see what the page took this frame.
    [DefaultExecutionOrder(-100)]
    public sealed class RuinOverlay : MonoBehaviour
    {
        [Tooltip("The page: a path under StreamingAssets.")]
        public string page = "Ruin/hud.html";

        [Tooltip("Pixels per CSS pixel. 0 takes it from the screen: Screen.dpi / 96, or 1 when Unity doesn't know.")]
        public float scale = 0;

        [Tooltip("IMGUI depth of the page's texture: lower draws over higher.")]
        public int guiDepth = -1000;

        [Tooltip("Send joystick buttons to the page as a gamepad's (the standard mapping, from Unity's Xbox numbering).")]
        public bool gamepadButtons = true;

        [Tooltip("Input Manager axes for the gamepad's left stick (or d-pad), which move the focus: empty sends none. " +
            "Use axes of the joystick alone, not ones the arrow keys also drive.")]
        public string padHorizontalAxis = "";
        public string padVerticalAxis = "";

        /// <summary>The page, once it's loaded: call Ruin through it (and <c>RuinNative</c> with its <c>Raw</c>).</summary>
        public Document Document { get; private set; }

        /// <summary>Raised for each event of the page's event log, after each update: activations, presses, keys.</summary>
        public event Action<RuinEvent> PageEvent;

        /// <summary>Whether the page took the pointer's last move or press: when it did, the game leaves it alone.</summary>
        public bool PointerTaken { get; private set; }

        /// <summary>Whether the page took the last key or text: a field has the focus, or the key moved it.</summary>
        public bool KeyboardTaken { get; private set; }

        Texture2D texture;
        byte[] pixels;
        bool redraw;
        Vector2 lastPointer = new Vector2(float.NaN, float.NaN);
        readonly HashSet<KeyCode> held = new HashSet<KeyCode>();
        readonly float[] axes = new float[2];

        static readonly (KeyCode key, uint button)[] PadButtons =
        {
            // Unity's numbering of an Xbox controller, as the legacy Input Manager has it on Windows, to the W3C
            // standard mapping's.
            (KeyCode.JoystickButton0, 0), // A, south
            (KeyCode.JoystickButton1, 1), // B, east
            (KeyCode.JoystickButton2, 2), // X, west
            (KeyCode.JoystickButton3, 3), // Y, north
            (KeyCode.JoystickButton4, 4), // left bumper
            (KeyCode.JoystickButton5, 5), // right bumper
            (KeyCode.JoystickButton6, 8), // back, select
            (KeyCode.JoystickButton7, 9), // start
            (KeyCode.JoystickButton8, 10), // left stick
            (KeyCode.JoystickButton9, 11), // right stick
        };

        void Start()
        {
            Document.CheckVersion();
            // Touches go to the page as touches, not also as a mouse.
            if (Input.touchSupported)
            {
                Input.simulateMouseWithTouches = false;
            }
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
            Document?.Dispose();
            Document = null;
            if (texture != null)
            {
                Destroy(texture);
            }
        }

        void OnApplicationFocus(bool focused)
        {
            if (!focused && Document != null)
            {
                Document.Blur();
                held.Clear();
            }
        }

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
            doc.SetTime(Time.realtimeSinceStartupAsDouble);
            Pointer(doc, height);
            Touches(doc, height);
            Pad(doc);

            var damage = doc.Update(width, height, Scale);
            foreach (var e in doc.Events())
            {
                PageEvent?.Invoke(e);
            }
            // A running transition can move with the clock alone, which a GPU core draws from its records; the CPU
            // renderer draws it again.
            if (damage != RuinDamage.None || doc.IsAnimating || redraw || texture == null
                || texture.width != width || texture.height != height)
            {
                Draw(doc, width, height);
            }
        }

        void Pointer(Document doc, uint height)
        {
            if (!Input.mousePresent)
            {
                return;
            }
            // Unity's mouse position is from the bottom left; Ruin's from the top left.
            Vector3 mouse = Input.mousePosition;
            var at = new Vector2(mouse.x, height - mouse.y);
            if (at != lastPointer)
            {
                lastPointer = at;
                PointerTaken = doc.PointerMove(at.x, at.y).taken != 0;
            }
            for (int b = 0; b < 3; b++)
            {
                // Unity's buttons 0, 1 and 2 are the left, right and middle ones, as Ruin numbers them.
                if (Input.GetMouseButtonDown(b))
                {
                    PointerTaken = doc.PointerDown(at.x, at.y, (uint)b).taken != 0;
                }
                if (Input.GetMouseButtonUp(b))
                {
                    PointerTaken = doc.PointerUp(at.x, at.y, (uint)b).taken != 0;
                }
            }
            Vector2 wheel = Input.mouseScrollDelta;
            if (wheel != Vector2.zero)
            {
                // Unity counts a notch up as positive; Ruin scrolls down for positive.
                doc.WheelLines(wheel.x, -wheel.y);
            }
        }

        unsafe void Touches(Document doc, uint height)
        {
            for (int i = 0; i < Input.touchCount; i++)
            {
                Touch t = Input.GetTouch(i);
                uint phase;
                switch (t.phase)
                {
                    case TouchPhase.Began: phase = RuinNative.RUIN_PHASE_DOWN; break;
                    case TouchPhase.Moved: phase = RuinNative.RUIN_PHASE_MOVE; break;
                    case TouchPhase.Ended: phase = RuinNative.RUIN_PHASE_UP; break;
                    case TouchPhase.Canceled: phase = RuinNative.RUIN_PHASE_CANCEL; break;
                    default: continue;
                }
                var e = new RuinPointerEvent
                {
                    phase = phase,
                    kind = RuinNative.RUIN_POINTER_TOUCH,
                    button = RuinNative.RUIN_BUTTON_PRIMARY,
                    id = (ulong)t.fingerId + 1,
                    x = t.position.x,
                    y = height - t.position.y,
                    pressure = t.pressure > 0 ? Mathf.Clamp01(t.pressure / Mathf.Max(t.maximumPossiblePressure, 1e-3f)) : 0.5f,
                    time = -1,
                };
                PointerTaken = RuinNative.ruin_document_pointer_event(doc.Raw, &e).taken != 0;
            }
            GC.KeepAlive(doc);
        }

        void Pad(Document doc)
        {
            if (gamepadButtons)
            {
                foreach (var (key, button) in PadButtons)
                {
                    if (Input.GetKeyDown(key))
                    {
                        doc.PadButton(button, true);
                    }
                    if (Input.GetKeyUp(key))
                    {
                        doc.PadButton(button, false);
                    }
                }
            }
            // The standard mapping's y is down; Unity's axes are up.
            Axis(doc, 0, padHorizontalAxis, 1);
            Axis(doc, 1, padVerticalAxis, -1);
        }

        void Axis(Document doc, int index, string axis, float sign)
        {
            if (string.IsNullOrEmpty(axis))
            {
                return;
            }
            float value = sign * Input.GetAxisRaw(axis);
            if (value != axes[index])
            {
                axes[index] = value;
                doc.PadAxis((uint)index, value);
            }
        }

        void Draw(Document doc, uint width, uint height)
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
            redraw = false;
        }

        // Keys and text come through IMGUI's events, which carry both, with repeats; the drawing goes after them.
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
                Key(doc, e);
            }
            else if (e.type == EventType.Repaint && texture != null)
            {
                GUI.depth = guiDepth;
                // Ruin's rows run top to bottom, a texture's bottom to top: draw it flipped.
                GUI.DrawTextureWithTexCoords(
                    new Rect(0, 0, Screen.width, Screen.height), texture, new Rect(0, 1, 1, -1), true);
            }
        }

        void Key(Document doc, Event e)
        {
            bool down = e.type == EventType.KeyDown;
            if (e.keyCode != KeyCode.None)
            {
                var (key, code) = RuinKeys.Name(e.keyCode, e.shift);
                if (key != null)
                {
                    bool repeat = down && !held.Add(e.keyCode);
                    if (!down)
                    {
                        held.Remove(e.keyCode);
                    }
                    var response = doc.Key(key, code, down, repeat, Mods(e));
                    KeyboardTaken = response.taken != 0;
                    Clipboard(doc, response);
                }
            }
            // A typed character comes as a key-down of its own (Windows sends it apart from the key). Control
            // characters are keys Ruin has already had: Enter, Tab, Backspace.
            if (down && e.character != '\0' && !char.IsControl(e.character) && !e.control && !e.command)
            {
                var response = doc.Text(e.character.ToString());
                KeyboardTaken = response.taken != 0;
            }
            if (KeyboardTaken)
            {
                e.Use();
            }
        }

        static uint Mods(Event e)
        {
            uint mods = 0;
            if (e.shift) mods |= RuinNative.RUIN_MOD_SHIFT;
            if (e.control) mods |= RuinNative.RUIN_MOD_CTRL;
            if (e.alt) mods |= RuinNative.RUIN_MOD_ALT;
            if (e.command) mods |= RuinNative.RUIN_MOD_META;
            return mods;
        }

        unsafe void Clipboard(Document doc, RuinResponse response)
        {
            if (response.outcome == RuinNative.RUIN_OUTCOME_COPIED || response.outcome == RuinNative.RUIN_OUTCOME_CUT)
            {
                GUIUtility.systemCopyBuffer = RuinNative.ruin_document_copied(doc.Raw).ToString();
                GC.KeepAlive(doc);
            }
            else if (response.outcome == RuinNative.RUIN_OUTCOME_PASTE)
            {
                doc.Text(GUIUtility.systemCopyBuffer ?? "");
            }
        }
    }
}
