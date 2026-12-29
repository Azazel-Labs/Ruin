// The words of the game's pages, for whatever translates them. Unity's own localization, built in or as the package, takes them
// by the menu Tools > Ruin > Gather Words: see Localization and LocalizationPackage beside this file.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using UnityEngine;

namespace Ruin.Unity
{
    /// <summary>A text that the game's pages ask a translator for.</summary>
    public sealed class RuinText
    {
        internal RuinText(Message found) => First = found;

        internal Message First { get; }

        /// <summary>The page's key for it, with the attribute after a dot when there's one: <c>search.placeholder</c>.</summary>
        public string Name => First.Name;

        /// <summary>
        /// The page's own words, with a value's name in braces where it goes, or null when it has none. <see cref="Plural"/> has
        /// those for every <c>count</c> but one, when they differ.
        /// </summary>
        public string Source => First.Source;

        public string Plural => First.Plural;

        /// <summary>The names of the values it's given.</summary>
        public IReadOnlyList<string> Args => First.Args;

        /// <summary>Whether it's a Smart String in Unity's localization: it has values in it.</summary>
        public bool IsSmart => Args.Count > 0;

        /// <summary>The page's own words as Unity's localization writes them: a Smart String when <see cref="IsSmart"/>.</summary>
        public string Smart
        {
            get
            {
                if (!IsSmart || Source == null)
                {
                    return Source ?? "";
                }
                string one = Escaped(Source);
                return Plural == null ? one : $"{{count:plural:{one.Replace("|", "\\u007C")}|{Escaped(Plural).Replace("|", "\\u007C")}}}";
            }
        }

        /// <summary>Braces are for values alone, and a backslash is itself.</summary>
        string Escaped(string words)
        {
            var said = new StringBuilder(words.Length);
            for (int i = 0; i < words.Length; i++)
            {
                int close = words[i] == '{' ? words.IndexOf('}', i) : -1;
                string name = close < 0 ? null : words.Substring(i + 1, close - i - 1).Trim();
                if (name != null && Args.Contains(name))
                {
                    said.Append('{').Append(name).Append('}');
                    i = close;
                    continue;
                }
                if (words[i] == '{' || words[i] == '}' || words[i] == '\\')
                {
                    said.Append('\\');
                }
                said.Append(words[i]);
            }
            return said.ToString();
        }
    }

    public static class RuinWords
    {
        /// <summary>
        /// Every text the project's pages ask for, once each: those of its <see cref="RuinPage"/> classes, and the pages in
        /// StreamingAssets. The console has a warning for a key whose words aren't the same everywhere. Ruin's own words are in
        /// <see cref="Document.Words"/>.
        /// </summary>
        public static List<RuinText> Find()
        {
            var all = new List<RuinText>();
            var named = new Dictionary<string, RuinText>();
            foreach (string page in Pages())
            {
                using (var doc = Document.Open(page))
                using (var model = new Model(doc))
                {
                    foreach (var found in model.FindMessages())
                    {
                        if (!named.TryGetValue(found.Name, out var text))
                        {
                            text = new RuinText(found);
                            named.Add(found.Name, text);
                            all.Add(text);
                        }
                        else if (found.Source != null && (found.Source != text.Source || found.Plural != text.Plural))
                        {
                            Debug.LogWarning($"Ruin: the page's words for {found.Name} are \"{text.Source}\" at {text.First.Place}, and " +
                                $"\"{found.Source}\" at {found.Place}: a key has one text. Give one of them another key.");
                        }
                    }
                }
            }
            return all;
        }

        static IEnumerable<string> Pages()
        {
            var pages = new SortedSet<string>(StringComparer.Ordinal);
            foreach (var type in RuinPageBuild.Classes)
            {
                string page = RuinPageFiles.Find(type, out string why);
                if (page != null)
                {
                    pages.Add(page);
                }
                else
                {
                    Debug.LogWarning("Ruin: " + why);
                }
            }
            if (Directory.Exists(Application.streamingAssetsPath))
            {
                pages.UnionWith(Directory.GetFiles(Application.streamingAssetsPath, "*.html", SearchOption.AllDirectories));
            }
            return pages;
        }
    }
}
