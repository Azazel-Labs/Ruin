// Unity's key codes as the UI Events names Ruin takes: `key`, what the key means ("a", "Enter"), and `code`, which
// key it is ("KeyA"). Unity's KeyCode names the key on a US layout, so `key` is too, for the keys that type;
// what they type on the user's layout comes as text (IMGUI's characters), which is what a field uses.

using System;
using UnityEngine;
#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM
using UnityEngine.InputSystem;
#endif

namespace Ruin.Unity
{
    public static class RuinKeys
    {
        /// <summary>
        /// The key's UI Events key and code, or (null, null) for one Ruin has no use for. Of what's held with it, only
        /// <see cref="EventModifiers.Shift"/> changes them.
        /// </summary>
        public static (string key, string code) Name(KeyCode k, EventModifiers held)
        {
            bool shift = (held & EventModifiers.Shift) != 0;
            if (k >= KeyCode.A && k <= KeyCode.Z)
            {
                char c = (char)('a' + (k - KeyCode.A));
                return ((shift ? char.ToUpperInvariant(c) : c).ToString(), "Key" + char.ToUpperInvariant(c));
            }
            if (k >= KeyCode.Alpha0 && k <= KeyCode.Alpha9)
            {
                string digit = ((int)(k - KeyCode.Alpha0)).ToString();
                return (digit, "Digit" + digit);
            }
            if (k >= KeyCode.Keypad0 && k <= KeyCode.Keypad9)
            {
                string digit = ((int)(k - KeyCode.Keypad0)).ToString();
                return (digit, "Numpad" + digit);
            }
            if (k >= KeyCode.F1 && k <= KeyCode.F15)
            {
                string f = "F" + (1 + (k - KeyCode.F1));
                return (f, f);
            }
            switch (k)
            {
                case KeyCode.Return: return ("Enter", "Enter");
                case KeyCode.KeypadEnter: return ("Enter", "NumpadEnter");
                case KeyCode.Tab: return ("Tab", "Tab");
                case KeyCode.Escape: return ("Escape", "Escape");
                case KeyCode.Backspace: return ("Backspace", "Backspace");
                case KeyCode.Delete: return ("Delete", "Delete");
                case KeyCode.Insert: return ("Insert", "Insert");
                case KeyCode.Space: return (" ", "Space");
                case KeyCode.LeftArrow: return ("ArrowLeft", "ArrowLeft");
                case KeyCode.RightArrow: return ("ArrowRight", "ArrowRight");
                case KeyCode.UpArrow: return ("ArrowUp", "ArrowUp");
                case KeyCode.DownArrow: return ("ArrowDown", "ArrowDown");
                case KeyCode.Home: return ("Home", "Home");
                case KeyCode.End: return ("End", "End");
                case KeyCode.PageUp: return ("PageUp", "PageUp");
                case KeyCode.PageDown: return ("PageDown", "PageDown");
                case KeyCode.LeftShift: return ("Shift", "ShiftLeft");
                case KeyCode.RightShift: return ("Shift", "ShiftRight");
                case KeyCode.LeftControl: return ("Control", "ControlLeft");
                case KeyCode.RightControl: return ("Control", "ControlRight");
                case KeyCode.LeftAlt: return ("Alt", "AltLeft");
                case KeyCode.RightAlt: return ("Alt", "AltRight");
                case KeyCode.AltGr: return ("AltGraph", "AltRight");
                case KeyCode.LeftCommand: return ("Meta", "MetaLeft");
                case KeyCode.RightCommand: return ("Meta", "MetaRight");
                case KeyCode.LeftWindows: return ("Meta", "MetaLeft");
                case KeyCode.RightWindows: return ("Meta", "MetaRight");
                case KeyCode.Menu: return ("ContextMenu", "ContextMenu");
                case KeyCode.CapsLock: return ("CapsLock", "CapsLock");
                case KeyCode.Minus: return (shift ? "_" : "-", "Minus");
                case KeyCode.Equals: return (shift ? "+" : "=", "Equal");
                case KeyCode.LeftBracket: return (shift ? "{" : "[", "BracketLeft");
                case KeyCode.RightBracket: return (shift ? "}" : "]", "BracketRight");
                case KeyCode.Backslash: return (shift ? "|" : "\\", "Backslash");
                case KeyCode.Semicolon: return (shift ? ":" : ";", "Semicolon");
                case KeyCode.Quote: return (shift ? "\"" : "'", "Quote");
                case KeyCode.BackQuote: return (shift ? "~" : "`", "Backquote");
                case KeyCode.Comma: return (shift ? "<" : ",", "Comma");
                case KeyCode.Period: return (shift ? ">" : ".", "Period");
                case KeyCode.Slash: return (shift ? "?" : "/", "Slash");
                case KeyCode.KeypadPeriod: return (".", "NumpadDecimal");
                case KeyCode.KeypadDivide: return ("/", "NumpadDivide");
                case KeyCode.KeypadMultiply: return ("*", "NumpadMultiply");
                case KeyCode.KeypadMinus: return ("-", "NumpadSubtract");
                case KeyCode.KeypadPlus: return ("+", "NumpadAdd");
                default: return (null, null);
            }
        }

