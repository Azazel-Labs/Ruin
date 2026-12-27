// A page that is your own class. Put the two side by side, and the component on an object:
//
//     Assets/Shop/shop.html    <h1>{{gold}} gold</h1> <button data-on-activated="buy(5)">Buy</button>
//     Assets/Shop/Shop.cs      public class Shop : RuinPage { public int gold = 25; void Buy(int price) => gold -= price; }
//
// There's nothing to register, and nothing to tell when a value changes: each frame, the values the page uses are read and
// the page is given those that changed. Every script callback (Start, Update and the rest) is yours: RuinPage has none.

using System;
using System.Collections.Generic;
using System.IO;
using UnityEngine;

namespace Ruin.Unity
{
    /// <summary>
    /// A page whose values and handlers are this class's own, by name: <c>{{gold}}</c> is its field or property <c>gold</c>
    /// (or <c>Gold</c>), <c>data-for="item in items"</c> goes through its list <c>Items</c>, and
    /// <c>data-on-activated="buy(item)"</c> calls its method <c>Buy</c> with the item. Public or private, it's all the same
    /// to the page. What it names that the class doesn't have is an error in the console, with what to write.
    /// <para>
    /// The page is the HTML file of the class's name beside its script, or else the only one of that name in the project:
    /// <c>Shop.cs</c> has <c>shop.html</c>, and <c>PauseMenu.cs</c> has <c>pause-menu.html</c> or <c>pause_menu.html</c>. A build takes it along, with the style sheets, pictures and fonts it names. In
    /// the editor, saving any of them shows at once.
    /// </para>
    /// <para>
    /// It's drawn over the screen by the <see cref="RuinOverlay"/> that comes with it. Add a <see cref="RuinPanel"/> to the
    /// object, and it stands there in the world instead.
    /// </para>
    /// </summary>
    [RequireComponent(typeof(RuinOverlay))]
    public abstract class RuinPage : MonoBehaviour
    {
        // Set by the component that shows it, as this has no callbacks: one here would be hidden by a class's own.
        internal Document shown;
        internal Model bound;

        /// <summary>The page, once it's loaded, and null until then: before the first Update, but on Android and the web.</summary>
        public Document Document => shown;

        /// <summary>What the page reads and calls, once it's loaded: for what isn't this class's to have.</summary>
        public Model Model => bound;

        /// <summary>Raised for each event of the page's event log, before each frame: activations, presses, keys.</summary>
        public event Action<RuinEvent> PageEvent;

        internal void Raise(RuinEvent e) => PageEvent?.Invoke(e);
    }

    /// <summary>Where the pages of classes are, in the project and in a build.</summary>
    static class RuinPageFiles
    {
        /// <summary>The folder a class's page is in, in a build's StreamingAssets: see RuinPageBuild.cs.</summary>
        public static string Folder(Type type) => "RuinPages/" + type.FullName.Replace('+', '.');

        public const string Html = "page.html";

        /// <summary>
        /// The name in that folder of a file the page calls <paramref name="name"/>, which can be in any folder, and on any case
        /// of file system.
        /// </summary>
        public static string Of(uint kind, string name)
        {
            uint hash = 2166136261;
            foreach (byte b in System.Text.Encoding.UTF8.GetBytes(kind + name))
            {
                hash = (hash ^ b) * 16777619;
            }
            return hash.ToString("x8");
        }

        /// <summary>The next file that a page read from text names and wasn't given: see <see cref="Give"/>.</summary>
        public static unsafe bool Wanted(Document doc, out uint kind, out string name)
        {
            RuinStr wanted;
            kind = RuinNative.ruin_document_wanted_file(doc.Raw, &wanted);
            name = kind == RuinNative.RUIN_FILE_NONE ? null : wanted.ToString();
            GC.KeepAlive(doc);
            return name != null;
        }

        /// <summary>Gives a page a file it wants, or says there's none, which its diagnostics have.</summary>
        public static unsafe void Give(Document doc, uint kind, string name, byte[] file)
        {
            byte[] named = System.Text.Encoding.UTF8.GetBytes(name), why = System.Text.Encoding.UTF8.GetBytes("no such file");
            fixed (byte* n = named)
            fixed (byte* w = why)
            fixed (byte* bytes = file)
            {
                if (file == null)
                {
                    RuinNative.ruin_document_file_failed(doc.Raw, kind, n, (nuint)named.Length, w, (nuint)why.Length);
                }
                else
                {
                    // One that can't be read is in the diagnostics too.
                    RuinNative.ruin_document_load_file(doc.Raw, kind, n, (nuint)named.Length, bytes, (nuint)file.Length);
                }
            }
            GC.KeepAlive(doc);
        }

#if UNITY_EDITOR
        /// <summary>The page of <paramref name="type"/> in the project, or null and <paramref name="why"/> there's none.</summary>
        public static string Find(Type type, out string why)
        {
            string script = null;
            foreach (string guid in UnityEditor.AssetDatabase.FindAssets($"{type.Name} t:MonoScript"))
            {
                string path = UnityEditor.AssetDatabase.GUIDToAssetPath(guid);
                if (UnityEditor.AssetDatabase.LoadAssetAtPath<UnityEditor.MonoScript>(path)?.GetClass() == type)
                {
                    script = path;
                }
            }
            // PauseMenu.cs has PauseMenu.html, pause_menu.html or pause-menu.html.
            static string Bare(string name) => name.Replace("_", "").Replace("-", "").ToLowerInvariant();
            bool Named(string path) => path.EndsWith(".html", StringComparison.OrdinalIgnoreCase)
                && Bare(Path.GetFileNameWithoutExtension(path)) == Bare(type.Name);
            List<string> pages = new List<string>(), elsewhere = new List<string>();
            if (script != null)
            {
                string folder = Path.GetFullPath(UnityEditor.FileUtil.GetPhysicalPath(Path.GetDirectoryName(script)));
                pages.AddRange(Array.FindAll(Directory.GetFiles(folder), Named));
                if (pages.Count == 1)
                {
                    why = null;
                    return pages[0];
                }
            }
            foreach (string guid in UnityEditor.AssetDatabase.FindAssets(type.Name))
            {
                string path = UnityEditor.AssetDatabase.GUIDToAssetPath(guid);
                if (pages.Count == 0 && Named(path))
                {
                    elsewhere.Add(path);
                }
            }
            pages.AddRange(elsewhere);
            string beside = script == null ? $"{type.Name}.html in the project" : $"a {type.Name}.html beside {script}";
            why = pages.Count == 1 ? null
                : pages.Count == 0 ? $"{type.Name} has no page. Put {beside}"
                : $"{type.Name} has more than one page: {string.Join(", ", pages)}. Put {beside}";
            // A package's isn't where its asset path says.
            return why == null ? Path.GetFullPath(UnityEditor.FileUtil.GetPhysicalPath(pages[0])) : null;
        }

        /// <summary>When the page, or a style sheet in its folder, was last saved.</summary>
        public static DateTime Saved(string page)
        {
            var last = DateTime.MinValue;
            foreach (string file in Directory.GetFiles(Path.GetDirectoryName(page)))
            {
                if (file.EndsWith(".html", StringComparison.OrdinalIgnoreCase) || file.EndsWith(".css", StringComparison.OrdinalIgnoreCase))
                {
                    var saved = File.GetLastWriteTimeUtc(file);
                    last = saved > last ? saved : last;
                }
            }
            return last;
        }
#endif
    }
}
