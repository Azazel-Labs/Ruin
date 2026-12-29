// A page in the game's world: a panel, flat or curved, that Ruin draws straight into each camera's frame, as sharp as the
// screen is. What stands in front of it hides it, and what the page lifts with `translateZ` stands off it.
//
//     var panel = wall.AddComponent<RuinPanel>();
//     panel.page = "Ruin/shop.html";
//     panel.pageSize = new Vector2Int(1280, 720);
//     panel.width = 1.8f;    // the world's units
//     panel.curve = 40;      // degrees
//
// The panel is read as Unity's own text is: from behind its object, looking along its Z axis. RuinPanels draws them.

using System;
using UnityEngine;

namespace Ruin.Unity
{
    [DisallowMultipleComponent]
    [AddComponentMenu("Ruin/Ruin Panel")]
    // Before the game's scripts, so they see what the page took this frame.
    [DefaultExecutionOrder(-100)]
    public sealed class RuinPanel : MonoBehaviour
    {
        [Tooltip("The page: a path under StreamingAssets. Not read beside a RuinPage, which has a page of its own.")]
        public string page = "Ruin/hud.html";

        [Tooltip("The size the page is laid out at, in CSS pixels.")]
        public Vector2Int pageSize = new Vector2Int(1280, 720);

        [Tooltip("How wide the panel is, along its curve, before the object's scale. Its height follows from the page's size.")]
        public float width = 1.2f;

        [Range(-350, 350)]
        [Tooltip("How far the panel goes around whoever reads it, in degrees: 0 is flat, and less than 0 bulges toward them. " +
            "A page with a curve of its own (:root { -ruin-bend: y 40deg }) is bent as it says.")]
        public float curve;

        [Tooltip("Pixels for each CSS pixel of what's drawn into textures first: blurs, masks and faded groups. The rest is as " +
            "sharp as the screen.")]
        [Range(0.25f, 4)]
        public float resolution = 1.5f;

        [Tooltip("Tell the page what the player set in their system: less motion, more contrast, the text size and the accent " +
            "color. Turn it off for a game that has settings of its own for them.")]
        public bool followUserSettings = true;

        [Tooltip("Raise Spoken with what a screen reader would say of the page, for a voice of the game's own to read it to a " +
            "player who has no reader.")]
        public bool readAloud = false;

        [Header("Look")]
        [Tooltip("The page's light, as a multiple of its colors: over 1, bright parts glow through the camera's bloom.")]
        [Min(0)]
        public float brightness = 1;

        [Tooltip("How much of the page shows.")]
        [Range(0, 1)]
        public float opacity = 1;

        [Tooltip("How much of the page's text shows through what hides it.")]
        [Range(0, 1)]
        public float ghost;

        [Tooltip("How much of the page shows from behind, where it's mirrored. 0 hides it there.")]
        [Range(0, 1)]
        public float behind;

        [Tooltip("How dark the lines between scan lines are.")]
        [Range(0, 1)]
        public float scanLines;

        [Tooltip("How far the page may be behind something and still be fading, in the world's units: a little keeps it whole on a wall.")]
        [Min(0.0001f)]
        public float fade = 0.002f;

        [Tooltip("Whether the page has a mark where the pointer is.")]
        public bool showPointer = true;

        [Tooltip("The pointer's mark.")]
        public Color pointerColor = Color.white;

        /// <summary>The page, once it's loaded: call Ruin through it (and <c>RuinNative</c> with its <c>Raw</c>).</summary>
        public Document Document { get; private set; }

        /// <summary>
        /// What the page's markup reads and calls, as <see cref="RuinOverlay.Model"/>, or null until the page is open.
        /// </summary>
        public Model Model
        {
            get
            {
                if (model == null && Document != null && own == null)
                {
                    model = new Model(Document);
                }
                return model;
            }
        }

        /// <summary>Raised for each event of the page's event log, before each update: activations, presses, keys.</summary>
        public event Action<RuinEvent> PageEvent;

        /// <summary>
        /// Raised for each line a voice is to say, while <see cref="readAloud"/> is on: what the focus comes to, what the
        /// player changes and what the page announces.
        /// </summary>
        public event Action<Spoken> Spoken;

