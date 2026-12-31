// Gizmos3D.cs: handles a pointer drags in a 3D view (`ruin_gizmos_*`), for a level editor. Points and transforms are Ruin's:
// right-handed, y up. `Axes` turns Unity's into them, and back.

using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace Ruin
{
    public partial struct RuinEdit
    {
        /// <summary>Whether this frame changed the value.</summary>
        public bool Changed => change == RuinChange.Changed;

        /// <summary>Whether a drag ended this frame: the time to keep an undo step.</summary>
        public bool Ended => phase == RuinNative.RUIN_EDIT_ENDED;

        /// <summary>Whether it's pressed or dragged.</summary>
        public bool Dragging => phase == RuinNative.RUIN_EDIT_BEGAN || phase == RuinNative.RUIN_EDIT_DRAGGING;
    }

    /// <summary>
    /// The gizmos of one view, kept from frame to frame: which handle the pointer is over, and the drag under way. The app
    /// keeps its own values. Each frame, inside <see cref="Draw"/>, a call for each handle draws it, and changes its value while
    /// it's dragged. Every handle has an id, the same from frame to frame. Use it from the document's thread.
    /// </summary>
    public sealed unsafe class Gizmos3D : SafeHandle
    {
        // What Prism hands over, kept so that a frame allocates nothing.
        RuinVec3[] outline = Array.Empty<RuinVec3>();

        public Gizmos3D() : base(IntPtr.Zero, true)
        {
            SetHandle((IntPtr)RuinNative.ruin_gizmos_new());
            if (IsInvalid)
            {
                throw RuinException.Last("ruin_gizmos_new");
            }
        }

        public override bool IsInvalid => handle == IntPtr.Zero;

        /// <summary>The gizmos for <c>RuinNative</c>'s functions: keep this object alive until the call returns.</summary>
        public RuinGizmos* Raw => (RuinGizmos*)Handles.Live(this);

        /// <summary>Whether a handle is dragged: the camera and the scene's own clicks leave the pointer to it.</summary>
        public bool Busy
        {
            get
            {
                bool busy = RuinNative.ruin_gizmos_busy(Raw);
                GC.KeepAlive(this);
                return busy;
            }
        }

        /// <summary>The gizmo the pointer is over or drags, or null.</summary>
        public ulong? Hovered
        {
            get
            {
                ulong id;
                bool over = RuinNative.ruin_gizmos_hovered(Raw, &id);
                GC.KeepAlive(this);
                return over ? id : (ulong?)null;
            }
        }

        /// <summary>What the last drag of <see cref="Transforms"/> found, for an undo step once it ends.</summary>
        public RuinTransform3d[] Before()
        {
            nuint count;
            RuinTransform3d* before = RuinNative.ruin_gizmos_before(Raw, &count);
            var copy = new ReadOnlySpan<RuinTransform3d>(before, checked((int)count)).ToArray();
            GC.KeepAlive(this);
            return copy;
        }

        /// <summary>Calls off the drag under way, for Escape: next frame its value is put back. Returns whether there was one.</summary>
        public bool Cancel()
        {
            bool dragged = RuinNative.ruin_gizmos_cancel(Raw);
            GC.KeepAlive(this);
            return dragged;
        }

        /// <summary>
        /// Records what <paramref name="view"/> draws, as <see cref="View3D.Draw"/> does, with these gizmos among it. The input
        /// is <see cref="View3D.GizmoInput"/>'s, or one the app fills in. Returns whether that changed what's drawn.
        /// </summary>
        public bool Draw(View3D view, RuinGizmoInput input, Action<Drawing3D> draw)
        {
            Document doc = view.Doc;
            RuinException.Check(RuinNative.ruin_gizmos_begin(Raw, doc.Raw, view.Node, &input), "ruin_gizmos_begin");
            draw(new Drawing3D(doc));
            RuinChange change = RuinNative.ruin_gizmos_end(Raw);
            GC.KeepAlive(doc);
            GC.KeepAlive(this);
            return RuinException.Check(change, "ruin_gizmos_end");
        }

        /// <summary>Moves, turns or scales a transform. <c>default</c> is a move gizmo as Ruin draws it.</summary>
        public RuinEdit Transform(ulong id, ref RuinTransform3d value, RuinTransformGizmo gizmo = default)
        {
            fixed (RuinTransform3d* v = &value)
            {
                return Check(RuinNative.ruin_gizmos_transforms(Raw, id, v, 1, &gizmo), "ruin_gizmos_transforms");
            }
        }

        /// <summary>Moves, turns or scales several transforms at once. <see cref="Before"/> has what they were.</summary>
        public RuinEdit Transforms(ulong id, Span<RuinTransform3d> values, RuinTransformGizmo gizmo = default)
        {
            fixed (RuinTransform3d* v = values)
            {
                var count = (nuint)values.Length;
                return Check(RuinNative.ruin_gizmos_transforms(Raw, id, v, count, &gizmo), "ruin_gizmos_transforms");
            }
        }

        /// <summary>A handle that moves a point along a line. <paramref name="before"/> is where its drag began.</summary>
        public RuinEdit Axis(
            ulong id, ref RuinVec3 value, RuinVec3 along, out RuinVec3 before, RuinHandleStyle style = default)
        {
            fixed (RuinVec3* v = &value, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_axis(Raw, id, v, along, &style, b), "ruin_gizmos_axis");
            }
        }

        /// <summary>A handle that moves a point on the plane with a normal.</summary>
        public RuinEdit Plane(
            ulong id, ref RuinVec3 value, RuinVec3 normal, out RuinVec3 before, RuinHandleStyle style = default)
        {
            fixed (RuinVec3* v = &value, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_plane(Raw, id, v, normal, &style, b), "ruin_gizmos_plane");
            }
        }

        /// <summary>A handle that moves a point across the screen.</summary>
        public RuinEdit Point(ulong id, ref RuinVec3 value, out RuinVec3 before, RuinHandleStyle style = default)
        {
            fixed (RuinVec3* v = &value, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_point(Raw, id, v, &style, b), "ruin_gizmos_point");
            }
        }

        /// <summary>A ring with a knob that turns an angle, in degrees.</summary>
        public RuinEdit Ring(
            ulong id, RuinVec3 center, RuinVec3 axis, float radius, ref float degrees, out float before,
            RuinHandleStyle style = default)
        {
            fixed (float* v = &degrees, b = &before)
            {
                return Check(
                    RuinNative.ruin_gizmos_ring(Raw, id, center, axis, radius, v, &style, b), "ruin_gizmos_ring");
            }
        }

        /// <summary>A ball with handles that change its radius.</summary>
        public RuinEdit Radius(
            ulong id, RuinVec3 center, ref float radius, out float before, RuinHandleStyle style = default)
        {
            fixed (float* v = &radius, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_radius(Raw, id, center, v, &style, b), "ruin_gizmos_radius");
            }
        }

        /// <summary>
        /// A box from <paramref name="min"/> to <paramref name="max"/>, put where <paramref name="place"/> says, with a handle on
        /// each side. <paramref name="before"/> is its two corners when the drag began.
        /// </summary>
        public RuinEdit Bounds(
            ulong id, RuinTransform3d place, ref RuinVec3 min, ref RuinVec3 max,
            out (RuinVec3 min, RuinVec3 max) before, RuinHandleStyle style = default)
        {
            RuinVec3* v = stackalloc RuinVec3[4];
            v[0] = min;
            v[1] = max;
            RuinEdit edit = Check(
                RuinNative.ruin_gizmos_bounds(Raw, id, place, v, &style, v + 2), "ruin_gizmos_bounds");
            min = v[0];
            max = v[1];
            before = (v[2], v[3]);
            return edit;
        }

        /// <summary>
        /// A box as <see cref="Bounds"/> has it, with the handles <paramref name="handles"/> says: a
        /// <c>RUIN_BOX_HANDLES_</c> value, for its sides, its corners or both.
        /// </summary>
        public RuinEdit BoundsBy(
            ulong id, RuinTransform3d place, ref RuinVec3 min, ref RuinVec3 max, uint handles,
            out (RuinVec3 min, RuinVec3 max) before, RuinHandleStyle style = default)
        {
            RuinVec3* v = stackalloc RuinVec3[4];
            v[0] = min;
            v[1] = max;
            RuinEdit edit = Check(
                RuinNative.ruin_gizmos_bounds_by(Raw, id, place, v, handles, &style, v + 2), "ruin_gizmos_bounds_by");
            min = v[0];
            max = v[1];
            before = (v[2], v[3]);
            return edit;
        }

        /// <summary>A cylinder, with a handle at each end and four round it. It goes by <c>radius_a</c>.</summary>
        public RuinEdit Cylinder(
            ulong id, ref RuinRod3d cylinder, out RuinRod3d before, RuinHandleStyle style = default)
        {
            fixed (RuinRod3d* v = &cylinder, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_cylinder(Raw, id, v, &style, b), "ruin_gizmos_cylinder");
            }
        }

        /// <summary>A capsule, with a handle on each round end and four round it. It goes by <c>radius_a</c>.</summary>
        public RuinEdit Capsule(
            ulong id, ref RuinRod3d capsule, out RuinRod3d before, RuinHandleStyle style = default)
        {
            fixed (RuinRod3d* v = &capsule, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_capsule(Raw, id, v, &style, b), "ruin_gizmos_capsule");
            }
        }

        /// <summary>A cone, whole or cut off, with a handle at each end and four round each end that isn't a tip.</summary>
        public RuinEdit CutCone(
            ulong id, ref RuinRod3d cutCone, out RuinRod3d before, RuinHandleStyle style = default)
        {
            fixed (RuinRod3d* v = &cutCone, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_cut_cone(Raw, id, v, &style, b), "ruin_gizmos_cut_cone");
            }
        }

        /// <summary>
        /// A perimeter volume: the outline <paramref name="points"/> on its floor, <paramref name="height"/> high along
        /// <paramref name="up"/>. Its corners, walls, top and bottom are dragged; a drag from an edge adds a corner to the list, and
        /// a corner dragged onto the one beside it leaves it. <paramref name="gizmo"/> turns each of those off. When a drag
        /// ends, <see cref="PrismBefore"/> has what it was.
        /// </summary>
        public RuinEdit Prism(
            ulong id, RuinTransform3d place, List<RuinVec3> points, RuinVec3 up, ref float height,
            RuinPrismGizmo gizmo = default)
        {
            // Room for the corner that a drag adds.
            if (outline.Length < points.Count + 1)
            {
                outline = new RuinVec3[points.Count + 16];
            }
            points.CopyTo(outline);
            nuint count = (nuint)points.Count;
            RuinEdit edit;
            fixed (RuinVec3* p = outline)
            fixed (float* h = &height)
            {
                edit = Check(
                    RuinNative.ruin_gizmos_prism(Raw, id, place, p, &count, (nuint)outline.Length, up, h, &gizmo),
                    "ruin_gizmos_prism");
            }
            if (edit.Changed)
            {
                points.Clear();
                for (int i = 0; i < (int)count; i++)
                {
                    points.Add(outline[i]);
                }
            }
            return edit;
        }

        /// <summary>The outline and the height that the last drag of <see cref="Prism"/> found, for an undo step once it ends.</summary>
        public RuinVec3[] PrismBefore(out float height)
        {
            nuint count;
            float h;
            RuinVec3* before = RuinNative.ruin_gizmos_prism_before(Raw, &count, &h);
            var copy = new ReadOnlySpan<RuinVec3>(before, checked((int)count)).ToArray();
            GC.KeepAlive(this);
            height = h;
            return copy;
        }

        /// <summary>The corner of perimeter volume <paramref name="id"/> that was pressed last, for a Delete key, or null.</summary>
        public int? PickedCorner(ulong id)
        {
            nuint corner;
            bool any = RuinNative.ruin_gizmos_picked_corner(Raw, id, &corner);
            GC.KeepAlive(this);
            return any ? checked((int)corner) : (int?)null;
        }

        /// <summary>Picks a corner of perimeter volume <paramref name="id"/>, or with null none of its corners.</summary>
        public void PickCorner(ulong id, int? corner)
        {
            nuint k = corner.HasValue ? checked((nuint)corner.Value) : RuinNative.RUIN_NO_CORNER;
            RuinStatus status = RuinNative.ruin_gizmos_pick_corner(Raw, id, k);
            GC.KeepAlive(this);
            RuinException.Check(status, "ruin_gizmos_pick_corner");
        }

        /// <summary>Whether an outline crosses itself, seen along <paramref name="up"/>, so that it has no inside to speak of.</summary>
        public static bool OutlineCrosses(ReadOnlySpan<RuinVec3> points, RuinVec3 up)
        {
            fixed (RuinVec3* p = points)
            {
                return RuinNative.ruin_outline_crosses(p, (nuint)points.Length, up);
            }
        }

        /// <summary>
        /// A rectangle dragged where no handle is, to pick with: once it ends, ask <see cref="Holds"/> and <see cref="Touches"/>.
        /// </summary>
        public RuinEdit Marquee(ulong id, out RuinMarquee marquee, uint color = 0)
        {
            fixed (RuinMarquee* m = &marquee)
            {
                return Check(RuinNative.ruin_gizmos_marquee(Raw, id, color, m), "ruin_gizmos_marquee");
            }
        }

        /// <summary>Whether a point is in this frame's marquee.</summary>
        public bool Holds(RuinVec3 point)
        {
            bool holds = RuinNative.ruin_gizmos_marquee_holds(Raw, point);
            GC.KeepAlive(this);
            return holds;
        }

        /// <summary>Whether any of a box, put where <paramref name="place"/> says, is in this frame's marquee.</summary>
        public bool Touches(RuinVec3 min, RuinVec3 max, RuinTransform3d place)
        {
            bool touches = RuinNative.ruin_gizmos_marquee_touches(Raw, min, max, place);
            GC.KeepAlive(this);
            return touches;
        }


        /// <summary>A spot light's cone, with handles on its reach and its angles. <paramref name="before"/> is what the drag began from.</summary>
        public RuinEdit LightCone(
            ulong id, ref RuinLightCone3d light, out RuinLightCone3d before, RuinHandleStyle style = default)
        {
            fixed (RuinLightCone3d* v = &light, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_light_cone(Raw, id, v, &style, b), "ruin_gizmos_light_cone");
            }
        }

        /// <summary>What a camera sees, with handles on its far and focus planes and its field of view. <paramref name="before"/> is what the drag began from.</summary>
        public RuinEdit Frustum(
            ulong id, ref RuinFrustum3d seen, out RuinFrustum3d before, RuinHandleStyle style = default)
        {
            fixed (RuinFrustum3d* v = &seen, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_frustum(Raw, id, v, &style, b), "ruin_gizmos_frustum");
            }
        }

        /// <summary>A dial, with a handle on its hand. <paramref name="before"/> is what the drag began from.</summary>
        public RuinEdit Dial(
            ulong id, ref RuinDial3d dial, out RuinDial3d before, RuinHandleStyle style = default)
        {
            fixed (RuinDial3d* v = &dial, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_dial(Raw, id, v, &style, b), "ruin_gizmos_dial");
            }
        }

        /// <summary>
        /// How far a joint may turn, with a handle on each limit, and with <paramref name="pose"/>, where its bone is.
        /// <paramref name="before"/> is what the drag began from.
        /// </summary>
        public RuinEdit Joint(
            ulong id, ref RuinJoint3d joint, RuinJointPose3d? pose, out RuinJoint3d before, RuinHandleStyle style = default)
        {
            RuinJointPose3d now = pose.GetValueOrDefault();
            fixed (RuinJoint3d* v = &joint, b = &before)
            {
                return Check(
                    RuinNative.ruin_gizmos_joint(Raw, id, v, pose.HasValue ? &now : null, &style, b),
                    "ruin_gizmos_joint");
            }
        }

        /// <summary>A cut through a space, with a handle that moves it. <paramref name="before"/> is what the drag began from.</summary>
        public RuinEdit Slice(
            ulong id, ref RuinSlice3d slice, out RuinSlice3d before, RuinHandleStyle style = default)
        {
            fixed (RuinSlice3d* v = &slice, b = &before)
            {
                return Check(RuinNative.ruin_gizmos_slice(Raw, id, v, &style, b), "ruin_gizmos_slice");
            }
        }

        /// <summary>
        /// A curve's knots and their tangents, each dragged on the plane with normal <paramref name="on"/>, or across the screen
        /// without one. Draw the curve itself with <see cref="Drawing3D.Spline"/>.
        /// </summary>
        public RuinEdit Spline(
            ulong id, Span<RuinKnot3d> knots, bool closed = false, RuinVec3 on = default, RuinHandleStyle style = default)
        {
            fixed (RuinKnot3d* k = knots)
            {
                return Check(
                    RuinNative.ruin_gizmos_spline(
                        Raw, id, k, (nuint)knots.Length, Curve.Ends(closed), on, &style, null),
                    "ruin_gizmos_spline");
            }
        }

        RuinEdit Check(RuinEdit edit, string call)
        {
            GC.KeepAlive(this);
            RuinException.Check(edit.change, call);
            return edit;
        }

        protected override bool ReleaseHandle()
        {
            RuinNative.ruin_gizmos_free((RuinGizmos*)handle);
            return true;
        }
    }
}
