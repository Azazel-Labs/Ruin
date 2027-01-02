//! Numbers no scene should have, from an app whose own went wrong: endless ones, ones that aren't a number, and ones too big or
//! too small to add to. Every shape, visualizer and handle takes them, and leaves out what can't be drawn.

use std::collections::HashSet;
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use super::super::gizmo::{
    BoxHandles, GizmoFrame, GizmoInput, Gizmos, HandleStyle, Prism, PrismGizmo, Rod, TransformGizmo,
};
use super::super::show::*;
use super::*;
use crate::paint::vector::Polyline;

const BLUE: Color = Color::rgba(0.0, 0.0, 1.0, 1.0);

/// What goes wrong: what's endless, what isn't a number, what's lost when it's added to 1 and what 1 is lost in, and turns
/// past the whole way round.
const ODD: [f32; 17] = [
    0.0,
    -0.0,
    1e-20,
    1e-40,
    1e9,
    1e12,
    1e19,
    1e30,
    -1e30,
    f32::MAX,
    f32::MIN,
    f32::INFINITY,
    f32::NEG_INFINITY,
    f32::NAN,
    360.0,
    720.5,
    -90.0,
];

/// Numbers in an order that's the same each time.
struct Numbers {
    seed: u64,
    /// How many of a hundred are odd ones.
    odd: u64,
}

impl Numbers {
    fn next(&mut self) -> u64 {
        self.seed = (self.seed.wrapping_mul(6_364_136_223_846_793_005)).wrapping_add(1_442_695_040_888_963_407);
        self.seed >> 33
    }

    fn below(&mut self, n: usize) -> usize {
        self.next() as usize % n
    }

    /// One of the odd ones, or one from -5 to 5.
    fn n(&mut self) -> f32 {
        if self.next() % 100 < self.odd {
            ODD[self.below(ODD.len())]
        } else {
            self.next() as f32 / (1u64 << 31) as f32 * 10.0 - 5.0
        }
    }

