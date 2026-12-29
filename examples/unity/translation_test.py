#!/usr/bin/env python3
"""Has Unity's localization gather the words of Ruin's pages, and show them in another language, twice: with the localization
that's built into Unity 6000.7 and later, and with the package com.unity.localization.

    python examples/unity/translation_test.py                 # both
    python examples/unity/translation_test.py builtin

It needs the Unity version in ProjectSettings/ProjectVersion.txt, a license (a free one will do), and sync.py run before. It
opens no window and uses no graphics card. For each it makes a small project in Build/translation, which is kept so that the
next run needn't import everything again. It exits with 1 when anything fails.
"""

import argparse
import json
import shutil
import subprocess
import sys
import xml.etree.ElementTree as xml
from pathlib import Path

from player_tests import editor

here = Path(__file__).resolve().parent

PACKAGES = {
    "builtin": {"com.unity.modules.localizationruntime": "1.0.0"},
    "package": {"com.unity.localization": "2.0.0"},
}

# Nobody gives this one anything: it's translated without the game asking for its model.
STILL = """<html id="page" lang="en"><h1 id="title" data-t="title">Settings</h1>
<p id="only" data-t="only">Only in English</p>
<p id="plain" data-t="plain">Plain</p></html>
"""

OWN = """<html lang="en"><p id="coins">{{t('coins', '{count} coin', plural: '{count} coins', count: gold)}}</p>
<p id="odd">{{t('odd', '{who} has {this} | that \\', who: name)}}</p>
<p id="raw">{{t('raw', 'By {who}', who: name)}}</p>
<p id="bare">{{t('bare', who: name)}}</p>
<input id="find" placeholder="Find" data-attr-placeholder="t_attr('find', 'placeholder')"></html>
"""

OWN_CLASS = """using Ruin.Unity;

public sealed class OwnWords : RuinPage
{
    public int gold = 1;
    public string name = "Ada";
}
"""

