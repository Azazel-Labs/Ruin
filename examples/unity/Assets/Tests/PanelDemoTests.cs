// The sample of a page in the world, played: a button on its panel lifts a parcel. What its camera sees is saved in
// Logs/panels, to look at.

using System.Collections;
using System.IO;
using NUnit.Framework;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;
using UnityEngine.InputSystem.LowLevel;
using UnityEngine.TestTools;

public sealed class PanelDemoTests
{
    [UnityTest]
    [Timeout(20 * 60 * 1000)]
    public IEnumerator AButtonLiftsItsParcel()
    {
        if (!RuinPainter.IsSupported(out string why))
        {
            Assert.Ignore($"no GPU drawing here: {why}");
        }
        // The sample's scripts are in the project's own assembly, which tests can't name.
        var demo = new GameObject("Demo");
        demo.AddComponent(System.Type.GetType("PanelDemo, Assembly-CSharp", true));
        RuinPanel panel = GameObject.Find("Panel").GetComponent<RuinPanel>();
        Camera camera = Camera.main;
        var target = new RenderTexture(1280, 720, 24, RenderTextureFormat.ARGB32, RenderTextureReadWrite.sRGB) { antiAliasing = 4 };
        camera.targetTexture = target;
        yield return new WaitUntil(() => panel.HasFrame);

        // Without the window's focus, the Input System would turn its devices off.
        bool ran = Application.runInBackground;
        var background = InputSystem.settings.backgroundBehavior;
        Application.runInBackground = true;
        InputSystem.settings.backgroundBehavior = InputSettings.BackgroundBehavior.IgnoreFocus;
#if UNITY_EDITOR
        var editor = InputSystem.settings.editorInputBehaviorInPlayMode;
        InputSystem.settings.editorInputBehaviorInPlayMode =
            InputSettings.EditorInputBehaviorInPlayMode.AllDeviceInputAlwaysGoesToGameView;
#endif
        var mouse = InputSystem.AddDevice<Mouse>("Demo mouse");
        mouse.MakeCurrent();
        try
        {
            Ruin.RuinRect button = panel.Document.ElementRect(panel.Document.Element("gold"));
            Vector2 honey = new Vector2(button.x + button.width / 2, button.y + button.height / 2) / panel.resolution;
            Vector2 at = camera.WorldToScreenPoint(panel.PointInWorld(honey));
            Transform parcel = demo.transform.GetChild(2);
            float before = parcel.position.y;
            InputSystem.QueueStateEvent(mouse, new MouseState { position = at });
            yield return null;
            yield return null;
            InputSystem.QueueStateEvent(mouse, new MouseState { position = at }.WithButton(MouseButton.Left));
            yield return null;
            yield return null;
            InputSystem.QueueStateEvent(mouse, new MouseState { position = at });
            float end = Time.time + 3;
            yield return new WaitUntil(() => Time.time > end);
            Assert.Greater(parcel.position.y, before + 0.4f, "the parcel is up");
        }
        finally
        {
            InputSystem.RemoveDevice(mouse);
            InputSystem.settings.backgroundBehavior = background;
#if UNITY_EDITOR
            InputSystem.settings.editorInputBehaviorInPlayMode = editor;
#endif
            Application.runInBackground = ran;
        }

        camera.Render();
        var flat = new RenderTexture(1280, 720, 0, RenderTextureFormat.ARGB32, RenderTextureReadWrite.sRGB);
        Graphics.Blit(target, flat);
        var seen = new Texture2D(1280, 720, TextureFormat.RGB24, false);
        RenderTexture.active = flat;
        seen.ReadPixels(new Rect(0, 0, 1280, 720), 0, 0);
        RenderTexture.active = null;
        string pictures = Path.GetFullPath(Path.Combine(Application.dataPath, "..", "Logs", "panels"));
        Directory.CreateDirectory(pictures);
        File.WriteAllBytes(Path.Combine(pictures, "demo.png"), seen.EncodeToPNG());

        Object.Destroy(GameObject.Find("Around"));
        Object.Destroy(GameObject.Find("Light"));
        Object.Destroy(panel.gameObject);
        Object.Destroy(demo);
        Object.Destroy(target);
        Object.Destroy(flat);
        Object.Destroy(seen);
    }
}
