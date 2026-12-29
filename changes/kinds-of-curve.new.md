**Curves of every kind in 3D views.** `Spline::fit` makes a curve of points as you need it: through them, through them without
overshooting where they're close (centripetal), past them with no jerk for a camera (a B-spline), or with an animation tool's tension,
continuity and bias. `Spline::hermite` and `Spline::quadratic` take curves kept those ways, `Spline::thrown` is a throw's path, and
`Spline::helix` a spring. All are splines, so they have the same handles and ribs. In C they're `ruin_spline3d_fit` and the like, and
in C# `Curve.Fit`.
