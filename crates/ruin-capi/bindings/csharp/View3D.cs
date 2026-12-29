// View3D.cs: an element of a page as a 3D view (`ruin_view3d_*`), and what's kept to draw in one: meshes, models and voxel
// terrain. Points are Ruin's: right-handed, y up. `Axes` turns Unity's into them.

using System;
using System.Runtime.InteropServices;

namespace Ruin
{
    public partial struct RuinVec3
    {
        public RuinVec3(float x, float y, float z)
        {
            this.x = x;
            this.y = y;
            this.z = z;
        }

        public override string ToString() => $"({x}, {y}, {z})";
    }

    public partial struct RuinLength3d
    {
        /// <summary>Pixels on screen, the same at any depth.</summary>
        public static RuinLength3d Px(float value) =>
            new RuinLength3d { value = value, unit = RuinNative.RUIN_LENGTH3D_PX };

        /// <summary>The scene's own units, shrinking with distance.</summary>
        public static RuinLength3d World(float value) =>
            new RuinLength3d { value = value, unit = RuinNative.RUIN_LENGTH3D_WORLD };
    }

    public unsafe partial struct RuinTransform3d
    {
        /// <summary>Scaled, turned by a unit quaternion (x, y, z, w), then moved to <paramref name="at"/>.</summary>
        public RuinTransform3d(RuinVec3 at, float x, float y, float z, float w, RuinVec3 scale)
        {
            this = default;
            translate = at;
            rotate[0] = x;
            rotate[1] = y;
            rotate[2] = z;
            rotate[3] = w;
            this.scale = scale;
        }

        /// <summary>Moved to <paramref name="at"/>, as it was recorded otherwise.</summary>
        public static RuinTransform3d At(RuinVec3 at) => new RuinTransform3d(at, 0, 0, 0, 1, new RuinVec3(1, 1, 1));

        /// <summary>Moved there, and turned <paramref name="degrees"/> to the left round the up axis, as seen from above.</summary>
        public static RuinTransform3d At(RuinVec3 at, float degrees, float scale = 1)
        {
            float half = degrees * MathF.PI / 360;
            var size = new RuinVec3(scale, scale, scale);
            return new RuinTransform3d(at, 0, MathF.Sin(half), 0, MathF.Cos(half), size);
        }
    }

    /// <summary>
    /// Unity's axes (left-handed, y up) in Ruin's (right-handed, y up): z is negated, and a turn goes the other way.
    /// Triangles keep their order, as both their sides are drawn.
    /// </summary>
    public static class Axes
    {
        public static RuinVec3 FromUnity(float x, float y, float z) => new RuinVec3(x, y, -z);

        /// <summary>A transform from Unity's position, rotation and scale.</summary>
        public static RuinTransform3d FromUnity(
            float px, float py, float pz, float qx, float qy, float qz, float qw, float sx, float sy, float sz) =>
            new RuinTransform3d(FromUnity(px, py, pz), -qx, -qy, qz, qw, new RuinVec3(sx, sy, sz));

        /// <summary>A transform in the other's axes, Unity's in Ruin's or Ruin's in Unity's: what a gizmo made of one, say.</summary>
        public static unsafe RuinTransform3d Flip(RuinTransform3d t)
        {
            t.translate.z = -t.translate.z;
            t.rotate[0] = -t.rotate[0];
            t.rotate[1] = -t.rotate[1];
            return t;
        }
    }

    /// <summary>
    /// Triangles, handed to Ruin once to draw as often as wanted. It never changes, so any thread may use it. Disposing it
    /// doesn't take it out of what already draws it.
    /// </summary>
    public sealed unsafe partial class Mesh3D : SafeHandle
    {
        /// <param name="points">Its points.</param>
        /// <param name="indices">Numbers of them, three a triangle.</param>
        /// <param name="colors">A color a point (RGBA8, red in the low byte), or null for white.</param>
        /// <param name="normals">The way it faces at each point, to be lit, or null for plain colors.</param>
        /// <param name="matte">Whether the light leaves no highlight on it.</param>
        public Mesh3D(
            ReadOnlySpan<RuinVec3> points, ReadOnlySpan<uint> indices, ReadOnlySpan<uint> colors = default,
            ReadOnlySpan<RuinVec3> normals = default, bool matte = false) : base(IntPtr.Zero, true)
        {
            Same(colors.Length, points.Length, nameof(colors));
            Same(normals.Length, points.Length, nameof(normals));
            fixed (RuinVec3* p = points, n = normals)
            fixed (uint* i = indices, c = colors)
            {
                var data = new RuinMeshData3d
                {
                    points = p, point_count = (nuint)points.Length, indices = i, index_count = (nuint)indices.Length,
                    colors = c, normals = n, matte = matte ? (byte)1 : (byte)0,
                };
                SetHandle((IntPtr)RuinNative.ruin_mesh3d_new(&data));
            }
            if (IsInvalid)
            {
                throw RuinException.Last("ruin_mesh3d_new");
            }
        }

