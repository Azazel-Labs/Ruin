// The page in the player's language. Unity's localization, built in or as the package, has a translator of its own beside this
// file, in Localization and LocalizationPackage. A game with another one writes its own:
//
//     sealed class MyWords : RuinTranslator
//     {
//         public override string Language => Lang.Current;                      // "pt-BR"
//         public override string Translate(Translation asked) => Lang.Has(asked.Name) ? asked.Fill(Lang.Get(asked.Name)) : null;
//     }
//
//     RuinTranslator.Current = new MyWords();

using System;
using System.Collections.Generic;
using UnityEngine;

namespace Ruin.Unity
{
    /// <summary>
    /// Where the words of the game's pages come from in the player's language: what markup asks for by key
    /// (<c>data-t="title"</c>, <c>{{t('coins', ...)}}</c>), and what Ruin says itself.
    /// </summary>
    public abstract class RuinTranslator
    {
        /// <summary>
        /// The one that every <see cref="RuinOverlay"/> and <see cref="RuinPanel"/> asks: Unity's own localization's, where the
        /// project has that, until the game puts another here. Null shows every page's own words.
        /// </summary>
        public static RuinTranslator Current { get; set; }

        /// <summary>
        /// The language the words are in, <c>de</c> or <c>pt-BR</c>: a page that asks for words says so, and turns around for one
        /// that's read from the right. Null or empty while pages show their own words, which leaves the language they say.
        /// </summary>
        public abstract string Language { get; }

        /// <summary>
        /// The text to show for what a page asks for, its values in it, or null where there's no translation: then the page's own
        /// words show. It's called as the page is updated, for a message whose values changed and after <see cref="Changed"/>.
        /// </summary>
        public abstract string Translate(Translation asked);

        /// <summary>
        /// One of Ruin's own words, such as the "Paste" of a text field's menu (<see cref="Document.Words"/> has them all), or null
        /// to leave it in English. <c>{1}</c> and <c>{2}</c> in it are where a number or a name goes.
        /// </summary>
        public virtual string Word(string word) => null;

        /// <summary>
        /// A message's values by name, as Unity's Smart Strings and most formatters take them: text, true or false, and numbers,
        /// whole ones as a <c>long</c>.
        /// </summary>
        protected static Dictionary<string, object> Values(Translation asked)
        {
            var values = new Dictionary<string, object>(asked.Args.Count);
            foreach (var (name, value) in asked.Args)
            {
                double number = value.Number;
                values[name] = value.Kind == RuinNative.RUIN_VALUE_BOOL ? value.Boolean
                    : value.Kind != RuinNative.RUIN_VALUE_NUMBER ? value.ToString()
                    : number == Math.Floor(number) && Math.Abs(number) < 1e15 ? (long)number
                    : (object)number;
            }
            return values;
        }

        internal int Revision { get; private set; }

        /// <summary>Has every page ask for its words again: the player picked another language, or translations came.</summary>
        public void Changed() => Revision++;

        // For an editor that enters play mode without loading the game's code again.
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.SubsystemRegistration)]
        static void Forget() => Current = null;
    }

    /// <summary>What an overlay or a panel does to have its page translated.</summary>
    sealed class RuinPageLanguage
    {
        Document followed;
        RuinTranslator translator;
        int revision;
        bool asks;

        /// <summary>Has <paramref name="model"/>, which isn't bound yet, ask the game's translator for its page's messages.</summary>
        public void Give(Model model)
        {
            asks = model.FindMessages().Length > 0;
            model.Translate(asked => RuinTranslator.Current?.Translate(asked));
        }

        public Model NewModel(Document page)
        {
            var model = new Model(page);
            Give(model);
            return model;
        }

        /// <summary>
        /// Each frame, before the model is flushed: puts the page in the player's language when it's new or that changed.
        /// </summary>
        public void Follow(Document page, ref Model model)
        {
            var now = RuinTranslator.Current;
            bool fresh = page != followed;
            if (!fresh && now == translator && (now?.Revision ?? 0) == revision)
            {
                return;
            }
            if (fresh && model == null)
            {
                // Nobody has to give this page anything, or somebody still will: they ask for its Model.
                model = NewModel(page);
                if (!asks || model.UsesNames())
                {
                    model.Dispose();
                    model = null;
                }
            }
            bool had = !fresh && translator != null;
            (followed, translator, revision) = (page, now, now?.Revision ?? 0);
            if (now == null && !had)
            {
                return;
            }
            foreach (string word in Document.Words)
            {
                page.SetWord(word, now?.Word(word) ?? word);
            }
            if (asks)
            {
                page.SetLanguage(now?.Language ?? "");
            }
            if (model != null && model.IsBound)
            {
                model.LocaleChanged();
            }
        }
    }
}
