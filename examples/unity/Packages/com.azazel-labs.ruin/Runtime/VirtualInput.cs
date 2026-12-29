// A mouse, a keyboard, a touch screen and a gamepad that aren't there, for tests of a game's UI. They're devices of
// Unity's Input System, so what they do goes the way real input goes after the operating system: through the Input
// System's events into RuinOverlay, and into the game's own scripts and actions. The computer's own cursor, keyboard
// and clipboard aren't touched, and the window needs no focus: a test runs while someone works in another window, or
// with no window at all (Unity's -batchmode).
//
//     using (var input = new VirtualInput(overlay))
//     {
//         input.Click("name");
//         input.Type("Nick");
//         input.Click("play");
//         yield return input.Done();
//         Assert.AreEqual("Played once, Nick", overlay.Document.TextContent(overlay.Document.Element("clicks")));
//     }
//
// Each call queues steps, and one step runs a frame, as a person's input takes frames; Done waits for all of them.

#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM

using System;
using System.Collections.Generic;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;

namespace Ruin.Unity
{
    public sealed class VirtualInput : IDisposable
    {
        // Runs a step each frame.
        sealed class Driver : MonoBehaviour
        {
            [NonSerialized] public VirtualInput input;

            void Update() => input.Step();
        }

        readonly RuinOverlay overlay;
        readonly Driver driver;
        readonly Queue<Action> steps = new Queue<Action>();
        readonly List<InputDevice> real = new List<InputDevice>();
        readonly Func<string> readClipboard;
        readonly Action<string> writeClipboard;
        readonly bool ignoredFocus, ranInBackground;
        readonly InputSettings.BackgroundBehavior background;
#if UNITY_EDITOR
        readonly InputSettings.EditorInputBehaviorInPlayMode editorBehavior;
#endif
        int lastStep = -1;
        bool disposed;

        MouseState mouse;
        KeyboardState keyboard;
        GamepadState pad;

        /// <summary>The virtual devices, for what the calls below don't do: queue events for them as for any other.</summary>
        public Mouse Mouse { get; }
        public Keyboard Keyboard { get; }
        public Touchscreen Touchscreen { get; }
        public Gamepad Gamepad { get; }

        /// <summary>The clipboard the page has while this is alive, in place of the system's.</summary>
        public string Clipboard { get; set; } = "";

        /// <summary>
        /// Adds the devices, and turns the real ones off for the game until this is disposed, so a person using the
        /// computer doesn't disturb the test.
        /// </summary>
        public VirtualInput(RuinOverlay overlay)
        {
            this.overlay = overlay != null ? overlay : throw new ArgumentNullException(nameof(overlay));

            // Without the focus, Unity stops updating and the Input System turns its devices off, unless told not to.
            var settings = InputSystem.settings;
            ranInBackground = Application.runInBackground;
            background = settings.backgroundBehavior;
            Application.runInBackground = true;
            settings.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
#if UNITY_EDITOR
            editorBehavior = settings.editorInputBehaviorInPlayMode;
            settings.editorInputBehaviorInPlayMode =
                InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
#endif
            ignoredFocus = overlay.IgnoreFocus;
            overlay.IgnoreFocus = true;
            readClipboard = overlay.ReadClipboard;
            writeClipboard = overlay.WriteClipboard;
            overlay.ReadClipboard = () => Clipboard;
            overlay.WriteClipboard = text => Clipboard = text;

            foreach (var device in InputSystem.devices)
            {
                bool drives = device is Pointer || device is Keyboard || device is Gamepad || device is Joystick;
                if (drives && device.enabled)
                {
                    real.Add(device);
                }
            }
            foreach (var device in real)
            {
                InputSystem.DisableDevice(device);
            }
            Mouse = InputSystem.AddDevice<Mouse>("Ruin virtual mouse");
            Keyboard = InputSystem.AddDevice<Keyboard>("Ruin virtual keyboard");
            Touchscreen = InputSystem.AddDevice<Touchscreen>("Ruin virtual touch screen");
            Gamepad = InputSystem.AddDevice<Gamepad>("Ruin virtual gamepad");

            var go = new GameObject("Ruin virtual input") { hideFlags = HideFlags.HideAndDontSave };
            driver = go.AddComponent<Driver>();
            driver.input = this;
        }

        /// <summary>Takes the devices away and puts back the real ones, the settings and the clipboard.</summary>
        public void Dispose()
        {
            if (disposed)
            {
                return;
            }
            disposed = true;
            steps.Clear();
            if (driver != null)
            {
                UnityEngine.Object.Destroy(driver.gameObject);
            }
            InputSystem.RemoveDevice(Mouse);
            InputSystem.RemoveDevice(Keyboard);
            InputSystem.RemoveDevice(Touchscreen);
            InputSystem.RemoveDevice(Gamepad);
            foreach (var device in real)
            {
                if (device.added)
                {
                    InputSystem.EnableDevice(device);
                }
            }
            if (overlay != null)
            {
                overlay.ReadClipboard = readClipboard;
                overlay.WriteClipboard = writeClipboard;
                overlay.IgnoreFocus = ignoredFocus;
            }
            var settings = InputSystem.settings;
            settings.backgroundBehavior = background;
#if UNITY_EDITOR
            settings.editorInputBehaviorInPlayMode = editorBehavior;
#endif
            Application.runInBackground = ranInBackground;
        }