        static void Same(int count, int points, string name)
        {
            if (count != 0 && count != points)
            {
                throw new ArgumentException($"{count} {name} for {points} points", name);
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The mesh for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinMesh3d* Raw => (RuinMesh3d*)Handles.Live(this);

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_mesh3d_free((RuinMesh3d*)handle);
            return true;
        }
    }

    /// <summary>
    /// Shapes recorded once (<see cref="View3D.Record"/>), to draw as one wherever they're put, in any view of any
    /// document. It never changes, so any thread may use it. Disposing it doesn't take it out of what already draws it.
    /// </summary>
    public sealed unsafe partial class Model3D : SafeHandle
    {
        internal Model3D(RuinModel3d* model, string call) : base(IntPtr.Zero, true)
        {
            SetHandle((IntPtr)model);
            if (IsInvalid)
            {
                throw RuinException.Last(call);
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The model for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinModel3d* Raw => (RuinModel3d*)Handles.Live(this);

        /// <summary>The box round it, and the bytes it takes.</summary>
        public RuinModelInfo3d Info
        {
            get
            {
                RuinModelInfo3d info;
                RuinException.Check(RuinNative.ruin_model3d_info(Raw, &info), "ruin_model3d_info");
                GC.KeepAlive(this);
                return info;
            }
        }

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_model3d_free((RuinModel3d*)handle);
            return true;
        }
    }

    /// <summary>
    /// Ground that can be dug into and built on: how deep inside the solid each corner of a box of cells is, and its color
    /// there. Use it from one thread at a time.
    /// </summary>
    public sealed unsafe class Voxels : SafeHandle
    {
        readonly uint[] corners;

