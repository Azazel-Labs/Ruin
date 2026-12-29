// Tools > Ruin > Gather Words, for the localization that's built into Unity.

using System.Collections.Generic;
using System.Linq;
using Unity.Localization;
using Unity.Localization.Editor;
using UnityEditor;
using UnityEngine;

namespace Ruin.Unity
{
    public static class RuinLocalizationWords
    {
        const string Folder = "Assets/Localization";

        /// <summary>
        /// Puts what the project's pages say in the project locale's table of the collection "Ruin", and makes that when there's
        /// none. What a page says now replaces what it said. Translations stay, as does a text that no page has any more, and
        /// what somebody wrote for a key that has no words in the page. "Ruin Words" is what Ruin says itself, in English.
        /// </summary>
        [MenuItem("Tools/Ruin/Gather Words")]
        public static void Gather()
        {
            var locale = LocalizationEditorSettings.ActiveSettings is LocalizationSettings settings ? settings.ProjectLocale : null;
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
            var collection = LocalizationEditorSettings.GetCollection(name);
            if (collection == null)
            {
                if (!AssetDatabase.IsValidFolder(Folder))
                {
                    AssetDatabase.CreateFolder("Assets", "Localization");
                }
                collection = LocalizationEditorSettings.CreateCollection(Folder, name);
            }
            var table = collection.GetTable(locale.Identifier) ?? LocalizationEditorSettings.AddTable(collection, locale);
            foreach (var (key, words, smart) in texts)
            {
                LocalizationEditorSettings.CreateStringEntry(collection, key);
                if (words != null || table.GetEntry(key) == null)
                {
                    table.AddStringEntry(key, words ?? "", smart);
                }
            }
            EditorUtility.SetDirty(table);
            EditorUtility.SetDirty(collection.SharedData);
        }
    }
}