    fn many<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.n())
    }

    fn p(&mut self) -> Vec3 {
        self.many()
    }

    fn box_(&mut self) -> [Vec3; 2] {
        [self.p(), self.p()]
    }

    fn points(&mut self) -> Vec<Vec3> {
        (0..self.below(7)).map(|_| self.p()).collect()
    }

    fn list(&mut self) -> Vec<f32> {
        (0..self.below(7)).map(|_| self.n()).collect()
    }

    fn length(&mut self) -> Length {
        let n = self.n();
        [Px(n), World(n), View(n)][self.below(3)]
    }

    fn place(&mut self) -> Transform {
        Transform {
            translate: self.p(),
            rotate: self.many(),
            scale: self.p(),
        }
    }

    fn scale(&mut self) -> ColorScale {
        let scale = ColorScale::new(self.many());
        _ = (scale.color(self.n()), scale.ticks(5));
        scale
    }

    fn ends(&mut self) -> Polyline {
        [Polyline::Open, Polyline::Closed][self.below(2)]
    }

    fn stroke(&mut self) -> Stroke {
        let line = Stroke::new(self.length()).color(RED).hidden(self.n());
        match self.below(3) {
            0 => line.dash(self.length(), self.length()),
            _ => line,
        }
    }

    fn camera(&mut self) -> Camera {
        let camera = match self.below(3) {
            0 => front(),
            1 => Camera::look_at(self.p(), self.p()).fov_deg(self.n()).near(self.n()),
            _ => {
                let mut orbit = Orbit::new(self.p(), self.n(), self.n(), self.n()).fov_deg(self.n());
                orbit.flat = self.below(2) == 0;
                _ = orbit.turn(self.many());
                _ = orbit.pan(self.many(), self.n());
                _ = orbit.zoom(self.n(), self.many(), self.n());
                orbit.camera()
            }
        };
        match self.below(4) {
            0 => camera.orthographic(self.n()),
            _ => camera,
        }
    }

    fn mesh(&mut self) -> Mesh {
        let points = self.points();
        // Now and then one past the end.
        let n = points.len() + 1;
        let triangles = (0..self.below(9)).map(|_| [0; 3].map(|_: u32| self.below(n) as u32));
        let triangles = triangles.collect();
        let mesh = Mesh::new(points, triangles);
        _ = mesh.hit(self.box_());
        mesh
    }

    fn spline(&mut self) -> Spline {
        let mut spline = match self.below(8) {
            0 => Spline::through(&self.points()),
            1 => Spline::round(&self.points()),
            2 => {
                let fits = [
                    SplineFit::Through,
                    SplineFit::Centripetal,
                    SplineFit::BSpline,
                    SplineFit::Tcb {
                        tension: self.n(),
                        continuity: self.n(),
                        bias: self.n(),
                    },
                ];
                Spline::fit(&self.points(), fits[self.below(4)], self.ends())
            }
            3 => {
                let points: Vec<_> = (0..self.below(5)).map(|_| self.box_()).collect();
                Spline::hermite(&points, self.ends())
            }
            4 => Spline::quadratic(&self.points()),
            5 => Spline::thrown(self.p(), self.p(), self.p(), self.n()),
            6 => Spline::helix(self.box_(), self.p(), self.n(), self.n()),
            _ => {
                let knots: Vec<Knot> = (0..self.below(5))
                    .map(|_| Knot::new(self.p(), self.p()).pull_after(self.p()).pull_before(self.p()))
                    .collect();
                Spline::new(knots)
            }
        };
        _ = spline.insert(self.n());
        _ = (spline.at(self.n()), spline.way(self.n()), spline.nearest(self.p()));
        _ = (
            spline.nearest_to_ray(self.box_()),
            spline.length(),
            spline.steps(self.n()),
        );
        spline
    }

    fn light(&mut self) -> LightCone {
        LightCone::new(self.p(), self.p(), self.n(), self.n()).inner(self.n())
    }

    fn frustum(&mut self) -> Frustum {
        let seen = Frustum::new(self.camera(), self.n(), self.n());
        match self.below(2) {
            0 => seen.focus(self.n()),
            _ => seen,
        }
    }

    fn dial(&mut self) -> Dial {
        Dial::new(self.p(), self.p(), self.p(), self.n(), self.n()).start(self.n())
    }

    fn joint(&mut self) -> JointLimits {
        let joint = JointLimits::new(self.p(), self.p(), self.n(), self.n());
        let joint = joint.swing(self.p(), self.n(), self.n()).twist(self.n(), self.n());
        _ = (joint.edge(self.n()), joint.allows(self.p()));
        joint
    }

    fn cut(&mut self) -> Slice {
        let cut = Slice::new(self.box_(), self.below(4));
        match self.below(2) {
            0 => cut.at(self.n()),
            _ => cut,
        }
    }

    fn rod(&mut self) -> Rod {
        Rod {
            a: self.p(),
            b: self.p(),
            radii: self.many(),
        }
    }

    fn wedge(&mut self) -> Wedge {
        let wedge = match self.below(2) {
            0 => Wedge::ball(self.p(), self.p(), self.n(), self.n(), self.n()),
            _ => Wedge::cylinder(self.p(), self.p(), self.n(), self.n(), self.n()),
        };
        _ = wedge.holds(self.p());
        wedge.near(self.n()).up(self.p())
    }

    fn torus(&mut self) -> Torus {
        Torus::new(self.p(), self.p(), self.n(), self.n()).part(self.p(), self.n())
    }

    fn sizes(&mut self) -> [[f32; 2]; 2] {
        [self.many(), self.many()]
    }

    fn land(&mut self) -> Terrain {
        let area = self.sizes();
        let size = [self.below(6), self.below(6)];
        let heights: Vec<f32> = (0..36).map(|_| self.n()).collect();
        let mut land = Terrain::new(area, size, |x, z| heights[(x + z).abs() as usize % 36]);
        for h in land.heights_mut() {
            *h = self.n();
        }
        land.sun = self.p();
        land.lines = self.n();
        if self.below(2) == 0 {
            land.water = Some(self.n());
        }
        if self.below(2) == 0 {
            land.cover = Cover::Land {
                sand: self.n(),
                snow: self.n(),
            };
        }
        _ = land.height(self.n(), self.n());
        land
    }

    fn towers(&mut self) -> Towers {
        let squares = [self.below(6), self.below(6)];
        let towers = match self.below(2) {
            0 => Towers::count(&self.points(), self.box_(), squares),
            _ => Towers::new(self.box_(), squares, &self.list()),
        };
        _ = (
            towers.square(self.p()),
            towers.hit(self.box_()),
            towers.most(),
            towers.scale(),
        );
        towers
    }

    fn trail(&mut self) -> Trail {
        let mut trail = Trail::new(self.n());
        for _ in 0..self.below(7) {
            trail.add(self.n(), self.place());
        }
        _ = (trail.at(self.n()), trail.times(self.n()));
        trail
    }

    fn rulers(&mut self) -> Rulers<'static> {
        let mut rulers = match self.below(2) {
            0 => Rulers::new(self.box_(), self.box_()),
            _ => Rulers::over(&self.points(), self.box_()),
        };
        rulers.ticks = [0, 1, 5, 40][self.below(4)];
        _ = (rulers.at(self.p()), rulers.amounts_at(self.p()));
        rulers.names(["x", "", "z"])
    }
}

