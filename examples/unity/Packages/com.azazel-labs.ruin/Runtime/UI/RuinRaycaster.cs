// Keeps Unity's own UI from having the clicks that a page over it has. An EventSystem asks raycasters what's at the pointer, and
// the first of what they say gets it: here, the page.

using System.Collections.Generic;
using UnityEngine;
using UnityEngine.EventSystems;

namespace Ruin.Unity
{
    /// <summary>
    /// Says to Unity's EventSystem where a page over the screen has the pointer, so that a button behind it isn't pressed
    /// too, and <c>EventSystem.current.IsPointerOverGameObject()</c> is true there. Every <see cref="RuinOverlay"/> gets
    /// one by itself.
    /// </summary>
    [AddComponentMenu("")]
    sealed class RuinRaycaster : BaseRaycaster
    {
        RuinOverlay overlay;

        // A page is drawn over every canvas.
        public override int sortOrderPriority => int.MaxValue;

        public override int renderOrderPriority => int.MaxValue;

        public override Camera eventCamera => null;

        [RuntimeInitializeOnLoadMethod(RuntimeInitializeLoadType.BeforeSceneLoad)]
        static void Hook() => RuinOverlay.Started = overlay =>
        {
            if (overlay.GetComponent<RuinRaycaster>() == null)
            {
                var raycaster = overlay.gameObject.AddComponent<RuinRaycaster>();
                raycaster.hideFlags = HideFlags.HideInInspector | HideFlags.DontSave;
                raycaster.overlay = overlay;
            }
        };

        public override void Raycast(PointerEventData eventData, List<RaycastResult> resultAppendList)
        {
            if (overlay != null && overlay.Covers(eventData.position))
            {
                resultAppendList.Add(new RaycastResult
                {
                    gameObject = gameObject,
                    module = this,
                    distance = 0,
                    index = resultAppendList.Count,
                    screenPosition = eventData.position,
                });
            }
        }
    }
}
