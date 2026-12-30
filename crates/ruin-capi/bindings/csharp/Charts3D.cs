// Charts3D.cs: pictures of many points, of amounts and of land, in a 3D view: where most shots land, a flow's way, a box with
// rulers, a relief map, how much there is on each square of a level.

using System;
using System.Runtime.ExceptionServices;
using System.Runtime.InteropServices;

namespace Ruin
{
    public sealed unsafe partial class Mesh3D
    {
        Mesh3D(RuinMesh3d* mesh, string call) : base(IntPtr.Zero, true)
        {
            SetHandle((IntPtr)mesh);
            if (IsInvalid)
            {
                throw RuinException.Last(call);
            }
        }

        /// <summary>
        /// The surface in a box where <paramref name="amount"/> is <paramref name="level"/>: a cloud's edge, a magnet's field. It's asked at each
        /// corner of so many cells (1 to 256 each way), and what's thinner than one is lost.
        /// </summary>
        public static Mesh3D Shell(
            RuinVec3 min, RuinVec3 max, uint cellsX, uint cellsY, uint cellsZ, float level, Func<RuinVec3, float> amount)
        {
            var asked = new Amounts(amount);
            var data = GCHandle.Alloc(asked);
            try
            {
                RuinMesh3d* mesh = RuinNative.ruin_mesh3d_shell(
                    min, max, cellsX, cellsY, cellsZ, level, Amounts.Pointer, (void*)GCHandle.ToIntPtr(data));
                return Made(mesh, asked.Failed, "ruin_mesh3d_shell");
            }
            finally
            {
                data.Free();
            }
        }

        /// <summary>
        /// A tube through <paramref name="points"/>, with closed ends: a pipe, a cable, a path. Each point has a radius and a color of its
        /// own, or, past the end of either list, its last. With no colors it's in the fill it's drawn with.
        /// </summary>
        public static Mesh3D Tube(
            ReadOnlySpan<RuinVec3> points, ReadOnlySpan<float> radii, ReadOnlySpan<uint> colors = default)
        {
            fixed (RuinVec3* p = points)
            fixed (float* r = radii)
            fixed (uint* c = colors)
            {
                return new Mesh3D(
                    RuinNative.ruin_mesh3d_tube(
                        p, (nuint)points.Length, r, (nuint)radii.Length, c, (nuint)colors.Length),
                    "ruin_mesh3d_tube");
            }
        }

        /// <summary>A tube as thick all the way, in one color or, with none, in the fill it's drawn with.</summary>
        public static Mesh3D Tube(ReadOnlySpan<RuinVec3> points, float radius, uint? color = null)
        {
            uint one = color.GetValueOrDefault();
            return Tube(points, new ReadOnlySpan<float>(&radius, 1), new ReadOnlySpan<uint>(&one, color.HasValue ? 1 : 0));
        }

        /// <summary>
        /// The way that something goes when <paramref name="flow"/> carries it from <paramref name="from"/>, until it leaves the box or is still:
        /// a tube in the colors of its speed, thicker where it slows and thinner where it's faster.
        /// </summary>
        public static Mesh3D Stream(
            RuinVec3 from, RuinVec3 min, RuinVec3 max, float radius, ColorScale speed, Func<RuinVec3, RuinVec3> flow)
        {
            var asked = new Flows(flow);
            var data = GCHandle.Alloc(asked);
            try
            {
                fixed (uint* own = speed.Colors)
                {
                    RuinColorScale s = speed.Raw(own);
                    RuinMesh3d* mesh = RuinNative.ruin_stream3d_mesh(
                        from, min, max, radius, &s, Flows.Pointer, (void*)GCHandle.ToIntPtr(data));
                    return Made(mesh, asked.Failed, "ruin_stream3d_mesh");
                }
            }
            finally
            {
                data.Free();
            }
        }

        /// <summary>A mesh made by asking the app, unless the app threw.</summary>
        static Mesh3D Made(RuinMesh3d* mesh, ExceptionDispatchInfo failed, string call)
        {
            if (failed != null)
            {
                RuinNative.ruin_mesh3d_free(mesh);
                failed.Throw();
            }
            return new Mesh3D(mesh, call);
        }
    }

    /// <summary>An app's function of a place that says which way it goes there, for Ruin to ask.</summary>
    sealed unsafe class Flows
    {
        static readonly RuinFlowAt3d Callback = Answer;
        internal static readonly IntPtr Pointer = Marshal.GetFunctionPointerForDelegate(Callback);
        readonly Func<RuinVec3, RuinVec3> flow;

        internal Flows(Func<RuinVec3, RuinVec3> flow) => this.flow = flow ?? throw new ArgumentNullException(nameof(flow));