        /// <param name="x">Cells across.</param>
        /// <param name="y">Cells high.</param>
        /// <param name="z">Cells deep.</param>
        /// <param name="cell">How wide a cell is.</param>
        /// <param name="origin">Where its least corner is.</param>
        /// <param name="walls">Whether it's closed where its box cuts through the solid.</param>
        public Voxels(int x, int y, int z, float cell, RuinVec3 origin, bool walls = false) : base(IntPtr.Zero, true)
        {
            corners = new[] { checked((uint)x + 1), checked((uint)y + 1), checked((uint)z + 1) };
            var grid = new RuinVoxelGrid3d { cell = cell, origin = origin, walls = walls ? (byte)1 : (byte)0 };
            for (int k = 0; k < 3; k++)
            {
                grid.cells[k] = corners[k] - 1;
            }
            SetHandle((IntPtr)RuinNative.ruin_voxels_new(&grid));
            if (IsInvalid)
            {
                throw RuinException.Last("ruin_voxels_new");
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The voxels for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinVoxels* Raw => (RuinVoxels*)Handles.Live(this);

        /// <summary>Every corner, for <see cref="Write"/> and <see cref="Read"/>: one more than the cells each way.</summary>
        public RuinVoxelBox3d All => Box(0, 0, 0, corners[0], corners[1], corners[2]);

        /// <summary>The corners from one on, so many along each axis.</summary>
        public static RuinVoxelBox3d Box(uint x, uint y, uint z, uint wide, uint high, uint deep)
        {
            RuinVoxelBox3d box;
            box.first[0] = x;
            box.first[1] = y;
            box.first[2] = z;
            box.size[0] = wide;
            box.size[1] = high;
            box.size[2] = deep;
            return box;
        }

        /// <summary>
        /// Sets corners, in order along x first, then y, then z: how deep inside the solid each is (under 0 in the air),
        /// and its color there, or none to leave the colors.
        /// </summary>
        public void Write(RuinVoxelBox3d box, ReadOnlySpan<float> depths, ReadOnlySpan<uint> colors = default)
        {
            if (colors.Length != 0 && colors.Length != depths.Length)
            {
                throw new ArgumentException($"{colors.Length} colors for {depths.Length} depths", nameof(colors));
            }
            fixed (float* d = depths)
            fixed (uint* c = colors)
            {
                Check(RuinNative.ruin_voxels_write(Raw, box, d, c, (nuint)depths.Length), "ruin_voxels_write");
            }
        }

        /// <summary>Reads corners out in the same order. Either span may be empty.</summary>
        public void Read(RuinVoxelBox3d box, Span<float> depths, Span<uint> colors = default)
        {
            if (colors.Length != 0 && depths.Length != 0 && colors.Length != depths.Length)
            {
                throw new ArgumentException($"{colors.Length} colors for {depths.Length} depths", nameof(colors));
            }
            fixed (float* d = depths)
            fixed (uint* c = colors)
            {
                var count = (nuint)Math.Max(depths.Length, colors.Length);
                Check(RuinNative.ruin_voxels_read(Raw, box, d, c, count), "ruin_voxels_read");
            }
        }

        /// <summary>Takes a ball of it away.</summary>
        public void Dig(RuinVec3 center, float radius) =>
            Check(RuinNative.ruin_voxels_dig(Raw, center, radius), "ruin_voxels_dig");

        /// <summary>Adds a ball of <paramref name="color"/> to it.</summary>
        public void Build(RuinVec3 center, float radius, uint color) =>
            Check(RuinNative.ruin_voxels_build(Raw, center, radius, color), "ruin_voxels_build");

        /// <summary>Wears its bumps down in a ball, by a share from 0 to 1.</summary>
        public void Smooth(RuinVec3 center, float radius, float share) =>
            Check(RuinNative.ruin_voxels_smooth(Raw, center, radius, share), "ruin_voxels_smooth");

        /// <summary>Where a ray first meets the ground, if it does: a click's (<see cref="View3D.Ray"/>), or a shot's.</summary>
        public bool Hit(RuinVec3 from, RuinVec3 way, out RuinVoxelHit3d hit)
        {
            fixed (RuinVoxelHit3d* h = &hit)
            {
                Check(RuinNative.ruin_voxels_hit(Raw, from, way, h), "ruin_voxels_hit");
            }
            return hit.hit != 0;
        }

        /// <summary>It as it is now, as a model: for a scene, or for another thread to draw.</summary>
        public Model3D Model()
        {
            var model = new Model3D(RuinNative.ruin_voxels_model(Raw), "ruin_voxels_model");
            GC.KeepAlive(this);
            return model;
        }

        void Check(RuinStatus status, string call)
        {
            GC.KeepAlive(this);
            RuinException.Check(status, call);
        }

        void Check(RuinChange change, string call)
        {
            GC.KeepAlive(this);
            RuinException.Check(change, call);
        }

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_voxels_free((RuinVoxels*)handle);
            return true;
        }
    }

