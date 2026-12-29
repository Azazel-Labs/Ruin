// Pages in the player's language by Unity's Localization package, com.unity.localization, once the project has Localization
// Settings. RuinWords.cs in the package's Editor folder puts the pages' words in its string tables.

using System.Collections.Generic;
using UnityEngine;
using UnityEngine.Localization;
using UnityEngine.Localization.Settings;
using UnityEngine.Localization.Tables;
using UnityEngine.Scripting;

[assembly: AlwaysLinkAssembly]

namespace Ruin.Unity
{
    /// <summary>
    /// Finds a page's words in the string table collection "Ruin", by their key, and Ruin's own in "Ruin Words". A text with
    /// values in it is a Smart String.
    /// </summary>
    sealed class RuinLocalizationPackage : RuinTranslator
    {
        /// <summary>What was asked for before it was loaded, and how much of that still isn't.</summary>
        sealed class Loading
        {
            public readonly HashSet<(string table, string name)> Asked = new HashSet<(string, string)>();
            public int Left;
        }

        /// <summary>One for each pick of a language: what was still loading for the last one says nothing of this one.</summary>
        Loading loading = new Loading();
        Locale locale;

        // After RuinLocalization, which has the project's words when it uses what's built into Unity. A game that sets one of
        // its own does it after this.
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        static void Begin()
        {
            if (Current == null && LocalizationSettings.HasSettings)
            {
                var translator = new RuinLocalizationPackage();
                LocalizationSettings.SelectedLocaleChanged += translator.Picked;
                Application.quitting += () => LocalizationSettings.SelectedLocaleChanged -= translator.Picked;
                LocalizationSettings.SelectedLocaleAsync.Completed += first =>
                {
                    // The game may have picked another by the time the first one is known.
                    if (translator.locale == null)
                    {
                        translator.Picked(first.Result);
                    }
                };
                Current = translator;
            }
        }

        void Picked(Locale picked)
        {
            locale = picked;
            loading = new Loading();
            Changed();
        }

        /// <summary>None while the game is in the language it's written in: the pages have those words themselves.</summary>
        public override string Language => locale == null || IsOwn(locale.Identifier) ? null : locale.Identifier.Code;

        static bool IsOwn(LocaleIdentifier language) =>
            LocalizationSettings.ProjectLocale is Locale own && own.Identifier.Code == language.Code;

        public override string Translate(Translation asked) => Find("Ruin", asked.Name, asked);

        public override string Word(string word) => Find("Ruin Words", word, null);

        string Find(string table, string name, Translation values)
        {
            if (locale == null)
            {
                return null;
            }
            var asked = LocalizationSettings.StringDatabase.GetTableEntryAsync(table, name, locale);
            if (!asked.IsDone)
            {
                var now = loading;
                if (now.Asked.Add((table, name)))
                {
                    now.Left++;
                    asked.Completed += _ =>
                    {
                        // One telling is for all that was asked for since the last: they're in the same tables.
                        if (--now.Left == 0 && now == loading)
                        {
                            Changed();
                        }
                    };
                }
                return null;
            }
            var entry = asked.Result.Entry;
            if (entry == null || string.IsNullOrEmpty(entry.Value))
            {
                return null;
            }
            // What the page says now, not what it said when its words were gathered.
            if (values?.Source != null && IsOwn(entry.Table.LocaleIdentifier))
            {
                return null;
            }
            if (values == null || values.Args.Count == 0)
            {
                return entry.GetLocalizedString();
            }
            // In a text that isn't a Smart String, a value's name in braces is still where it goes.
            return entry.IsSmart ? entry.GetLocalizedString(new object[] { Values(values) }) : values.Fill(entry.GetLocalizedString());
        }
    }
}
