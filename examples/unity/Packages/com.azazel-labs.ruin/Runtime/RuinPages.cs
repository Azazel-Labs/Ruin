// What a page over the screen (RuinOverlay) and one in the world (RuinPanel) both do: open their file, and keep the page's
// values up to date.

using System;
using System.Collections;
using System.IO;
using UnityEngine;
using UnityEngine.Networking;

namespace Ruin.Unity
{
    static class RuinPages
    {
        /// <summary>What's after a page's name in that of what the build cooked it to: see RuinPageBuild.cs.</summary>
        public const string Cooked = ".cooked";

        /// <summary>
        /// Opens a page of StreamingAssets and hands it to <paramref name="opened"/>, before this returns where its files can
        /// be read, else some frames later.
        /// </summary>
        public static void Open(MonoBehaviour owner, string page, Action<Document> opened)
        {
            string path = Path.Combine(Application.streamingAssetsPath, page);
            if (path.Contains("://"))
            {
                // Android and WebGL keep StreamingAssets in the package, not as files: read the page's text. Style
                // sheets it links aren't read from there; keep its style in its own <style> elements.
                owner.StartCoroutine(LoadText(path, page, opened));
            }
            else if (!File.Exists(path))
            {
                Debug.LogError($"Ruin: {owner.name} has no page to show: there's no {page} in Assets/StreamingAssets. Set " +
                    "Page to an HTML file there, or make a script that inherits RuinPage with an HTML file of its name " +
                    "beside it, and add that instead.", owner);
            }
            else
            {
                Opened(Document.Open(path), page, opened);
            }
        }

        static IEnumerator LoadText(string url, string page, Action<Document> opened)
        {
            using (var request = UnityWebRequest.Get(url))
            {
                yield return request.SendWebRequest();
                if (request.result != UnityWebRequest.Result.Success)
                {
                    Debug.LogError($"Ruin: can't read {url}: {request.error}");
                    yield break;
                }
                byte[] cooked = null;
                using (var more = UnityWebRequest.Get(url + Cooked))
                {
                    yield return more.SendWebRequest();
                    if (more.result == UnityWebRequest.Result.Success)
                    {
                        cooked = more.downloadHandler.data;
                    }
                }
                Opened(Document.FromCooked(request.downloadHandler.text, cooked), page, opened);
            }
        }

        public static void Opened(Document doc, string page, Action<Document> opened)
        {
            string diagnostics = doc.Diagnostics;
            if (diagnostics.Length > 0)
            {
                Debug.LogWarning("Ruin: " + page + "\n" + diagnostics);
            }
            doc.SetEventLog(true);
            opened(doc);
        }

        /// <summary>Takes what the frame's input did into the model, and calls the page's handlers.</summary>
        public static void TakeEvents(Model model, MonoBehaviour owner)
        {
            if (model == null || !model.IsBound)
            {
                return;
            }
            try
            {
                model.TakeEvents();
            }
            catch (Exception e)
            {
                // A handler's. The page goes on, as the rest of the game does.
                Debug.LogException(e, owner);
            }
        }

        /// <summary>Writes the model's changes to the page, binding it to the page the first time.</summary>
        public static void Flush(Model model, string page)
        {
            if (model == null)
            {
                return;
            }
            if (model.IsBound)
            {
                model.Flush();
            }
            else
            {
                try
                {
                    model.Bind();
                }
                catch (RuinException e)
                {
                    // The rest of the page is bound.
                    Debug.LogError($"Ruin: {page}: {e.Message}");
                }
            }
            string problems = model.TakeProblems();
            if (problems.Length > 0)
            {
                Debug.LogError($"Ruin: {problems}");
            }
        }
    }
}