        /// <summary>What it threw, which can't go through Ruin.</summary>
        internal ExceptionDispatchInfo Failed { get; private set; }

        [MonoPInvokeCallback(typeof(RuinFlowAt3d))]
        static RuinVec3 Answer(RuinVec3 at, void* data)
        {
            var asked = (Flows)GCHandle.FromIntPtr((IntPtr)data).Target;
            if (asked.Failed == null)
            {
                try
                {
                    return asked.flow(at);
                }
                catch (Exception e)
                {
                    asked.Failed = ExceptionDispatchInfo.Capture(e);
                }
            }
            // Still, so that nothing more is asked.
            return default;
        }
    }

    public sealed unsafe partial class Model3D
    {
        /// <summary>
        /// Where most of <paramref name="points"/> are: a shell for each of <paramref name="shares"/>, from 0 to 1, that holds so many of them, the
        /// innermost nearly solid. Where shots land, players die, loot drops.
        /// </summary>
        /// <param name="points">The places.</param>
        /// <param name="shares">How much of them each shell holds: 0.5, 0.8 and 0.95, say.</param>
        /// <param name="scale">Colors for how many there are in a cubic unit, or null to go from the outermost to the innermost.</param>
        /// <param name="reach">How far each point reaches: less follows them closer, and 0 goes by how many there are and how far apart.</param>
        public static Model3D Shells(
            ReadOnlySpan<RuinVec3> points, ReadOnlySpan<float> shares, ColorScale scale = null, float reach = 0)
        {
            fixed (RuinVec3* p = points)
            fixed (float* s = shares)
            fixed (uint* own = scale?.Colors)
            {
                RuinColorScale colors = scale?.Raw(own) ?? default;
                RuinModel3d* model = RuinNative.ruin_shells3d_model(
                    p, (nuint)points.Length, s, (nuint)shares.Length, reach, scale == null ? null : &colors);
                return new Model3D(model, "ruin_shells3d_model");
            }
        }

        /// <summary>
        /// Land as a relief map: in the sun with the shadows its hills throw, dim in its hollows, with height lines and water. It takes tens of
        /// milliseconds for a few hundred heights each way, so make it when the land changes, on another thread if you like.
        /// </summary>
        public static Model3D Terrain(Terrain3D land)
        {
            fixed (float* h = land.Heights)
            fixed (uint* c = land.Colors)
            {
                RuinTerrain3d raw = land.Raw(h, c);
                return new Model3D(RuinNative.ruin_terrain3d_model(&raw), "ruin_terrain3d_model");
            }
        }
    }

    /// <summary>Land from a height map, to make a <see cref="Model3D.Terrain"/> of.</summary>
    public sealed unsafe class Terrain3D
    {
        /// <param name="heights">Heights row by row along x, <paramref name="pointsX"/> in each row (2 to 2048 each way).</param>
        /// <param name="pointsX">How many there are along x.</param>
        /// <param name="minX">Where it starts and ends on the ground.</param>
        /// <param name="minZ">Where it starts on z.</param>
        /// <param name="maxX">Where it ends on x.</param>
        /// <param name="maxZ">Where it ends on z.</param>
        public Terrain3D(float[] heights, int pointsX, float minX, float minZ, float maxX, float maxZ)
        {
            Heights = heights ?? throw new ArgumentNullException(nameof(heights));
            if (pointsX < 2 || heights.Length % pointsX != 0)
            {
                throw new ArgumentException($"{heights.Length} heights aren't rows of {pointsX}", nameof(pointsX));
            }
            PointsX = pointsX;
            (MinX, MinZ, MaxX, MaxZ) = (minX, minZ, maxX, maxZ);
        }

        public float[] Heights { get; }

        public int PointsX { get; }

        public int PointsZ => Heights.Length / PointsX;

        public float MinX { get; }

        public float MinZ { get; }

        public float MaxX { get; }

        public float MaxZ { get; }

        /// <summary>The way to the sun: low for long shadows. All zeros is a low one.</summary>
        public RuinVec3 Sun { get; set; }

        /// <summary>How high the water in it stands, or null for dry land.</summary>
        public float? Water { get; set; }

        /// <summary>How far apart in height its lines are, each fourth of them stronger; 0 for none, or null for a round step.</summary>
        public float? Lines { get; set; }

        /// <summary>How high its sand goes and where its snow starts, with grass between them, or null to go by its heights.</summary>
        public (float Sand, float Snow)? Cover { get; set; }

        /// <summary>One color for all of it, or one for each height (RGBA8, red in the low byte), or null for land's own.</summary>
        public uint[] Colors { get; set; }

