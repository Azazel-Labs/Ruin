// Narrator.cs: what a screen reader would say of a page, as text for a voice of the game's own.

using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Ruin
{
    /// <summary>A line for a voice to say.</summary>
    public readonly struct Spoken
    {
        /// <summary>What to say, in words alone.</summary>
        public string Text { get; }

        /// <summary>
        /// Whether it cuts off what's being said, as the player has moved on. Otherwise it waits for that to end.
        /// </summary>
        public bool Interrupts { get; }

        /// <summary>
        /// The language the page says it's in, a tag such as <c>pt-BR</c>, to pick a voice by. Empty when it doesn't say.
        /// </summary>
        public string Language { get; }

        /// <summary>What it's about: an element, or a run of text.</summary>
        public ulong Node { get; }

        internal Spoken(in RuinSpoken said)
        {
            Text = said.text.ToString();
            Interrupts = said.interrupts != 0;
            Language = said.language.ToString();
            Node = said.node;
        }

        public override string ToString() => Text;
    }

    /// <summary>
    /// Follows a player through a page and says what a screen reader would, for where the platform has none that reads it:
    /// a console, or a player who has no reader. Hand each line to whatever speaks. It keeps no page, so one narrator can
    /// follow a game from page to page. Use it from one thread at a time.
    /// </summary>
    public sealed unsafe class Narrator : SafeHandle
    {
        static readonly Spoken[] Nothing = new Spoken[0];

        /// <summary>The user it follows, from 1.</summary>
        public uint User { get; }

        public Narrator(uint user = 1) : base(IntPtr.Zero, true)
        {
            User = user;
            SetHandle((IntPtr)RuinNative.ruin_narrator_new());
            if (IsInvalid)
            {
                throw RuinException.Last("ruin_narrator_new");
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The narrator for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinNarrator* Raw => (RuinNarrator*)Handles.Live(this);

        /// <summary>
        /// What there is to say since the last call, in order: call it after each update of the page. The first time, and
        /// when it's another page, that's the page's title and what has the focus.
        /// </summary>
        public IReadOnlyList<Spoken> Update(Document page)
        {
            nuint count;
            return Lines(page, RuinNative.ruin_narrator_update(Raw, page.Raw, User, &count), count, "ruin_narrator_update");
        }

        /// <summary>What the player is on, once more and with all it's in: for a button that asks "where am I?".</summary>
        public IReadOnlyList<Spoken> ReadFocus(Document page)
        {
            nuint count;
            return Lines(
                page, RuinNative.ruin_narrator_read_focus(Raw, page.Raw, User, &count), count, "ruin_narrator_read_focus");
        }

        /// <summary>The whole page from its top, a line for each thing on it: for a button that reads it out.</summary>
        public IReadOnlyList<Spoken> ReadPage(Document page)
        {
            nuint count;
            return Lines(
                page, RuinNative.ruin_narrator_read_page(Raw, page.Raw, User, &count), count, "ruin_narrator_read_page");
        }

        IReadOnlyList<Spoken> Lines(Document page, RuinSpoken* said, nuint count, string call)
        {
            if (said == null)
            {
                throw RuinException.Last(call);
            }
            var lines = count == 0 ? Nothing : new Spoken[(int)count];
            for (int i = 0; i < lines.Length; i++)
            {
                lines[i] = new Spoken(in said[i]);
            }
            GC.KeepAlive(page);
            GC.KeepAlive(this);
            return lines;
        }

        /// <summary>
        /// Forgets the page it follows, so that the next <see cref="Update"/> starts from the title: for a player who turns
        /// the voice on again. Its words stay.
        /// </summary>
        public void Restart()
        {
            RuinException.Check(RuinNative.ruin_narrator_restart(Raw), "ruin_narrator_restart");
            GC.KeepAlive(this);
        }

        /// <summary>
        /// Whether what the pointer is on is said too, for those who see a little and look with the mouse or a finger.
        /// </summary>
        public void SetFollowsPointer(bool follow)
        {
            RuinException.Check(RuinNative.ruin_narrator_set_follows_pointer(Raw, follow), "ruin_narrator_set_follows_pointer");
            GC.KeepAlive(this);
        }

        /// <summary>
        /// Says <paramref name="to"/> in place of <paramref name="word"/>, one of <see cref="Words"/>, for a page in another
        /// language: "Schaltfläche" for "button". <c>{1}</c> and <c>{2}</c> in a word are where numbers go.
        /// </summary>
        public void SetWord(string word, string to)
        {
            byte[] w = Utf8.Bytes(word), t = Utf8.Bytes(to);
            fixed (byte* wp = w, tp = t)
            {
                RuinException.Check(
                    RuinNative.ruin_narrator_set_word(Raw, wp, (nuint)(w.Length - 1), tp, (nuint)(t.Length - 1)),
                    "ruin_narrator_set_word");
            }
            GC.KeepAlive(this);
        }

        /// <summary>Every word of a narrator's own, in English, which is also what <see cref="SetWord"/> calls it by.</summary>
        public static string[] Words => RuinNative.ruin_narrator_words().ToString().Split('\n');

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_narrator_free((RuinNarrator*)handle);
            return true;
        }
    }
}