type Shape = (&'static str, fn(&mut Draw3d<'_>, &mut Numbers));

/// Each with a name of a function of [`Draw3d`], or of what makes something to draw.
const SHAPES: &[Shape] = &[
    ("segment", |d, o| _ = d.segment(o.p(), o.p())),
    ("polyline", |d, o| _ = d.polyline(&o.points())),
    ("polygon", |d, o| _ = d.polygon(&o.points())),
    ("ring", |d, o| _ = d.ring(o.p(), o.length()).normal(o.p())),
    ("arc", |d, o| {
        _ = d.arc(o.p(), o.length(), o.n(), o.n()).along(o.p(), o.p())
    }),
    ("disc", |d, o| _ = d.disc(o.p(), o.length()).facing_camera()),
    ("sector", |d, o| _ = d.sector(o.p(), o.length(), o.n(), o.n())),
    ("grid", |d, o| _ = d.grid(o.p(), o.p(), o.p(), [3, 4])),
    ("arrow", |d, o| _ = d.arrow(o.p(), o.p(), o.length())),
    ("sphere", |d, o| _ = d.sphere(o.p(), o.length()).stretch(o.p())),
    ("capsule", |d, o| _ = d.capsule(o.p(), o.p(), o.length()).taper(o.n())),
    ("block", |d, o| _ = d.block(o.p(), o.p()).turn(o.p(), o.n())),
    ("mesh", |d, o| _ = d.mesh(&Arc::new(o.mesh())).placed(o.place())),
    ("model", |d, o| {
        let model = Model3d::record(|d| {
            d.fill(BLUE).stroke(o.stroke());
            d.sphere(o.p(), o.length());
            d.polyline(&o.points());
        });
        d.model(&model).placed(o.place()).fade(o.n());
    }),
    ("voxels", |d, o| {
        let mut ground = Voxels::new([5, 4, 6], o.n()).at(o.p());
        ground.dig(o.p(), o.n());
        ground.build(o.p(), o.n(), RED);
        ground.smooth(o.p(), o.n(), o.n());
        let [from, way] = o.box_();
        _ = (ground.hit(from, way), ground.voxel(o.p()));
        d.voxels(&ground);
    }),
    ("text", |d, o| _ = d.text(o.p(), "odd", o.length())),
    ("cut_cone", |d, o| _ = d.cut_cone(o.p(), o.p(), o.many())),
    ("cut_pyramid", |d, o| _ = d.cut_pyramid(o.p(), o.p(), o.sizes(), o.p())),
    ("prism", |d, o| _ = d.prism(&o.points(), o.p())),
    ("wire_prism", |d, o| _ = d.wire_prism(&o.points(), o.p())),
    ("wire_mesh", |d, o| _ = d.wire_mesh(&o.mesh(), &o.place(), o.n())),
    ("wedge", |d, o| _ = d.wedge(&o.wedge())),
    ("wire_wedge", |d, o| _ = d.wire_wedge(&o.wedge())),
    ("torus", |d, o| _ = d.torus(&o.torus())),
    ("wire_torus", |d, o| _ = d.wire_torus(&o.torus())),
    ("ellipsoid", |d, o| _ = d.ellipsoid(&o.place())),
    ("wire_ellipsoid", |d, o| _ = d.wire_ellipsoid(&o.place())),
    ("half_sphere", |d, o| _ = d.half_sphere(o.p(), o.p(), o.n())),
    ("wire_half_sphere", |d, o| _ = d.wire_half_sphere(o.p(), o.p(), o.n())),
    ("solid_arrow", |d, o| _ = d.solid_arrow(o.p(), o.p(), o.n())),
    ("wire_arrow", |d, o| _ = d.wire_arrow(o.p(), o.p(), o.n())),
    ("wire_block", |d, o| _ = d.wire_block(o.p(), o.p())),
    ("wire_bounds", |d, o| _ = d.wire_bounds(o.box_(), &o.place())),
    ("wire_sphere", |d, o| _ = d.wire_sphere(o.p(), o.n())),
    ("wire_capsule", |d, o| _ = d.wire_capsule(o.p(), o.p(), o.n())),
    ("wire_cylinder", |d, o| _ = d.wire_cylinder(o.p(), o.p(), o.n())),
    ("wire_cone", |d, o| _ = d.wire_cone(o.p(), o.p(), o.n())),
    ("wire_cut_cone", |d, o| _ = d.wire_cut_cone(o.p(), o.p(), o.many())),
    ("wire_cut_pyramid", |d, o| {
        _ = d.wire_cut_pyramid(o.p(), o.p(), o.sizes(), o.p())
    }),
    ("wire_frustum", |d, o| {
        _ = d.wire_frustum(&o.camera(), o.n(), o.n(), o.n())
    }),
    ("field", |d, o| {
        let samples: Vec<_> = (0..o.below(7)).map(|_| (o.p(), o.p())).collect();
        d.field(samples, &o.scale(), o.n());
    }),
    ("force", |d, o| _ = d.force(o.p(), o.p(), &o.scale(), o.n())),
    ("contact", |d, o| _ = d.contact(o.p(), o.p(), o.n(), &o.scale(), o.n())),
    ("cast", |d, o| {
        let hit = (o.below(2) == 0).then(|| (o.p(), o.p()));
        d.cast(o.p(), o.p(), hit);
    }),
    ("sweep", |d, o| _ = d.sweep(o.p(), o.p(), o.n(), o.n())),
    ("bone", |d, o| _ = d.bone(o.p(), o.p())),
    ("skeleton", |d, o| {
        let joints = o.points();
        let parents: Vec<_> = joints.iter().map(|_| (o.below(4) > 0).then(|| o.below(9))).collect();
        d.skeleton(&joints, &parents);
    }),
    ("axes", |d, o| _ = d.axes(&o.place(), o.n())),
    ("view_cube", |d, o| _ = d.view_cube(CubeSide::new(o.p()))),
    ("ground", |d, o| {
        let ground = match o.below(2) {
            0 => Ground::new(o.p(), o.n()),
            _ => Ground::seen_from(o.p(), o.n()),
        };
        d.ground(&ground);
    }),
    ("slice", |d, o| {
        let (a, b) = (o.n(), o.n());
        d.slice(&o.cut(), &o.scale(), |p| p[0] * a + b);
    }),
    ("contours", |d, o| _ = d.contours(&o.mesh(), &o.list(), &o.list())),
    ("probe", |d, o| _ = d.probe(o.p(), o.p(), o.n(), "odd")),
    ("light_cone", |d, o| {
        let light = o.light();
        _ = light.holds(o.p());
        d.light_cone(&light);
    }),
    ("frustum", |d, o| {
        let seen = o.frustum();
        _ = seen.picture(o.n());
        d.frustum(&seen);
    }),
    ("measure", |d, o| _ = d.measure(o.p(), o.p(), o.p(), "odd")),
    ("measure_angle", |d, o| _ = d.measure_angle(o.p(), o.p(), o.p(), o.n())),
    ("plot", |d, o| {
        let values = o.list();
        let plot = Plot::new(&values, o.many());
        let plot = if o.below(2) == 0 {
            plot
        } else {
            plot.between(o.n(), o.n())
        };
        d.plot(o.p(), &plot, &o.camera());
    }),
    ("rulers", |d, o| _ = d.rulers(&o.rulers(), &o.camera())),
    ("shadows", |d, o| {
        _ = d.shadows(&o.rulers(), &o.points(), o.n(), &o.camera())
    }),
    ("shells", |d, o| {
        // Those that are drawn take a while: a few of them.
        let points = if o.below(8) == 0 { o.points() } else { vec![o.p()] };
        let shells = match o.below(2) {
            0 => Shells::new(&points, &o.list()),
            _ => Shells::with_reach(&points, &o.list(), o.n()),
        };
        d.shells(&shells, &o.scale());
    }),
    ("shell", |d, o| {
        let (a, b) = (o.n(), o.n());
        let shell = Mesh::shell(o.box_(), [4, 3, 5], o.n(), |p| p[0] * a + b);
        d.mesh(&Arc::new(shell));
    }),
    ("spline", |d, o| _ = d.spline(&o.spline())),
    ("ribs", |d, o| _ = d.ribs(&o.spline(), o.n(), o.n())),
    ("spread", |d, o| {
        let spread = match Spread::of(&o.points()) {
            Some(spread) => spread,
            None => Spread {
                middle: o.p(),
                axes: [o.p(), o.p(), o.p()],
            },
        };
        _ = (spread.holds(o.p(), o.n()), spread.out(o.n()));
        d.spread(&spread, o.n());
    }),
    ("terrain", |d, o| _ = d.model(&o.land().model())),
    ("towers", |d, o| _ = d.towers(&o.towers(), &o.scale())),
    ("trail", |d, o| _ = d.trail(&o.trail(), o.n(), &o.scale())),
    ("dial", |d, o| _ = d.dial(&o.dial())),
    ("joint", |d, o| {
        let pose = (o.below(2) == 0).then(|| (o.p(), o.n()));
        d.joint(&o.joint(), pose);
    }),
    ("stream", |d, o| {
        let by = o.p();
        let stream = Stream::follow(|p| math::add(p, by), o.p(), o.box_());
        d.mesh(&Arc::new(stream.tube(o.n(), &o.scale())));
    }),
    ("tube", |d, o| {
        _ = d.mesh(&Arc::new(Mesh::tube(&o.points(), &o.list(), &[RED])))
    }),
    ("lattice", |d, o| {
        for p in lattice(o.box_(), [3, 2, 4]) {
            d.sphere(p, Px(2.0));
        }
    }),
    ("label", |d, o| _ = d.label(o.p(), "odd", o.n())),
];

