// Tools > Ruin > Gather Words, for Unity's Localization package.

using System.Collections.Generic;
using System.Linq;
using UnityEditor;
using UnityEditor.Localization;
using UnityEngine;
using UnityEngine.Localization;
using UnityEngine.Localization.Settings;
using UnityEngine.Localization.Tables;

namespace Ruin.Unity
{
    public static class RuinLocalizationPackageWords
    {
        const string Folder = "Assets/Localization";

        /// <summary>
        /// Puts what the project's pages say in the project locale's table of the collection "Ruin", and makes that when there's
        /// none. What a page says now replaces what it said. Translations stay, as does a text that no page has any more, and
        /// what somebody wrote for a key that has no words in the page. "Ruin Words" is what Ruin says itself, in English.
        /// </summary>
        [MenuItem("Tools/Ruin/Gather Words (Localization Package)")]
        public static void Gather()
        {
            var locale = LocalizationSettings.HasSettings ? LocalizationSettings.ProjectLocale : null;
            if (locale == null)
            {
                Debug.LogError("Ruin: the localization settings have no project locale: pick the one your pages are written in");
                return;
            }
            var texts = RuinWords.Find();
            Fill("Ruin", locale, texts.Select(t => (t.Name, t.Source == null ? null : t.Smart, t.IsSmart)));
            bool english = locale.Identifier.Code.Split('-')[0] == "en";
            Fill("Ruin Words", locale, Document.Words.Select(word => (word, english ? word : null, false)));
            AssetDatabase.SaveAssets();
            Debug.Log($"Ruin: the tables Ruin and Ruin Words have the {texts.Count} texts of the pages, and Ruin's own");
        }

        static void Fill(string name, Locale locale, IEnumerable<(string key, string words, bool smart)> texts)
        {
            var collection = LocalizationEditorSettings.GetStringTableCollection(name)
                ?? LocalizationEditorSettings.CreateStringTableCollection(name, Folder);
            var table = (StringTable)(collection.GetTable(locale.Identifier) ?? collection.AddNewTable(locale.Identifier));
            foreach (var (key, words, smart) in texts)
            {
                if (!collection.SharedData.Contains(key))
                {
                    collection.SharedData.AddKey(key);
                }
                if (words != null || table.GetEntry(key) == null)
                {
                    table.AddEntry(key, words ?? "").IsSmart = smart;
                }
            }
            EditorUtility.SetDirty(table);
            EditorUtility.SetDirty(collection.SharedData);
        }
    }
}