        /// <summary>Whether steps are still to run, or the page hasn't updated since the last one.</summary>
        // A step queues its events in one frame's Update; the Input System reads them before the next one's.
        public bool Busy => !disposed && (steps.Count > 0 || Time.frameCount <= lastStep + 1);

        /// <summary>Waits, in a coroutine or a [UnityTest], until everything asked for has reached the page.</summary>
        public CustomYieldInstruction Done() => new WaitUntil(() => !Busy);

        /// <summary>Lets this many frames pass before the next step.</summary>
        public void Wait(int frames)
        {
            for (int i = 0; i < frames; i++)
            {
                steps.Enqueue(null);
            }
        }

        void Step()
        {
            if (disposed || steps.Count == 0 || overlay == null || overlay.Document == null)
            {
                return;
            }
            lastStep = Time.frameCount;
            var step = steps.Dequeue();
            try
            {
                step?.Invoke();
            }
            catch (Exception e) when (e is InvalidOperationException || e is RuinException)
            {
                // An element that can't be pressed. Unity's tests fail on a logged error.
                Debug.LogError("Ruin virtual input: " + e.Message, overlay);
            }
        }

        // The mouse. Positions are the screen's pixels from its bottom left, as Unity has them; an element is named by
        // its id, and pressed in the middle, when nothing covers it there.

        public void Move(Vector2 to) => Move(() => to);

        public void Move(string id) => Move(() => PointOf(id));

        void Move(Func<Vector2> to) => steps.Enqueue(() =>
        {
            Vector2 at = to();
            mouse.delta = at - mouse.position;
            mouse.position = at;
            SendMouse();
        });

        public void Down(MouseButton button = MouseButton.Left) => steps.Enqueue(() =>
        {
            mouse = mouse.WithButton(button);
            SendMouse();
        });

        public void Up(MouseButton button = MouseButton.Left) => steps.Enqueue(() =>
        {
            mouse = mouse.WithButton(button, false);
            SendMouse();
        });

        public void Click(string id, MouseButton button = MouseButton.Left)
        {
            Move(id);
            Down(button);
            Up(button);
        }

        public void Click(Vector2 at, MouseButton button = MouseButton.Left)
        {
            Move(at);
            Down(button);
            Up(button);
        }

        /// <summary>Drags with the left button from one point to another, in this many moves.</summary>
        public void Drag(Vector2 from, Vector2 to, int moves = 8)
        {
            Move(from);
            Down();
            for (int i = 1; i <= moves; i++)
            {
                Move(Vector2.Lerp(from, to, (float)i / moves));
            }
            Up();
        }

        /// <summary>Turns the wheel by notches where the mouse is: positive scrolls down.</summary>
        public void Wheel(float down, float right = 0) => steps.Enqueue(() =>
        {
            mouse.scroll = new Vector2(right, -down) * RuinOverlay.ScrollNotch;
            SendMouse();
        });

        void SendMouse()
        {
            InputSystem.QueueStateEvent(Mouse, mouse);
            mouse.delta = Vector2.zero;
            mouse.scroll = Vector2.zero;
        }

        // The keyboard.

        public void KeyDown(Key key) => steps.Enqueue(() => SendKey(key, true));

        public void KeyUp(Key key) => steps.Enqueue(() => SendKey(key, false));

        /// <summary>Presses a key and lets it go, with others held: <c>Press(Key.V, Key.LeftCtrl)</c> pastes.</summary>
        public void Press(Key key, params Key[] held)
        {
            foreach (Key k in held)
            {
                KeyDown(k);
            }
            KeyDown(key);
            KeyUp(key);
            for (int i = held.Length - 1; i >= 0; i--)
            {
                KeyUp(held[i]);
            }
        }

        /// <summary>
        /// Types text, a character a step: the key a US keyboard has for a letter, a digit or a space, and the
        /// character it types. Other characters come as text alone, as an input method sends them.
        /// </summary>
        public void Type(string text)
        {
            foreach (char c in text)
            {
                Key key = KeyOf(c);
                bool shift = c >= 'A' && c <= 'Z';
                steps.Enqueue(() =>
                {
                    if (shift)
                    {
                        SendKey(Key.LeftShift, true);
                    }
                    if (key != Key.None)
                    {
                        SendKey(key, true);
                    }
                    InputSystem.QueueTextEvent(Keyboard, c);
                });
                if (key != Key.None)
                {
                    steps.Enqueue(() =>
                    {
                        SendKey(key, false);
                        if (shift)
                        {
                            SendKey(Key.LeftShift, false);
                        }
                    });
                }
            }
        }

