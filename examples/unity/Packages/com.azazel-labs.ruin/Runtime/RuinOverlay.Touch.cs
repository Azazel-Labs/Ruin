// The page's touch controls (`touch-control`, docs/touch-controls.md) in the game: with the Input System, a gamepad of
// their own, which the game's actions and scripts read as any other. The old Input Manager can't be given input, so
// there, and for what no gamepad has, the game asks here.

using UnityEngine;

#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
#endif

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        [Tooltip("With the Input System: make the page's touch controls (its touch-control elements) a gamepad the game reads, " +
            "from the first touch on one.")]
        public bool touchGamepad = true;

        /// <summary>
        /// What fingers hold on the page's touch controls now, as a gamepad has it: the standard mapping's buttons, a bit for
        /// each, and the sticks, down positive. With the Input System the game's gamepad has it already.
        /// </summary>
        public RuinTouchPad TouchPad { get; private set; }

        /// <summary>
        /// How far fingers moved on the page's <c>look</c> controls since this was last asked, in the screen's pixels, up
        /// positive as Unity has it: what a camera turns by.
        /// </summary>
        public Vector2 TakeLook()
        {
            var look = Document == null ? default : Document.TakeLook(1);
            return new Vector2(look.x, -look.y);
        }

        /// <summary>
        /// Raised as a finger presses a touch control, to tick a phone's motor by. Unity's own <c>Handheld.Vibrate</c> is a
        /// long buzz: a plugin for the phone's haptics does better.
        /// </summary>
        public event System.Action TouchTick;

        // After each update's input, and when the page let go of a control by itself.
        void PlayTouch(Document doc)
        {
            var pad = doc.TouchPad(1);
            var before = TouchPad;
            TouchPad = pad;
            bool changed = pad.buttons != before.buttons || pad.left_x != before.left_x || pad.left_y != before.left_y
                || pad.right_x != before.right_x || pad.right_y != before.right_y;
            if (changed)
            {
                SendTouch(pad);
            }
            if (doc.TakeTouchTick())
            {
                TouchTick?.Invoke();
            }
        }

#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM
        Gamepad touchDevice;

        // The standard mapping's buttons as the Input System has them, by index. The triggers (6 and 7) are axes there, and
        // it has no button for a gamepad's own (16).
        static readonly GamepadButton[] TouchButtons =
        {
            GamepadButton.South, GamepadButton.East, GamepadButton.West, GamepadButton.North,
            GamepadButton.LeftShoulder, GamepadButton.RightShoulder, GamepadButton.LeftTrigger, GamepadButton.RightTrigger,
            GamepadButton.Select, GamepadButton.Start, GamepadButton.LeftStick, GamepadButton.RightStick,
            GamepadButton.DpadUp, GamepadButton.DpadDown, GamepadButton.DpadLeft, GamepadButton.DpadRight,
        };

        void SendTouch(RuinTouchPad pad)
        {
            if (!touchGamepad)
            {
                RemoveTouchDevice();
                return;
            }
            if (touchDevice == null || !touchDevice.added)
            {
                touchDevice = InputSystem.AddDevice<Gamepad>("Ruin touch controls");
            }
            var state = new GamepadState
            {
                leftStick = new Vector2(pad.left_x, -pad.left_y),
                rightStick = new Vector2(pad.right_x, -pad.right_y),
                leftTrigger = (pad.buttons & 1u << 6) != 0 ? 1 : 0,
                rightTrigger = (pad.buttons & 1u << 7) != 0 ? 1 : 0,
            };
            for (int i = 0; i < TouchButtons.Length; i++)
            {
                if (i != 6 && i != 7 && (pad.buttons & 1u << i) != 0)
                {
                    state = state.WithButton(TouchButtons[i]);
                }
            }
            // The Input System reads it before the next frame's scripts, as it does its own on-screen controls.
            InputSystem.QueueStateEvent(touchDevice, state);
        }

        // Whether a gamepad is the touch controls', which no page takes for one in the player's hands.
        bool IsTouch(Gamepad pad) => pad != null && pad == touchDevice;

        void RemoveTouchDevice()
        {
            if (touchDevice != null && touchDevice.added)
            {
                InputSystem.RemoveDevice(touchDevice);
            }
            touchDevice = null;
        }
#else
        void SendTouch(RuinTouchPad pad)
        {
        }

        void RemoveTouchDevice()
        {
        }
#endif
    }
}
