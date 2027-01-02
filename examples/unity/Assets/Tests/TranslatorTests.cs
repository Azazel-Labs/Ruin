// A page in another language, by a translator of the game's own (RuinTranslator). translation_test.py has Unity's.

using System.Collections;
using NUnit.Framework;
using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.TestTools;

public sealed class TranslatorTests
{
    sealed class French : RuinTranslator
    {
        public override string Language => "fr";
        public override string Translate(Translation asked) => asked.Name == "play" ? asked.Fill("{who} joue") : null;
        public override string Word(string word) => word == "Copy" ? "Copier" : null;
    }

    [UnityTest]
    public IEnumerator AGameHasATranslatorOfItsOwn()
    {
        var before = RuinTranslator.Current;
        var thing = new GameObject("translated");
        try
        {
            var page = thing.AddComponent<TranslatedPage>();
            yield return null;
            yield return null;
            var doc = page.Document;
            string Text(string id) => doc.TextContent(doc.Element(id));
            Assert.AreEqual("Ada plays", Text("play"));

            RuinTranslator.Current = new French();
            yield return null;
            yield return null;
            Assert.AreEqual("Ada joue", Text("play"));
            Assert.AreEqual("Quit", Text("quit"), "it has no French: the page's own words show");

            page.who = "Bo";
            yield return null;
            yield return null;
            Assert.AreEqual("Bo joue", Text("play"));

            RuinTranslator.Current = null;
            yield return null;
            yield return null;
            Assert.AreEqual("Bo plays", Text("play"));
        }
        finally
        {
            RuinTranslator.Current = before;
            Object.DestroyImmediate(thing);
        }
    }
}