# What a person does in the editor: settings, languages, Gather Words, and the translations.
MAKE = {
    "builtin": """using System;
using System.Linq;
using Ruin.Unity;
using Unity.Localization;
using Unity.Localization.Editor;
using UnityEditor;
using UnityEngine;

public static class Make
{
    static readonly string[] Codes = { "en", "de", "ar" };

    public static void Project()
    {
        if (!AssetDatabase.IsValidFolder("Assets/Localization"))
        {
            AssetDatabase.CreateFolder("Assets", "Localization");
        }
        var settings = ScriptableObject.CreateInstance<LocalizationSettings>();
        AssetDatabase.CreateAsset(settings, "Assets/Localization/Settings.asset");
        LocalizationEditorSettings.ActiveSettings = settings;
        foreach (string code in Codes)
        {
            settings.AddLocale(new Locale(code, code) { FallbackCode = code == "en" ? "" : "en" });
        }
        settings.ProjectLocale = settings.GetLocale("en");
        EditorUtility.SetDirty(settings);
        AssetDatabase.SaveAssets();
        RuinLocalizationWords.Gather();
        Checks.Gathered((collection, key) =>
        {
            var found = LocalizationEditorSettings.GetCollection(collection);
            return (found.GetTable("en").GetEntry<StringEntry>(key)?.Value, found.SharedData.GetEntry(key)?.IsSmart ?? false);
        });
        foreach (var (collection, code, key, words) in Checks.Translations)
        {
            LocalizationEditorSettings.GetCollection(collection).GetTable(code).AddStringEntry(key, words, null);
        }
        // Smart is a key's here, whatever the language.
        LocalizationEditorSettings.GetCollection("Ruin").SharedData.GetEntry("raw").IsSmart = false;
        foreach (string name in new[] { "Ruin", "Ruin Words" })
        {
            var collection = LocalizationEditorSettings.GetCollection(name);
            collection.Tables.ToList().ForEach(EditorUtility.SetDirty);
            EditorUtility.SetDirty(collection.SharedData);
        }
        AssetDatabase.SaveAssets();
    }
}
""",
    "package": """using System;
using System.Linq;
using Ruin.Unity;
using UnityEditor;
using UnityEditor.Localization;
using UnityEngine;
using UnityEngine.Localization;
using UnityEngine.Localization.Metadata;
using UnityEngine.Localization.Settings;
using UnityEngine.Localization.Tables;

public static class Make
{
    static readonly string[] Codes = { "en", "de", "ar" };

    public static void Project()
    {
        if (!AssetDatabase.IsValidFolder("Assets/Localization"))
        {
            AssetDatabase.CreateFolder("Assets", "Localization");
        }
        var settings = ScriptableObject.CreateInstance<LocalizationSettings>();
        AssetDatabase.CreateAsset(settings, "Assets/Localization/Settings.asset");
        LocalizationEditorSettings.ActiveLocalizationSettings = settings;
        foreach (string code in Codes)
        {
            var locale = Locale.CreateLocale(code);
            AssetDatabase.CreateAsset(locale, $"Assets/Localization/{code}.asset");
            LocalizationEditorSettings.AddLocale(locale);
        }
        var english = LocalizationSettings.ProjectLocale = LocalizationEditorSettings.GetLocale("en");
        foreach (var locale in LocalizationEditorSettings.GetLocales().Where(l => l != english))
        {
            locale.Metadata.AddMetadata(new FallbackLocale(english));
            EditorUtility.SetDirty(locale);
        }
        LocalizationSettings.StringDatabase.UseFallback = true;
        EditorUtility.SetDirty(settings);
        AssetDatabase.SaveAssets();
        RuinLocalizationPackageWords.Gather();
        Checks.Gathered((collection, key) =>
        {
            var table = (StringTable)LocalizationEditorSettings.GetStringTableCollection(collection).GetTable("en");
            return (table.GetEntry(key)?.Value, table.GetEntry(key)?.IsSmart ?? false);
        });
        foreach (var (collection, code, key, words) in Checks.Translations)
        {
            var table = (StringTable)LocalizationEditorSettings.GetStringTableCollection(collection).GetTable(code);
            table.AddEntry(key, words).IsSmart = key == "coins" || key == "odd";
            EditorUtility.SetDirty(table);
        }
        AssetDatabase.SaveAssets();
    }
}
""",
}

CHECKS = """using System;
using UnityEngine;

public static class Checks
{
    public static readonly (string collection, string code, string key, string words)[] Translations =
    {
        ("Ruin", "de", "title", "Einstellungen"),
        ("Ruin", "de", "plain", "Einfach"),
        ("Ruin", "de", "coins", "{count:plural:{count} M\\u00fcnze|{count} M\\u00fcnzen}"),
        ("Ruin", "de", "odd", "{who} hat \\\\{das\\\\}"),
        ("Ruin", "de", "raw", "Von {who}"),
        ("Ruin", "de", "find.placeholder", "Suchen"),
        ("Ruin", "ar", "title", "\\u0627\\u0644\\u0625\\u0639\\u062f\\u0627\\u062f\\u0627\\u062a"),
        ("Ruin Words", "de", "Copy", "Kopieren"),
        // Written since for a page's key that has no words, and out of date: the page's own are newer.
        ("Ruin", "en", "bare", "For Ada"),
        ("Ruin", "en", "title", "Options"),
    };

    public static void Gathered(Func<string, string, (string words, bool smart)> table)
    {
        void Is(string collection, string key, string words, bool smart)
        {
            var found = table(collection, key);
            if (found != (words, smart))
            {
                throw new Exception($"{collection} has {found} for {key}, and should have {(words, smart)}");
            }
        }
        Is("Ruin", "title", "Settings", false);
        Is("Ruin", "coins", "{count:plural:{count} coin|{count} coins}", true);
        Is("Ruin", "odd", "{who} has \\\\{this\\\\} | that \\\\\\\\", true);
        Is("Ruin", "find.placeholder", "Find", false);
        Is("Ruin Words", "Copy", "Copy", false);
        Debug.Log("RUIN GATHERED");
    }
}
"""