/// The handles, dragged from one place in the view to another.
type Handles = (&'static str, fn(&mut GizmoFrame<'_, '_, '_>, &mut Numbers));

const HANDLES: &[Handles] = &[
    ("axis", |g, o| _ = g.axis(1, &mut o.p(), o.p(), &HandleStyle::default())),
    ("plane", |g, o| {
        _ = g.plane(1, &mut o.p(), o.p(), &HandleStyle::default())
    }),
    ("point", |g, o| _ = g.point(1, &mut o.p(), &HandleStyle::default())),
    ("ring", |g, o| {
        _ = g.ring(1, o.p(), o.p(), o.n(), &mut o.n(), &HandleStyle::default());
    }),
    ("radius", |g, o| {
        _ = g.radius(1, o.p(), &mut o.n(), &HandleStyle::default())
    }),
    ("bounds", |g, o| {
        _ = g.bounds(1, &o.place(), &mut o.box_(), &HandleStyle::default());
    }),
    ("bounds_by", |g, o| {
        let by = [BoxHandles::Corners, BoxHandles::All][o.below(2)];
        _ = g.bounds_by(1, &o.place(), &mut o.box_(), by, &HandleStyle::default());
    }),
    ("cylinder", |g, o| {
        _ = g.cylinder(1, &mut o.rod(), &HandleStyle::default())
    }),
    ("capsule", |g, o| {
        _ = g.capsule(1, &mut o.rod(), &HandleStyle::default())
    }),
    ("cut_cone", |g, o| {
        _ = g.cut_cone(1, &mut o.rod(), &HandleStyle::default())
    }),
    ("prism", |g, o| {
        let mut prism = Prism {
            up: o.p(),
            ..Prism::new(o.points(), o.n())
        };
        _ = g.prism(1, &o.place(), &mut prism, &PrismGizmo::default());
    }),
    ("marquee", |g, _| _ = g.marquee(1, RED)),
    ("light_cone", |g, o| {
        _ = g.light_cone(1, &mut o.light(), &HandleStyle::default())
    }),
    ("frustum", |g, o| {
        _ = g.frustum(1, &mut o.frustum(), &HandleStyle::default())
    }),
    ("spline", |g, o| {
        let on = (o.below(2) == 0).then(|| o.p());
        _ = g.spline(1, &mut o.spline(), on, &HandleStyle::default());
    }),
    ("dial", |g, o| _ = g.dial(1, &mut o.dial(), &HandleStyle::default())),
    ("joint", |g, o| {
        let pose = (o.below(2) == 0).then(|| (o.p(), o.n()));
        _ = g.joint(1, &mut o.joint(), pose, &HandleStyle::default());
    }),
    ("slice", |g, o| _ = g.slice(1, &mut o.cut(), &HandleStyle::default())),
    ("transform", |g, o| {
        _ = g.transform(1, &mut o.place(), &TransformGizmo::default())
    }),
    ("transforms", |g, o| {
        _ = g.transforms(1, &mut [o.place(), o.place()], &TransformGizmo::default());
    }),
];

