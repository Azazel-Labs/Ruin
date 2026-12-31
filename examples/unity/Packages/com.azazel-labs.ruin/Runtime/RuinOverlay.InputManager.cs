// RuinOverlay's input from Unity's old Input Manager (UnityEngine.Input and IMGUI's key events), for projects without
// the Input System package: see RuinOverlay.InputSystem.cs for that one, which is used when both are on.

#if !(ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM)

using System.Collections.Generic;
using UnityEngine;

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
#if ENABLE_LEGACY_INPUT_MANAGER
        readonly HashSet<KeyCode> held = new HashSet<KeyCode>();

        static readonly (KeyCode key, uint button)[] PadButtons =
        {
            // Unity's numbering of an Xbox controller, as the old Input Manager has it on Windows, to the W3C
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

        void StartInput()
        {
            // Touches go to the page as touches, not also as a mouse.
            if (Input.touchSupported)
            {
                Input.simulateMouseWithTouches = false;
            }
        }

        void StopInput()
        {
        }

        void ReleaseKeys() => held.Clear();

        static void UseIme(bool on) => Input.imeCompositionMode = on ? IMECompositionMode.On : IMECompositionMode.Auto;

        static void PlaceIme(Vector2 at) => Input.compositionCursorPos = at;

        void ReadInput(Document doc, uint height)
        {
            Compose(doc, Input.compositionString);
            if (Input.mousePresent)
            {
                Vector2 at = MouseAt(doc, Input.mousePosition, height);
                for (int b = 0; b < 3; b++)
                {
                    // Unity's buttons 0, 1 and 2 are the left, right and middle ones, as Ruin numbers them.
                    MouseButton(doc, at, (uint)b, Input.GetMouseButtonDown(b), Input.GetMouseButtonUp(b));
                }
                Wheel(doc, Input.mouseScrollDelta);
            }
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
                float pressure = t.pressure / Mathf.Max(t.maximumPossiblePressure, 1e-3f);
                TouchAt(doc, phase, t.fingerId, t.position, pressure, height);
            }
            foreach (var (key, button) in PadButtons)
            {
                if (Input.GetKeyDown(key))
                {
                    if (gamepad)
                    {
                        ShowPad(doc);
                    }
                    ButtonIn(doc, 0, button, RuinPress.Down);
                }
                if (Input.GetKeyUp(key))
                {
                    ButtonIn(doc, 0, button, RuinPress.Up);
                }
            }
            // The standard mapping's y is down; Unity's axes are up.
            bool on = gamepad && HearsAll;
            Axis(doc, 0, !on || string.IsNullOrEmpty(padHorizontalAxis) ? 0 : Input.GetAxisRaw(padHorizontalAxis));
            Axis(doc, 1, !on || string.IsNullOrEmpty(padVerticalAxis) ? 0 : -Input.GetAxisRaw(padVerticalAxis));
        }

        // The page shows the buttons of the gamepad there is: the old Input Manager says neither which was pressed nor
        // when one comes or goes, so it's looked for at a press.
        static void ShowPad(Document doc)
        {
            string name = System.Array.Find(Input.GetJoystickNames(), n => !string.IsNullOrEmpty(n));
            doc.SetPad(1, Document.IdentifyPad(name ?? ""));
        }

        // Keys and text come through IMGUI's events, which carry both, with repeats. Says whether the page took this one,
        // `place` telling it from the frame's others.
        bool ReadKey(Document doc, Event e, int place)
        {
            bool down = e.type == EventType.KeyDown;
            // Only an event the page took is used up: one Ruin has no name for goes on to the game's own IMGUI.
            bool taken = false;
            uint mods = 0;
            if (e.shift) mods |= RuinNative.RUIN_MOD_SHIFT;
            if (e.control) mods |= RuinNative.RUIN_MOD_CTRL;
            if (e.alt) mods |= RuinNative.RUIN_MOD_ALT;
            if (e.command) mods |= RuinNative.RUIN_MOD_META;
            if (e.keyCode != KeyCode.None && !(down && Composing))
            {
                var (key, code) = RuinKeys.Name(e.keyCode, e.modifiers);
                if (key != null)
                {
                    bool repeat = down && !held.Add(e.keyCode);
                    if (!down)
                    {
                        held.Remove(e.keyCode);
                    }
                    RuinPress press = !down ? RuinPress.Up : repeat ? RuinPress.Held : RuinPress.Down;
                    taken = SendKey(doc, place, key, code, press, mods);
                }
            }
            // A typed character comes as a key-down of its own (Windows sends it apart from the key).
            if (down)
            {
                taken |= SendCharacter(doc, e.character, mods);
            }
            return taken;
        }
#else
        // UnityEngine.Input throws and OnGUI gets no keys then: draw the page, and say why it doesn't answer.
        void StartInput() =>
            Debug.LogError("Ruin: the page gets no input. This project uses the Input System alone, and its package " +
                "(com.unity.inputsystem) isn't installed: install it, or set Project Settings > Player > Active " +
                "Input Handling to \"Input Manager (Old)\".", this);

        void StopInput()
        {
        }

        void ReleaseKeys()
        {
        }

        static void UseIme(bool on)
        {
        }

        static void PlaceIme(Vector2 at)
        {
        }

        void ReadInput(Document doc, uint height)
        {
        }

        bool ReadKey(Document doc, Event e, int place) => false;
#endif
    }
}

#endif
