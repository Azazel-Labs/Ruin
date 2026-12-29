// Solids3D.cs: round solids, outlines pulled up and meshes as wires, in a 3D view: what a guard sees, a room, a donut, a collider.

using System;

namespace Ruin
{
    public partial struct RuinWedge3d
    {
        /// <summary>
        /// A slice of a ball round <paramref name="at"/>, facing <paramref name="way"/>: what something sees. It's
        /// <paramref name="acrossDeg"/> degrees wide and <paramref name="highDeg"/> high.
        /// </summary>
        public static RuinWedge3d Ball(RuinVec3 at, RuinVec3 way, float far, float acrossDeg, float highDeg) =>
            new RuinWedge3d { at = at, way = way, to = far, across_deg = acrossDeg, high_deg = highDeg };

        /// <summary>
        /// A slice of a cylinder round <paramref name="at"/>, facing <paramref name="way"/>: half of <paramref name="height"/>
        /// is above there, and half below.
        /// </summary>
        public static RuinWedge3d Cylinder(RuinVec3 at, RuinVec3 way, float far, float acrossDeg, float height) =>
            new RuinWedge3d { at = at, way = way, to = far, across_deg = acrossDeg, height = height };

        /// <summary>Whether a point is in it.</summary>
        public bool Holds(RuinVec3 point) => RuinNative.ruin_wedge3d_holds(this, point);
    }

    public partial struct RuinTorus3d
    {
        /// <summary>
        /// A whole donut round <paramref name="center"/>: the middle of its tube is <paramref name="radius"/> from there, and its
        /// skin <paramref name="thick"/> from that.
        /// </summary>
        public RuinTorus3d(RuinVec3 center, RuinVec3 axis, float radius, float thick) : this()
        {
            (this.center, this.axis, this.radius, this.thick) = (center, axis, radius, thick);
        }

        /// <summary>The part of it from direction <paramref name="from"/>, so many degrees round, with its ends closed.</summary>
        public RuinTorus3d(RuinVec3 center, RuinVec3 axis, float radius, float thick, RuinVec3 from, float sweepDeg)
            : this(center, axis, radius, thick)
        {
            (this.from, sweep_deg) = (from, sweepDeg);
        }
    }

    public readonly unsafe partial struct Drawing3D
    {
        /// <summary>What a guard sees or a turret reaches, solid: give it a fill that's see-through.</summary>
        public void Wedge(RuinWedge3d wedge) =>
            Check(RuinNative.ruin_view3d_wedge(doc.Raw, wedge), "ruin_view3d_wedge");

        /// <summary>A wedge's edges.</summary>
        public void WireWedge(RuinWedge3d wedge) =>
            Check(RuinNative.ruin_view3d_wire_wedge(doc.Raw, wedge), "ruin_view3d_wire_wedge");

        /// <summary>A donut, or part of one.</summary>
        public void Torus(RuinTorus3d torus) =>
            Check(RuinNative.ruin_view3d_torus(doc.Raw, torus), "ruin_view3d_torus");

        /// <summary>A donut, or part of one, as lines along its tube and across it.</summary>
        public void WireTorus(RuinTorus3d torus) =>
            Check(RuinNative.ruin_view3d_wire_torus(doc.Raw, torus), "ruin_view3d_wire_torus");

        /// <summary>A ball of radius 1 stretched by the scale of <paramref name="place"/>.</summary>
        public void Ellipsoid(RuinTransform3d place) =>
            Check(RuinNative.ruin_view3d_ellipsoid(doc.Raw, place), "ruin_view3d_ellipsoid");

        /// <summary>A stretched ball as three rings.</summary>
        public void WireEllipsoid(RuinTransform3d place) =>
            Check(RuinNative.ruin_view3d_wire_ellipsoid(doc.Raw, place), "ruin_view3d_wire_ellipsoid");

        /// <summary>The half of a ball that <paramref name="way"/> points at, with a flat bottom: a dome.</summary>
        public void HalfSphere(RuinVec3 center, RuinVec3 way, float radius) =>
            Check(RuinNative.ruin_view3d_half_sphere(doc.Raw, center, way, radius), "ruin_view3d_half_sphere");

        /// <summary>Half a ball as its edge and two lines over it.</summary>
        public void WireHalfSphere(RuinVec3 center, RuinVec3 way, float radius) =>
            Check(RuinNative.ruin_view3d_wire_half_sphere(doc.Raw, center, way, radius), "ruin_view3d_wire_half_sphere");

        /// <summary>
        /// A solid arrow whose shaft is <paramref name="radius"/> thick, as big as it is in the scene from any distance.
        /// </summary>
        public void SolidArrow(RuinVec3 from, RuinVec3 to, float radius) =>
            Check(RuinNative.ruin_view3d_solid_arrow(doc.Raw, from, to, radius), "ruin_view3d_solid_arrow");

        /// <summary>A solid arrow's edges.</summary>
        public void WireArrow(RuinVec3 from, RuinVec3 to, float radius) =>
            Check(RuinNative.ruin_view3d_wire_arrow(doc.Raw, from, to, radius), "ruin_view3d_wire_arrow");

        /// <summary>
        /// The solid between an outline, a floor's corners in turn, and the same moved by <paramref name="up"/>: a room, a
        /// trigger. The outline can have dents, but not cross itself.
        /// </summary>
        public void Prism(ReadOnlySpan<RuinVec3> outline, RuinVec3 up)
        {
            fixed (RuinVec3* p = outline)
            {
                Check(RuinNative.ruin_view3d_prism(doc.Raw, p, (nuint)outline.Length, up), "ruin_view3d_prism");
            }
        }

        /// <summary>The edges of an outline pulled up.</summary>
        public void WirePrism(ReadOnlySpan<RuinVec3> outline, RuinVec3 up)
        {
            fixed (RuinVec3* p = outline)
            {
                Check(RuinNative.ruin_view3d_wire_prism(doc.Raw, p, (nuint)outline.Length, up), "ruin_view3d_wire_prism");
            }
        }

        /// <summary>
        /// A mesh as its edges: a collider made of triangles. Only those where it bends by <paramref name="leastDeg"/> degrees
        /// or more are drawn, so 0 is every one and 20 leaves out those inside a flat side. It finds them each time: record what's
        /// drawn every frame in a <see cref="Model3D"/> once.
        /// </summary>
        public void WireMesh(Mesh3D mesh, RuinTransform3d place, float leastDeg = 0)
        {
            var status = RuinNative.ruin_view3d_wire_mesh(doc.Raw, mesh.Raw, place, leastDeg);
            GC.KeepAlive(mesh);
            Check(status, "ruin_view3d_wire_mesh");
        }
    }
}
