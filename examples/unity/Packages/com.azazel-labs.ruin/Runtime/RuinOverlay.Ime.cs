// Input methods, which Chinese, Japanese and Korean are typed with: what's being composed shows in the page's field as it
// goes, with the system's list of candidates by the caret. The words that are chosen come as typed characters do.

using UnityEngine;

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        // The overlay the system's input method is on for: it's the whole game's, and only one page is typed into.
        static RuinOverlay composer;

        // What's composed now, and the frame that last had some of it.
        string composed = "";
        int composedAt = -1;

        // Whether the keys are the input method's: Enter chooses a word and the arrows a candidate, and Unity sends those
        // keys too. The one that ends a composition can come after its end, in the same frame.
        bool Composing => composed.Length > 0 || composedAt == Time.frameCount;

        void Compose(Document doc, string text)
        {
            if (text == composed || composer != this)
            {
                return;
            }
            composedAt = Time.frameCount;
            composed = text;
            KeyboardTaken = doc.Compose(text).taken != 0;
        }

        // Turns the input method on while a field is typed into, with its candidates under the caret. A password has none.
        unsafe void SyncIme(Document doc)
        {
            RuinTextInput input;
            bool typing = RuinNative.ruin_document_text_input(doc.Raw, &input);
            System.GC.KeepAlive(doc);
            if (!typing || input.hints.secret != 0 || systemKeyboard != null || InspectedElsewhere
                || !(Application.isFocused || IgnoreFocus))
            {
                CloseIme();
                return;
            }
            if (composer != this)
            {
                composer?.CloseIme();
                composer = this;
                UseIme(true);
            }
            // From the window's top left, but on a Mac from its bottom left, as Unity has it.
            float under = input.caret.y + input.caret.height;
            bool mac = Application.platform == RuntimePlatform.OSXPlayer
                || Application.platform == RuntimePlatform.OSXEditor;
            PlaceIme(new Vector2(input.caret.x, mac ? Screen.height - under : under));
        }

        void CloseIme()
        {
            if (composer == this)
            {
                composer = null;
                UseIme(false);
            }
            // The page takes back what was being composed by itself, as the field is left.
            composed = "";
        }
    }
}