        [Obsolete("Say EventModifiers.Shift for true, and EventModifiers.None for false.")]
        public static (string key, string code) Name(KeyCode k, bool shift) =>
            Name(k, shift ? EventModifiers.Shift : EventModifiers.None);

#if ENABLE_INPUT_SYSTEM && RUIN_INPUT_SYSTEM
        /// <summary>The KeyCode of an Input System key, or None for one <see cref="Name"/> has no name for.</summary>
        public static KeyCode KeyCodeOf(Key k)
        {
            if (k >= Key.A && k <= Key.Z) return KeyCode.A + (k - Key.A);
            if (k >= Key.Digit1 && k <= Key.Digit9) return KeyCode.Alpha1 + (k - Key.Digit1);
            if (k >= Key.Numpad0 && k <= Key.Numpad9) return KeyCode.Keypad0 + (k - Key.Numpad0);
            if (k >= Key.F1 && k <= Key.F12) return KeyCode.F1 + (k - Key.F1);
            switch (k)
            {
                case Key.Digit0: return KeyCode.Alpha0;
                case Key.Enter: return KeyCode.Return;
                case Key.NumpadEnter: return KeyCode.KeypadEnter;
                case Key.Tab: return KeyCode.Tab;
                case Key.Escape: return KeyCode.Escape;
                case Key.Backspace: return KeyCode.Backspace;
                case Key.Delete: return KeyCode.Delete;
                case Key.Insert: return KeyCode.Insert;
                case Key.Space: return KeyCode.Space;
                case Key.LeftArrow: return KeyCode.LeftArrow;
                case Key.RightArrow: return KeyCode.RightArrow;
                case Key.UpArrow: return KeyCode.UpArrow;
                case Key.DownArrow: return KeyCode.DownArrow;
                case Key.Home: return KeyCode.Home;
                case Key.End: return KeyCode.End;
                case Key.PageUp: return KeyCode.PageUp;
                case Key.PageDown: return KeyCode.PageDown;
                case Key.LeftShift: return KeyCode.LeftShift;
                case Key.RightShift: return KeyCode.RightShift;
                case Key.LeftCtrl: return KeyCode.LeftControl;
                case Key.RightCtrl: return KeyCode.RightControl;
                case Key.LeftAlt: return KeyCode.LeftAlt;
                case Key.RightAlt: return KeyCode.RightAlt;
                case Key.LeftMeta: return KeyCode.LeftCommand;
                case Key.RightMeta: return KeyCode.RightCommand;
                case Key.ContextMenu: return KeyCode.Menu;
                case Key.CapsLock: return KeyCode.CapsLock;
                case Key.Minus: return KeyCode.Minus;
                case Key.Equals: return KeyCode.Equals;
                case Key.LeftBracket: return KeyCode.LeftBracket;
                case Key.RightBracket: return KeyCode.RightBracket;
                case Key.Backslash: return KeyCode.Backslash;
                case Key.Semicolon: return KeyCode.Semicolon;
                case Key.Quote: return KeyCode.Quote;
                case Key.Backquote: return KeyCode.BackQuote;
                case Key.Comma: return KeyCode.Comma;
                case Key.Period: return KeyCode.Period;
                case Key.Slash: return KeyCode.Slash;
                case Key.NumpadPeriod: return KeyCode.KeypadPeriod;
                case Key.NumpadDivide: return KeyCode.KeypadDivide;
                case Key.NumpadMultiply: return KeyCode.KeypadMultiply;
                case Key.NumpadMinus: return KeyCode.KeypadMinus;
                case Key.NumpadPlus: return KeyCode.KeypadPlus;
                default: return KeyCode.None;
            }
        }
#endif
    }
}