/// Runs `each` with a round's numbers a number of times for each of `names`, and fails when one panics or doesn't come back.
/// They're the same each time, so what's told finds it again. `RUIN_ODD_ROUNDS` is how many, for a longer search.
fn come_back(names: &'static [&'static str], each: fn(usize, &mut Numbers)) {
    let rounds = std::env::var("RUIN_ODD_ROUNDS").map_or(60, |n| n.parse().unwrap());
    let (told, at) = channel();
    let work = std::thread::spawn(move || {
        for (i, _) in names.iter().enumerate() {
            for round in 0..rounds {
                _ = told.send((i, round));
                let numbers = &mut Numbers {
                    seed: (i as u64) << 32 | round,
                    // From a few to all of them.
                    odd: [3, 12, 33, 100][round as usize % 4],
                };
                // So that the first aren't alike.
                (0..4).for_each(|_| _ = numbers.next());
                each(i, numbers);
            }
        }
    });
    let mut last = (0, 0);
    loop {
        match at.recv_timeout(Duration::from_secs(60)) {
            Ok(now) => last = now,
            Err(RecvTimeoutError::Timeout) => panic!("{} doesn't come back in round {}", names[last.0], last.1),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    assert!(work.join().is_ok(), "{} panicked in round {}", names[last.0], last.1);
}

fn names<T>(list: &'static [(&'static str, T)]) -> &'static [&'static str] {
    list.iter().map(|s| s.0).collect::<Vec<_>>().leak()
}

