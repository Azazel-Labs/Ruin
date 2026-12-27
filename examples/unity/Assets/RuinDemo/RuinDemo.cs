// The sample's game side: it puts StreamingAssets/Ruin/hud.html over whatever scene is open, counts the Play
// button's clicks into the page, and greets the name typed into its field. Press Play in any scene, an empty one
// included: if the scene has no RuinOverlay, this makes one. PanelDemo.unity has a page in its world instead.

using Ruin;
using Ruin.Unity;
using UnityEngine;
using UnityEngine.InputSystem;

public sealed class RuinDemo : MonoBehaviour
{
    RuinOverlay overlay;
    int plays;

    [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.AfterSceneLoad)]
    static void Bootstrap()
    {
        if (FindAnyObjectByType<RuinOverlay>() != null || FindAnyObjectByType<PanelDemo>() != null)
        {
            return;
        }
        var go = new GameObject("Ruin HUD");
        go.AddComponent<RuinOverlay>().page = "Ruin/hud.html";
        go.AddComponent<RuinDemo>();
    }

    void Start()
    {
        overlay = GetComponent<RuinOverlay>();
        overlay.PageEvent += OnPageEvent;
    }

    void OnDestroy()
    {
        if (overlay != null)
        {
            overlay.PageEvent -= OnPageEvent;
        }
    }

    void OnPageEvent(RuinEvent e)
    {
        var doc = overlay.Document;
        if (e.kind == RuinNative.RUIN_EVENT_ACTIVATED && e.node == doc.Element("play"))
        {
            plays++;
            string name = doc.Value(doc.Element("name"));
            string who = name.Length > 0 ? name : "you";
            doc.SetText(doc.Element("clicks"), plays == 1 ? $"Played once, {who}" : $"Played {plays} times, {who}");
        }
    }

    void Update()
    {
        // The game's own input: only what the page didn't take.
        if (Mouse.current != null && Mouse.current.leftButton.wasPressedThisFrame && !overlay.PointerTaken)
        {
            Debug.Log("A click for the game, outside the page's panel");
        }
    }
}