        /// <summary>
        /// Has an input method compose this text, under 64 characters: each replaces the last, and an empty one ends it.
        /// What it settles on is typed with <see cref="Type"/>.
        /// </summary>
        public void Compose(string text) => steps.Enqueue(() =>
        {
            var e = IMECompositionEvent.Create(Keyboard.deviceId, text, InputState.currentTime);
            InputSystem.QueueEvent(ref e);
        });

        static Key KeyOf(char c)
        {
            if (c >= 'a' && c <= 'z') return Key.A + (c - 'a');
            if (c >= 'A' && c <= 'Z') return Key.A + (c - 'A');
            if (c >= '1' && c <= '9') return Key.Digit1 + (c - '1');
            if (c == '0') return Key.Digit0;
            return c == ' ' ? Key.Space : Key.None;
        }

        void SendKey(Key key, bool down)
        {
            keyboard.Set(key, down);
            InputSystem.QueueStateEvent(Keyboard, keyboard);
        }

        // The touch screen, each finger a number from 1.

        public void TouchDown(int finger, Vector2 at) =>
            steps.Enqueue(() => SendTouch(finger, UnityEngine.InputSystem.TouchPhase.Began, at));

        public void TouchMove(int finger, Vector2 at) =>
            steps.Enqueue(() => SendTouch(finger, UnityEngine.InputSystem.TouchPhase.Moved, at));

        public void TouchUp(int finger, Vector2 at) =>
            steps.Enqueue(() => SendTouch(finger, UnityEngine.InputSystem.TouchPhase.Ended, at));

        /// <summary>Touches an element and lifts the finger.</summary>
        public void Tap(string id, int finger = 1)
        {
            Vector2 at = Vector2.zero;
            steps.Enqueue(() =>
            {
                at = PointOf(id);
                SendTouch(finger, UnityEngine.InputSystem.TouchPhase.Began, at);
            });
            steps.Enqueue(() => SendTouch(finger, UnityEngine.InputSystem.TouchPhase.Ended, at));
        }

        /// <summary>Drags a finger from one point to another, in this many moves.</summary>
        public void Swipe(Vector2 from, Vector2 to, int moves = 8, int finger = 1)
        {
            TouchDown(finger, from);
            for (int i = 1; i <= moves; i++)
            {
                TouchMove(finger, Vector2.Lerp(from, to, (float)i / moves));
            }
            TouchUp(finger, to);
        }

        void SendTouch(int finger, UnityEngine.InputSystem.TouchPhase phase, Vector2 at)
        {
            var state = new TouchState { touchId = finger, phase = phase, position = at, pressure = 1 };
            InputSystem.QueueStateEvent(Touchscreen, state);
        }

        // The gamepad.

        public void PadDown(GamepadButton button) => steps.Enqueue(() =>
        {
            pad = pad.WithButton(button);
            InputSystem.QueueStateEvent(Gamepad, pad);
        });

        public void PadUp(GamepadButton button) => steps.Enqueue(() =>
        {
            pad = pad.WithButton(button, false);
            InputSystem.QueueStateEvent(Gamepad, pad);
        });

        public void PadPress(GamepadButton button)
        {
            PadDown(button);
            PadUp(button);
        }

        /// <summary>Holds the sticks here until the next call: each from -1 to 1, up positive as Unity has it.</summary>
        public void Sticks(Vector2 left, Vector2 right = default) => steps.Enqueue(() =>
        {
            pad.leftStick = left;
            pad.rightStick = right;
            InputSystem.QueueStateEvent(Gamepad, pad);
        });

        /// <summary>
        /// The middle of where the page draws an element, on the screen, where a pointer would press it. Throws when
        /// it isn't drawn, or something else is over it there.
        /// </summary>
        public unsafe Vector2 PointOf(string id)
        {
            var doc = overlay.Document ?? throw new InvalidOperationException("the page isn't loaded yet");
            ulong node = doc.Element(id);
            if (node == RuinNative.RUIN_NO_NODE)
            {
                throw new InvalidOperationException($"the page has no element with the id \"{id}\"");
            }
            RuinRect r = doc.ElementRect(node);
            if (r.width <= 0 || r.height <= 0)
            {
                throw new InvalidOperationException($"#{id} isn't drawn");
            }
            float x = r.x + r.width / 2, y = r.y + r.height / 2;
            ulong hit = RuinNative.ruin_document_hit_test(doc.Raw, x, y);
            while (hit != node && hit != RuinNative.RUIN_NO_NODE)
            {
                hit = RuinNative.ruin_document_parent(doc.Raw, hit);
            }
            GC.KeepAlive(doc);
            if (hit != node)
            {
                throw new InvalidOperationException($"#{id} can't be pressed at ({x}, {y}): something else is there");
            }
            return new Vector2(x, Screen.height - y);
        }
    }
}

#endif
