// What RuinOverlay and RuinPanel do for an object with a RuinPage: open the page of its class, make the class the page's
// model, and in the editor open it again when it's saved.

using System;
using System.Collections;
using System.IO;
using System.Text;
using UnityEngine;
using UnityEngine.Networking;

namespace Ruin.Unity
{
    sealed class OwnPage
    {
        public readonly RuinPage Page;
        readonly MonoBehaviour owner;

        OwnPage(MonoBehaviour owner, RuinPage page) => (this.owner, Page) = (owner, page);

        public static OwnPage Of(MonoBehaviour owner) =>
            owner.TryGetComponent(out RuinPage page) ? new OwnPage(owner, page) : null;

        /// <summary>
        /// Hands the page to <paramref name="opened"/>, before this returns where its files can be read, else some frames later.
        /// </summary>
        public void Open(Action<Document> opened)
        {
#if UNITY_EDITOR
            file = RuinPageFiles.Find(Page.GetType(), out string why);
            if (file == null)
            {
                Debug.LogError("Ruin: " + why, Page);
                return;
            }
            saved = RuinPageFiles.Saved(file);
            RuinPages.Opened(Document.Open(file), Path.GetFileName(file), opened);
#else
            string folder = Path.Combine(Application.streamingAssetsPath, RuinPageFiles.Folder(Page.GetType()));
            if (folder.Contains("://"))
            {
                owner.StartCoroutine(Load(folder, opened));
            }
            else
            {
                for (var step = Load(folder, opened); step.MoveNext();)
                {
                }
            }
#endif
        }

        /// <summary>Each frame, before the page's input: makes the class its model, once every Start has run.</summary>
        public Document Frame(
            Document doc, ref Model model, RuinPageLanguage language, Action<Document> opened = null)
        {
            if (doc == null)
            {
                return null;
            }
            doc = Reopened(doc, ref model, opened);
            if (model == null)
            {
                model = Model.Of(
                    doc, Page, typeof(RuinPage), problem => Debug.LogError($"Ruin: {problem}", Page), language.Give);
            }
            (Page.shown, Page.bound) = (doc, model);
            return doc;
        }

        public void Close() => (Page.shown, Page.bound) = (null, null);

#if UNITY_EDITOR
        string file;
        DateTime saved;
        double nextLook;

        unsafe Document Reopened(Document old, ref Model model, Action<Document> opened)
        {
            if (Time.realtimeSinceStartupAsDouble < nextLook)
            {
                return old;
            }
            nextLook = Time.realtimeSinceStartupAsDouble + 0.25;
            Document fresh = null;
            try
            {
                var now = RuinPageFiles.Saved(file);
                if (now == saved)
                {
                    return old;
                }
                saved = now;
                RuinPages.Opened(Document.Open(file), Path.GetFileName(file), doc => fresh = doc);
            }
            catch (Exception e) when (e is IOException || e is RuinException)
            {
                saved = default; // It's being saved: once more, in a moment.
                return old;
            }
            RuinException.Check(RuinNative.ruin_document_keep_state_from(fresh.Raw, old.Raw), "ruin_document_keep_state_from");
            model?.Dispose();
            model = null;
            old.Dispose();
            opened?.Invoke(fresh);
            return fresh;
        }
#else
        static Document Reopened(Document doc, ref Model model, Action<Document> opened) => doc;
#endif

        /// <summary>Reads the page and each file it names from a build's folder, where RuinPageBuild.cs put them.</summary>
        IEnumerator Load(string folder, Action<Document> opened)
        {
            byte[] html = null;
            for (var reading = Read(folder + "/" + RuinPageFiles.Html, bytes => html = bytes); reading.MoveNext();)
            {
                yield return reading.Current;
            }
            if (html == null)
            {
                Debug.LogError($"Ruin: the build has no page for {Page.GetType().Name}", Page);
                yield break;
            }
            byte[] cooked = null;
            for (var reading = Read(folder + "/" + RuinPageFiles.Html + RuinPages.Cooked, bytes => cooked = bytes); reading.MoveNext();)
            {
                yield return reading.Current;
            }
            var doc = Document.FromCooked(Encoding.UTF8.GetString(html), cooked);
            while (RuinPageFiles.Wanted(doc, out uint kind, out string name))
            {
                byte[] file = null;
                for (var reading = Read(folder + "/" + RuinPageFiles.Of(kind, name), bytes => file = bytes); reading.MoveNext();)
                {
                    yield return reading.Current;
                }
                RuinPageFiles.Give(doc, kind, name, file);
            }
            if (Page == null)
            {
                doc.Dispose(); // Its object went while the files came.
                yield break;
            }
            RuinPages.Opened(doc, Page.GetType().Name, opened);
        }

        static IEnumerator Read(string path, Action<byte[]> read)
        {
            if (!path.Contains("://"))
            {
                if (File.Exists(path))
                {
                    read(File.ReadAllBytes(path));
                }
                yield break;
            }
            using (var request = UnityWebRequest.Get(path))
            {
                yield return request.SendWebRequest();
                if (request.result == UnityWebRequest.Result.Success)
                {
                    read(request.downloadHandler.data);
                }
            }
        }
    }
}
