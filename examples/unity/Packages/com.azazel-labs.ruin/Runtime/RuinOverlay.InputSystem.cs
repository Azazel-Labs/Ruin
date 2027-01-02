// RuinOverlay's input from Unity's Input System package: the mouse, touches, the keyboard and gamepads, real ones and
// the virtual ones tests make (VirtualInput.cs). RuinOverlay.InputManager.cs reads the old Input Manager instead.

#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM

using System.Collections.Generic;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.Controls;
using UnityEngine.InputSystem.LowLevel;

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        // Seconds a key is held before it repeats, and between repeats: the Input System has no repeats of its own.
        const float RepeatDelay = 0.5f, RepeatInterval = 1f / 30;

        // What the keyboards did since the last update, in the order it happened: a frame can hold several keys, and a
        // Backspace typed after a letter has to come after it.
        struct Typed
        {
            public Keyboard keyboard;
            public Key key; // None for a character
            public bool down;
            public char character;
            public string composed; // null but for what an input method composes
        }

        readonly List<Typed> typed = new List<Typed>();
        readonly HashSet<Key> held = new HashSet<Key>();
        uint mods;
        Typed repeating;
        float repeatAt = float.PositiveInfinity;

        void StartInput() => InputSystem.onEvent += OnInputEvent;

        void StopInput() => InputSystem.onEvent -= OnInputEvent;

        void ReleaseKeys()
        {
            held.Clear();
            typed.Clear();
            mods = 0;
            repeatAt = float.PositiveInfinity;
        }

        unsafe void OnInputEvent(InputEventPtr e, InputDevice device)
        {
            // In the editor, keys typed into its other windows come in updates of its own: they aren't the game's.
            if (!(device is Keyboard keyboard) || InputState.currentUpdateType == InputUpdateType.Editor)
            {
                return;
            }
            if (e.IsA<TextEvent>())
            {
                int c = TextEvent.From(e)->character;
                string text = c > 0xFFFF ? char.ConvertFromUtf32(c) : ((char)c).ToString();
                foreach (char unit in text)
                {
                    typed.Add(new Typed { keyboard = keyboard, character = unit });
                }
            }
            else if (e.IsA<IMECompositionEvent>())
            {
                string text = ((IMECompositionEvent*)e.data)->compositionString.ToString();
                typed.Add(new Typed { keyboard = keyboard, composed = text });
            }
            else if (e.IsA<StateEvent>() || e.IsA<DeltaStateEvent>())
            {
                foreach (KeyControl key in keyboard.allKeys)
                {
                    if (key != null && key.ReadValueFromEvent(e, out float value))
                    {
                        bool down = value >= 0.5f;
                        if (down ? held.Add(key.keyCode) : held.Remove(key.keyCode))
                        {
                            typed.Add(new Typed { keyboard = keyboard, key = key.keyCode, down = down });
                        }
                    }
                }
            }
        }

        void ReadInput(Document doc, uint height)
        {
            var mouse = Mouse.current;
            if (mouse != null && mouse.enabled)
            {
                Vector2 at = MouseAt(doc, mouse.position.ReadValue(), height);
                MouseButton(doc, at, 0, mouse.leftButton.wasPressedThisFrame, mouse.leftButton.wasReleasedThisFrame);
                MouseButton(doc, at, 1, mouse.rightButton.wasPressedThisFrame, mouse.rightButton.wasReleasedThisFrame);
                MouseButton(doc, at, 2, mouse.middleButton.wasPressedThisFrame, mouse.middleButton.wasReleasedThisFrame);
                Wheel(doc, mouse.scroll.ReadValue() / ScrollNotch);
            }
            var screen = Touchscreen.current;
            if (screen != null && screen.enabled)
            {
                foreach (TouchControl touch in screen.touches)
                {
                    ReadTouch(doc, touch, height);
                }
            }
            ReadPads(doc);
            ReadKeys(doc);
        }

        // What the scroll control reads for one notch of a wheel.
        internal static float ScrollNotch
        {
            get
            {
                bool raw = InputSystem.settings.scrollDeltaBehavior
                    == InputSettings.ScrollDeltaBehavior.KeepPlatformSpecificInputRange;
                bool windows = Application.platform == RuntimePlatform.WindowsPlayer
                    || Application.platform == RuntimePlatform.WindowsEditor;
                return raw && windows ? 120 : 1;
            }
        }

        void ReadTouch(Document doc, TouchControl touch, uint height)
        {
            bool began = touch.press.wasPressedThisFrame, ended = touch.press.wasReleasedThisFrame;
            if (!began && !ended && !touch.press.isPressed)
            {
                return;
            }
            int finger = touch.touchId.ReadValue();
            Vector2 at = touch.position.ReadValue();
            float pressure = touch.pressure.ReadValue();
            if (began)
            {
                Vector2 start = ended ? touch.startPosition.ReadValue() : at;
                TouchAt(doc, RuinNative.RUIN_PHASE_DOWN, finger, start, pressure, height);
            }
            else if (touch.delta.ReadValue() != Vector2.zero)
            {
                TouchAt(doc, RuinNative.RUIN_PHASE_MOVE, finger, at, pressure, height);
            }
            if (ended)
            {
                bool canceled = touch.phase.ReadValue() == UnityEngine.InputSystem.TouchPhase.Canceled;
                uint phase = canceled ? RuinNative.RUIN_PHASE_CANCEL : RuinNative.RUIN_PHASE_UP;
                TouchAt(doc, phase, finger, at, pressure, height);
            }
        }

        // The gamepad used last, and the page told of it.
        Gamepad shownPad;
        Document shownOn;

        // The gamepad in the player's hands: the one used last, but for the page's own touch controls.
        Gamepad CurrentPad => IsTouch(Gamepad.current) ? shownPad : Gamepad.current;

        // The page shows the buttons of the gamepad used last.
        void ShowPad(Document doc)
        {
            var pad = CurrentPad;
            if (pad != null && (!pad.added || !pad.enabled))
            {
                pad = null;
            }
            if (pad == shownPad && doc == shownOn)
            {
                return;
            }
            (shownPad, shownOn) = (pad, doc);
            // The layout names one Unity knows, such as DualSenseGamepadHID or SwitchProControllerHID.
            doc.SetPad(1, pad == null
                ? RuinNative.RUIN_PAD_NONE
                : Document.IdentifyPad($"{pad.layout} {pad.description.manufacturer} {pad.description.product}"));
        }

        // Each pad's buttons, as the W3C standard mapping numbers them, and the sticks of the one used last.
        void ReadPads(Document doc)
        {
            if (gamepad)
            {
                ShowPad(doc);
            }
            foreach (var pad in Gamepad.all)
            {
                if (!pad.enabled || IsTouch(pad))
                {
                    continue;
                }
                readPad = pad.deviceId;
                PadButton(doc, 0, pad.buttonSouth);
                PadButton(doc, 1, pad.buttonEast);
                PadButton(doc, 2, pad.buttonWest);
                PadButton(doc, 3, pad.buttonNorth);
                PadButton(doc, 4, pad.leftShoulder);
                PadButton(doc, 5, pad.rightShoulder);
                PadButton(doc, 6, pad.leftTrigger);
                PadButton(doc, 7, pad.rightTrigger);
                PadButton(doc, 8, pad.selectButton);
                PadButton(doc, 9, pad.startButton);
                PadButton(doc, 10, pad.leftStickButton);
                PadButton(doc, 11, pad.rightStickButton);
                PadButton(doc, 12, pad.dpad.up);
                PadButton(doc, 13, pad.dpad.down);
                PadButton(doc, 14, pad.dpad.left);
                PadButton(doc, 15, pad.dpad.right);
            }
            // The standard mapping's y is down; Unity's is up.
            var current = CurrentPad;
            bool on = current != null && current.added && current.enabled && gamepad && HearsAll;
            Vector2 left = on ? current.leftStick.ReadValue() : Vector2.zero;
            Vector2 right = on ? current.rightStick.ReadValue() : Vector2.zero;
            Axis(doc, 0, left.x);
            Axis(doc, 1, -left.y);
            Axis(doc, 2, right.x);
            Axis(doc, 3, -right.y);
        }

        int readPad;

        void PadButton(Document doc, uint index, ButtonControl button)
        {
            if (button.wasPressedThisFrame)
            {
                ButtonIn(doc, readPad, index, RuinPress.Down);
            }
            if (button.wasReleasedThisFrame)
            {
                ButtonIn(doc, readPad, index, RuinPress.Up);
            }
        }

        void ReadKeys(Document doc)
        {
            for (int i = 0; i < typed.Count; i++)
            {
                var t = typed[i];
                if (t.composed != null)
                {
                    Compose(doc, t.composed);
                    repeatAt = float.PositiveInfinity;
                    continue;
                }
                if (t.key == Key.None)
                {
                    SendCharacter(doc, t.character, mods);
                    continue;
                }
                uint mod = Modifier(t.key);
                mods = t.down ? mods | mod : mods & ~mod;
                if (t.down && Composing)
                {
                    continue;
                }
                SendKey(doc, typed.Count - i, t, t.down ? RuinPress.Down : RuinPress.Up);
                if (t.down && mod == 0)
                {
                    repeating = t;
                    repeatAt = Time.unscaledTime + RepeatDelay;
                }
                else if (!t.down && t.key == repeating.key)
                {
                    repeatAt = float.PositiveInfinity;
                }
            }
            typed.Clear();
            // The characters a held key types repeat by themselves, as the system sends them.
            if (Time.unscaledTime >= repeatAt)
            {
                repeatAt = Time.unscaledTime + RepeatInterval;
                SendKey(doc, 0, repeating, RuinPress.Held);
            }
        }

        static void UseIme(bool on) => Keyboard.current?.SetIMEEnabled(on);

        static void PlaceIme(Vector2 at) => Keyboard.current?.SetIMECursorPosition(at);

        void SendKey(Document doc, int place, Typed t, RuinPress press)
        {
            bool shift = (mods & RuinNative.RUIN_MOD_SHIFT) != 0;
            var (key, code) = RuinKeys.Name(RuinKeys.KeyCodeOf(t.key), shift ? EventModifiers.Shift : EventModifiers.None);
            if (key == null)
            {
                return;
            }
            // Key is where the key is on a US keyboard: what it means is the letter the user's layout has there.
            string label = t.keyboard[t.key].displayName;
            if (label != null && label.Length == 1 && char.IsLetter(label[0]))
            {
                key = shift ? label.ToUpperInvariant() : label.ToLowerInvariant();
            }
            SendKey(doc, place, key, code, press, mods);
        }

        static uint Modifier(Key key)
        {
            switch (key)
            {
                case Key.LeftShift:
                case Key.RightShift: return RuinNative.RUIN_MOD_SHIFT;
                case Key.LeftCtrl:
                case Key.RightCtrl: return RuinNative.RUIN_MOD_CTRL;
                case Key.LeftAlt:
                case Key.RightAlt: return RuinNative.RUIN_MOD_ALT;
                case Key.LeftMeta:
                case Key.RightMeta: return RuinNative.RUIN_MOD_META;
                default: return 0;
            }
        }

        // Keys come from the Input System above, so IMGUI's own are left alone.
        bool ReadKey(Document doc, Event e, int place) => false;
    }
}

#endif