    /// <summary>An element of a page as a 3D view: a box with a camera of its own.</summary>
    public readonly unsafe struct View3D
    {
        readonly Document doc;

        internal Document Doc => doc;

        /// <summary>The element.</summary>
        public ulong Node { get; }

        /// <summary>Makes <paramref name="node"/> a 3D view seen through <paramref name="camera"/>.</summary>
        public View3D(Document doc, ulong node, RuinCamera camera)
        {
            this.doc = doc;
            Node = node;
            SetCamera(camera);
        }

        /// <summary>A camera at <paramref name="eye"/> looking at <paramref name="target"/>, y up.</summary>
        public static RuinCamera LookAt(RuinVec3 eye, RuinVec3 target, float fovDegrees = 45, float near = 0.1f) =>
            new RuinCamera { eye = eye, target = target, up = new RuinVec3(0, 1, 0), fov_deg = fovDegrees, near_plane = near };

        public void SetCamera(RuinCamera camera) =>
            Check(RuinNative.ruin_view3d_set_camera(doc.Raw, Node, camera), "ruin_view3d_set_camera");


        /// <summary>The camera it's seen through: the one set, or where <see cref="Fit"/> put it.</summary>
        public RuinCamera Camera
        {
            get
            {
                RuinCamera camera;
                Check(RuinNative.ruin_view3d_camera(doc.Raw, Node, &camera), "ruin_view3d_camera");
                return camera;
            }
        }

        /// <summary>
        /// Keeps something in view, whatever the view's size: the camera keeps the way it looks, and how far off it is goes by
        /// what's kept. Returns whether that's new.
        /// </summary>
        public bool Fit(RuinFit3d fit)
        {
            RuinChange change = RuinNative.ruin_view3d_fit(doc.Raw, Node, fit);
            GC.KeepAlive(doc);
            return RuinException.Check(change, "ruin_view3d_fit");
        }

        /// <summary>Keeps points in view, with the fit's margin, steadiness and zoom.</summary>
        public bool Fit(ReadOnlySpan<RuinVec3> points, RuinFit3d fit = default)
        {
            fixed (RuinVec3* p = points)
            {
                RuinChange change = RuinNative.ruin_view3d_fit_points(doc.Raw, Node, p, (nuint)points.Length, fit);
                GC.KeepAlive(doc);
                return RuinException.Check(change, "ruin_view3d_fit_points");
            }
        }

        /// <summary>
        /// Moves <paramref name="orbit"/> as the user drags, scrolls, pinches and types in the view, and looks from there. Call it each
        /// frame between the input and the update, or while <see cref="Gizmos3D.Busy"/>, <see cref="LeaveOrbit"/>.
        /// </summary>
        public RuinOrbited3d Orbit(ref RuinOrbit3d orbit, uint user = 1)
        {
            fixed (RuinOrbit3d* o = &orbit)
            {
                RuinOrbited3d did = RuinNative.ruin_document_orbit3d(doc.Raw, Node, user, o);
                Check(did.change, "ruin_document_orbit3d");
                return did;
            }
        }

        /// <summary>Leaves the user's input so far to something else in the view: a gizmo that's dragged.</summary>
        public void LeaveOrbit(uint user = 1) =>
            Check(RuinNative.ruin_document_leave_orbit3d(doc.Raw, Node, user), "ruin_document_leave_orbit3d");

        /// <summary>
        /// Where a point of the scene falls in the view, in target pixels from its top left corner. False behind the camera, or
        /// before the view is laid out.
        /// </summary>
        public bool Project(RuinVec3 at, out float x, out float y)
        {
            fixed (float* px = &x, py = &y)
            {
                (*px, *py) = (0, 0);
                bool seen = RuinNative.ruin_view3d_project(doc.Raw, Node, at, px, py);
                GC.KeepAlive(doc);
                return seen;
            }
        }

        /// <summary>
        /// Has an element of the page follow a point of the scene: a label, positioned absolutely in the view. The anchor is in shares
        /// of its box: 0.5, 1 is the middle of its bottom edge.
        /// </summary>
        public void Pin(ulong label, RuinVec3 at, float anchorX = 0.5f, float anchorY = 0.5f) =>
            Check(RuinNative.ruin_view3d_pin(doc.Raw, label, Node, at, anchorX, anchorY), "ruin_view3d_pin");

        /// <summary>Lets a pinned element go.</summary>
        public void Unpin(ulong label) => Check(RuinNative.ruin_view3d_unpin(doc.Raw, label), "ruin_view3d_unpin");

        /// <summary>Makes the element an ordinary one again.</summary>
        public void Remove() => Check(RuinNative.ruin_view3d_remove(doc.Raw, Node), "ruin_view3d_remove");

        /// <summary>Draws it with 1, 2, 4 or 8 samples a pixel, or 0 for the document's.</summary>
        public void SetSamples(uint samples) =>
            Check(RuinNative.ruin_view3d_set_samples(doc.Raw, Node, samples), "ruin_view3d_set_samples");

        /// <summary>
        /// Records what the view draws, in place of what it drew. Returns whether that changed anything: a frame the same as
        /// the last repaints nothing.
        /// </summary>
        public bool Draw(Action<Drawing3D> draw)
        {
            Check(RuinNative.ruin_view3d_begin(doc.Raw, Node), "ruin_view3d_begin");
            draw(new Drawing3D(doc));
            return RuinException.Check(RuinNative.ruin_view3d_end(doc.Raw), "ruin_view3d_end");
        }

        /// <summary>
        /// Records a model, its text in the view's font. It can be called while drawing, for one that's just come into sight.
        /// </summary>
        public Model3D Record(Action<Drawing3D> draw)
        {
            Check(RuinNative.ruin_model3d_begin(doc.Raw, Node), "ruin_model3d_begin");
            RuinModel3d* model = null;
            try
            {
                draw(new Drawing3D(doc));
            }
            catch
            {
                // What was being drawn goes on without it.
                RuinNative.ruin_model3d_free(RuinNative.ruin_model3d_end(doc.Raw));
                throw;
            }
            model = RuinNative.ruin_model3d_end(doc.Raw);
            GC.KeepAlive(doc);
            return new Model3D(model, "ruin_model3d_end");
        }

        /// <summary>What a user's pointer (1 to 8) does in the view, for <see cref="Gizmos3D.Draw"/>, once it's laid out.</summary>
        public RuinGizmoInput GizmoInput(uint user = 1)
        {
            RuinGizmoInput input;
            Check(RuinNative.ruin_document_gizmo_input(doc.Raw, Node, user, &input), "ruin_document_gizmo_input");
            return input;
        }

        /// <summary>The pick id of the shape under a point in target pixels, or 0.</summary>
        public ulong Pick(float x, float y)
        {
            ulong pick;
            Check(RuinNative.ruin_view3d_pick(doc.Raw, Node, x, y, &pick), "ruin_view3d_pick");
            return pick;
        }

        /// <summary>The ray under a point in target pixels: the camera's eye, and the way from it, a unit long.</summary>
        public void Ray(float x, float y, out RuinVec3 from, out RuinVec3 way)
        {
            fixed (RuinVec3* f = &from, w = &way)
            {
                Check(RuinNative.ruin_view3d_ray(doc.Raw, Node, x, y, f, w), "ruin_view3d_ray");
            }
        }

        void Check(RuinStatus status, string call)
        {
            GC.KeepAlive(doc);
            RuinException.Check(status, call);
        }

        void Check(RuinChange change, string call)
        {
            GC.KeepAlive(doc);
            RuinException.Check(change, call);
        }
    }

