// Unity's key codes as the UI Events names Ruin takes: `key`, what the key means ("a", "Enter"), and `code`, which
// key it is ("KeyA"). Unity's KeyCode names the key on a US layout, so `key` is too, for the keys that type;
// what they type on the user's layout comes as text (IMGUI's characters), which is what a field uses.

using UnityEngine;

namespace Ruin.Unity
{
    public static class RuinKeys
    {
        /// <summary>The key's UI Events key and code, or (null, null) for one Ruin has no use for.</summary>
        public static (string key, string code) Name(KeyCode k, bool shift)
        {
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
    }
}