thread_local! {
    static LETTERS: std::cell::RefCell<crate::text::TextEngine> = crate::text::TextEngine::new().into();
}

/// As [`with_text`], with fonts that are read once.
fn lettered(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    LETTERS.with_borrow_mut(|engine| {
        let choice = engine.choose(&["sans-serif".into()], 400, FontStyle::Normal);
        let mut v = View3d::new(camera);
        v.add_with(Some(Letters::new(engine, choice)), f);
        v
    })
}

/// All that a frame does with a view.
fn look(view: &View3d) {
    drawn(view);
    shot_in(view, Rect::new(0.0, 0.0, 40.0, 30.0));
    _ = view.pick(BOX, [100.0, 100.0], 4.0);
    _ = view.camera.fitted([200.0, 200.0], &Fit::scene(), view.shapes());
}

/// Fails when `f` panics or doesn't come back.
#[track_caller]
fn soon(f: impl FnOnce() + Send + 'static) {
    let (done, at) = channel();
    let work = std::thread::spawn(move || {
        f();
        _ = done.send(());
    });
    match at.recv_timeout(Duration::from_secs(30)) {
        Err(RecvTimeoutError::Timeout) => panic!("it doesn't come back"),
        _ => assert!(work.join().is_ok(), "it panicked"),
    }
}

