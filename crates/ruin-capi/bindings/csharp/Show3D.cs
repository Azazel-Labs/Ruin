// Show3D.cs: pictures of what can't be seen, in a 3D view: a light's reach, a camera's view, a joint's limits, a wind, a trail, the
// heat in a wall; the wire shapes and lines a level editor draws; and the scale that turns amounts into colors.

using System;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Ruin
{
    /// <summary>
    /// Which colors stand for which amounts: those of metal getting hotter, from black at <see cref="From"/> through red, orange
    /// and yellow to white at <see cref="To"/>, unless <see cref="Colors"/> has others.
    /// </summary>
    public sealed unsafe class ColorScale
    {
        public ColorScale(float from, float to)
        {
            From = from;
            To = to;
        }

        /// <summary>One for lines, arrows and dots: it starts at a dull red, as black doesn't show on a dark background.</summary>
        public static ColorScale Lines(float from, float to) => new ColorScale(from, to) { ForLines = true };

        public float From { get; set; }

        public float To { get; set; }

        /// <summary>Whether it leaves out the black, for lines on a dark background.</summary>
        public bool ForLines { get; set; }

        /// <summary>How much of its alpha the least loses, from 0 (none) to 1: for slices that cross, and clouds.</summary>
        public float Fade { get; set; }

        /// <summary>The app's own, at even steps from the least to the most (RGBA8, red in the low byte), or null.</summary>
        public uint[] Colors { get; set; }

        /// <summary>The color of each amount: a mesh's, for a heat map.</summary>
        public uint[] Of(ReadOnlySpan<float> values)
        {
            var colors = new uint[values.Length];
            fixed (float* v = values)
            fixed (uint* own = Colors, c = colors)
            {
                RuinColorScale scale = Raw(own);
                RuinException.Check(
                    RuinNative.ruin_color_scale_colors(&scale, v, (nuint)values.Length, c), "ruin_color_scale_colors");
            }
            return colors;
        }

        /// <summary>The color of an amount.</summary>
        public uint Of(float value) => Of(new ReadOnlySpan<float>(&value, 1))[0];

        /// <summary>
        /// Round amounts on it, about <paramref name="count"/> of them: where its key has labels, and what a map has contours at.
        /// </summary>
        public float[] Ticks(int count)
        {
            var ticks = new float[checked(count * 2 + 2)];
            int filled;
            fixed (uint* own = Colors)
            fixed (float* t = ticks)
            {
                RuinColorScale scale = Raw(own);
                nuint made = RuinNative.ruin_color_scale_ticks(&scale, (nuint)count, t, (nuint)ticks.Length);
                filled = (int)Math.Min(made, (nuint)ticks.Length);
            }
            Array.Resize(ref ticks, filled);
            return ticks;
        }

        /// <summary>It for Ruin's functions, with <see cref="Colors"/> pinned at <paramref name="colors"/>.</summary>
        public RuinColorScale Raw(uint* colors) => new RuinColorScale
        {
            from = From, to = To, colors = colors, color_count = (nuint)(Colors?.Length ?? 0), fade = Fade,
            lines = ForLines ? (byte)1 : (byte)0,
        };
    }

    public partial struct RuinSample3d
    {
        /// <summary>What's at a place: which way it goes, and how strongly.</summary>
        public RuinSample3d(RuinVec3 at, RuinVec3 way)
        {
            this.at = at;
            this.way = way;
        }
    }

    public partial struct RuinKnot3d
    {
        /// <summary>A point the curve goes through toward <paramref name="toward"/>, as it came.</summary>
        public RuinKnot3d(RuinVec3 at, RuinVec3 toward)
        {
            this.at = at;
            before = new RuinVec3(-toward.x, -toward.y, -toward.z);
            after = toward;
            tangents = RuinNative.RUIN_TANGENTS_MIRRORED;
        }
    }

    public partial struct RuinOrbited3d
    {
        /// <summary>Whether the camera moved.</summary>
        public bool Moved => change == RuinChange.Changed;

        /// <summary>Whether the user clicked the view, at x and y.</summary>
        public bool Clicked => clicked != 0;
    }

    public unsafe partial struct RuinJoint3d
    {
        /// <summary>
        /// A joint at <paramref name="at"/>, whose bone points <paramref name="way"/> at rest and swings so many degrees from there
        /// toward <paramref name="side"/>, and square to that. Its twist is <c>twist_deg</c>, none to begin with.
        /// </summary>
        public RuinJoint3d(RuinVec3 at, RuinVec3 way, RuinVec3 side, float length, float swingSide, float swingAcross) : this()
        {
            this.at = at;
            this.way = way;
            this.side = side;
            this.length = length;
            swing_deg[0] = swingSide;
            swing_deg[1] = swingAcross;
        }
    }

    public unsafe partial struct RuinCutPyramid3d
    {
        /// <summary>
        /// One <paramref name="wideA"/> wide and <paramref name="deepA"/> deep at <paramref name="a"/>, and
        /// <paramref name="wideB"/> by <paramref name="deepB"/> at <paramref name="b"/>, its width along
        /// <paramref name="across"/>.
        /// </summary>
        public RuinCutPyramid3d(
            RuinVec3 a, float wideA, float deepA, RuinVec3 b, float wideB, float deepB, RuinVec3 across) : this()
        {
            (this.a, this.b, this.across) = (a, b, across);
            (size_a[0], size_a[1]) = (wideA, deepA);
            (size_b[0], size_b[1]) = (wideB, deepB);
        }
    }

    public unsafe partial struct RuinOrbit3d
    {
        /// <summary>A camera round <paramref name="target"/>, in degrees round it and above it.</summary>
        public RuinOrbit3d(RuinVec3 target, float yaw, float pitch, float distance) : this()
        {
            this.target = target;
            (yaw_deg, pitch_deg, this.distance) = (yaw, pitch, distance);
        }

        /// <summary>
        /// Turns toward looking from a side of the view cube, as far as it gets in <paramref name="seconds"/>. Call it each frame
        /// after a click on the cube until it returns false: it's there.
        /// </summary>
        public bool LookFrom(RuinVec3 side, float seconds)
        {
            fixed (RuinOrbit3d* o = &this)
            {
                return RuinException.Check(
                    RuinNative.ruin_orbit3d_look_from(o, side, seconds), "ruin_orbit3d_look_from");
            }
        }
    }

    /// <summary>Where something has been, for the last seconds of it. Use it from one thread at a time.</summary>
    public sealed unsafe class Trail3D : SafeHandle
    {
        /// <param name="seconds">How long it remembers.</param>
        public Trail3D(float seconds) : base(IntPtr.Zero, true)
        {
            SetHandle((IntPtr)RuinNative.ruin_trail3d_new(seconds));
            if (IsInvalid)
            {
                throw RuinException.Last("ruin_trail3d_new");
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The trail for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinTrail3d* Raw => (RuinTrail3d*)Handles.Live(this);

        /// <summary>It was at <paramref name="place"/> at <paramref name="time"/>, in seconds.</summary>
        public void Add(float time, RuinTransform3d place)
        {
            RuinStatus status = RuinNative.ruin_trail3d_add(Raw, time, place);
            GC.KeepAlive(this);
            RuinException.Check(status, "ruin_trail3d_add");
        }

        /// <summary>Forgets where it has been, as when it's put somewhere else.</summary>
        public void Clear()
        {
            RuinStatus status = RuinNative.ruin_trail3d_clear(Raw);
            GC.KeepAlive(this);
            RuinException.Check(status, "ruin_trail3d_clear");
        }

        /// <summary>Where it was at a time, to draw it again, faint, as it was. False for a time it doesn't remember.</summary>
        public bool At(float time, out RuinTransform3d place)
        {
            RuinTransform3d was = default;
            bool known = RuinNative.ruin_trail3d_at(Raw, time, &was);
            GC.KeepAlive(this);
            place = was;
            return known;
        }

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_trail3d_free((RuinTrail3d*)handle);
            return true;
        }
    }

    public readonly unsafe partial struct Drawing3D
    {
        /// <summary>
        /// Whether what's drawn after it goes over the whole scene, as handles do. It starts off each frame.
        /// </summary>
        public void OnTop(bool onTop) =>
            Check(RuinNative.ruin_view3d_set_on_top(doc.Raw, onTop), "ruin_view3d_set_on_top");

        /// <summary>How much of its alpha a line after it keeps behind a solid, from 0 to 1.</summary>
        public void HiddenLines(float share) =>
            Check(RuinNative.ruin_view3d_hidden_lines(doc.Raw, share), "ruin_view3d_hidden_lines");

        /// <summary>The least the lines after it are drawn wide, in pixels, however far off they are.</summary>
        public void LeastWidth(float px) =>
            Check(RuinNative.ruin_view3d_least_width(doc.Raw, px), "ruin_view3d_least_width");

        /// <summary>Lights the solids after it from the way <paramref name="toward"/>.</summary>
        public void Light(RuinVec3 toward) =>
            Check(RuinNative.ruin_view3d_light(doc.Raw, toward), "ruin_view3d_light");

        /// <summary>Lines from point to point.</summary>
        public void Polyline(ReadOnlySpan<RuinVec3> points)
        {
            fixed (RuinVec3* p = points)
            {
                Check(
                    RuinNative.ruin_view3d_polyline(doc.Raw, p, (nuint)points.Length, RuinPolyline.Open),
                    "ruin_view3d_polyline");
            }
        }

        /// <summary>A flat shape with corners, filled and stroked.</summary>
        public void Polygon(ReadOnlySpan<RuinVec3> points)
        {
            fixed (RuinVec3* p = points)
            {
                Check(
                    RuinNative.ruin_view3d_polyline(doc.Raw, p, (nuint)points.Length, RuinPolyline.Closed),
                    "ruin_view3d_polyline");
            }
        }

        /// <summary>A circle round <paramref name="center"/>, square to <paramref name="normal"/>.</summary>
        public void Ring(RuinVec3 center, RuinLength3d radius, RuinVec3 normal) =>
            Round(RuinNative.RUIN_ROUND3D_RING, center, radius, normal, 0, 0);

        /// <summary>Part of a circle: <paramref name="sweep"/> degrees from <paramref name="from"/>.</summary>
        public void Arc(RuinVec3 center, RuinLength3d radius, RuinVec3 normal, float from, float sweep) =>
            Round(RuinNative.RUIN_ROUND3D_ARC, center, radius, normal, from, sweep);

        /// <summary>A filled circle.</summary>
        public void Disc(RuinVec3 center, RuinLength3d radius, RuinVec3 normal) =>
            Round(RuinNative.RUIN_ROUND3D_DISC, center, radius, normal, 0, 0);

        /// <summary>A filled slice of a circle.</summary>
        public void Sector(RuinVec3 center, RuinLength3d radius, RuinVec3 normal, float from, float sweep) =>
            Round(RuinNative.RUIN_ROUND3D_SECTOR, center, radius, normal, from, sweep);

        /// <summary>A dot that faces the camera.</summary>
        public void Dot(RuinVec3 center, RuinLength3d radius) =>
            Check(
                RuinNative.ruin_view3d_round(doc.Raw, new RuinRound3d
                {
                    kind = RuinNative.RUIN_ROUND3D_DISC, center = center, radius = radius,
                    orient = RuinNative.RUIN_ORIENT3D_FACING,
                }),
                "ruin_view3d_round");

        void Round(uint kind, RuinVec3 center, RuinLength3d radius, RuinVec3 normal, float from, float sweep) =>
            Check(
                RuinNative.ruin_view3d_round(doc.Raw, new RuinRound3d
                {
                    kind = kind, center = center, radius = radius, from_deg = from, sweep_deg = sweep,
                    orient = RuinNative.RUIN_ORIENT3D_NORMAL, normal = normal,
                }),
                "ruin_view3d_round");

        /// <summary>
        /// Columns by rows of cells from <paramref name="origin"/>, each <paramref name="u"/> across and <paramref name="v"/> along.
        /// </summary>
        public void Grid(RuinVec3 origin, RuinVec3 u, RuinVec3 v, ushort columns, ushort rows) =>
            Check(RuinNative.ruin_view3d_grid(doc.Raw, origin, u, v, columns, rows), "ruin_view3d_grid");

        /// <summary>An arrow, its head <paramref name="head"/> long.</summary>
        public void Arrow(RuinVec3 from, RuinVec3 to, RuinLength3d head) =>
            Check(RuinNative.ruin_view3d_arrow(doc.Raw, from, to, head), "ruin_view3d_arrow");

        /// <summary>
        /// A block turned so its width runs along <paramref name="across"/> and its height toward <paramref name="up"/>.
        /// </summary>
        public void Block(RuinVec3 center, RuinVec3 size, RuinVec3 across, RuinVec3 up, float taper = 0) =>
            Check(RuinNative.ruin_view3d_block(doc.Raw, center, size, across, up, taper), "ruin_view3d_block");

        /// <summary>
        /// Words in the scene, on the plane of <paramref name="across"/> and <paramref name="up"/>; facing the camera with neither.
        /// </summary>
        public void Text(RuinVec3 at, string text, RuinLength3d size, RuinVec3 across = default, RuinVec3 up = default)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                Check(RuinNative.ruin_view3d_text(doc.Raw, at, Utf8.View(p, bytes), size, across, up), "ruin_view3d_text");
            }
        }

        /// <summary>Words over the scene, as big at any distance, with a dark edge that keeps them readable.</summary>
        public void Label(RuinVec3 at, string text, float px = 12)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                Check(RuinNative.ruin_view3d_label(doc.Raw, at, Utf8.View(p, bytes), px), "ruin_view3d_label");
            }
        }

        /// <summary>A box's edges, put where <paramref name="place"/> says.</summary>
        public void WireBlock(RuinTransform3d place, RuinVec3 size) =>
            Check(RuinNative.ruin_view3d_wire_block(doc.Raw, place, size), "ruin_view3d_wire_block");

        /// <summary>A ball as three circles.</summary>
        public void WireSphere(RuinVec3 center, float radius) =>
            Check(RuinNative.ruin_view3d_wire_sphere(doc.Raw, center, radius), "ruin_view3d_wire_sphere");

        /// <summary>
        /// The edges of a rod with round ends, whose middles are <paramref name="a"/> and <paramref name="b"/>.
        /// </summary>
        public void WireCapsule(RuinVec3 a, RuinVec3 b, float radius) =>
            Check(RuinNative.ruin_view3d_wire_capsule(doc.Raw, a, b, radius), "ruin_view3d_wire_capsule");

        /// <summary>The edges of a cylinder.</summary>
        public void WireCylinder(RuinVec3 a, RuinVec3 b, float radius) =>
            Check(RuinNative.ruin_view3d_wire_cylinder(doc.Raw, a, b, radius), "ruin_view3d_wire_cylinder");

        /// <summary>The edges of a cone, from its point to its open end.</summary>
        public void WireCone(RuinVec3 tip, RuinVec3 end, float radius) =>
            Check(RuinNative.ruin_view3d_wire_cone(doc.Raw, tip, end, radius), "ruin_view3d_wire_cone");

        /// <summary>
        /// The edges of a cone with its top cut off, from <paramref name="a"/> to <paramref name="b"/>.
        /// </summary>
        public void WireCutCone(RuinVec3 a, RuinVec3 b, float radiusA, float radiusB) =>
            Check(RuinNative.ruin_view3d_wire_cut_cone(doc.Raw, a, b, radiusA, radiusB), "ruin_view3d_wire_cut_cone");

        /// <summary>The edges of a pyramid with its top cut off.</summary>
        public void WireCutPyramid(RuinCutPyramid3d pyramid) =>
            Check(RuinNative.ruin_view3d_wire_cut_pyramid(doc.Raw, pyramid), "ruin_view3d_wire_cut_pyramid");

        /// <summary>
        /// A solid cone with its top cut off, from <paramref name="a"/> to <paramref name="b"/>: whole when a radius is 0, and a
        /// cylinder when they're the same.
        /// </summary>
        public void CutCone(RuinVec3 a, RuinVec3 b, float radiusA, float radiusB) =>
            Check(RuinNative.ruin_view3d_cut_cone(doc.Raw, a, b, radiusA, radiusB), "ruin_view3d_cut_cone");

        /// <summary>A solid pyramid with its top cut off.</summary>
        public void CutPyramid(RuinCutPyramid3d pyramid) =>
            Check(RuinNative.ruin_view3d_cut_pyramid(doc.Raw, pyramid), "ruin_view3d_cut_pyramid");

        /// <summary>What a spot light reaches.</summary>
        public void LightCone(RuinLightCone3d light) =>
            Check(RuinNative.ruin_view3d_light_cone(doc.Raw, light), "ruin_view3d_light_cone");

        /// <summary>What a camera in the scene sees.</summary>
        public void Frustum(RuinFrustum3d seen) =>
            Check(RuinNative.ruin_view3d_frustum(doc.Raw, seen), "ruin_view3d_frustum");

        /// <summary>How far something is turned.</summary>
        public void Dial(RuinDial3d dial) =>
            Check(RuinNative.ruin_view3d_dial(doc.Raw, dial), "ruin_view3d_dial");

        /// <summary>How far a joint may turn, and with <paramref name="pose"/>, where its bone is.</summary>
        public void Joint(RuinJoint3d joint, RuinJointPose3d? pose = null)
        {
            RuinJointPose3d now = pose.GetValueOrDefault();
            Check(RuinNative.ruin_view3d_joint(doc.Raw, joint, pose.HasValue ? &now : null), "ruin_view3d_joint");
        }

        /// <summary>A bone from a joint to its end.</summary>
        public void Bone(RuinVec3 a, RuinVec3 b) =>
            Check(RuinNative.ruin_view3d_bone(doc.Raw, a, b), "ruin_view3d_bone");

        /// <summary>
        /// A rig: a bone to each joint from its parent, whose place in the list <paramref name="parents"/> has (-1 for a root).
        /// </summary>
        public void Skeleton(ReadOnlySpan<RuinVec3> joints, ReadOnlySpan<int> parents)
        {
            if (joints.Length != parents.Length)
            {
                throw new ArgumentException($"{parents.Length} parents for {joints.Length} joints", nameof(parents));
            }
            fixed (RuinVec3* j = joints)
            fixed (int* p = parents)
            {
                Check(RuinNative.ruin_view3d_skeleton(doc.Raw, j, p, (nuint)joints.Length), "ruin_view3d_skeleton");
            }
        }

        /// <summary>Which way something faces: its x, y and z in red, green and blue.</summary>
        public void Axes(RuinTransform3d place, float size) =>
            Check(RuinNative.ruin_view3d_axes(doc.Raw, place, size), "ruin_view3d_axes");

        /// <summary>
        /// An arrow at each sample, the way it goes and colored by how strongly, the most <paramref name="longest"/> long.
        /// </summary>
        public void Field(ReadOnlySpan<RuinSample3d> samples, ColorScale scale, float longest)
        {
            fixed (RuinSample3d* p = samples)
            fixed (uint* own = scale.Colors)
            {
                RuinColorScale s = scale.Raw(own);
                Check(
                    RuinNative.ruin_view3d_field(doc.Raw, p, (nuint)samples.Length, &s, longest), "ruin_view3d_field");
            }
        }

        /// <summary>A force on what's at a place, <paramref name="per"/> scene units long for each unit of it.</summary>
        public void Force(RuinVec3 at, RuinVec3 force, ColorScale scale, float per)
        {
            fixed (uint* own = scale.Colors)
            {
                RuinColorScale s = scale.Raw(own);
                Check(RuinNative.ruin_view3d_force(doc.Raw, at, force, &s, per), "ruin_view3d_force");
            }
        }

        /// <summary>
        /// Where two things touch, and how hard. Draw it on top (<see cref="OnTop"/>): it's often inside them.
        /// </summary>
        public void Contact(RuinVec3 at, RuinVec3 normal, float strength, ColorScale scale, float per)
        {
            fixed (uint* own = scale.Colors)
            {
                RuinColorScale s = scale.Raw(own);
                Check(RuinNative.ruin_view3d_contact(doc.Raw, at, normal, strength, &s, per), "ruin_view3d_contact");
            }
        }

        /// <summary>
        /// A ray cast, and with <paramref name="hit"/>, where it stopped and which way the surface there faces.
        /// </summary>
        public void Cast(RuinVec3 from, RuinVec3 to, RuinSample3d? hit = null)
        {
            RuinSample3d there = hit.GetValueOrDefault();
            Check(RuinNative.ruin_view3d_cast(doc.Raw, from, to, hit.HasValue ? &there : null), "ruin_view3d_cast");
        }

        /// <summary>A ball swept along a line, which got <paramref name="stopped"/> of the way, from 0 to 1.</summary>
        public void Sweep(RuinVec3 from, RuinVec3 to, float radius, float stopped = 1) =>
            Check(RuinNative.ruin_view3d_sweep(doc.Raw, from, to, radius, stopped), "ruin_view3d_sweep");

        /// <summary>How far it is between two points, on a line moved <paramref name="off"/> out of the way.</summary>
        public void Measure(RuinVec3 a, RuinVec3 b, string text, RuinVec3 off = default)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                Check(RuinNative.ruin_view3d_measure(doc.Raw, a, b, off, Utf8.View(p, bytes)), "ruin_view3d_measure");
            }
        }

        /// <summary>The angle at a corner, and its degrees.</summary>
        public void MeasureAngle(RuinVec3 a, RuinVec3 corner, RuinVec3 b, float radius) =>
            Check(RuinNative.ruin_view3d_measure_angle(doc.Raw, a, corner, b, radius), "ruin_view3d_measure_angle");

        /// <summary>A pin in a surface that says what's there.</summary>
        public void Probe(RuinVec3 at, RuinVec3 normal, float high, string text)
        {
            var bytes = Utf8.Bytes(text);
            fixed (byte* p = bytes)
            {
                Check(RuinNative.ruin_view3d_probe(doc.Raw, at, normal, high, Utf8.View(p, bytes)), "ruin_view3d_probe");
            }
        }

        /// <summary>
        /// A small graph that faces the camera, the middle of its bottom at <paramref name="at"/>. It goes by its values with no
        /// <paramref name="least"/> and <paramref name="most"/>.
        /// </summary>
        public void Plot(
            RuinVec3 at, ReadOnlySpan<float> values, float width, float height, float least = 0, float most = 0)
        {
            fixed (float* v = values)
            {
                Check(
                    RuinNative.ruin_view3d_plot(doc.Raw, at, v, (nuint)values.Length, width, height, least, most),
                    "ruin_view3d_plot");
            }
        }

        /// <summary>The ground's lines round a place, fading out with distance, <paramref name="step"/> apart.</summary>
        public void Ground(RuinVec3 around, float step) =>
            Check(RuinNative.ruin_view3d_ground(doc.Raw, around, step, 0), "ruin_view3d_ground");

        /// <summary>The ground's lines, as far apart as is best seen from <paramref name="distance"/> away.</summary>
        public void GroundSeenFrom(RuinVec3 around, float distance) =>
            Check(RuinNative.ruin_view3d_ground(doc.Raw, around, 0, distance), "ruin_view3d_ground");

        /// <summary>What an amount is all over a cut through a space. It's asked about 2,000 times.</summary>
        public void Slice(RuinSlice3d slice, ColorScale scale, Func<RuinVec3, float> amount)
        {
            var asked = new Amounts(amount);
            var data = GCHandle.Alloc(asked);
            try
            {
                fixed (uint* own = scale.Colors)
                {
                    RuinColorScale s = scale.Raw(own);
                    RuinStatus status = RuinNative.ruin_view3d_slice(
                        doc.Raw, slice, &s, Amounts.Pointer, (void*)GCHandle.ToIntPtr(data));
                    asked.Failed?.Throw();
                    Check(status, "ruin_view3d_slice");
                }
            }
            finally
            {
                data.Free();
            }
        }

        /// <summary>
        /// Lines on a mesh where its values are each of <paramref name="levels"/> (<see cref="ColorScale.Ticks"/>).
        /// </summary>
        public void Contours(Mesh3D mesh, ReadOnlySpan<float> values, ReadOnlySpan<float> levels)
        {
            fixed (float* v = values, l = levels)
            {
                RuinStatus status = RuinNative.ruin_view3d_contours(
                    doc.Raw, mesh.Raw, v, (nuint)values.Length, l, (nuint)levels.Length);
                GC.KeepAlive(mesh);
                Check(status, "ruin_view3d_contours");
            }
        }

        /// <summary>A curve through <paramref name="knots"/>.</summary>
        public void Spline(ReadOnlySpan<RuinKnot3d> knots, bool closed = false)
        {
            fixed (RuinKnot3d* k = knots)
            {
                Check(
                    RuinNative.ruin_view3d_spline(doc.Raw, k, (nuint)knots.Length, Curve.Ends(closed)),
                    "ruin_view3d_spline");
            }
        }

        /// <summary>Lines across a curve: how wide a road on it is, and how fast it bends.</summary>
        public void Ribs(ReadOnlySpan<RuinKnot3d> knots, float width, float every, bool closed = false)
        {
            fixed (RuinKnot3d* k = knots)
            {
                Check(
                    RuinNative.ruin_view3d_ribs(doc.Raw, k, (nuint)knots.Length, Curve.Ends(closed), width, every),
                    "ruin_view3d_ribs");
            }
        }

        /// <summary>Where something has been, colored by its speed, <paramref name="width"/> pixels wide.</summary>
        public void Trail(Trail3D trail, float width, ColorScale speed)
        {
            fixed (uint* own = speed.Colors)
            {
                RuinColorScale s = speed.Raw(own);
                RuinStatus status = RuinNative.ruin_view3d_trail(doc.Raw, trail.Raw, width, &s);
                GC.KeepAlive(trail);
                Check(status, "ruin_view3d_trail");
            }
        }

        /// <summary>The cube that shows which way a camera looks, in a view of its own (<see cref="ViewCube"/>).</summary>
        public void Cube(RuinVec3 hot = default) =>
            Check(RuinNative.ruin_view3d_view_cube(doc.Raw, hot), "ruin_view3d_view_cube");
    }

    /// <summary>An app's function of a place, for Ruin to ask.</summary>
    sealed unsafe class Amounts
    {
        static readonly RuinAmountAt3d Callback = Answer;
        internal static readonly IntPtr Pointer = Marshal.GetFunctionPointerForDelegate(Callback);
        readonly Func<RuinVec3, float> amount;

        internal Amounts(Func<RuinVec3, float> amount) =>
            this.amount = amount ?? throw new ArgumentNullException(nameof(amount));

        /// <summary>What it threw, which can't go through Ruin.</summary>
        internal ExceptionDispatchInfo Failed { get; private set; }

        [MonoPInvokeCallback(typeof(RuinAmountAt3d))]
        static float Answer(RuinVec3 at, void* data)
        {
            var asked = (Amounts)GCHandle.FromIntPtr((IntPtr)data).Target;
            if (asked.Failed != null)
            {
                return float.NaN;
            }
            try
            {
                return asked.amount(at);
            }
            catch (Exception e)
            {
                asked.Failed = ExceptionDispatchInfo.Capture(e);
                return float.NaN;
            }
        }
    }

    /// <summary>What's on a curve that <see cref="Drawing3D.Spline"/> draws.</summary>
    public static unsafe partial class Curve
    {
        internal static RuinPolyline Ends(bool closed) => closed ? RuinPolyline.Closed : RuinPolyline.Open;

        /// <summary>
        /// The place <paramref name="t"/> of the way along, where a whole number is a knot, and the way the curve goes there: a
        /// train on a rail.
        /// </summary>
        public static RuinVec3 At(ReadOnlySpan<RuinKnot3d> knots, float t, out RuinVec3 way, bool closed = false)
        {
            RuinVec3 at;
            fixed (RuinKnot3d* k = knots)
            fixed (RuinVec3* w = &way)
            {
                RuinException.Check(
                    RuinNative.ruin_spline3d_at(k, (nuint)knots.Length, Ends(closed), t, &at, w), "ruin_spline3d_at");
            }
            return at;
        }
    }

    /// <summary>
    /// The cube in a corner that shows which way a camera looks, and turns it: a small <see cref="View3D"/> of its own, seen through
    /// <see cref="Camera"/>, that draws <see cref="Drawing3D.Cube"/>.
    /// </summary>
    public static unsafe class ViewCube
    {
        /// <summary>The camera of the cube's view, for the scene's.</summary>
        public static RuinCamera Camera(RuinCamera scene) => RuinNative.ruin_view_cube_camera(scene);

        /// <summary>
        /// The side under the pointer, for the cube to light up and a click to go to (<see cref="RuinOrbit3d.LookFrom"/>). False off
        /// the cube.
        /// </summary>
        public static bool Side(RuinGizmoInput input, out RuinVec3 side)
        {
            RuinVec3 way = default;
            bool on = input.over != 0
                && RuinNative.ruin_view_cube_side(input.camera, input.width, input.height, input.x, input.y, &way);
            side = way;
            return on;
        }
    }
}
