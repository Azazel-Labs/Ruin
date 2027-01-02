// Ruin.cs: a little C# over Ruin's C API, beside the generated Ruin.g.cs: a document that frees itself, UTF-8
// strings, and exceptions for failed calls. Anything it doesn't wrap is called through `RuinNative` with
// `Document.Raw`. C# 9 and .NET Standard 2.1, so it compiles in Unity too.

using System;
using System.Numerics;
using System.Runtime.InteropServices;
using System.Text;

namespace Ruin
{
    public unsafe partial struct RuinStr
    {
        /// <summary>The view's text, copied: Ruin's views are valid only for as long as each function says.</summary>
        public override string ToString() =>
            ptr == null || len == 0 ? string.Empty : Encoding.UTF8.GetString(ptr, checked((int)len));
    }

    public unsafe partial struct RuinShape
    {
        /// <summary>From its outline's units to the target's pixels: <c>Vector2.Transform(point, shape.ToTarget)</c>.</summary>
        public Matrix3x2 ToTarget =>
            new Matrix3x2(to_target[0], to_target[1], to_target[2], to_target[3], to_target[4], to_target[5]);

        /// <summary>Its color now, red, green, blue and alpha, sRGB-encoded with straight alpha.</summary>
        public Vector4 Color => new Vector4(color[0], color[1], color[2], color[3]);
    }

    /// <summary>The curves around a shape, in its own units: see <see cref="Document.Outline"/>.</summary>
    public sealed class ShapeOutline
    {
        public ShapeOutline(ShapeContour[] contours, float stroke, bool evenOdd)
        {
            Contours = contours;
            Stroke = stroke;
            EvenOdd = evenOdd;
        }

        public ShapeContour[] Contours { get; }

        /// <summary>The width of the line drawn along them, or 0 when they're filled.</summary>
        public float Stroke { get; }

        /// <summary>Whether only what they wind around an odd number of times is inside, rather than all of it.</summary>
        public bool EvenOdd { get; }

        /// <summary>
        /// It with thickness, as triangles for a mesh: a front whose edge slopes in by <paramref name="bevel"/> (in the outline's own
        /// units, and by less in corners too tight for that), a back, and the sides between them. Any thread may call it. It
        /// takes up to a few milliseconds for a hundred curves and longer for more, so do it on one that no frame waits for.
        /// An outline with far more in it than a letter or an icon has no triangles.
        /// </summary>
        public unsafe ShapeSolid Solid(float bevel)
        {
            var contours = new RuinContour[Contours.Length];
            int count = 0;
            for (int i = 0; i < contours.Length; i++)
            {
                contours[i] = new RuinContour { first = (uint)count, count = (uint)Contours[i].Points.Length, closed = Contours[i].Closed ? (byte)1 : (byte)0 };
                count += Contours[i].Points.Length;
            }
            var points = new Vector2[count];
            for (int i = 0; i < contours.Length; i++)
            {
                Contours[i].Points.CopyTo(points, (int)contours[i].first);
            }
            RuinSolid solid;
            fixed (RuinContour* c = contours)
            fixed (Vector2* p = points)
            {
                var outline = new RuinShapeOutline
                {
                    contours = c,
                    contour_count = (nuint)contours.Length,
                    points = (RuinShapePoint*)p,
                    point_count = (nuint)points.Length,
                    stroke = Stroke,
                    even_odd = EvenOdd ? (byte)1 : (byte)0,
                };
                RuinException.Check(RuinNative.ruin_shape_outline_solid(&outline, bevel, &solid), "ruin_shape_outline_solid");
            }
            try
            {
                var places = new Vector3[checked((int)solid.corner_count)];
                var normals = new Vector3[places.Length];
                for (int i = 0; i < places.Length; i++)
                {
                    RuinSolidCorner* at = solid.corners + i;
                    places[i] = new Vector3(at->place[0], at->place[1], at->place[2]);
                    normals[i] = new Vector3(at->normal[0], at->normal[1], at->normal[2]);
                }
                var triangles = new ReadOnlySpan<int>(solid.indices, checked((int)solid.index_count)).ToArray();
                return new ShapeSolid(places, normals, triangles);
            }
            finally
            {
                RuinNative.ruin_solid_free(&solid);
            }
        }
    }

