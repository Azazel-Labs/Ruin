// Which keyboard the page's text fields are typed into on without a real one: the system's on a phone or a tablet, and
// Ruin's own, which a gamepad types on, on a console.

using System;
using UnityEngine;

namespace Ruin.Unity
{
    /// <summary>The keyboard a page's text fields open.</summary>
    public enum OverlayKeyboard
    {
        /// <summary>Ruin's on a console, else the system's.</summary>
        Automatic,

        /// <summary>The system's on-screen keyboard where Unity has one, as on a phone or a tablet.</summary>
        System,

        /// <summary>Ruin's own, on the page: a gamepad, the mouse or a finger types on it.</summary>
        Ruin,
    }

    /// <summary>A system's on-screen keyboard while it's open: Unity's <c>TouchScreenKeyboard</c>, or a test's.</summary>
    public interface ISystemKeyboard
    {
        /// <summary>All the text it edits.</summary>
        string Text { get; set; }

        /// <summary>Whether it's open, and how it was closed.</summary>
        TouchScreenKeyboard.Status Status { get; }

        /// <summary>Puts it away.</summary>
        void Close();
    }

    public sealed partial class RuinOverlay
    {
        [Tooltip("What the page's text fields are typed into on without a real keyboard. Automatic is Ruin's own on a console, " +
            "which a gamepad types on, and the system's elsewhere, as on a phone or a tablet.")]
        public OverlayKeyboard keyboard = OverlayKeyboard.Automatic;

        /// <summary>
        /// Opens the system's on-screen keyboard with a field's text, for the keyboard it asks for, or returns null
        /// where there is none. A test puts its own here.
        /// </summary>
        public Func<string, RuinInputHints, ISystemKeyboard> OpenKeyboard = TouchKeyboard.Open;

        ISystemKeyboard systemKeyboard;
        // The field it was opened for, which it isn't opened for again until the user taps it.
        ulong keyboardField = RuinNative.RUIN_NO_NODE;
        string keyboardText;
        bool tapped;
        uint keyboardMode = RuinNative.RUIN_KEYBOARD_HOST;

        bool RuinsKeyboard => keyboard == OverlayKeyboard.Ruin
            || (keyboard == OverlayKeyboard.Automatic && Application.isConsolePlatform);

        // Chooses the keyboard, before the frame's input.
        unsafe void ChooseKeyboard(Document doc)
        {
            uint mode = RuinsKeyboard ? RuinNative.RUIN_KEYBOARD_ON_SCREEN : RuinNative.RUIN_KEYBOARD_HOST;
            if (mode != keyboardMode)
            {
                keyboardMode = mode;
                RuinException.Check(
                    RuinNative.ruin_document_set_keyboard_mode(doc.Raw, 1, mode), "ruin_document_set_keyboard_mode");
                GC.KeepAlive(doc);
            }
        }

        // Opens the system's keyboard for the field being typed into, puts what's typed on it in the field, and puts it
        // away when the user leaves the field.
        unsafe void SyncKeyboard(Document doc)
        {
            bool again = tapped;
            tapped = false;
            RuinTextInput input;
            bool typing = RuinNative.ruin_document_text_input(doc.Raw, &input);
            GC.KeepAlive(doc);
            if (!typing || input.hints.mode == RuinNative.RUIN_INPUT_MODE_NONE)
            {
                CloseKeyboard();
                return;
            }
            if (input.field != keyboardField || (again && systemKeyboard == null))
            {
                CloseKeyboard();
                keyboardField = input.field;
                keyboardText = doc.Value(input.field);
                systemKeyboard = OpenKeyboard?.Invoke(keyboardText, input.hints);
            }
            if (systemKeyboard == null)
            {
                return;
            }
            var status = systemKeyboard.Status;
            // Canceled, Unity's keyboard goes back to the text it was opened with: what was typed stays, as in a browser.
            string text = status == TouchScreenKeyboard.Status.Canceled ? keyboardText : systemKeyboard.Text ?? "";
            bool done = status == TouchScreenKeyboard.Status.Done && input.hints.multiline == 0;
            if (text != keyboardText || done)
            {
                Commit(doc, text, done);
                // The field may keep less of it: it has a `maxlength`, say. The inspector's have no node on the page to ask.
                keyboardText = input.field == RuinNative.RUIN_NO_NODE ? text : doc.Value(input.field);
                if (keyboardText != text && status == TouchScreenKeyboard.Status.Visible)
                {
                    systemKeyboard.Text = keyboardText;
                }
            }
            if (status != TouchScreenKeyboard.Status.Visible)
            {
                // Closed by the user: it opens again when they tap the field.
                systemKeyboard = null;
            }
        }

        unsafe void Commit(Document doc, string text, bool submit)
        {
            byte[] bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                KeyboardTaken = RuinNative.ruin_document_commit_text(doc.Raw, p, (nuint)(bytes.Length - 1),
                    submit ? RuinSubmit.Yes : RuinSubmit.No).taken != 0;
            }
            GC.KeepAlive(doc);
        }

        void CloseKeyboard()
        {
            systemKeyboard?.Close();
            systemKeyboard = null;
            keyboardField = RuinNative.RUIN_NO_NODE;
        }

        sealed class TouchKeyboard : ISystemKeyboard
        {
            readonly TouchScreenKeyboard keyboard;

            TouchKeyboard(TouchScreenKeyboard keyboard) => this.keyboard = keyboard;

            public static ISystemKeyboard Open(string text, RuinInputHints hints)
            {
                // Where a field is typed into in place, a real keyboard is connected, and its keys come as they always do.
                if (!TouchScreenKeyboard.isSupported || TouchScreenKeyboard.isInPlaceEditingAllowed)
                {
                    return null;
                }
                // The page shows the text, so the system's own box for it is left out where that can be.
                TouchScreenKeyboard.hideInput = true;
                var opened = TouchScreenKeyboard.Open(
                    text, TypeOf(hints), hints.autocorrect != 0, hints.multiline != 0, hints.secret != 0, false, "");
                return opened == null ? null : new TouchKeyboard(opened);
            }

            public string Text
            {
                get => keyboard.text;
                set => keyboard.text = value;
            }

            public TouchScreenKeyboard.Status Status => keyboard.status;

            public void Close() => keyboard.active = false;
        }

        /// <summary>Unity's nearest keyboard to the one a field asks for.</summary>
        public static TouchScreenKeyboardType TypeOf(RuinInputHints hints)
        {
            switch (hints.mode)
            {
                case RuinNative.RUIN_INPUT_MODE_NUMERIC:
                    return TouchScreenKeyboardType.NumberPad;
                case RuinNative.RUIN_INPUT_MODE_DECIMAL:
                    return TouchScreenKeyboardType.DecimalPad;
                case RuinNative.RUIN_INPUT_MODE_NUMBER:
                    return TouchScreenKeyboardType.NumbersAndPunctuation;
                case RuinNative.RUIN_INPUT_MODE_TEL:
                    return TouchScreenKeyboardType.PhonePad;
                case RuinNative.RUIN_INPUT_MODE_EMAIL:
                    return TouchScreenKeyboardType.EmailAddress;
                case RuinNative.RUIN_INPUT_MODE_URL:
                    return TouchScreenKeyboardType.URL;
                case RuinNative.RUIN_INPUT_MODE_SEARCH:
                    return TouchScreenKeyboardType.Search;
                default:
                    return TouchScreenKeyboardType.Default;
            }
        }
    }
}