PICK = {
    "builtin": """using Unity.Localization;

static class Pick
{
    public static void Language(string code) =>
        LocalizationSettings.SelectedLocale = LocalizationSettings.Instance.GetLocale(code);
}
""",
    "package": """using UnityEngine.Localization.Settings;

static class Pick
{
    public static void Language(string code) =>
        LocalizationSettings.SelectedLocale = LocalizationSettings.AvailableLocales.GetLocale(code);
}
""",
}

TESTS = """using System.Collections;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.TestTools;

public sealed unsafe class TranslationTests
{
    GameObject thing;

    [TearDown]
    public void TearDown() => Object.DestroyImmediate(thing);

    static string Text(Document doc, string id) => doc.TextContent(doc.Element(id));

    static string Attr(Document doc, ulong node, string name)
    {
        var bytes = System.Text.Encoding.UTF8.GetBytes(name);
        fixed (byte* b = bytes)
        {
            return RuinNative.ruin_document_attr(doc.Raw, node, b, (nuint)bytes.Length).ToString();
        }
    }

    static string Language(Document doc, string attr) => Attr(doc, doc.Element("page"), attr);

    static IEnumerator Until(System.Func<string> what, string wanted)
    {
        // Frames are quick without a graphics card, and the package loads its tables in its own time.
        for (float start = Time.realtimeSinceStartup; Time.realtimeSinceStartup < start + 20 && what() != wanted;)
        {
            yield return null;
        }
        Assert.AreEqual(wanted, what());
    }

    [UnityTest]
    public IEnumerator APageThatNeedsNothingIsTranslated()
    {
        yield return null;
        Pick.Language("en");
        thing = new GameObject("still");
        var overlay = thing.AddComponent<RuinOverlay>();
        overlay.page = "still.html";
        yield return new WaitUntil(() => overlay.Document != null);
        var doc = overlay.Document;
        for (int i = 0; i < 30; i++)
        {
            yield return null;
        }
        Assert.AreEqual("Settings", Text(doc, "title"));
        Pick.Language("de");
        yield return Until(() => Text(doc, "title"), "Einstellungen");
        Assert.AreEqual("Einfach", Text(doc, "plain"));
        Assert.AreEqual("Only in English", Text(doc, "only"));
        Assert.AreEqual("de", Language(doc, "lang"));
        Pick.Language("ar");
        yield return Until(() => Language(doc, "dir"), "rtl");
        yield return Until(() => Text(doc, "title"), "\\u0627\\u0644\\u0625\\u0639\\u062f\\u0627\\u062f\\u0627\\u062a");
        yield return Until(() => Text(doc, "plain"), "Plain");
        Pick.Language("en");
        yield return Until(() => Text(doc, "title"), "Settings");
        Assert.AreEqual("en", Language(doc, "lang"));
        Assert.AreEqual("", Language(doc, "dir"));
    }

    [UnityTest]
    public IEnumerator AClassesPageIsTranslated()
    {
        yield return null;
        Pick.Language("de");
        thing = new GameObject("own");
        var page = thing.AddComponent<OwnWords>();
        yield return new WaitUntil(() => page.Document != null);
        var doc = page.Document;
        yield return Until(() => Text(doc, "coins"), "1 M\\u00fcnze");
        yield return Until(() => Text(doc, "odd"), "Ada hat {das}");
        yield return Until(() => Text(doc, "raw"), "Von Ada");
        yield return Until(() => Text(doc, "bare"), "For Ada");
        yield return Until(() => Attr(doc, doc.Element("find"), "placeholder"), "Suchen");
        page.gold = 3;
        yield return Until(() => Text(doc, "coins"), "3 M\\u00fcnzen");
        Pick.Language("en");
        yield return Until(() => Text(doc, "coins"), "3 coins");
        Assert.AreEqual("Ada has {this} | that \\\\", Text(doc, "odd"));
        yield return Until(() => RuinTranslator.Current.Word("Copy"), "Copy");
        Pick.Language("de");
        yield return Until(() => RuinTranslator.Current.Word("Copy"), "Kopieren");
    }
}
"""