    /// <summary>A shape with thickness, as triangles: see <see cref="ShapeOutline.Solid"/>.</summary>
    public sealed class ShapeSolid
    {
        public ShapeSolid(Vector3[] places, Vector3[] normals, int[] triangles)
        {
            Places = places;
            Normals = normals;
            Triangles = triangles;
        }

        /// <summary>
        /// Where each corner is: x and y in the outline's own units, and z from 0 at the back to 1 at the front, to scale to any
        /// thickness.
        /// </summary>
        public Vector3[] Places { get; }

        /// <summary>Which way the surface faces at each.</summary>
        public Vector3[] Normals { get; }

        /// <summary>
        /// Three corners a triangle, counterclockwise seen from outside where x goes right, y up and z towards the eye. Unity,
        /// whose z goes the other way, wants the last two of each swapped once z is negated.
        /// </summary>
        public int[] Triangles { get; }
    }

    /// <summary>One of an outline's lines: cubic curves, end to end.</summary>
    public readonly struct ShapeContour
    {
        public ShapeContour(Vector2[] points, bool closed)
        {
            Points = points;
            Closed = closed;
        }

        /// <summary>Where it starts, then for each curve its two middle points and its end.</summary>
        public Vector2[] Points { get; }

        public bool Closed { get; }
    }

    /// <summary>UTF-8 for Ruin's strings, which are a pointer and a length in bytes.</summary>
    public static unsafe class Utf8
    {
        /// <summary>
        /// The string's UTF-8 bytes and a NUL byte after them, so a pointer to them is never null: pin them and give
        /// <see cref="View"/> to Ruin.
        /// </summary>
        public static byte[] Bytes(string text)
        {
            var bytes = new byte[Encoding.UTF8.GetByteCount(text) + 1];
            Encoding.UTF8.GetBytes(text, 0, text.Length, bytes, 0);
            return bytes;
        }

        /// <summary>
        /// What <see cref="Bytes"/> gave, as Ruin takes text: <paramref name="pinned"/> points at
        /// <paramref name="bytes"/>, and stays pinned while the view is used. Null is no text at all, which isn't the same as
        /// empty text.
        /// </summary>
        public static RuinStr View(byte* pinned, byte[] bytes) =>
            bytes == null ? default : new RuinStr { ptr = pinned, len = (nuint)(bytes.Length - 1) };
    }

    /// <summary>A call into Ruin that failed, with its status and Ruin's message.</summary>
    public sealed class RuinException : Exception
    {
        public RuinStatus Status { get; }

        public RuinException(RuinStatus status, string message) : base(message) => Status = status;

        /// <summary>The last failure on this thread, from <c>ruin_last_status</c> and <c>ruin_last_error</c>.</summary>
        public static RuinException Last(string call) =>
            new RuinException(RuinNative.ruin_last_status(), $"{call}: {RuinNative.ruin_last_error()}");

        /// <summary>Throws when <paramref name="status"/> isn't <c>RUIN_OK</c>.</summary>
        public static void Check(RuinStatus status, string call)
        {
            if (status != RuinStatus.Ok)
            {
                throw new RuinException(status, $"{call}: {status}: {RuinNative.ruin_last_error()}");
            }
        }

        /// <summary>
        /// Throws when a setter failed. Returns whether it changed what it sets: false when it was so already.
        /// </summary>
        public static bool Check(RuinChange change, string call)
        {
            if (change == RuinChange.ChangeFailed)
            {
                throw Last(call);
            }
            return change == RuinChange.Changed;
        }
    }

    /// <summary>A <c>RuinDocument*</c> that <c>ruin_document_free</c> frees when it's disposed or collected.</summary>
    public sealed unsafe class DocumentHandle : SafeHandle
    {
        public DocumentHandle(RuinDocument* doc) : base(IntPtr.Zero, true) => SetHandle((IntPtr)doc);

