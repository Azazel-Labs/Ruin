// The page for the system's screen reader, while there's one on (PageReader.cs).

using UnityEngine;
#if UNITY_6000_3_OR_NEWER
using UnityEngine.Accessibility;
#endif

namespace Ruin.Unity
{
    public sealed partial class RuinOverlay
    {
        [Tooltip("Let a screen reader read and use the page, where the system has one on. From Unity 6000.3.")]
        public bool screenReaders = true;

#if UNITY_6000_3_OR_NEWER
        PageReader reader;

        // After the page's update: what a reader finds is where the frame draws it.
        void SyncAccess(Document doc)
        {
            // The editor has no reader, but its Accessibility Hierarchy Viewer shows what one would find.
            if (screenReaders && (AssistiveSupport.isScreenReaderEnabled || Application.isEditor))
            {
                (reader ??= new PageReader()).Sync(doc);
            }
            else
            {
                CloseAccess();
            }
        }

        void CloseAccess()
        {
            reader?.Close(Document);
            reader = null;
        }
#else
        void SyncAccess(Document doc) { }

        void CloseAccess() { }
#endif
    }
}