        /// <summary>What finds those lines: it can say them in the page's language, or follow the pointer too.</summary>
        public Narrator Narrator => voice.Narrator;

        /// <summary>Says again what the player is on, for a button that asks "where am I?".</summary>
        public void ReadFocus() => RuinVoice.Say(Narrator.ReadFocus(Document), Spoken);

        /// <summary>Reads the whole page out from its top.</summary>
        public void ReadPage() => RuinVoice.Say(Narrator.ReadPage(Document), Spoken);

        /// <summary>How the panel is bent now, in degrees: as its page says, or else <see cref="curve"/>.</summary>
        public float Curve => pageCurve ?? curve;

        /// <summary>The panel's height, before the object's scale.</summary>
        public float Height => width * pageSize.y / Mathf.Max(pageSize.x, 1);

        /// <summary>
        /// Whether the page is ready for cameras to see: it has loaded, and its shaders are compiled, which takes a moment the
        /// first time.
        /// </summary>
        public bool HasFrame { get; private set; }

        internal RuinPainter Painter { get; private set; }

        /// <summary>Around all that the panel's page draws, in the world.</summary>
        internal Bounds Bounds { get; private set; }

        static bool saidWhy;

        readonly RuinTextures textures = new RuinTextures();
        readonly RuinVoice voice = new RuinVoice();
        Model model;
        OwnPage own;
        float? pageCurve;
        uint drawnWidth, drawnHeight;
        double clock, lastUpdate;
        Vector2 pointerAt;
        bool pointing, pressed;

        /// <summary>Draws a texture of the game's wherever the page draws a picture: <see cref="RuinOverlay.SetImageTexture"/>.</summary>
        public void SetImageTexture(string src, Texture texture, bool transparent = false)
        {
            if (!textures.Set(src, texture, transparent))
            {
                Debug.LogError($"Ruin: {texture.name} can't be the picture {src}: it takes 2D textures of one sample a pixel");
            }
        }

        void Start()
        {
            Document.CheckVersion();
            own = OwnPage.Of(this);
            if (own != null)
            {
                own.Open(Opened);
            }
            else
            {
                RuinPages.Open(this, page, Opened);
            }
        }

        unsafe void Opened(Document doc)
        {
            RuinException.Check(RuinNative.ruin_document_set_in_world(doc.Raw, true), "ruin_document_set_in_world");
            Document = doc;
        }

        void OnEnable()
        {
            lastUpdate = Time.realtimeSinceStartupAsDouble;
            RuinPanels.Add(this);
        }

        void OnDisable() => RuinPanels.Remove(this);

        void OnDestroy()
        {
            own?.Close();
            model?.Dispose();
            model = null;
            Document?.Dispose();
            Document = null;
            Painter?.Dispose();
            Painter = null;
            textures.Clear();
            voice.Dispose();
        }

        // After the game's scripts have moved the panel.
        void LateUpdate() => Bounds = Around();

        void Update()
        {
            if (own != null)
            {
                var before = Document;
                Document = own.Frame(before, ref model, Opened);
                if (Document != before)
                {
                    textures.Forget();
                }
            }
            var doc = Document;
            if (doc == null)
            {
                return;
            }
            // Real time, so that a page in a paused game still moves. A recording has its own.
            var now = Time.realtimeSinceStartupAsDouble;
            clock += Time.captureDeltaTime > 0 ? Time.captureDeltaTime : now - lastUpdate;
            lastUpdate = now;
            doc.SetTime(clock);
            RuinPages.TakeEvents(model, this);
            foreach (var e in doc.Events())
            {
                PageEvent?.Invoke(e);
                own?.Page.Raise(e);
            }
            RuinPages.Flush(model, page);
            textures.Update(doc);
            if (followUserSettings)
            {
                doc.FollowUserSettings();
            }
            uint width = (uint)Mathf.Max(Mathf.RoundToInt(pageSize.x * resolution), 1);
            uint height = (uint)Mathf.Max(Mathf.RoundToInt(pageSize.y * resolution), 1);
            var damage = doc.Update(width, height, resolution);
            voice.Follow(doc, readAloud, Spoken);
            pageCurve = PageCurve(doc);
            bool changed = damage != RuinDamage.None || doc.MovesEachFrame || width != drawnWidth || height != drawnHeight;
            if (Painter != null && !Painter.IsIntact)
            {
                Painter.Dispose();
                Painter = null;
            }
            if (Painter == null)
            {
                Painter = RuinPainter.Create();
                HasFrame = false;
                if (Painter == null)
                {
                    if (!saidWhy)
                    {
                        saidWhy = true;
                        RuinPainter.IsSupported(out string why);
                        Debug.LogWarning($"Ruin draws no pages in the world here: {why}");
                    }
                    return;
                }
            }
            if (changed || !HasFrame || Painter.IsLive)
            {
                HasFrame = Painter.Draw(doc);
                (drawnWidth, drawnHeight) = (width, height);
            }
        }