#[test]
fn a_mesh_with_a_point_too_far_away_has_the_edges_of_the_rest() {
    soon(|| {
        let near = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        for far in [f32::MAX, f32::INFINITY, f32::NAN] {
            let mut points = near.to_vec();
            points.push([far, 0.0, 0.0]);
            // Its triangle is left out, as it can't be drawn.
            let mesh = Mesh::new(points, vec![[0, 1, 2], [2, 1, 3]]);
            look(&record(front(), |d| {
                _ = d
                    .stroke(Stroke::px(1.0).color(RED))
                    .wire_mesh(&mesh, &Transform::IDENTITY, 0.0);
            }));
            if !far.is_finite() {
                let edges = mesh.edges(0.0);
                assert_eq!(edges.iter().map(|l| l.len() - 1).sum::<usize>(), 3, "{far}: {edges:?}");
            }
        }
        let ends = [[f32::MIN; 3], [f32::MAX; 3], [0.0, 1.0, 0.0]];
        _ = Mesh::new(ends.to_vec(), vec![[0, 1, 2]]).edges(0.0);
    });
}

#[test]
fn land_far_under_water_has_no_lines() {
    soon(|| {
        for water in [1e19, 1e30, f32::MAX, f32::INFINITY] {
            let mut land = Terrain::new([[-4.0; 2], [4.0; 2]], [9, 9], |x, z| x + z);
            land.lines = 1.0;
            let dry = land.model().bytes();
            land.water = Some(water);
            assert!(land.model().bytes() < dry);
        }
    });
}

#[test]
fn a_slice_of_a_box_that_isnt_one_draws_nothing() {
    let shapes = |cut: Slice| {
        let view = record(front(), |d| {
            d.stroke(Stroke::px(1.0).color(RED));
            d.slice(&cut, &ColorScale::new([0.0, 1.0]), |p| p[0]);
        });
        view.shapes().len()
    };
    let nan = f32::NAN;
    for axis in 0..3 {
        for bounds in [
            [[nan; 3]; 2],
            [[0.0; 3], [nan; 3]],
            [[0.0; 3], [nan, 1.0, 1.0]],
            [[0.0; 3], [1.0, nan, 1.0]],
            [[f32::NEG_INFINITY; 3], [1.0; 3]],
        ] {
            let cut = Slice::new(bounds, axis).at(0.5);
            assert_eq!(shapes(cut), 0, "{bounds:?} across {axis}");
        }
        let cut = Slice::new([[0.0; 3], [1.0; 3]], axis);
        assert_eq!(shapes(cut.at(nan)), 0, "nowhere in a box");
        assert!(shapes(cut) > 0 && shapes(cut.at(f32::MAX)) > 0, "held to the box");
    }
}

