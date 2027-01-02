using System;

namespace Ruin
{
    public partial struct RuinSplineFit3d
    {
        /// <summary>
        /// Through each point, as animation tools bend it (Kochanek-Bartels), each from -1 to 1: a <paramref name="tension"/> of 1 is
        /// straight lines, a <paramref name="continuity"/> other than 0 makes corners, and a <paramref name="bias"/> above 0 swings
        /// past a point before it turns.
        /// </summary>
        public static RuinSplineFit3d Tcb(float tension, float continuity, float bias) => new RuinSplineFit3d
        {
            kind = RuinNative.RUIN_SPLINE_FIT_TCB,
            tension = tension,
            continuity = continuity,
            bias = bias,
        };

        /// <summary>Through each point: the usual Catmull-Rom curve.</summary>
        public static RuinSplineFit3d Through => default;

        /// <summary>Through each point, without overshooting or looping where some are close together.</summary>
        public static RuinSplineFit3d Centripetal => new RuinSplineFit3d { kind = RuinNative.RUIN_SPLINE_FIT_CENTRIPETAL };

        /// <summary>
        /// Past the points rather than through them, but for an open curve's ends, and the smoothest: a camera on it doesn't jerk.
        /// </summary>
        public static RuinSplineFit3d BSpline => new RuinSplineFit3d { kind = RuinNative.RUIN_SPLINE_FIT_B_SPLINE };
    }

    /// <summary>The kinds of curve that become a spline's knots, for <see cref="Drawing3D.Spline"/> and handles alike.</summary>
    public static unsafe partial class Curve
    {
        /// <summary>
        /// The curve that <paramref name="fit"/> makes of <paramref name="points"/>, one knot for each: a camera's path through places
        /// somebody clicked. Give the same <paramref name="closed"/> to what draws it.
        /// </summary>
        public static RuinKnot3d[] Fit(ReadOnlySpan<RuinVec3> points, RuinSplineFit3d fit = default, bool closed = false)
        {
            var knots = new RuinKnot3d[points.Length];
            fixed (RuinVec3* p = points)
            fixed (RuinKnot3d* k = knots)
            {
                Wrote(RuinNative.ruin_spline3d_fit(p, (nuint)points.Length, Ends(closed), fit, k, (nuint)knots.Length), knots, "ruin_spline3d_fit");
            }
            return knots;
        }

        /// <summary>
        /// The curve through <paramref name="points"/> that goes past each at its place in <paramref name="speeds"/>, in scene units a
        /// span: a Hermite curve, as Unity's and animation tools' are.
        /// </summary>
        public static RuinKnot3d[] Hermite(ReadOnlySpan<RuinVec3> points, ReadOnlySpan<RuinVec3> speeds)
        {
            if (points.Length != speeds.Length)
            {
                throw new ArgumentException("A Hermite curve has a speed for each point.", nameof(speeds));
            }
            var knots = new RuinKnot3d[points.Length];
            fixed (RuinVec3* p = points, s = speeds)
            fixed (RuinKnot3d* k = knots)
            {
                Wrote(RuinNative.ruin_spline3d_hermite(p, s, (nuint)points.Length, k, (nuint)knots.Length), knots, "ruin_spline3d_hermite");
            }
            return knots;
        }

        /// <summary>
        /// Quadratic Bezier curves end to end: a point on the curve, the one that pulls it, the next on the curve and so on.
        /// </summary>
        public static RuinKnot3d[] Quadratic(ReadOnlySpan<RuinVec3> points)
        {
            var knots = new RuinKnot3d[(points.Length + 1) / 2];
            fixed (RuinVec3* p = points)
            fixed (RuinKnot3d* k = knots)
            {
                Wrote(RuinNative.ruin_spline3d_quadratic(p, (nuint)points.Length, k, (nuint)knots.Length), knots, "ruin_spline3d_quadratic");
            }
            return knots;
        }

        /// <summary>
        /// The way of something thrown from <paramref name="from"/> at <paramref name="speed"/>, with <paramref name="gravity"/> pulling
        /// it and no air. Place <c>t</c> of it (<see cref="At"/>) is where it is after <c>t * seconds</c>.
        /// </summary>
        public static RuinKnot3d[] Thrown(RuinVec3 from, RuinVec3 speed, RuinVec3 gravity, float seconds)
        {
            var knots = new RuinKnot3d[2];
            fixed (RuinKnot3d* k = knots)
            {
                Wrote(RuinNative.ruin_spline3d_thrown(from, speed, gravity, seconds, k, 2), knots, "ruin_spline3d_thrown");
            }
            return knots;
        }

        /// <summary>
        /// A curve <paramref name="radius"/> from the line between <paramref name="from"/> and <paramref name="to"/> that winds round it
        /// <paramref name="turns"/> times, counterclockwise looking down it from <paramref name="to"/>, or the other way for less than
        /// 0: a spring, a spiral stair. It starts on the side that <paramref name="across"/> is.
        /// </summary>
        public static RuinKnot3d[] Helix(RuinVec3 from, RuinVec3 to, float radius, float turns, RuinVec3 across = default)
        {
            nuint count = RuinNative.ruin_spline3d_helix(from, to, across, radius, turns, null, 0);
            var knots = new RuinKnot3d[(int)count];
            fixed (RuinKnot3d* k = knots)
            {
                Wrote(RuinNative.ruin_spline3d_helix(from, to, across, radius, turns, k, count), knots, "ruin_spline3d_helix");
            }
            return knots;
        }

        private static void Wrote(nuint count, RuinKnot3d[] knots, string call)
        {
            if (count != (nuint)knots.Length)
            {
                throw RuinException.Last(call);
            }
        }
    }
}