        internal RuinTerrain3d Raw(float* heights, uint* colors) => new RuinTerrain3d
        {
            min_x = MinX, min_z = MinZ, max_x = MaxX, max_z = MaxZ,
            heights = heights, points_x = (uint)PointsX, points_z = (uint)PointsZ,
            sun = Sun, water = Water ?? 0, wet = Water.HasValue ? (byte)1 : (byte)0,
            lines = Lines is float l ? (l > 0 ? l : -1) : 0,
            sand = Cover?.Sand ?? 0, snow = Cover?.Snow ?? 0,
            colors = colors, color_count = (nuint)(Colors?.Length ?? 0),
        };
    }

    public unsafe partial struct RuinSpread3d
    {
        /// <summary>How far <paramref name="points"/> spread from their middle, and which way. False for fewer than two.</summary>
        public static bool Of(ReadOnlySpan<RuinVec3> points, out RuinSpread3d spread)
        {
            spread = default;
            fixed (RuinVec3* p = points)
            fixed (RuinSpread3d* s = &spread)
            {
                return RuinNative.ruin_spread3d_of(p, (nuint)points.Length, s);
            }
        }

        /// <summary>Whether a point is in the ball that holds <paramref name="share"/> of the cloud, from 0 to 1.</summary>
        public bool Holds(RuinVec3 point, float share) => RuinNative.ruin_spread3d_holds(this, point, share);
    }

    /// <summary>
    /// A box to measure by: what's in it stands where three amounts say (<see cref="At"/>). <see cref="Drawing3D.Rulers"/> draws it.
    /// </summary>
    public sealed unsafe class Rulers3D
    {
        /// <param name="least">The amounts at <paramref name="min"/>, along x, y and z.</param>
        /// <param name="most">The amounts at <paramref name="max"/>.</param>
        /// <param name="min">Its least corner in the scene.</param>
        /// <param name="max">Its greatest.</param>
        public Rulers3D(RuinVec3 least, RuinVec3 most, RuinVec3 min, RuinVec3 max)
        {
            (Least, Most, Min, Max) = (least, most, min, max);
        }

        /// <summary>One with round amounts at its ends for <paramref name="points"/>, each of them three amounts.</summary>
        public static Rulers3D Over(ReadOnlySpan<RuinVec3> points, RuinVec3 min, RuinVec3 max)
        {
            fixed (RuinVec3* p = points)
            {
                RuinRulers3d r = new() { min = min, max = max };
                RuinException.Check(RuinNative.ruin_rulers3d_fit(p, (nuint)points.Length, &r), "ruin_rulers3d_fit");
                return new Rulers3D(r.least, r.most, min, max);
            }
        }

        public RuinVec3 Least { get; }

        public RuinVec3 Most { get; }

        public RuinVec3 Min { get; }

        public RuinVec3 Max { get; }

        /// <summary>What the amounts along x are, or null.</summary>
        public string NameX { get; set; }

        /// <summary>What the amounts along y are, or null.</summary>
        public string NameY { get; set; }

        /// <summary>What the amounts along z are, or null.</summary>
        public string NameZ { get; set; }

        /// <summary>About how many numbers there are along each.</summary>
        public int Ticks { get; set; } = 5;

        /// <summary>Where three amounts are in the scene.</summary>
        public RuinVec3 At(RuinVec3 amounts)
        {
            RuinRulers3d raw = Raw();
            return RuinNative.ruin_rulers3d_at(&raw, amounts);
        }

        /// <summary>It for Ruin's functions, without its names.</summary>
        internal RuinRulers3d Raw() => new RuinRulers3d
        {
            min = Min, max = Max, least = Least, most = Most, ticks = (uint)Math.Max(Ticks, 1),
        };
    }

    /// <summary>
    /// How much there is on each square of the ground: where players go, where frames are slow. <see cref="Drawing3D.Towers"/> draws a tower on
    /// each, and the most reaches the top of its box.
    /// </summary>
    public sealed unsafe class Towers3D
    {
        /// <param name="amounts">Row by row along x, <paramref name="squaresX"/> in each row (up to 512 each way).</param>
        /// <param name="squaresX">How many there are along x.</param>
        /// <param name="min">The least corner of the box they stand in.</param>
        /// <param name="max">Its greatest.</param>
        public Towers3D(float[] amounts, int squaresX, RuinVec3 min, RuinVec3 max)
        {
            Amounts = amounts ?? throw new ArgumentNullException(nameof(amounts));
            if (squaresX < 1 || amounts.Length % squaresX != 0)
            {
                throw new ArgumentException($"{amounts.Length} amounts aren't rows of {squaresX}", nameof(squaresX));
            }
            (SquaresX, Min, Max) = (squaresX, min, max);
        }