        public override bool IsInvalid => handle == IntPtr.Zero;

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_document_free((RuinDocument*)handle);
            return true;
        }
    }

    /// <summary>
    /// A page: its markup, style, layout, input and last frame. Update it once a frame at the target's size, after
    /// sending the frame's input. Positions are in the target's pixels. Use it from one thread at a time.
    /// </summary>
    public sealed unsafe class Document : IDisposable
    {
        readonly DocumentHandle handle;

        Document(RuinDocument* doc, string call)
        {
            if (doc == null)
            {
                throw RuinException.Last(call);
            }
            handle = new DocumentHandle(doc);
        }

        /// <summary>
        /// Throws unless the library is the version these bindings were generated for: call it once before
        /// anything else.
        /// </summary>
        public static void CheckVersion()
        {
            uint library = RuinNative.ruin_abi_version();
            if (library != RuinNative.RUIN_ABI_VERSION)
            {
                throw new InvalidOperationException(
                    $"ruin_capi has C API version {library}, and these bindings {RuinNative.RUIN_ABI_VERSION}: " +
                    "build the library and generate the bindings from the same Ruin");
            }
        }

        /// <summary>Ruin's version, such as 0.188.0.</summary>
        public static string Version => RuinNative.ruin_version().ToString();

        /// <summary>A document from a page's HTML, with its <c>style</c> elements.</summary>
        public static Document FromHtml(string html)
        {
            var bytes = Utf8.Bytes(html);
            fixed (byte* p = bytes)
            {
                return new Document(RuinNative.ruin_document_from_html(Utf8.View(p, bytes)), "ruin_document_from_html");
            }
        }

        /// <summary>
        /// <see cref="FromHtml"/> for a page that was cooked when the game was built: <paramref name="cooked"/>, what
        /// <see cref="Cook"/> gave, is read rather than parse the HTML and the style sheets the page is given. It makes the same
        /// page. What isn't as it was cooked, or was by another build of Ruin, is parsed; so is all of it without
        /// <paramref name="cooked"/>.
        /// </summary>
        public static Document FromCooked(string html, byte[] cooked)
        {
            var bytes = Utf8.Bytes(html);
            fixed (byte* p = bytes)
            fixed (byte* c = cooked)
            {
                return new Document(
                    RuinNative.ruin_document_from_cooked(Utf8.View(p, bytes), c, (nuint)(cooked?.Length ?? 0)),
                    "ruin_document_from_cooked");
            }
        }

        /// <summary>
        /// Cooks the page, for a game's build: bytes that <see cref="FromCooked"/> opens it from without parsing it. Load its
        /// files first, or its style sheets aren't in them. Keep nothing cooked from one build of Ruin to the next, or keep
        /// <see cref="CookBuild"/> with it.
        /// </summary>
        public byte[] Cook()
        {
            RuinBytes bytes;
            RuinException.Check(RuinNative.ruin_document_cook(Raw, &bytes), "ruin_document_cook");
            return Keep(new ReadOnlySpan<byte>(bytes.data, checked((int)bytes.len)).ToArray());
        }

        /// <summary>Whether the page's HTML was read from what was cooked of it, rather than parsed.</summary>
        public bool WasCooked => Keep(RuinNative.ruin_document_was_cooked(Raw));

        /// <summary>Which build of Ruin's parser this is: what another one cooked isn't read.</summary>
        public static string CookBuild => RuinNative.ruin_cook_build().ToString();

        /// <summary>A document from an HTML file, with the style sheets it links, read from beside it.</summary>
        public static Document Open(string path)
        {
            var bytes = Utf8.Bytes(path);
            fixed (byte* p = bytes)
            {
                return new Document(RuinNative.ruin_document_open(Utf8.View(p, bytes)), "ruin_document_open");
            }
        }

        /// <summary>
        /// The document for <c>RuinNative</c>'s functions. It's valid while this object is alive and not disposed:
        /// keep a reference to it (or <c>GC.KeepAlive</c> it) until the call returns.
        /// </summary>
        public RuinDocument* Raw
        {
            get
            {
                if (handle.IsClosed)
                {
                    throw new ObjectDisposedException(nameof(Document));
                }
                return (RuinDocument*)handle.DangerousGetHandle();
            }
        }

        public void Dispose() => handle.Dispose();

        internal bool IsDisposed => handle.IsClosed;

        /// <summary>Every problem found in the page's markup and CSS, as text: empty when there are none.</summary>
        public string Diagnostics => Keep(RuinNative.ruin_document_diagnostics(Raw).ToString());

        /// <summary>Sets the document's clock, in seconds, before the frame's update.</summary>
        public void SetTime(double seconds)
        {
            RuinException.Check(Keep(RuinNative.ruin_document_set_time(Raw, seconds)), "ruin_document_set_time");
            time = seconds;
        }

        double time;

        /// <summary>
        /// Tells the page what the player set in their system: less motion (<c>prefers-reduced-motion</c>), more contrast
        /// (<c>prefers-contrast</c>), the text size (<c>env(preferred-text-scale)</c>) and the accent color. Call it each
        /// frame, before the update: it asks the system once a second. What the game sets to something else stays.
        /// </summary>
        public void FollowUserSettings() =>
            RuinException.Check(Keep(RuinNative.ruin_document_follow_user_settings(Raw)), "ruin_document_follow_user_settings");

        /// <summary>
        /// Brings the frame up to date for a target <paramref name="width"/> by <paramref name="height"/> pixels at
        /// <paramref name="scale"/> pixels per CSS pixel, and says what changed.
        /// </summary>
        public RuinDamage Update(uint width, uint height, float scale)
        {
            var damage = Keep(RuinNative.ruin_document_update(Raw, width, height, scale));
            if (damage == RuinDamage.Error)
            {
                throw RuinException.Last("ruin_document_update");
            }
            return damage;
        }

        /// <summary>
        /// Whether a transition or animation is running or an animated picture plays, so the clock moving changes what's
        /// drawn.
        /// </summary>
        public bool IsAnimating => Keep(RuinNative.ruin_document_is_animating(Raw));

        /// <summary>
        /// When the document next changes by itself, in seconds on its own clock: the current time while something moves
        /// with every frame, the time of its next frame when only animated pictures play, and null when nothing does.
        /// </summary>
        public double? NextFrameAt
        {
            get
            {
                double at = Keep(RuinNative.ruin_document_next_frame_at(Raw));
                return at < 0 ? null : (double?)at;
            }
        }

        /// <summary>
        /// Whether something moves with every frame, so that there's one to draw though <see cref="Update"/> changed nothing.
        /// An animated picture between two of its frames doesn't.
        /// </summary>
        public bool MovesEachFrame => NextFrameAt <= time;

        /// <summary>
        /// The element whose <c>id</c> is <paramref name="id"/>: <c>doc.Element("play").Text = "Go"</c>. When there's none,
        /// its <see cref="Ruin.Element.Exists"/> is false, its number is <c>RUIN_NO_NODE</c>, and all else asked of it throws, naming the <c>id</c>.
        /// To keep one in a field, use an <see cref="ElementRef"/>: it's still right after the page was loaded again.
        /// </summary>
        public Element Element(string id)
        {
            var bytes = Utf8.Bytes(id);
            fixed (byte* p = bytes)
            {
                return new Element(this, Keep(RuinNative.ruin_document_element(Raw, Utf8.View(p, bytes))), id, Ruin.Element.By.Id);
            }
        }

        /// <summary>The element whose number is <paramref name="node"/>, from a call to <see cref="RuinNative"/>.</summary>
        public Element Element(ulong node) => new Element(this, node, null, Ruin.Element.By.Member);

        /// <summary>The page's <c>body</c>.</summary>
        public Element Body => new Element(this, Keep(RuinNative.ruin_document_body(Raw)), nameof(Body), Ruin.Element.By.Member);

        /// <summary>Where an element is drawn in the last frame, in target pixels.</summary>
        public RuinRect ElementRect(ulong node)
        {
            RuinRect rect;
            RuinException.Check(Keep(RuinNative.ruin_document_element_rect(Raw, node, &rect)), "ruin_document_element_rect");
            return rect;
        }

        /// <summary>
        /// What the page drew in its last update, as shapes rather than pixels: each letter, box, border and vector path,
        /// from the first drawn to the last, as it is at this moment of its transitions.
        /// <c>ruin_document_shapes</c> says what isn't among them.
        /// </summary>
        public RuinShape[] Shapes()
        {
            nuint count;
            var shapes = RuinNative.ruin_document_shapes(Raw, &count);
            var copy = new ReadOnlySpan<RuinShape>(shapes, checked((int)count)).ToArray();
            GC.KeepAlive(this);
            return copy;
        }

        /// <summary>
        /// The curves around a shape, by its place in the last <see cref="Shapes"/>. Shapes with the same <c>key</c> have the
        /// same ones, so keep what you make of them by it.
        /// </summary>
        public ShapeOutline Outline(int shape)
        {
            RuinShapeOutline outline;
            RuinException.Check(RuinNative.ruin_document_shape_outline(Raw, checked((nuint)shape), &outline), "ruin_document_shape_outline");
            var points = new ReadOnlySpan<Vector2>(outline.points, checked((int)outline.point_count));
            var contours = new ShapeContour[checked((int)outline.contour_count)];
            for (int i = 0; i < contours.Length; i++)
            {
                RuinContour c = outline.contours[i];
                contours[i] = new ShapeContour(points.Slice((int)c.first, (int)c.count).ToArray(), c.closed != 0);
            }
            GC.KeepAlive(this);
            return new ShapeOutline(contours, outline.stroke, outline.even_odd != 0);
        }

        /// <summary>Replaces a text node's text, or an element's first text child's.</summary>
        public void SetText(ulong node, string text)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                var status = RuinNative.ruin_document_set_text(Raw, node, Utf8.View(p, bytes));
                RuinException.Check(Keep(status), "ruin_document_set_text");
            }
        }

        /// <summary>
        /// Says <paramref name="to"/> in place of <paramref name="word"/>, one of <see cref="Words"/>, wherever Ruin puts it on
        /// this page by itself: the "Paste" of the menu over selected text, the "Done" of the on-screen keyboard, and what a
        /// screen reader or a <see cref="Narrator"/> says of a control. What's on the page already changes with it. <c>{1}</c>
        /// and <c>{2}</c> in a word are where a number or a name goes.
        /// </summary>
        public void SetWord(string word, string to)
        {
            byte[] w = Utf8.Bytes(word), t = Utf8.Bytes(to);
            fixed (byte* wp = w, tp = t)
            {
                var status = RuinNative.ruin_document_set_word(Raw, Utf8.View(wp, w), Utf8.View(tp, t));
                RuinException.Check(Keep(status), "ruin_document_set_word");
            }
        }

        /// <summary>
        /// Says that the page is in <paramref name="language"/> now, whatever its markup says: <c>de</c>, <c>pt-BR</c> or
        /// <c>zh-Hant</c>. A page in a language that reads from the right, such as Arabic, is laid out from the right. An empty
        /// text gives the page back what it says itself.
        /// </summary>
        public void SetLanguage(string language)
        {
            var bytes = Utf8.Bytes(language);
            fixed (byte* p = bytes)
            {
                var status = RuinNative.ruin_document_set_language(Raw, Utf8.View(p, bytes));
                RuinException.Check(Keep(status), "ruin_document_set_language");
            }
        }

        /// <summary>Every word that Ruin says itself, in English, which is also what <see cref="SetWord"/> calls it by.</summary>
        public static string[] Words => RuinNative.ruin_document_words().ToString().Split('\n');

        /// <summary>Puts a class on an element, or takes it off.</summary>
        public void SetClass(ulong node, string name, bool on)
        {
            var bytes = Utf8.Bytes(name);
            fixed (byte* p = bytes)
            {
                var status = RuinNative.ruin_document_set_class(Raw, node, Utf8.View(p, bytes), on);
                RuinException.Check(Keep(status), "ruin_document_set_class");
            }
        }

        /// <summary>Sets an element's attribute, <c>style</c> say, or removes it with a null value.</summary>
        public void SetAttribute(ulong node, string name, string value)
        {
            var names = Utf8.Bytes(name);
            var values = value == null ? null : Utf8.Bytes(value);
            fixed (byte* n = names, v = values)
            {
                var status = RuinNative.ruin_document_set_attr(Raw, node, Utf8.View(n, names), Utf8.View(v, values));
                RuinException.Check(Keep(status), "ruin_document_set_attr");
            }
        }

        /// <summary>
        /// Sets one CSS property of an element, a bar's <c>width</c> say, and leaves the rest of its <c>style</c>. A null or
        /// empty value takes it away. One that isn't a declaration Ruin takes throws, with what's wrong with it.
        /// </summary>
        public void SetStyle(ulong node, string property, string value)
        {
            var names = Utf8.Bytes(property);
            var values = value == null ? null : Utf8.Bytes(value);
            fixed (byte* n = names, v = values)
            {
                var status = RuinNative.ruin_document_set_style(Raw, node, Utf8.View(n, names), Utf8.View(v, values));
                RuinException.Check(Keep(status), "ruin_document_set_style");
            }
        }

        /// <summary>
        /// Has the picture <paramref name="src"/>, an <c>img</c>'s or a <c>url()</c>'s, draw from a texture of the host's own,
        /// which its renderer knows by <paramref name="key"/>: see <c>ruin_document_set_image_texture_as</c>.
        /// </summary>
        public void SetImageTexture(string src, uint width, uint height, ulong key, uint levels, uint flags)
        {
            var bytes = Utf8.Bytes(src);
            fixed (byte* p = bytes)
            {
                var name = Utf8.View(p, bytes);
                var status = RuinNative.ruin_document_set_image_texture_as(
                    Raw, name, width, height, key, levels, flags, null, 0);
                RuinException.Check(Keep(status), "ruin_document_set_image_texture_as");
            }
        }

        /// <summary>Forgets the picture <paramref name="src"/>.</summary>
        public void RemoveImage(string src)
        {
            var bytes = Utf8.Bytes(src);
            fixed (byte* p = bytes)
            {
                var status = RuinNative.ruin_document_remove_image(Raw, Utf8.View(p, bytes));
                RuinException.Check(Keep(status), "ruin_document_remove_image");
            }
        }

        /// <summary>A node's text, its descendants' joined.</summary>
        public string TextContent(ulong node) => Keep(RuinNative.ruin_document_text_content(Raw, node).ToString());

        /// <summary>A form control's value: a text field's text, a checkbox's or a select's value.</summary>
        public string Value(ulong node) => Keep(RuinNative.ruin_document_value(Raw, node).ToString());

        /// <summary>Turns off the event log that <see cref="Events"/> reads, or on again: it's on from the start.</summary>
        public void SetEventLog(bool on) =>
            RuinException.Check(Keep(RuinNative.ruin_document_set_event_log(Raw, on)), "ruin_document_set_event_log");

        /// <summary>
        /// What input did since the last update, oldest first: each is a <c>RuinEvent</c>, and has the
        /// <see cref="PageEvent.Element"/> it happened to.
        /// </summary>
        public PageEvent[] Events()
        {
            var doc = Raw;
            var events = new PageEvent[(int)RuinNative.ruin_document_event_count(doc)];
            for (int i = 0; i < events.Length; i++)
            {
                RuinEvent e = default;
                RuinNative.ruin_document_event(doc, (nuint)i, &e, (nuint)sizeof(RuinEvent));
                events[i] = new PageEvent(this, e);
            }
            GC.KeepAlive(this);
            return events;
        }

        public RuinResponse PointerMove(float x, float y) => Keep(RuinNative.ruin_document_pointer_move(Raw, x, y));

        public RuinResponse PointerDown(float x, float y, uint button = RuinNative.RUIN_BUTTON_PRIMARY) =>
            Keep(RuinNative.ruin_document_pointer_down(Raw, x, y, button));

        public RuinResponse PointerUp(float x, float y, uint button = RuinNative.RUIN_BUTTON_PRIMARY) =>
            Keep(RuinNative.ruin_document_pointer_up(Raw, x, y, button));

        public RuinResponse PointerLeave() => Keep(RuinNative.ruin_document_pointer_leave(Raw));

        /// <summary>A wheel scrolled by notches, positive <paramref name="dy"/> down.</summary>
        public RuinResponse WheelLines(float dx, float dy) => Keep(RuinNative.ruin_document_wheel_lines(Raw, dx, dy));

        /// <summary>
        /// A key went down or up: <paramref name="key"/> as the UI Events spec names it (<c>"a"</c>, <c>"Enter"</c>),
        /// <paramref name="code"/> the physical key (<c>"KeyA"</c>) or empty, <paramref name="mods"/>
        /// <c>RUIN_MOD_*</c> or'd.
        /// </summary>
        public RuinResponse Key(string key, string code, RuinPress press, uint mods = 0)
        {
            var k = Utf8.Bytes(key);
            var c = Utf8.Bytes(code);
            fixed (byte* kp = k)
            fixed (byte* cp = c)
            {
                return Keep(RuinNative.ruin_document_key(
                    Raw, Utf8.View(kp, k), Utf8.View(cp, c), press, mods));
            }
        }

        /// <summary>Text typed into the field being edited.</summary>
        public RuinResponse Text(string text)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                return Keep(RuinNative.ruin_document_text(Raw, Utf8.View(p, bytes)));
            }
        }

        /// <summary>
        /// What an input method is composing, shown in the field being edited but not typed yet. Each replaces the last,
        /// an empty one takes it back, and <see cref="Text"/> types what it settles on.
        /// </summary>
        public RuinResponse Compose(string text)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                return Keep(RuinNative.ruin_document_compose(
                    Raw, Utf8.View(p, bytes), RuinNative.RUIN_NUL, RuinNative.RUIN_NUL));
            }
        }

        public RuinResponse PadButton(uint index, RuinPress press) =>
            Keep(RuinNative.ruin_document_pad_button(Raw, index, press));

        /// <summary>
        /// Presses the element whose <c>accesskey</c> this key is, wherever the focus is: a page's
        /// <c>&lt;button accesskey="m pad:select"&gt;</c> is pressed with M. <see cref="Key"/> does this with a key nothing
        /// else on the page had a use for. When several pages are on the screen, send a key to the one that has the
        /// keyboard, and what that one doesn't take here, to each of the others until one takes it.
        /// </summary>
        public RuinResponse AccessKey(string key, string code = "", uint mods = 0)
        {
            var k = Utf8.Bytes(key);
            var c = Utf8.Bytes(code);
            fixed (byte* kp = k)
            fixed (byte* cp = c)
            {
                return Keep(RuinNative.ruin_document_access_key(Raw, Utf8.View(kp, k), Utf8.View(cp, c), mods));
            }
        }

        /// <summary><see cref="AccessKey"/> for a gamepad's button that went down: a <c>RUIN_PAD_BUTTON_*</c>.</summary>
        public RuinResponse AccessPadButton(uint index) =>
            Keep(RuinNative.ruin_document_access_pad_button(Raw, index));

        /// <summary>
        /// Sets what the page keeps of its input from what's behind it, which is what <c>taken</c> says: the pointer where
        /// the page shows something, everywhere on it, or nothing.
        /// </summary>
        public void SetTakes(RuinTakes takes) =>
            RuinException.Check(Keep(RuinNative.ruin_document_set_takes(Raw, takes)), "ruin_document_set_takes");

        /// <summary>
        /// Whether the page has the pointer at this place, or lets it by to what's behind it, as <see cref="SetTakes"/> says.
        /// </summary>
        public bool Covers(float x, float y) => Keep(RuinNative.ruin_document_covers(Raw, x, y));

        public RuinResponse PadAxis(uint index, float value) => Keep(RuinNative.ruin_document_pad_axis(Raw, index, value));

        /// <summary>
        /// A finger is at this place on a touch surface that isn't the screen, such as an Apple TV's remote: from its middle,
        /// right and down positive, 1 at half its shorter side. Tell each move, and then <see cref="SwipeEnd"/>.
        /// </summary>
        public RuinResponse Swipe(float x, float y) => Keep(RuinNative.ruin_document_swipe(Raw, x, y));

        /// <summary>The finger is off the touch surface: a flick goes on by itself.</summary>
        public RuinResponse SwipeEnd() => Keep(RuinNative.ruin_document_swipe_end(Raw));

        /// <summary>
        /// Says which gamepad <paramref name="user"/> (1 to 8) has, a <c>RUIN_PAD_*</c>: when one is plugged in or picked
        /// up, and <c>RUIN_PAD_NONE</c> when it's unplugged. The pictures of its buttons
        /// (<c>&lt;img src="pad:south"&gt;</c>) are that gamepad's while they play with it.
        /// </summary>
        public void SetPad(uint user, uint pad) =>
            RuinException.Check(Keep(RuinNative.ruin_document_set_pad(Raw, user, pad)), "ruin_document_set_pad");

        /// <summary>
        /// What <paramref name="user"/> plays with, whichever they used last: a <c>RUIN_PAD_*</c>, <c>RUIN_PAD_NONE</c> for
        /// the keyboard and mouse.
        /// </summary>
        public uint PlayingWith(uint user) => Keep(RuinNative.ruin_document_playing_with(Raw, user));

        /// <summary>
        /// Says what <paramref name="user"/> plays with, for a page that isn't sent all of their input, such as a HUD whose
        /// game has the gamepad: a <c>RUIN_PAD_*</c>, <c>RUIN_PAD_NONE</c> for the keyboard and mouse.
        /// </summary>
        public void SetPlayingWith(uint user, uint pad) => RuinException.Check(
            Keep(RuinNative.ruin_document_set_playing_with(Raw, user, pad)), "ruin_document_set_playing_with");

        /// <summary>
        /// The kind of a gamepad, a <c>RUIN_PAD_*</c>, by the name the system or the engine gives it, and its USB vendor and
        /// product id where they're known.
        /// </summary>
        public static uint IdentifyPad(string name, uint vendor = 0, uint product = 0)
        {
            var bytes = Utf8.Bytes(name);
            fixed (byte* p = bytes)
            {
                return RuinNative.ruin_pad_identify(vendor, product, Utf8.View(p, bytes));
            }
        }

        /// <summary>
        /// What the page's touch controls (its <c>touch-control</c> elements) hold down for <paramref name="user"/> (1 to
        /// 8), as a gamepad has it: read it each frame beside theirs.
        /// </summary>
        public RuinTouchPad TouchPad(uint user)
        {
            RuinTouchPad pad = default;
            Keep(RuinNative.ruin_document_touch_pad(Raw, user, &pad));
            return pad;
        }

        /// <summary>
        /// How far <paramref name="user"/>'s fingers moved on their <c>look</c> controls since this was last asked, right and
        /// down positive: what a camera turns by.
        /// </summary>
        public (float x, float y) TakeLook(uint user)
        {
            float x = 0, y = 0;
            Keep(RuinNative.ruin_document_take_look(Raw, user, &x, &y));
            return (x, y);
        }

        /// <summary>Whether a finger pressed a touch control since this was last asked: tick the phone's motor.</summary>
        public bool TakeTouchTick() => Keep(RuinNative.ruin_document_take_touch_tick(Raw));

        /// <summary>
        /// Whether the players left the touch controls for a gamepad or the keyboard, and <c>ruin:touch</c> hides them until a
        /// finger touches the page.
        /// </summary>
        public bool TouchAway => Keep(RuinNative.ruin_document_touch_away(Raw));

        /// <summary>The host lost the user's input (its window lost the focus).</summary>
        public RuinResponse Blur() => Keep(RuinNative.ruin_document_blur(Raw));

        /// <summary>
        /// Draws the last frame with Ruin's CPU renderer: straight-alpha RGBA8, rows top to bottom, into
        /// <paramref name="pixels"/> when it's the right size (or a new array).
        /// </summary>
        public byte[] RenderCpu(out uint width, out uint height, byte[] pixels = null) =>
            Keep(RenderCpu(Raw, out width, out height, pixels));

        /// <summary>
        /// The same for a document <see cref="RuinNative"/> lent, such as <c>ruin_document_inspector</c>'s.
        /// </summary>
        public static byte[] RenderCpu(RuinDocument* doc, out uint width, out uint height, byte[] pixels = null)
        {
            RuinImage image;
            RuinException.Check(RuinNative.ruin_document_render_cpu(doc, &image), "ruin_document_render_cpu");
            try
            {
                width = image.width;
                height = image.height;
                int len = checked((int)image.len);
                if (pixels == null || pixels.Length != len)
                {
                    pixels = new byte[len];
                }
                Marshal.Copy((IntPtr)image.pixels, pixels, 0, len);
                return pixels;
            }
            finally
            {
                RuinNative.ruin_image_free(&image);
            }
        }

        /// <summary>Returns <paramref name="value"/>, keeping this document alive until the call that made it is done.</summary>
        T Keep<T>(T value)
        {
            GC.KeepAlive(this);
            return value;
        }
    }

    static class Handles
    {
        /// <summary>The handle in <paramref name="of"/>, which throws once it's disposed.</summary>
        internal static IntPtr Live(SafeHandle of)
        {
            if (of.IsClosed)
            {
                throw new ObjectDisposedException(of.GetType().Name);
            }
            return of.DangerousGetHandle();
        }
    }

    /// <summary>What IL2CPP finds a callback by, whoever declares it: Unity's own is in UnityEngine's assembly.</summary>
    [AttributeUsage(AttributeTargets.Method)]
    sealed class MonoPInvokeCallbackAttribute : Attribute
    {
        public MonoPInvokeCallbackAttribute(Type type) => Type = type;

        public Type Type { get; }
    }
}