    /// <summary>What a view draws, or a model holds, as it's recorded: each shape in the style last set.</summary>
    public readonly unsafe partial struct Drawing3D
    {
        readonly Document doc;

        internal Drawing3D(Document doc) => this.doc = doc;

        /// <summary>
        /// The style of the shapes after it, whole: see <c>RuinStyle3d</c>. The shapes that aren't here are
        /// <c>RuinNative.ruin_view3d_*</c>'s, called in between.
        /// </summary>
        public void Style(RuinStyle3d style) => Check(RuinNative.ruin_view3d_style(doc.Raw, style), "ruin_view3d_style");

        /// <summary>Fills the shapes after it with a color (RGBA8, red in the low byte), without a stroke.</summary>
        public void Fill(uint color, ulong pick = 0) =>
            Style(new RuinStyle3d { fill_on = 1, fill = color, pick = pick });

        /// <summary>Draws the lines after it in a color, <paramref name="width"/> wide, without a fill.</summary>
        public void Stroke(uint color, RuinLength3d width, ulong pick = 0) =>
            Style(new RuinStyle3d { stroke_on = 1, stroke = color, width = width, cap = 1, join = 1, pick = pick });

        public void Segment(RuinVec3 a, RuinVec3 b) =>
            Check(RuinNative.ruin_view3d_segment(doc.Raw, a, b), "ruin_view3d_segment");

        public void Sphere(RuinVec3 center, RuinLength3d radius) =>
            Check(RuinNative.ruin_view3d_sphere(doc.Raw, center, radius), "ruin_view3d_sphere");

        public void Capsule(RuinVec3 a, RuinVec3 b, RuinLength3d radius) =>
            Check(RuinNative.ruin_view3d_capsule(doc.Raw, a, b, radius), "ruin_view3d_capsule");

        /// <summary>A block square to the axes, its top narrowed by <paramref name="taper"/>, from 0 to 1.</summary>
        public void Block(RuinVec3 center, RuinVec3 size, float taper = 0) =>
            Check(RuinNative.ruin_view3d_block(doc.Raw, center, size, default, default, taper), "ruin_view3d_block");

        /// <summary>A mesh, tinted by the fill: white leaves its colors as they are.</summary>
        public void Mesh(Mesh3D mesh)
        {
            var status = RuinNative.ruin_view3d_mesh(doc.Raw, mesh.Raw);
            GC.KeepAlive(mesh);
            Check(status, "ruin_view3d_mesh");
        }

        /// <summary>A model in its own colors. With a pick id in the style it's picked whole.</summary>
        public void Model(Model3D model, RuinTransform3d at, float opacity = 1)
        {
            var status = RuinNative.ruin_view3d_model(doc.Raw, model.Raw, at, opacity);
            GC.KeepAlive(model);
            Check(status, "ruin_view3d_model");
        }

        /// <summary>Voxels, as they are now.</summary>
        public void Voxels(Voxels voxels, RuinTransform3d at, float opacity = 1)
        {
            var status = RuinNative.ruin_view3d_voxels(doc.Raw, voxels.Raw, at, opacity);
            GC.KeepAlive(voxels);
            Check(status, "ruin_view3d_voxels");
        }

        void Check(RuinStatus status, string call)
        {
            GC.KeepAlive(doc);
            RuinException.Check(status, call);
        }

        void Check(RuinChange change, string call)
        {
            GC.KeepAlive(doc);
            RuinException.Check(change, call);
        }
    }
}