def assembly(name, references, editor=False, tests=False):
    return json.dumps({
        "name": name,
        "references": references,
        "includePlatforms": ["Editor"] if editor else [],
        "allowUnsafeCode": True,
        "overrideReferences": tests,
        "precompiledReferences": ["nunit.framework.dll"] if tests else [],
        "autoReferenced": not tests,
        "defineConstraints": ["UNITY_INCLUDE_TESTS"] if tests else [],
    })


def write(project, kind):
    version = (here / "ProjectSettings" / "ProjectVersion.txt").read_text()
    localization = ["Unity.Localization"] if kind == "package" else []
    files = {
        "Packages/manifest.json": json.dumps({"dependencies": {
            "com.azazel-labs.ruin": "file:" + (here / "Packages" / "com.azazel-labs.ruin").as_posix(),
            "com.unity.test-framework": "1.9.0",
            **PACKAGES[kind],
        }}),
        "ProjectSettings/ProjectVersion.txt": version,
        "Assets/StreamingAssets/still.html": STILL,
        "Assets/Words/Words.asmdef": assembly("Words", ["Ruin.Runtime"]),
        "Assets/Words/OwnWords.cs": OWN_CLASS,
        "Assets/Words/OwnWords.html": OWN,
        "Assets/Editor/Make.asmdef": assembly("Make", [
            "Ruin.Runtime", "Ruin.Editor", *localization,
            *(["Ruin.LocalizationPackage.Editor", "Unity.Localization.Editor"] if localization else ["Ruin.Localization.Editor"]),
        ], editor=True),
        "Assets/Editor/Make.cs": MAKE[kind],
        "Assets/Editor/Checks.cs": CHECKS,
        "Assets/Tests/Tests.asmdef": assembly("Tests", [
            "Ruin.Runtime", "Words", "UnityEngine.TestRunner", "UnityEditor.TestRunner", *localization,
            *(["Unity.ResourceManager"] if localization else []),
        ], tests=True),
        "Assets/Tests/Pick.cs": PICK[kind],
        "Assets/Tests/TranslationTests.cs": TESTS,
    }
    # Everything but what Unity imported.
    shutil.rmtree(project / "Assets", ignore_errors=True)
    for name, text in files.items():
        path = project / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")


def test(unity, kind):
    project = here / "Build" / "translation" / kind
    write(project, kind)
    start = [str(unity), "-batchmode", "-nographics", "-projectPath", str(project)]
    log = project / "make.log"
    code = subprocess.run([*start, "-executeMethod", "Make.Project", "-quit", "-logFile", str(log)], timeout=1800).returncode
    if code != 0 or "RUIN GATHERED" not in log.read_text(encoding="utf-8", errors="replace"):
        print(f"{kind}: gathering failed ({code}): see {log}")
        return False
    log, results = project / "play.log", project / "results.xml"
    results.unlink(missing_ok=True)
    subprocess.run([*start, "-runTests", "-testPlatform", "PlayMode", "-testResults", str(results), "-logFile", str(log)], timeout=1800)
    if not results.is_file():
        print(f"{kind}: no tests ran: see {log}")
        return False
    cases = list(xml.parse(results).getroot().iter("test-case"))
    for case in cases:
        why = case.findtext("failure/message") or ""
        print(f"{kind}: {case.get('result')} {case.get('name')} {why.strip()}")
    return len(cases) == 2 and all(case.get("result") == "Passed" for case in cases)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("kinds", nargs="*", help="builtin or package: both without it")
    parser.add_argument("--unity", help="Unity.exe, when its Hub doesn't have it")
    args = parser.parse_args()
    unknown = set(args.kinds) - set(PACKAGES)
    if unknown:
        parser.error(f"no such localization: {', '.join(sorted(unknown))}")
    unity = editor(args.unity)
    passed = [test(unity, kind) for kind in args.kinds or PACKAGES]
    print("RUIN TRANSLATION TEST " + ("PASSED" if all(passed) else "FAILED"))
    sys.exit(0 if all(passed) else 1)


if __name__ == "__main__":
    main()