        static unsafe float? PageCurve(Document doc)
        {
            float degrees;
            float? curve = RuinNative.ruin_document_curve(doc.Raw, &degrees) ? degrees : (float?)null;
            GC.KeepAlive(doc);
            return curve;
        }

        // A point of the page, from (-0.5, -0.5) at its top left to (0.5, 0.5), in the object's space, and which way it faces.
        Vector3 Place(float u, float v, out Vector3 normal)
        {
            float angle = Curve * Mathf.Deg2Rad;
            float y = -v * Height;
            if (Mathf.Abs(angle) < 1e-3f)
            {
                normal = Vector3.back;
                return new Vector3(u * width, y, 0);
            }
            float radius = width / angle, at = u * angle;
            normal = new Vector3(-Mathf.Sin(at), 0, -Mathf.Cos(at));
            return new Vector3(radius * Mathf.Sin(at), y, radius * (Mathf.Cos(at) - 1));
        }

        Bounds Around()
        {
            // What the page lifts off itself stands around it too, by no more than its own size.
            var around = new Bounds(transform.position, Vector3.zero);
            float lift = Mathf.Max(width, Height);
            for (int i = 0; i <= 8; i++)
            {
                for (int side = -1; side <= 1; side += 2)
                {
                    Vector3 at = Place(i / 8f - 0.5f, side * 0.5f, out Vector3 normal);
                    around.Encapsulate(transform.TransformPoint(at));
                    around.Encapsulate(transform.TransformPoint(at + normal * lift));
                }
            }
            return around;
        }

        /// <summary>
        /// The panel as a camera sees it, for <see cref="RuinPainter.DrawInWorld"/>. <paramref name="toClip"/> goes from the
        /// world, moved so that the camera is at its origin, to the clip space of a texture whose first row is its bottom one.
        /// </summary>
        internal unsafe RuinWorldView See(in Matrix4x4 toClip, Vector3 camera, Rect view, float near, Vector2 decode)
        {
            RuinWorldView see = RuinNative.ruin_world_view(drawnWidth, drawnHeight);
            float unit = width / drawnWidth;
            Matrix4x4 place = transform.localToWorldMatrix;
            place.m03 -= camera.x;
            place.m13 -= camera.y;
            place.m23 -= camera.z;
            // The page's y goes down, and out of it is toward its reader.
            Matrix4x4 panel = toClip * place * Matrix4x4.Scale(new Vector3(unit, -unit, -unit));
            for (int i = 0; i < 16; i++)
            {
                see.panel_to_clip[i] = panel[i];
            }
            (see.view[0], see.view[1], see.view[2], see.view[3]) = (view.x, view.y, view.width, view.height);
            (see.depth_view[0], see.depth_view[1], see.depth_view[2], see.depth_view[3]) = (view.x, view.y, view.width, view.height);
            (see.depth_decode[0], see.depth_decode[1]) = (decode.x, decode.y);
            see.scale = resolution;
            see.curve = Curve;
            see.near = near;
            see.brightness = brightness;
            see.opacity = opacity;
            see.ghost = ghost;
            see.fade = fade;
            see.scan_lines = scanLines;
            see.time = (float)(clock % 1000);
            see.behind = behind;
            if (pointing && showPointer)
            {
                Color mark = pointerColor.linear;
                (see.pointer[0], see.pointer[1]) = (pointerAt.x, pointerAt.y);
                (see.pointer_color[0], see.pointer_color[1], see.pointer_color[2], see.pointer_color[3]) =
                    (mark.r, mark.g, mark.b, mark.a);
                see.pointer_pressed = pressed ? 1u : 0u;
            }
            return see;
        }