#[test]
fn ground_round_a_place_too_far_away_comes_back() {
    soon(|| {
        for far in [1e9, 1e19, 1e30, -1e30, f32::MAX] {
            for step in [1e-20, 1.0, 1e30, f32::MAX] {
                look(&record(front(), |d| _ = d.ground(&Ground::new([far, 0.0, -far], step))));
            }
        }
    });
}

#[test]
fn every_shape_comes_back_from_odd_numbers() {
    come_back(names(SHAPES), |i, o| {
        let camera = if o.below(2) == 0 { front() } else { o.camera() };
        look(&lettered(camera, |d| {
            d.fill(BLUE).pick(1);
            if o.below(2) == 0 {
                d.stroke(Stroke::px(1.0).color(RED));
            } else {
                d.stroke(o.stroke());
            }
            SHAPES[i].1(d, o);
        }));
    });
}

#[test]
fn every_handle_comes_back_from_odd_numbers() {
    come_back(names(HANDLES), |i, o| {
        let camera = if o.below(2) == 0 { front() } else { o.camera() };
        let mut gizmos = Gizmos::default();
        let mut view = View3d::new(camera);
        // The value is the same in each frame, as one that's dragged is.
        let seed = o.seed;
        let mut input = GizmoInput::new(camera, [200.0, 200.0]).at([100.0, 100.0]);
        // As far as any handle is off, so that one is taken.
        input.reach = 1e4;
        for (at, down) in [
            (100.0, false),
            (100.0, true),
            (130.0, true),
            (20.0, true),
            (20.0, false),
        ] {
            input = input.at([at, 100.0]).down(down);
            let numbers = &mut Numbers { seed, ..*o };
            view.record(|d| HANDLES[i].1(&mut gizmos.frame(d, &input), numbers));
        }
        look(&view);
    });
}

#[test]
fn every_shape_and_handle_is_among_those_tried() {
    let had = |list: &[&'static str]| list.iter().copied().collect::<HashSet<_>>();
    let shapes = had(names(SHAPES));
    let handles = had(names(HANDLES));
    // How what's added is drawn, or what it's added to.
    let set = had(&[
        "fill",
        "no_fill",
        "stroke",
        "no_stroke",
        "pick",
        "no_pick",
        "light",
        "on_top",
        "in_scene",
    ]);
    let mut found = [0; 2];
    let mut folders = vec![concat!(env!("CARGO_MANIFEST_DIR"), "/src/paint/view3d").into()];
    let mut files = vec![std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/paint/view3d.rs"
    ))];
    while let Some(folder) = folders.pop() {
        for file in std::fs::read_dir::<std::path::PathBuf>(folder).unwrap() {
            let file = file.unwrap().path();
            if file.is_dir() {
                folders.push(file);
            } else {
                files.push(file);
            }
        }
    }
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for (k, (of, tried)) in [(" Draw3d<", &shapes), (" GizmoFrame<", &handles)]
            .into_iter()
            .enumerate()
        {
            let blocks = text.split("\nimpl").skip(1);
            for block in blocks.filter(|b| b.lines().next().is_some_and(|l| l.contains(of) && !l.contains(" for "))) {
                let block = block.split("\n}").next().unwrap();
                for f in block.split("\n    pub fn ").skip(1) {
                    let name = f.split(['(', '<']).next().unwrap();
                    found[k] += 1;
                    let not = set.contains(name) || ["draw", "before"].contains(&name);
                    assert!(
                        tried.contains(name) || not,
                        "{name} in {} isn't tried with odd numbers: add it to tests/odd.rs",
                        file.display()
                    );
                }
            }
        }
    }
    assert!(found[0] > 60 && found[1] > 10, "{found:?}: they're looked for wrongly");
}
