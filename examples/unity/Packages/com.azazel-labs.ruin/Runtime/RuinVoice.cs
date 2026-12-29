// A page read aloud: what a screen reader would say of it, for a voice of the game's own.

using System;
using System.Collections.Generic;

namespace Ruin.Unity
{
    /// <summary>A component's narrator, which follows its page while the component's <c>readAloud</c> is on.</summary>
    sealed class RuinVoice : IDisposable
    {
        Narrator narrator;
        bool on;

        /// <summary>Made when it's first asked for: a page that's never read costs nothing.</summary>
        public Narrator Narrator => narrator ??= new Narrator();

        /// <summary>After each update of the page.</summary>
        public void Follow(Document doc, bool read, Action<Spoken> say)
        {
            if (on != read)
            {
                on = read;
                narrator?.Restart();
            }
            if (on)
            {
                Say(Narrator.Update(doc), say);
            }
        }

        public static void Say(IReadOnlyList<Spoken> lines, Action<Spoken> say)
        {
            for (int i = 0; i < lines.Count; i++)
            {
                say?.Invoke(lines[i]);
            }
        }

        public void Dispose()
        {
            narrator?.Dispose();
            narrator = null;
        }
    }
}