        /// <summary>
        /// Where a ray meets the front of the panel: the point of the page, in CSS pixels, and how far along the ray it is.
        /// What's between isn't looked at: compare the distance with a <c>Physics.Raycast</c>'s.
        /// </summary>
        public bool Trace(Ray ray, out Vector2 point, out float distance)
        {
            // How far along is the same in the object's space, as its direction isn't made one long there.
            Vector3 s = transform.InverseTransformPoint(ray.origin), d = transform.InverseTransformVector(ray.direction);
            float angle = Curve * Mathf.Deg2Rad;
            (point, distance) = (default, 0);
            if (Mathf.Abs(angle) < 1e-3f)
            {
                return Mathf.Abs(d.z) > 1e-12f && Meets(s, d, angle, -s.z / d.z, ref point, ref distance);
            }
            // A line and a circle, seen from above.
            float radius = width / angle;
            var c = new Vector2(s.x, s.z + radius);
            var w = new Vector2(d.x, d.z);
            float a = w.sqrMagnitude, b = Vector2.Dot(c, w), under = b * b - a * (c.sqrMagnitude - radius * radius);
            if (a < 1e-12f || under < 0)
            {
                return false;
            }
            float root = Mathf.Sqrt(under);
            return Meets(s, d, angle, (-b - root) / a, ref point, ref distance)
                || Meets(s, d, angle, (-b + root) / a, ref point, ref distance);
        }

        bool Meets(Vector3 s, Vector3 d, float angle, float t, ref Vector2 point, ref float distance)
        {
            if (t < 0)
            {
                return false;
            }
            Vector3 p = s + d * t;
            Vector2 at = Unrolled(p, angle);
            if (Mathf.Abs(at.x) > 0.5f || Mathf.Abs(at.y) > 0.5f)
            {
                return false;
            }
            Place(at.x, at.y, out Vector3 normal);
            if (Vector3.Dot(normal, d) >= 0)
            {
                return false;
            }
            point = new Vector2((at.x + 0.5f) * pageSize.x, (at.y + 0.5f) * pageSize.y);
            distance = t;
            return true;
        }

        // The point of the page that a place of the object's space is in front of or behind, from -0.5 to 0.5 on it.
        Vector2 Unrolled(Vector3 p, float angle)
        {
            float u = p.x / width;
            if (Mathf.Abs(angle) >= 1e-3f)
            {
                float radius = width / angle;
                u = Mathf.Atan2(p.x / radius, 1 + p.z / radius) / angle;
            }
            return new Vector2(u, -p.y / Height);
        }

        /// <summary>Where a point of the page, in CSS pixels, is in the world.</summary>
        public Vector3 PointInWorld(Vector2 point) => transform.TransformPoint(
            Place(point.x / Mathf.Max(pageSize.x, 1) - 0.5f, point.y / Mathf.Max(pageSize.y, 1) - 0.5f, out _));

        /// <summary>The pointer, at a point of the page in CSS pixels. Whether the page took it.</summary>
        public bool PointerMove(Vector2 point)
        {
            (pointing, pointerAt) = (true, point);
            Vector2 at = point * resolution;
            return Document != null && Document.PointerMove(at.x, at.y).taken != 0;
        }

        /// <summary>A button of the pointer, pressed or let go where it is. Whether the page took it.</summary>
        public bool PointerButton(bool down, uint button = RuinNative.RUIN_BUTTON_PRIMARY)
        {
            pressed = down;
            Vector2 at = pointerAt * resolution;
            return Document != null
                && (down ? Document.PointerDown(at.x, at.y, button) : Document.PointerUp(at.x, at.y, button)).taken != 0;
        }

        /// <summary>The pointer is off the panel.</summary>
        public void PointerLeave()
        {
            if (pointing)
            {
                pointing = pressed = false;
                Document?.PointerLeave();
            }
        }
    }
}