        /// <summary>How many of <paramref name="points"/> are over each square, whatever their height.</summary>
        public static Towers3D Count(ReadOnlySpan<RuinVec3> points, RuinVec3 min, RuinVec3 max, int squaresX, int squaresZ)
        {
            var amounts = new float[checked(squaresX * squaresZ)];
            fixed (RuinVec3* p = points)
            fixed (float* a = amounts)
            {
                RuinException.Check(
                    RuinNative.ruin_towers3d_count(
                        p, (nuint)points.Length, min, max, (uint)squaresX, (uint)squaresZ, a),
                    "ruin_towers3d_count");
            }
            return new Towers3D(amounts, squaresX, min, max);
        }

        public float[] Amounts { get; }

        public int SquaresX { get; }

        public int SquaresZ => Amounts.Length / SquaresX;

        public RuinVec3 Min { get; }

        public RuinVec3 Max { get; }

        /// <summary>The middle of the top of the tower on a square: where its label goes.</summary>
        public RuinVec3 Top(int x, int z)
        {
            fixed (float* a = Amounts)
            {
                RuinTowers3d raw = Raw(a);
                return RuinNative.ruin_towers3d_top(&raw, (uint)x, (uint)z);
            }
        }

        /// <summary>The square whose tower a ray meets first: the one under the pointer. False when it meets none.</summary>
        public bool Hit(RuinVec3 from, RuinVec3 way, out int x, out int z)
        {
            uint atX = 0, atZ = 0;
            bool met;
            fixed (float* a = Amounts)
            {
                RuinTowers3d raw = Raw(a);
                met = RuinNative.ruin_towers3d_hit(&raw, from, way, &atX, &atZ);
            }
            (x, z) = ((int)atX, (int)atZ);
            return met;
        }

        internal RuinTowers3d Raw(float* amounts) => new RuinTowers3d
        {
            min = Min, max = Max, amounts = amounts, squares_x = (uint)SquaresX, squares_z = (uint)SquaresZ,
        };
    }

    public readonly unsafe partial struct Drawing3D
    {
        /// <summary>
        /// The ball that holds <paramref name="share"/> of a cloud, 0.95 for 95 in 100: how a gun's shots scatter, how sure a tracker is.
        /// </summary>
        public void Spread(RuinSpread3d spread, float share) =>
            Check(RuinNative.ruin_view3d_spread(doc.Raw, spread, share), "ruin_view3d_spread");

        /// <summary>
        /// A box's three far walls as the view's camera sees them, with a line across them at each number, and its numbers and names along its near
        /// edges. The lines are in the stroke, and the letters in the fill.
        /// </summary>
        public void Rulers(Rulers3D rulers)
        {
            byte[] x = Utf8.Bytes(rulers.NameX ?? ""), y = Utf8.Bytes(rulers.NameY ?? ""), z = Utf8.Bytes(rulers.NameZ ?? "");
            fixed (byte* nameX = x, nameY = y, nameZ = z)
            {
                RuinRulers3d raw = rulers.Raw();
                raw.x_name = Utf8.View(nameX, x);
                raw.y_name = Utf8.View(nameY, y);
                raw.z_name = Utf8.View(nameZ, z);
                Check(RuinNative.ruin_view3d_rulers(doc.Raw, &raw), "ruin_view3d_rulers");
            }
        }

        /// <summary>
        /// Where <paramref name="points"/>, each three amounts, are along two rulers at a time: a dot for each on the three far walls, in the fill.
        /// </summary>
        public void Shadows(Rulers3D rulers, ReadOnlySpan<RuinVec3> points, float radius)
        {
            fixed (RuinVec3* p = points)
            {
                RuinRulers3d raw = rulers.Raw();
                Check(
                    RuinNative.ruin_view3d_shadows(doc.Raw, &raw, p, (nuint)points.Length, radius), "ruin_view3d_shadows");
            }
        }

        /// <summary>A tower on each square, as high as how much there is on it, in the colors of <paramref name="scale"/> or its own.</summary>
        public void Towers(Towers3D towers, ColorScale scale = null)
        {
            fixed (float* a = towers.Amounts)
            fixed (uint* own = scale?.Colors)
            {
                RuinTowers3d raw = towers.Raw(a);
                RuinColorScale colors = scale?.Raw(own) ?? default;
                Check(
                    RuinNative.ruin_view3d_towers(doc.Raw, &raw, scale == null ? null : &colors), "ruin_view3d_towers");
            }
        }
    }
}
