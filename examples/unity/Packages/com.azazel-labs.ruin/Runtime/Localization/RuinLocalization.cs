// Pages in the player's language by the localization that's built into Unity (6000.7 and later), once the project has Localization
// Settings. RuinWords.cs in the package's Editor folder puts the pages' words in its tables.

using System.Collections.Generic;
using System.Threading;
using Unity.Localization;
using UnityEngine;
using UnityEngine.Scripting;

[assembly: AlwaysLinkAssembly]

namespace Ruin.Unity
{
    /// <summary>
    /// Finds a page's words in the table collection "Ruin", by their key, and Ruin's own in "Ruin Words". A text with values in it
    /// is a Smart String.
    /// </summary>
    sealed class RuinLocalization : RuinTranslator
    {
        /// <summary>What was asked for in this language and isn't loaded, or isn't there: it's looked for once.</summary>
        readonly HashSet<(string table, string name)> missing = new HashSet<(string, string)>();
        bool changing;

        // A game that sets one of its own does it after this.
        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSplashScreen)]
        static void Begin()
        {
            if (LocalizationSettings.HasSettings)
            {
                var translator = new RuinLocalization();
                LocalizationSettings.SelectedLocaleChanged += translator.Picked;
                Application.quitting += () => LocalizationSettings.SelectedLocaleChanged -= translator.Picked;
                Current = translator;
            }
        }

        void Picked(Locale locale)
        {
            missing.Clear();
            Changed();
        }

        /// <summary>None while the game is in the language it's written in: the pages have those words themselves.</summary>
        public override string Language =>
            LocalizationSettings.SelectedLocale is Locale locale && !IsOwn(locale) ? locale.Code : null;

        static bool IsOwn(Locale locale) => locale.Code == LocalizationSettings.Instance.ProjectLocale?.Code;

        public override string Translate(Translation asked)
        {
            if (!(Find("Ruin", asked.Name) is string text))
            {
                return null;
            }
            // What the page says now, not what it said when its words were gathered.
            if (asked.Source != null && IsProjects("Ruin", asked.Name))
            {
                return null;
            }
            if (asked.Args.Count == 0)
            {
                return Format("Ruin", asked.Name, null);
            }
            string found = Format("Ruin", asked.Name, new object[] { Values(asked) });
            // One that comes out as it was written isn't a Smart String. A value's name in braces is still where it goes.
            return found == text ? asked.Fill(found) : found;
        }

        public override string Word(string word) => Find("Ruin Words", word) == null ? null : Format("Ruin Words", word, null);

        static string Format(string table, string name, object[] values) =>
            LocalizationSettings.ResourceDatabase.GetLocalizedString(table, name, null, values, true, null);

        /// <summary>Whether what's found for it is the text of the language the game is written in.</summary>
        static bool IsProjects(string table, string name)
        {
            var database = LocalizationSettings.ResourceDatabase;
            var own = LocalizationSettings.Instance.ProjectLocale;
            return own != null
                && database.GetTable(table, own)?.GetEntry(name) is IResourceEntry written
                && ReferenceEquals(written, database.GetEntry(table, name, null, true));
        }

        /// <summary>The text as the tables have it, in the player's language or one that falls back to.</summary>
        string Find(string table, string name)
        {
            var database = LocalizationSettings.ResourceDatabase;
            if (database == null || LocalizationSettings.SelectedLocale == null)
            {
                return null;
            }
            if (database.GetEntry(table, name, null, true) is IStringEntry entry && !string.IsNullOrEmpty(entry.Value))
            {
                return entry.Value;
            }
            if (missing.Add((table, name)))
            {
                Load(database, table, name);
            }
            return null;
        }

        /// <summary>Loads the table that has it, whether the language's own or one it falls back to, and shows it then.</summary>
        async void Load(ResourceDatabase database, string table, string name)
        {
            var locale = LocalizationSettings.SelectedLocale;
            var entry = await database.GetEntryAsync(table, name, locale, CancellationToken.None, true);
            if (entry is IStringEntry text && !string.IsNullOrEmpty(text.Value) && locale == LocalizationSettings.SelectedLocale && !changing)
            {
                // All that came in this frame at once.
                changing = true;
                await Awaitable.EndOfFrameAsync();
                changing = false;
                Changed();
            }
        }
    }
}
