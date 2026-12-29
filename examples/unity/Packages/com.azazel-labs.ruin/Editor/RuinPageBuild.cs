// What a build needs of the game's RuinPage classes: their pages, with each file those name, and all the members a page can
// call by name, which Unity would otherwise strip as nothing in C# calls them. And it cooks each page, those in StreamingAssets
// too, so that the game doesn't parse it: that goes beside the page in the build, never in the project, and is made in every
// build, so nothing old stays when a page or Ruin changes.

using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using UnityEditor;
using UnityEditor.Build;
using UnityEditor.Build.Reporting;
using UnityEditor.UnityLinker;

namespace Ruin.Unity
{
    sealed class RuinPageBuild : BuildPlayerProcessor, IUnityLinkerProcessor
    {
        const string Made = "Library/RuinPages";

        internal static IEnumerable<Type> Classes => TypeCache.GetTypesDerivedFrom<RuinPage>()
            .Where(t => !t.IsAbstract && !t.IsGenericTypeDefinition && !IsEditors(t.Assembly));

        // The editor's own and tests' aren't in a build.
        static bool IsEditors(Assembly assembly) => assembly.GetReferencedAssemblies()
            .Any(a => a.Name == "UnityEditor" || a.Name == "UnityEditor.CoreModule" || a.Name == "nunit.framework");

        public override void PrepareForBuild(BuildPlayerContext context)
        {
            if (Directory.Exists(Made))
            {
                Directory.Delete(Made, true);
            }
            foreach (var type in Classes)
            {
                string page = RuinPageFiles.Find(type, out string why);
                if (page == null)
                {
                    throw new BuildFailedException("Ruin: " + why);
                }
                string folder = Path.GetFullPath(Path.Combine(Made, type.FullName.Replace('+', '.')));
                Directory.CreateDirectory(folder);
                Copy(page, folder);
                foreach (string file in Directory.GetFiles(folder))
                {
                    string at = RuinPageFiles.Folder(type) + "/" + Path.GetFileName(file);
                    context.AddAdditionalPathToStreamingAssets(file, at);
                }
            }
            CookStreamingAssets(context);
        }

        /// <summary>Cooks the pages that RuinOverlay and RuinPanel open by their path in StreamingAssets.</summary>
        static void CookStreamingAssets(BuildPlayerContext context)
        {
            string root = UnityEngine.Application.streamingAssetsPath;
            if (!Directory.Exists(root))
            {
                return;
            }
            foreach (string page in Directory.GetFiles(root, "*.html", SearchOption.AllDirectories))
            {
                string at = page.Substring(root.Length + 1).Replace('\\', '/') + RuinPages.Cooked;
                string file = Path.GetFullPath(Path.Combine(Made, "StreamingAssets", at));
                Directory.CreateDirectory(Path.GetDirectoryName(file));
                using (var doc = Document.Open(page))
                {
                    Report(page, doc);
                    File.WriteAllBytes(file, doc.Cook());
                }
                context.AddAdditionalPathToStreamingAssets(file, at);
            }
        }

        /// <summary>Says what's wrong with a page, with its file and line, while the game is built.</summary>
        static void Report(string page, Document doc)
        {
            string problems = doc.Diagnostics;
            if (problems.Length > 0)
            {
                UnityEngine.Debug.LogWarning($"Ruin: {page}\n{problems}");
            }
        }

        static void Copy(string page, string folder)
        {
            string html = File.ReadAllText(page);
            File.WriteAllText(Path.Combine(folder, RuinPageFiles.Html), html, new UTF8Encoding(false));
            using (var doc = Document.FromHtml(html))
            {
                while (RuinPageFiles.Wanted(doc, out uint kind, out string name))
                {
                    string file = Path.Combine(Path.GetDirectoryName(page), Uri.UnescapeDataString(name));
                    byte[] bytes = File.Exists(file) ? File.ReadAllBytes(file) : null;
                    if (bytes == null)
                    {
                        UnityEngine.Debug.LogWarning($"Ruin: {page} names {name}, which isn't there");
                    }
                    else
                    {
                        File.WriteAllBytes(Path.Combine(folder, RuinPageFiles.Of(kind, name)), bytes);
                    }
                    RuinPageFiles.Give(doc, kind, name, bytes);
                }
                Report(page, doc);
                File.WriteAllBytes(Path.Combine(folder, RuinPageFiles.Html + RuinPages.Cooked), doc.Cook());
            }
        }

        int IOrderedCallback.callbackOrder => 0;

        string IUnityLinkerProcessor.GenerateAdditionalLinkXmlFile(BuildReport report, UnityLinkerBuildPipelineData data)
        {
            // A dictionary's entries: only the page reads their Key and Value.
            var kept = new HashSet<Type> { typeof(KeyValuePair<,>) };
            foreach (var type in Classes)
            {
                Keep(type, kept);
            }
            var xml = new StringBuilder("<linker>\n");
            foreach (var types in kept.GroupBy(t => t.Assembly))
            {
                // One of those may be in an assembly that isn't for this platform.
                xml.Append($"  <assembly fullname=\"{types.Key.GetName().Name}\" ignoreIfMissing=\"1\">\n");
                foreach (var type in types)
                {
                    // Nested types have a / there.
                    string name = System.Security.SecurityElement.Escape(type.FullName.Replace('+', '/'));
                    xml.Append($"    <type fullname=\"{name}\" preserve=\"all\"/>\n");
                }
                xml.Append("  </assembly>\n");
            }
            xml.Append("</linker>\n");
            Directory.CreateDirectory(Made);
            string file = Path.GetFullPath(Path.Combine(Made, "link.xml"));
            File.WriteAllText(file, xml.ToString());
            return file;
        }

        /// <summary>A page's class, what it inherits, the game's own types that its members have and take, and what derives from those.</summary>
        static void Keep(Type type, HashSet<Type> kept)
        {
            if (type.IsArray)
            {
                Keep(type.GetElementType(), kept);
                return;
            }
            if (type.IsGenericType)
            {
                foreach (var argument in type.GetGenericArguments())
                {
                    Keep(argument, kept);
                }
                type = type.GetGenericTypeDefinition();
            }
            string assembly = type.Assembly.GetName().Name;
            bool own = !(assembly == "mscorlib" || assembly == "netstandard" || assembly.StartsWith("System")
                || assembly.StartsWith("Unity") || assembly.StartsWith("Ruin."));
            if (!own || type.IsGenericParameter || !kept.Add(type))
            {
                return;
            }
            const BindingFlags declared = BindingFlags.Public | BindingFlags.NonPublic | BindingFlags.Instance
                | BindingFlags.Static | BindingFlags.DeclaredOnly;
            foreach (var p in type.GetProperties(declared))
            {
                Keep(p.PropertyType, kept);
            }
            foreach (var f in type.GetFields(declared))
            {
                Keep(f.FieldType, kept);
            }
            foreach (var m in type.GetMethods(declared))
            {
                foreach (var p in m.GetParameters())
                {
                    Keep(p.ParameterType.IsByRef ? p.ParameterType.GetElementType() : p.ParameterType, kept);
                }
            }
            if (type.BaseType != null)
            {
                Keep(type.BaseType, kept);
            }
            // A list of things can hold a sword, which nothing else here may name.
            foreach (var derived in TypeCache.GetTypesDerivedFrom(type))
            {
                if (!IsEditors(derived.Assembly))
                {
                    Keep(derived, kept);
                }
            }
        }
    }
}
