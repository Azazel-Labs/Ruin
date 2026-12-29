//! 3D views drawn on the CPU and checked by their pixels, within a tolerance: where shapes land, how wide and
//! how faded they are, and what a click picks.

mod editor;
mod fit;
mod kept;
mod odd;
mod orthographic;
mod solids;

use super::*;
use crate::paint::Cmd;
use crate::style::computed::FontStyle;

pub(super) const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 200.0,
    h: 200.0,
};

/// A camera 10 units in front of the origin, looking at it, 90 degrees top to bottom: a unit at the origin's
/// depth is 10 pixels, and the origin is the box's middle.
pub(super) fn front() -> Camera {
    Camera::look_at([0.0, 0.0, 10.0], [0.0, 0.0, 0.0]).fov_deg(90.0)
}

fn drawn(view: &View3d) -> Vec<Cmd> {
    let mut cmds = Vec::new();
    view.draw(BOX, &mut cmds);
    cmds
}

pub(super) fn record(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    let mut v = View3d::new(camera);
    v.record(f);
    v
}

/// A view's image as the CPU draws it at four samples a pixel: premultiplied colors, by pixel of the list.
pub(super) struct Shot {
    px: Vec<u8>,
    cover: [f32; 4],
    w: usize,
    h: usize,
}

fn shot_in(view: &View3d, content: Rect) -> Shot {
    shot_of(view, view.pieces(), content)
}

fn shot_of(view: &View3d, pieces: Arc<piece::Pieces>, content: Rect) -> Shot {
    match Render3d::new(0, pieces, view.camera, content, 1.0, 4) {
        Some(r) => {
            let (w, h) = r.size();
            Shot {
                px: raster::draw(&r),
                cover: r.cover,
                w: w as usize,
                h: h as usize,
            }
        }
        None => Shot {
            px: Vec::new(),
            cover: [0.0; 4],
            w: 0,
            h: 0,
        },
    }
}

pub(super) fn shot(view: &View3d) -> Shot {
    shot_in(view, BOX)
}

impl Shot {
    /// The pixel holding point `x, y`: premultiplied RGBA, 0 to 1.
    pub(super) fn at(&self, x: f32, y: f32) -> [f32; 4] {
        let (i, j) = ((x - self.cover[0]).floor(), (y - self.cover[1]).floor());
        if i < 0.0 || j < 0.0 || i as usize >= self.w || j as usize >= self.h {
            return [0.0; 4];
        }
        let k = (j as usize * self.w + i as usize) * 4;
        std::array::from_fn(|c| f32::from(self.px[k + c]) / 255.0)
    }

    pub(super) fn alpha(&self, x: f32, y: f32) -> f32 {
        self.at(x, y)[3]
    }

    /// The most opaque pixel of the 3 by 3 round point `x, y`.
    fn most(&self, x: f32, y: f32) -> f32 {
        (-1..=1)
            .flat_map(|i| (-1..=1).map(move |j| (i as f32, j as f32)))
            .map(|(i, j)| self.alpha(x + i, y + j))
            .fold(0.0, f32::max)
    }

    /// Each pixel's middle, in the list's coordinates, and its color.
    fn pixels(&self) -> impl Iterator<Item = ([f32; 2], [f32; 4])> + '_ {
        (0..self.w * self.h).map(move |k| {
            let (i, j) = (k % self.w, k / self.w);
            (
                [self.cover[0] + i as f32 + 0.5, self.cover[1] + j as f32 + 0.5],
                std::array::from_fn(|c| f32::from(self.px[k * 4 + c]) / 255.0),
            )
        })
    }

    /// The box round the pixels at least half opaque: left, top, right, bottom.
    fn ink(&self) -> [f32; 4] {
        self.pixels().filter(|(_, c)| c[3] >= 0.5).fold(
            [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY],
            |b, (p, _)| {
                [
                    b[0].min(p[0] - 0.5),
                    b[1].min(p[1] - 0.5),
                    b[2].max(p[0] + 0.5),
                    b[3].max(p[1] + 0.5),
                ]
            },
        )
    }

    /// The pixels' alpha all told: the area covered.
    fn area(&self) -> f32 {
        self.pixels().map(|(_, c)| c[3]).sum()
    }

    /// Channel `c` summed down column `x` from row `y0` to `y1`: across a level line, its width (or with a
    /// color, how much of it there is).
    fn down(&self, x: f32, y0: i32, y1: i32, c: usize) -> f32 {
        (y0..y1).map(|y| self.at(x, y as f32 + 0.5)[c]).sum()
    }

    pub(super) fn blank(&self) -> bool {
        self.px.iter().all(|&b| b == 0)
    }
}

pub(super) const GREEN: Color = Color::rgba(0.0, 1.0, 0.0, 1.0);
pub(super) const RED: Color = Color::rgba(1.0, 0.0, 0.0, 1.0);

/// A black ball lit from behind (so it's black where it's seen) and whatever `f` adds after it.
fn black_ball(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    record(camera, |d| {
        d.light([0.0, 0.0, -1.0]);
        d.no_stroke().fill(Color::rgba(0.0, 0.0, 0.0, 1.0));
        d.sphere([0.0; 3], World(2.0));
        f(d);
    })
}

#[test]
fn a_view_draws_as_one_image() {
    let v = record(front(), |d| {
        d.segment([0.0, 0.0, 0.0], [5.0, 5.0, 0.0]);
        d.fill(Color::WHITE).sphere([0.0; 3], World(1.0));
    });
    let cmds = drawn(&v);
    assert_eq!(cmds.len(), 1);
    let Cmd::Image { image, .. } = &cmds[0] else {
        panic!("{:?}", cmds[0])
    };
    assert!(Render3d::of(image).is_some());
}

#[test]
fn a_segment_projects_through_the_camera() {
    let s = shot(&record(front(), |d| {
        d.segment([0.0, 0.0, 0.0], [5.0, 5.0, 0.0]);
    }));
    // y up in the scene is up the page: from the middle to 50 pixels right and up.
    for t in [0.1, 0.5, 0.9] {
        assert!(s.most(100.0 + 50.0 * t, 100.0 - 50.0 * t) > 0.5, "{t}");
    }
    assert_eq!(s.most(125.0, 100.0), 0.0);
    assert_eq!(s.most(156.0, 44.0), 0.0, "it stops at its end");
    // White, a pixel wide: across a column, a pixel's worth of white (√2 for 45 degrees).
    let across = s.down(125.5, 60, 90, 3);
    assert!((across - 2f32.sqrt()).abs() < 0.15, "{across}");
    assert!(s.pixels().all(|(_, c)| c[0] == c[3] && c[1] == c[3] && c[2] == c[3]));
}

#[test]
fn a_line_through_the_near_plane_ends_there() {
    // From the origin to well behind the camera: what's drawn stops where it reaches the near plane.
    let cam = front().near(1.0);
    let s = shot(&record(cam, |d| {
        d.segment([0.0, -0.5, 0.0], [0.0, -0.5, 20.0]);
    }));
    // At the near plane (depth 1, z = 9), y = -0.5 is 0.5 * 100 pixels below the middle.
    let row = |y: f32| (95..105).map(|x| s.alpha(x as f32 + 0.5, y)).sum::<f32>();
    assert!((row(120.5) - 1.0).abs() < 0.1, "{}", row(120.5));
    assert!((row(147.5) - 1.0).abs() < 0.1, "{}", row(147.5));
    assert_eq!(row(152.5), 0.0);
    // Wholly behind the camera, nothing.
    let s = shot(&record(cam, |d| {
        d.segment([0.0, 0.0, 12.0], [1.0, 0.0, 15.0]);
    }));
    assert!(s.blank());
}

#[test]
fn a_ring_seen_head_on_is_a_circle() {
    let s = shot(&record(front(), |d| {
        d.ring([0.0, 0.0, 0.0], World(5.0)).normal([0.0, 0.0, 1.0]);
    }));
    let (mut sum, mut weight) = (0.0, 0.0);
    for (p, c) in s.pixels().filter(|(_, c)| c[3] > 0.0) {
        let r = (p[0] - 100.0).hypot(p[1] - 100.0);
        assert!((r - 50.0).abs() < 1.6, "ink at radius {r}");
        sum += r * c[3];
        weight += c[3];
    }
    assert!((sum / weight - 50.0).abs() < 0.1, "radius {}", sum / weight);
    // A pixel wide all round.
    assert!((weight / (TURN * 50.0) - 1.0).abs() < 0.03, "{weight}");
}

#[test]
fn a_tilted_ring_follows_its_projection() {
    // A ring on the ground seen from above at an angle, in perspective.
    let cam = Camera::orbit([0.0, 0.0, 0.0], 30.0, 35.0, 12.0).fov_deg(60.0);
    let v = record(cam, |d| {
        d.ring([0.0, 0.0, 0.0], World(4.0));
    });
    let s = shot(&v);
    let truth: Vec<Point> = (0..4000)
        .map(|i| {
            let t = i as f32 / 4000.0 * TURN;
            v.project(BOX, [4.0 * t.cos(), 0.0, -4.0 * t.sin()]).unwrap()
        })
        .collect();
    for (p, c) in s.pixels().filter(|(_, c)| c[3] >= 0.3) {
        let d = truth
            .iter()
            .map(|t| (t[0] - p[0]).hypot(t[1] - p[1]))
            .fold(f32::INFINITY, f32::min);
        assert!(d < 1.2, "{p:?} ({}) strays {d}", c[3]);
    }
    for t in truth.iter().step_by(40) {
        assert!(s.most(t[0], t[1]) >= 0.3, "nothing drawn at {t:?}");
    }
}

#[test]
fn a_disc_through_the_near_plane_is_cut_along_it() {
    // A big floor disc the camera stands inside: the part in front is filled up to the near plane.
    let cam = Camera::orbit([0.0, 0.0, 0.0], 0.0, 20.0, 5.0).near(0.5);
    let v = record(cam, |d| {
        d.fill(Color::WHITE).no_stroke().disc([0.0, 0.0, 0.0], World(50.0));
    });
    // The middle of the box, looking down at the ground, is covered.
    let s = shot(&v);
    assert_eq!(s.alpha(100.0, 150.0), 1.0);
    assert_eq!(s.alpha(100.0, 199.5), 1.0);
    assert_eq!(v.pick(BOX, [100.0, 150.0], 0.0), None, "no pick id: nothing picked");
    let v = record(cam, |d| {
        d.pick(7).fill(Color::WHITE).disc([0.0, 0.0, 0.0], World(50.0));
    });
    assert_eq!(v.pick(BOX, [100.0, 150.0], 0.0), Some(7));
}

#[test]
fn lengths_in_pixels_stay_and_in_units_shrink_with_distance() {
    let width = |z: f32, w: Length| {
        let s = shot(&record(front(), |d| {
            d.stroke(Stroke::new(w)).segment([-1.0, 0.0, z], [1.0, 0.0, z]);
        }));
        s.down(100.5, 80, 120, 3)
    };
    for (got, want) in [
        (width(0.0, Px(3.0)), 3.0),
        (width(-10.0, Px(3.0)), 3.0),
        (width(0.0, World(0.5)), 5.0),
        (width(-10.0, World(0.5)), 2.5),
        (width(-10.0, View(0.01)), 2.0),
    ] {
        assert!((got - want).abs() < 0.15, "{got} vs {want}");
    }
}

#[test]
fn a_dot_facing_the_camera_keeps_its_pixel_radius() {
    for z in [0.0, -30.0, 5.0] {
        let v = record(front(), |d| {
            d.fill(Color::WHITE)
                .no_stroke()
                .disc([2.0, 1.0, z], Px(6.0))
                .facing_camera();
        });
        let s = shot(&v);
        let area = s.area();
        assert!(
            (area / (36.0 * std::f32::consts::PI) - 1.0).abs() < 0.02,
            "z {z}: {area}"
        );
        let c = v.project(BOX, [2.0, 1.0, z]).unwrap();
        let mid = s
            .pixels()
            .fold([0.0; 2], |m, (p, k)| [m[0] + p[0] * k[3], m[1] + p[1] * k[3]])
            .map(|m| m / area);
        assert!((mid[0] - c[0]).hypot(mid[1] - c[1]) < 0.1, "z {z}: {mid:?} vs {c:?}");
    }
}

#[test]
fn a_dashed_ring_comes_out_in_whole_dashes() {
    let s = shot(&record(front(), |d| {
        d.stroke(Stroke::px(1.0).dash(Px(7.0), Px(7.0)))
            .ring([0.0, 0.0, 0.0], World(5.0))
            .normal([0.0, 0.0, 1.0]);
    }));
    // 314 pixels round in 14 pixel periods: 22 dashes, each the same.
    let on: Vec<bool> = (0..3600)
        .map(|i| {
            let t = i as f32 / 3600.0 * TURN;
            s.most(100.0 + 50.0 * t.cos(), 100.0 - 50.0 * t.sin()) >= 0.3
        })
        .collect();
    let starts = (0..on.len())
        .filter(|&i| on[i] && !on[(i + on.len() - 1) % on.len()])
        .count();
    assert_eq!(starts, 22);
}

#[test]
fn picking_finds_the_last_shape_drawn_with_an_id() {
    let v = record(front(), |d| {
        d.pick(1)
            .stroke(Stroke::px(2.0))
            .segment([-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
        d.pick(2)
            .fill(Color::WHITE)
            .disc([0.0, 0.0, 0.0], Px(4.0))
            .facing_camera();
        d.no_pick().segment([0.0, -5.0, 0.0], [0.0, 5.0, 0.0]);
    });
    assert_eq!(v.pick(BOX, [100.0, 100.0], 0.0), Some(2));
    assert_eq!(v.pick(BOX, [140.0, 100.5], 0.0), Some(1));
    assert_eq!(v.pick(BOX, [140.0, 103.0], 0.0), None);
    assert_eq!(v.pick(BOX, [140.0, 103.0], 3.0), Some(1));
    assert_eq!(
        v.pick(BOX, [100.0, 140.0], 4.0),
        None,
        "the unpicked line can't be clicked"
    );
}

#[test]
fn an_arrow_has_a_head_at_its_tip() {
    let s = shot(&record(front(), |d| {
        d.arrow([0.0, 0.0, 0.0], [5.0, 0.0, 0.0], Px(10.0));
    }));
    // Its head: from the tip, 50 pixels right of the middle, back 10 pixels and about 4.5 either side.
    assert_eq!(s.alpha(143.0, 102.5), 1.0);
    assert_eq!(s.alpha(143.0, 97.5), 1.0);
    assert_eq!(s.alpha(143.0, 106.0), 0.0);
    assert_eq!(s.alpha(147.5, 100.0), 1.0);
    assert_eq!(s.most(153.0, 100.0), 0.0);
    // The line, a pixel wide, up to it.
    assert!((s.down(120.5, 90, 110, 3) - 1.0).abs() < 0.1);
}

#[test]
fn a_sector_runs_from_its_center_round_its_arc_and_back() {
    let cam = Camera::look_at([0.0, 10.0, 0.0], [0.0, 0.0, 0.0])
        .up([0.0, 0.0, -1.0])
        .fov_deg(90.0);
    let s = shot(&record(cam, |d| {
        d.fill(Color::WHITE)
            .no_stroke()
            .sector([0.0, 0.0, 0.0], World(5.0), 0.0, 90.0);
    }));
    // Seen from above with -z up the page: from the center, out along +x, round to -z (up the page).
    assert_eq!(s.alpha(120.0, 80.0), 1.0);
    assert_eq!(s.alpha(80.0, 80.0), 0.0);
    assert_eq!(s.alpha(120.0, 120.0), 0.0);
    assert_eq!(s.alpha(140.0, 60.0), 0.0, "past its arc");
    let quarter = 2500.0 * std::f32::consts::PI / 4.0;
    assert!((s.area() / quarter - 1.0).abs() < 0.01, "{}", s.area());
}

#[test]
fn nothing_is_drawn_through_a_camera_that_cant_see() {
    let mut cam = front();
    cam.target = cam.eye;
    let v = record(cam, |d| {
        d.segment([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    });
    assert!(drawn(&v).is_empty());
    let v = record(front().fov_deg(f32::NAN), |d| {
        d.segment([0.0, 0.0, 0.0], [1.0, 1.0, 0.0]);
    });
    assert!(drawn(&v).is_empty());
}

#[test]
fn a_view_drawn_on_many_threads_is_the_one_drawn_on_one() {
    // Solids, lines, a fill and dashes across many bands, some bands with nothing in them.
    let cam = Camera::orbit([0.0, 0.0, 0.0], 35.0, 25.0, 9.0).fov_deg(60.0);
    let v = record(cam, |d| {
        d.no_stroke()
            .fill(Color::BLACK.with_alpha(0.3))
            .disc([0.0, -2.0, 0.0], World(4.0))
            .normal([0.0, 1.0, 0.0]);
        d.fill(Color::from_hex(0x3a7bd5)).sphere([0.0; 3], World(1.5));
        d.fill(Color::WHITE)
            .capsule([-2.0, 0.0, 0.0], [2.0, 1.0, 0.0], World(0.3));
        d.no_fill()
            .stroke(Stroke::px(2.0).dash(Px(6.0), Px(4.0)))
            .ring([0.0; 3], World(3.0));
        d.stroke(Stroke::px(1.5)).segment([-3.0, -3.0, 0.0], [3.0, 3.0, 0.0]);
    });
    let tall = Rect {
        x: 0.0,
        y: 0.0,
        w: 300.0,
        h: 420.0,
    };
    let pieces = v.pieces();
    let r = Render3d::new(0, pieces, v.camera, tall, 1.0, 4).unwrap();
    let one = raster::draw_on(&r, &crate::jobs::Serial, 1);
    assert!(one.chunks(4).filter(|p| p[3] > 0).count() > 1000);
    for jobs in [
        &crate::jobs::Scoped(4) as &dyn crate::jobs::Jobs,
        &crate::jobs::Scoped(3),
        &crate::jobs::Scoped(16),
    ] {
        assert!(
            raster::draw_on(&r, jobs, 1) == one,
            "{} threads drew other pixels",
            jobs.threads()
        );
    }
}

#[test]
fn a_small_view_is_drawn_on_one_thread_and_the_same_on_many() {
    // A gizmo's worth: a few lines and discs in a 96 pixel box.
    let v = record(front(), |d| {
        for (to, hex) in [
            ([4.0, 0.0, 0.0], 0xe5484d),
            ([0.0, 4.0, 0.0], 0x46a758),
            ([0.0, 0.0, 4.0], 0x3e63dd),
        ] {
            let color = Color::from_hex(hex);
            d.no_fill()
                .stroke(Stroke::px(2.5).color(color))
                .arrow([0.0; 3], to, Px(8.0));
            d.no_stroke().fill(color).disc(to, Px(7.0)).facing_camera();
        }
    });
    let small = Rect {
        x: 0.0,
        y: 0.0,
        w: 96.0,
        h: 96.0,
    };
    let pieces = v.pieces();
    let r = Render3d::new(0, pieces, v.camera, small, 1.0, 4).unwrap();
    let one = raster::draw_on(&r, &crate::jobs::Serial, 1);
    assert!(one.chunks(4).filter(|p| p[3] > 0).count() > 100);
    // Split as finely as it goes, then as it's drawn: on one thread, too little for more.
    for least in [1, raster::WORK_A_THREAD] {
        assert!(
            raster::draw_on(&r, &crate::jobs::Scoped(8), least) == one,
            "split for {least} drew other pixels"
        );
    }
    let (w, h) = r.size();
    let work = (w * h * 4) as usize;
    assert_eq!(raster::threads_for(8, work, 3, raster::WORK_A_THREAD), 1);
    assert_eq!(raster::threads_for(8, 0, 0, raster::WORK_A_THREAD), 1);
    assert_eq!(
        raster::threads_for(8, 40 * raster::WORK_A_THREAD, 43, raster::WORK_A_THREAD),
        8
    );
    assert_eq!(
        raster::threads_for(4, 40 * raster::WORK_A_THREAD, 43, raster::WORK_A_THREAD),
        4
    );
    assert_eq!(
        raster::threads_for(16, 40 * raster::WORK_A_THREAD, 3, raster::WORK_A_THREAD),
        3
    );
}

#[test]
fn flat_shapes_with_no_solids_round_draw_as_those_tested_against_them() {
    // Where a band holds no solid, flat shapes skip the depth test: the pixels away from a solid are those drawn
    // with one in the band, testing its depth.
    let flats = |d: &mut Draw3d<'_>| {
        d.no_stroke()
            .fill(Color::from_hex(0x3a7bd5).with_alpha(0.4))
            .disc([0.0; 3], World(6.0))
            .normal([0.0, 0.0, 1.0]);
        d.no_fill()
            .stroke(Stroke::px(2.0).color(Color::WHITE.with_alpha(0.7)))
            .ring([0.0; 3], World(8.0))
            .normal([0.0, 0.0, 1.0]);
        d.stroke(Stroke::px(3.0)).segment([-9.0, -4.0, 0.0], [9.0, 6.0, 0.0]);
    };
    let ball = |d: &mut Draw3d<'_>| {
        d.no_stroke().fill(Color::WHITE).sphere([-8.5, 8.5, -1.0], World(0.6));
    };
    let alone = shot(&record(front(), flats));
    let with = shot(&record(front(), |d| {
        flats(d);
        ball(d);
    }));
    let solid = shot(&record(front(), ball));
    let mut compared = 0;
    for (at, color) in alone.pixels() {
        if solid.most(at[0], at[1]) > 0.0 {
            continue;
        }
        assert_eq!(color, with.at(at[0], at[1]), "at {at:?}");
        compared += 1;
    }
    assert!(compared > 10_000 && alone.pixels().filter(|(_, c)| c[3] > 0.0).count() > 2_000);
}

#[test]
fn a_floor_under_the_camera_is_cut_to_the_view() {
    // A disc 80 units across with the camera a unit above it: past the box's edges it would run tens of thousands
    // of pixels. Its image is kept to the box, and covers what it did there.
    let cam = Camera::orbit([0.0, 0.0, 6.0], 0.0, 12.0, 6.0).fov_deg(70.0).near(0.5);
    let wide = Rect {
        x: 0.0,
        y: 0.0,
        w: 440.0,
        h: 150.0,
    };
    let v = record(cam, |d| {
        d.pick(1).no_stroke().fill(Color::WHITE).disc([0.0; 3], World(80.0));
        d.pick(2).no_fill().stroke(Stroke::px(2.0)).grid(
            [-40.0, 0.0, -40.0],
            [4.0, 0.0, 0.0],
            [0.0, 0.0, 4.0],
            [20, 20],
        );
    });
    let s = shot_in(&v, wide);
    let [x0, y0, x1, y1] = s.cover;
    assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= 440.0 && y1 <= 150.0, "{:?}", s.cover);
    // Below the horizon is floor; above it isn't.
    assert_eq!(s.alpha(220.0, 140.0), 1.0);
    assert_eq!(s.alpha(220.0, 10.0), 0.0);
    assert!(v.pick(wide, [220.0, 140.0], 0.0).is_some());
    assert!(v.pick(wide, [20.0, 145.0], 0.0).is_some());
    assert_eq!(v.pick(wide, [220.0, 10.0], 0.0), None);
}

#[test]
fn a_fill_reaching_far_past_the_box_covers_what_it_should_in_it() {
    // A triangle with corners far off two sides.
    let cam = front();
    let corners = [[-300.0, -30.0, 0.0], [40.0, 300.0, 0.0], [9.0, -9.0, 0.0]];
    let v = record(cam, |d| {
        d.fill(Color::WHITE).no_stroke().polygon(&corners);
    });
    let s = shot(&v);
    let p = corners.map(|c| v.project(BOX, c).unwrap());
    // How far point `q` is inside the triangle (negative outside), in pixels, the triangle wound `sign`.
    let inside = |q: Point, sign: f32| {
        (0..3)
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % 3]);
                let d = [b[0] - a[0], b[1] - a[1]];
                sign * ((q[0] - a[0]) * d[1] - (q[1] - a[1]) * d[0]) / d[0].hypot(d[1])
            })
            .fold(f32::INFINITY, f32::min)
    };
    let a = (p[1][0] - p[0][0]) * (p[2][1] - p[0][1]) - (p[1][1] - p[0][1]) * (p[2][0] - p[0][0]);
    let sign = -a.signum();
    let mut checked = 0;
    for y in (0..200).step_by(7) {
        for x in (0..200).step_by(7) {
            let q = [x as f32 + 0.5, y as f32 + 0.5];
            let k = inside(q, sign);
            if k.abs() > 1.5 {
                assert_eq!(s.alpha(q[0], q[1]), if k > 0.0 { 1.0 } else { 0.0 }, "at {q:?}");
                checked += 1;
            }
        }
    }
    assert!(checked > 700);
}

/// A pixel's color with its alpha taken out.
fn straight(c: [f32; 4]) -> [f32; 3] {
    [c[0] / c[3], c[1] / c[3], c[2] / c[3]]
}

fn brightness(c: [f32; 4]) -> f32 {
    straight(c).iter().sum()
}

#[test]
fn a_translucent_sphere_is_shaded_round_its_highlight() {
    let s = shot(&record(front(), |d| {
        d.fill(Color::rgba(0.2, 0.5, 0.9, 0.5)).no_stroke();
        d.sphere([0.0, 0.0, 0.0], World(2.0));
    }));
    // Its outline is where the cone from the eye touches it: f·r / sqrt(d² − r²) pixels round.
    let r = 100.0 * 2.0 / 96f32.sqrt();
    for (p, c) in s.pixels().filter(|(_, c)| c[3] > 0.0) {
        assert!((p[0] - 100.0).hypot(p[1] - 100.0) < r + 1.0, "{p:?}");
        // Its front alone: never more than its alpha.
        assert!(c[3] <= 0.51, "{p:?} {c:?}");
    }
    assert!((s.alpha(100.5, 100.5) - 0.5).abs() < 0.01);
    assert!(
        (s.area() / (std::f32::consts::PI * r * r) - 0.5).abs() < 0.02,
        "{}",
        s.area()
    );
    // Lit from above, left and in front: brighter up and left of its middle than down and right.
    assert!(brightness(s.at(93.0, 93.0)) > brightness(s.at(107.0, 107.0)) + 0.3);
}

#[test]
fn a_translucent_sphere_off_to_the_side_covers_the_ellipse_it_projects_to() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(1.0, 1.0, 1.0, 0.5)).no_stroke();
        d.sphere([6.0, -3.0, 2.0], World(1.5));
    });
    let s = shot(&v);
    let c = v.project(BOX, [6.0, -3.0, 2.0]).unwrap();
    assert!((s.alpha(c[0], c[1]) - 0.5).abs() < 0.01);
    // A sphere seen off the axis is an ellipse longer toward the middle than across.
    let [l, t, r, b] = s.ink();
    assert!(r - l > b - t, "{:?}", s.ink());
}

#[test]
fn a_light_from_behind_leaves_a_translucent_sphere_dark_and_one_round_the_eye_is_not_drawn() {
    let s = shot(&record(front(), |d| {
        d.fill(Color::rgba(1.0, 1.0, 1.0, 0.5))
            .no_stroke()
            .light([0.0, 0.0, -1.0]);
        d.sphere([0.0, 0.0, 0.0], World(2.0));
        d.sphere([0.0, 0.0, 9.5], World(1.0));
    }));
    // Only the ambient light reaches what the camera sees.
    for (p, c) in s.pixels().filter(|(_, c)| c[3] > 0.2) {
        assert!(straight(c).iter().all(|&v| v < 0.36), "{p:?} {c:?}");
    }
    assert_eq!(s.alpha(190.0, 10.0), 0.0);
}

#[test]
fn a_sphere_is_picked_inside_its_outline() {
    let v = record(front(), |d| {
        d.fill(Color::WHITE).pick(7);
        d.sphere([0.0, 0.0, 0.0], World(2.0));
    });
    assert_eq!(v.pick(BOX, [110.0, 95.0], 0.0), Some(7));
    assert_eq!(v.pick(BOX, [119.5, 100.0], 0.0), Some(7));
    assert_eq!(v.pick(BOX, [121.5, 100.0], 0.0), None);
}

#[test]
fn a_translucent_capsule_covers_both_ends_and_its_sides_and_is_shaded_across() {
    let v = record(front(), |d| {
        d.fill(Color::rgba(0.9, 0.4, 0.2, 0.5)).pick(3);
        d.capsule([-3.0, 0.0, 0.0], [3.0, 0.0, 0.0], World(1.0));
    });
    // Its middle, its ends' caps and just past them.
    assert_eq!(v.pick(BOX, [100.0, 105.0], 0.0), Some(3));
    assert_eq!(v.pick(BOX, [138.0, 100.0], 0.0), Some(3));
    assert_eq!(v.pick(BOX, [100.0, 115.0], 0.0), None);
    assert_eq!(v.pick(BOX, [145.0, 100.0], 0.0), None);
    let s = shot(&v);
    assert!((s.alpha(138.0, 100.0) - 0.5).abs() < 0.01);
    assert_eq!(s.alpha(100.0, 115.0), 0.0);
    // Lit from above: brighter along its top than its bottom.
    assert!(brightness(s.at(100.0, 92.0)) > brightness(s.at(100.0, 108.0)) + 0.2);
}

/// A view through `camera` recording with a text engine of the built-in font.
pub(super) fn with_text(camera: Camera, f: impl FnOnce(&mut Draw3d<'_>)) -> View3d {
    let mut engine = crate::text::TextEngine::new();
    let choice = engine.choose(&["sans-serif".into()], 400, FontStyle::Normal);
    let mut v = View3d::new(camera);
    v.add_with(Some(Letters::new(&mut engine, choice)), f);
    v
}

#[test]
fn text_faces_the_camera_centered_on_its_point_and_sitting_on_its_baseline() {
    let s = shot(&with_text(front(), |d| {
        d.fill(Color::WHITE).no_stroke();
        d.text([0.0; 3], "HI", Px(20.0));
    }));
    let [l, t, r, b] = s.ink();
    // Centered across the box's middle, its baseline through it, capitals about 0.73 em tall.
    assert!(((l + r) / 2.0 - 100.0).abs() < 1.5, "{l} {r}");
    assert!((b - 100.0).abs() < 0.6, "{b}");
    assert!((100.0 - t - 14.5).abs() < 1.1, "{t}");
}

#[test]
fn text_in_world_units_shrinks_with_distance_and_in_pixels_does_not() {
    // How tall "H" is drawn, big enough that a pixel either way doesn't count for much.
    let tall = |z: f32, size: Length| {
        let v = with_text(front(), |d| {
            d.fill(Color::WHITE).no_stroke();
            d.text([0.0, 0.0, z], "H", size);
        });
        let [_, t, _, b] = shot(&v).ink();
        b - t
    };
    // A unit at the origin's depth is 10 pixels, so 8 units of em is the same as 80 pixels there: capitals
    // about 58 pixels tall.
    let px = tall(0.0, Px(80.0));
    assert!((px - 58.0).abs() <= 1.0, "{px}");
    assert!((tall(0.0, World(8.0)) - px).abs() <= 1.0);
    assert!((tall(-10.0, World(8.0)) * 2.0 - px).abs() <= 2.0);
    assert!((tall(-10.0, Px(80.0)) - px).abs() <= 1.0);
}

#[test]
fn text_laid_along_a_plane_turns_with_it() {
    let width = |across: Vec3, up: Vec3| {
        let v = with_text(front(), |d| {
            d.fill(Color::WHITE).no_stroke();
            d.text([0.0; 3], "HHH", Px(20.0)).along(across, up);
        });
        let [l, _, r, _] = shot(&v).ink();
        r - l
    };
    let flat = width([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let facing = width([1.0, 0.0, 0.0], [0.0, 2.0, 0.0]);
    assert!((flat - facing).abs() < 1.01, "{flat} {facing}");
    // Turned 60 degrees about y, it's half as wide.
    let turned = width([0.5, 0.0, -0.75f32.sqrt()], [0.0, 1.0, 0.0]);
    assert!((turned / flat - 0.5).abs() < 0.05, "{turned} {flat}");
    // Directions that don't span a plane leave it facing the camera.
    assert!((width([1.0, 0.0, 0.0], [3.0, 0.0, 0.0]) - flat).abs() < 1.01);
}

#[test]
fn text_is_picked_anywhere_in_its_box_and_without_an_engine_draws_nothing() {
    let v = with_text(front(), |d| {
        d.pick(4);
        d.text([0.0; 3], "H H", Px(20.0));
    });
    // The space between the letters picks it; above them doesn't.
    assert_eq!(v.pick(BOX, [100.0, 95.0], 0.0), Some(4));
    assert_eq!(v.pick(BOX, [100.0, 80.0], 0.0), None);
    let v = record(front(), |d| {
        d.fill(Color::WHITE);
        d.text([0.0; 3], "H", Px(20.0)).along([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    });
    assert!(v.shapes().is_empty() && drawn(&v).is_empty());
}

#[test]
fn a_line_behind_a_ball_is_faded_where_the_ball_hides_it() {
    // How much green crosses column `x`: a pixel wide line's share.
    let line = |z: f32, stroke: Stroke| {
        shot(&black_ball(front(), |d| {
            d.no_fill()
                .stroke(stroke.color(GREEN))
                .segment([-5.0, 0.0, z], [5.0, 0.0, z]);
        }))
    };
    let green = |s: &Shot, x: f32| s.down(x, 90, 110, 1);
    // The ball's outline is 100·2/√96 pixels round the middle.
    let r = 200.0 / 96f32.sqrt();
    let s = line(-5.0, Stroke::px(1.0));
    for x in [100.5, 100.0 - r + 2.0, 100.0 + r - 2.0] {
        assert!((green(&s, x) - HIDDEN).abs() < 0.05, "{x}: {}", green(&s, x));
    }
    for x in [72.5, 100.0 - r - 2.0, 100.0 + r + 2.0] {
        assert!((green(&s, x) - 1.0).abs() < 0.05, "{x}: {}", green(&s, x));
    }
    // In front of the ball, it's whole; told to, it's left out or drawn as in sight.
    assert!((green(&line(5.0, Stroke::px(1.0)), 100.5) - 1.0).abs() < 0.05);
    assert!(green(&line(-5.0, Stroke::px(1.0).hidden(0.0)), 100.5) < 0.01);
    assert!((green(&line(-5.0, Stroke::px(1.0).hidden(1.0)), 100.5) - 1.0).abs() < 0.05);
}

#[test]
fn a_ring_round_a_ball_fades_its_far_side_and_an_outline_hides_nothing() {
    let camera = Camera::look_at([0.0, 6.0, 10.0], [0.0; 3]).fov_deg(60.0);
    let ring = |d: &mut Draw3d<'_>| {
        d.no_fill()
            .stroke(Stroke::px(1.0).color(GREEN))
            .ring([0.0; 3], World(2.0));
    };
    let v = black_ball(camera, ring);
    let s = shot(&v);
    // How much green round where scene point `p` is drawn.
    let green = |s: &Shot, p: Vec3| {
        let c = v.project(BOX, p).unwrap();
        (-3..=3)
            .flat_map(|i| (-3..=3).map(move |j| (i, j)))
            .map(|(i, j)| s.at(c[0] + i as f32, c[1] + j as f32)[1])
            .sum::<f32>()
    };
    // The near side is in sight, the far side behind the ball.
    let (near, far) = (green(&s, [0.0, 0.0, 2.0]), green(&s, [0.0, 0.0, -2.0]));
    assert!(near > 4.0, "{near}");
    assert!((far / near - HIDDEN).abs() < 0.1, "{far} {near}");
    // An outline alone (no fill) hides nothing.
    let s = shot(&record(camera, |d| {
        d.no_fill()
            .stroke(Stroke::px(1.0).color(RED))
            .sphere([0.0; 3], World(2.0));
        ring(d);
    }));
    let far = green(&s, [0.0, 0.0, -2.0]);
    assert!((far / near - 1.0).abs() < 0.15, "{far} {near}");
}

#[test]
fn a_capsule_hides_a_line_behind_it() {
    let s = shot(&record(front(), |d| {
        d.light([0.0, 0.0, -1.0]);
        d.no_stroke()
            .fill(Color::rgba(0.0, 0.0, 0.0, 1.0))
            .capsule([-1.0, -3.0, 0.0], [1.0, 3.0, 0.0], World(1.0));
        d.no_fill()
            .stroke(Stroke::px(1.0).color(GREEN))
            .segment([-5.0, 0.0, -5.0], [5.0, 0.0, -5.0]);
    }));
    let green = |x: f32| s.down(x, 90, 110, 1);
    assert!((green(100.5) - HIDDEN).abs() < 0.05, "{}", green(100.5));
    assert!((green(75.5) - 1.0).abs() < 0.05, "{}", green(75.5));
}

/// A hut, a post, a patch of ground and a path to it.
fn hut(d: &mut Draw3d<'_>) {
    let ground = Mesh::new(
        vec![
            [-6.0, -3.0, -3.0],
            [6.0, -3.0, -3.0],
            [6.0, -3.0, 3.0],
            [-6.0, -3.0, 3.0],
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    );
    d.no_stroke().fill(Color::from_hex(0x3f7a4a)).mesh(&Arc::new(ground));
    d.fill(Color::WHITE).block([0.0, -1.0, 0.0], [4.0, 4.0, 2.0]);
    d.fill(Color::from_hex(0xf4a259)).sphere([4.0, 0.0, 0.0], World(1.0));
    d.stroke(Stroke::world(0.2).color(Color::BLACK))
        .segment([-6.0, -2.0, 2.0], [6.0, -2.0, 2.0]);
}

#[test]
fn a_model_draws_what_its_shapes_do_moved_and_stretched() {
    let camera = Camera::look_at([3.0, 4.0, 16.0], [0.0; 3]);
    let model = Model3d::record(hut);
    assert_eq!(model, Model3d::record(hut));
    let [lo, hi] = model.bounds();
    assert!(lo[1] == -3.0 && hi[1] == 1.0 && (-6.5..=-6.0).contains(&lo[0]) && (6.0..=6.5).contains(&hi[0]));
    let own = shot(&record(camera, hut));
    let placed = shot(&record(camera, |d| {
        d.model(&model);
    }));
    assert!(own.area() > 1000.0);
    assert_eq!(own.px, placed.px);

    // Twice as wide and half as high, up two: the box's corners say where.
    let moved = record(front(), |d| {
        d.model(&model).at([0.0, 2.0, 0.0]).stretch([1.0, 0.5, 1.0]);
    });
    let by_hand = record(front(), |d| {
        d.fill(Color::WHITE).block([0.0, 1.5, 0.0], [4.0, 2.0, 2.0]);
    });
    let (a, b) = (shot(&moved), shot(&by_hand));
    for (x, y) in [(82.0, 77.0), (100.0, 85.0), (118.0, 93.0)] {
        assert!(b.alpha(x, y) > 0.9 && a.at(x, y)[0] > 0.2, "{x} {y}");
    }
    assert!(a.blank() == b.blank() && a.alpha(100.0, 70.0) == 0.0);
}

#[test]
fn a_faded_model_shows_what_is_behind_it_and_a_gone_one_draws_nothing() {
    let model = Model3d::record(|d| {
        d.no_stroke().fill(Color::WHITE).block([0.0; 3], [8.0, 8.0, 1.0]);
        // Behind its front: a faded model's own solids hide each other.
        d.fill(Color::from_hex(0xff0000))
            .block([0.0, 0.0, -3.0], [4.0, 4.0, 1.0]);
    });
    let faded = |opacity: f32| {
        shot(&record(front(), |d| {
            d.model(&model).fade(opacity);
        }))
    };
    let (whole, half) = (faded(1.0), faded(0.5));
    assert!(whole.alpha(100.0, 100.0) > 0.99);
    let c = half.at(100.0, 100.0);
    assert!((c[3] - 0.5).abs() < 0.02, "{c:?}");
    assert!((c[0] - c[1]).abs() < 0.02, "the block behind shows through: {c:?}");
    assert!(faded(0.0).blank());
    let mirrored = record(front(), |d| {
        d.model(&model).stretch([-1.0, 1.0, 1.0]);
    });
    assert!(shot(&mirrored).blank());
}

/// Whichever of its shapes is nearer, and whichever kind it is.
#[test]
fn a_faded_model_is_its_near_side_alone() {
    // Lit from behind, so each shape is one color.
    let model = |ball: f32| {
        Model3d::record(move |d| {
            d.light([0.0, 0.0, -1.0]).no_stroke();
            d.fill(Color::WHITE).block([0.0; 3], [8.0, 8.0, 1.0]);
            d.fill(RED).sphere([0.0, 0.0, ball], World(1.5));
        })
    };
    let (front_ball, back_ball) = (model(3.0), model(-3.0));
    let middle = |f: &dyn Fn(&mut Draw3d<'_>)| shot(&record(front(), |d| f(d))).at(100.0, 100.0);
    let ball = middle(&|d| {
        d.model(&front_ball).fade(0.5);
    });
    assert!(
        (ball[3] - 0.5).abs() < 0.02,
        "the wall shows through the ball: {ball:?}"
    );
    assert!(
        ball[0] > 0.1 && ball[1] < 0.02,
        "the wall shows through the ball: {ball:?}"
    );
    let wall = middle(&|d| {
        d.model(&back_ball).fade(0.5);
    });
    assert!(
        (wall[3] - 0.5).abs() < 0.02,
        "the ball shows through the wall: {wall:?}"
    );
    assert!(
        (wall[0] - wall[1]).abs() < 0.02,
        "the ball shows through the wall: {wall:?}"
    );
    // One recorded before it, and behind it, does.
    let both = middle(&|d| {
        d.model(&back_ball).at([0.0, 0.0, -6.0]).fade(0.5);
        d.model(&front_ball).fade(0.5);
    });
    assert!((both[3] - 0.75).abs() < 0.02, "{both:?}");
}

#[test]
fn a_line_in_units_is_never_thinner_than_its_least_width() {
    let line = |far: f32| {
        let v = record(Camera::look_at([0.0, 0.0, far], [0.0; 3]).fov_deg(90.0), |d| {
            d.stroke(Stroke::world(1.0).at_least(3.0).color(Color::WHITE))
                .segment([-1000.0, 0.0, 0.0], [1000.0, 0.0, 0.0]);
        });
        shot(&v).down(100.0, 60, 140, 3)
    };
    // A unit is 10 pixels from 10 units off, and a tenth of one from a thousand.
    assert!((line(10.0) - 10.0).abs() < 0.3, "{}", line(10.0));
    assert!((line(1000.0) - 3.0).abs() < 0.3, "{}", line(1000.0));
}

#[test]
fn a_mesh_reaching_behind_the_eye_is_cut_and_picked_where_it_shows() {
    let mesh = Arc::new(Mesh::new(
        vec![
            [-50.0, -2.0, 40.0],
            [50.0, -2.0, 40.0],
            [0.0, -2.0, -200.0],
            [0.0, 0.0, 0.0],
        ],
        // The last names a point there isn't.
        vec![[0, 1, 2], [0, 1, 9]],
    ));
    assert_eq!(mesh.triangles().len(), 1);
    let v = record(front(), |d| {
        d.no_stroke().fill(Color::WHITE).pick(7).mesh(&mesh);
    });
    let s = shot(&v);
    assert!(s.alpha(100.0, 180.0) > 0.99 && s.alpha(100.0, 90.0) == 0.0);
}

#[test]
fn models_out_of_sight_are_left_out() {
    let model = Model3d::record(hut);
    let v = record(front(), |d| {
        for x in [-100.0, 0.0, 100.0] {
            d.model(&model).at([x, 0.0, 0.0]);
        }
        d.model(&model).at([0.0, 0.0, 30.0]);
    });
    let pieces = v.pieces();
    let r = Render3d::new(0, pieces.clone(), front(), BOX, 1.0, 4).unwrap();
    let seen = model::sighted(&pieces, &r.frame().unwrap());
    assert_eq!(seen.iter().map(|m| m.nth).collect::<Vec<_>>(), [1]);
}

/// A house of two rooms, each picked by itself: a red one to the left and a wider white one to the right.
fn rooms(d: &mut Draw3d<'_>) {
    d.no_stroke().fill(Color::from_hex(0xff0000));
    d.pick(1).block([-3.0, 0.0, 0.0], [2.0, 4.0, 2.0]);
    d.fill(Color::WHITE);
    d.pick(2).block([2.0, 0.0, 0.0], [4.0, 4.0, 2.0]);
}

/// Whether two pictures are the same but for rounding.
fn same(a: &Shot, b: &Shot) -> bool {
    let apart = |k: usize| {
        let (x, y) = ((k % 200) as f32 + 0.5, (k / 200) as f32 + 0.5);
        let (a, b) = (a.at(x, y), b.at(x, y));
        (0..4).any(|c| (a[c] - b[c]).abs() > 0.012)
    };
    // A sample on an edge may go either way.
    (0..200 * 200).filter(|&k| apart(k)).count() < 12
}

#[test]
fn a_turned_model_is_where_its_shapes_would_be_and_lit_there() {
    let model = Model3d::record(rooms);
    let up = [0.0, 1.0, 0.0];
    // To the left, seen from above.
    let (sin, cos) = 40f32.to_radians().sin_cos();
    let by_hand = record(Camera::look_at([2.0, 9.0, 15.0], [0.0; 3]), |d| {
        let across = |x: f32| [1.0 + x * cos, 0.5, -x * sin];
        d.no_stroke().fill(Color::from_hex(0xff0000));
        d.block(across(-6.0), [4.0, 4.0, 2.0]).along([cos, 0.0, -sin], up);
        d.fill(Color::WHITE)
            .block(across(4.0), [8.0, 4.0, 2.0])
            .along([cos, 0.0, -sin], up);
    });
    let by_hand = shot(&by_hand);
    let placed = |f: &dyn Fn(&mut Draw3d<'_>)| shot(&record(Camera::look_at([2.0, 9.0, 15.0], [0.0; 3]), f));
    let turned = placed(&|d| {
        d.model(&model)
            .at([1.0, 0.5, 0.0])
            .turn(up, 40.0)
            .stretch([2.0, 1.0, 1.0]);
    });
    assert!(by_hand.area() > 2000.0 && same(&by_hand, &turned));
    // In two turns, one of them inside another model.
    let within = Model3d::record(|d| {
        d.model(&model).turn(up, 15.0).stretch([2.0, 1.0, 1.0]);
    });
    let twice = placed(&|d| {
        d.model(&within).at([1.0, 0.5, 0.0]).turn(up, 10.0).turn(up, 15.0);
    });
    assert!(same(&by_hand, &twice));
    // And as a node of a scene.
    use super::scene::{Scene, Shape, Transform};
    let mut scene = Scene::new();
    scene.set_light(LIGHT);
    let node = scene.add(Shape::model(&model));
    let at = Transform::translate([1.0, 0.5, 0.0])
        .rotate(up, 40.0)
        .scale3([2.0, 1.0, 1.0]);
    assert!(scene.set_transform(node, at).changed());
    let node = placed(&|d| scene.record(d, &|_| None));
    assert!(same(&by_hand, &node));
}

#[test]
fn a_model_is_picked_whole_or_by_what_is_in_it() {
    let model = Model3d::record(rooms);
    let pick = |f: &dyn Fn(&mut Draw3d<'_>), x: f32, y: f32| record(front(), f).pick(BOX, [x, y], 3.0);
    let whole = |d: &mut Draw3d<'_>| {
        d.pick(9).model(&model);
    };
    assert_eq!(pick(&whole, 70.0, 100.0), Some(9));
    assert_eq!(pick(&whole, 120.0, 100.0), Some(9));
    assert_eq!(pick(&whole, 85.0, 100.0), None, "between the rooms");
    let rooms = |d: &mut Draw3d<'_>| {
        d.model(&model);
    };
    assert_eq!(pick(&rooms, 70.0, 100.0), Some(1));
    assert_eq!(pick(&rooms, 120.0, 100.0), Some(2));
    // Half round, the rooms change sides; in another model, and stretched too.
    let within = Model3d::record(|d| {
        d.model(&model).turn([0.0, 1.0, 0.0], 180.0).stretch([1.0, 0.5, 1.0]);
    });
    let turned = |d: &mut Draw3d<'_>| {
        d.model(&within);
    };
    assert_eq!(pick(&turned, 130.0, 100.0), Some(1));
    assert_eq!(pick(&turned, 80.0, 100.0), Some(2));
    assert_eq!(pick(&turned, 130.0, 85.0), None, "over it, now it's half as high");
    // The nearest solid, whichever was recorded last; and what's drawn over it since.
    let behind = |d: &mut Draw3d<'_>| {
        d.model(&model);
        d.no_stroke()
            .fill(Color::WHITE)
            .pick(3)
            .sphere([-3.0, 0.0, -6.0], World(2.0));
    };
    assert_eq!(pick(&behind, 70.0, 100.0), Some(1));
    let over = |d: &mut Draw3d<'_>| {
        d.model(&model);
        d.no_fill()
            .stroke(Stroke::px(2.0).color(Color::BLACK))
            .pick(4)
            .segment([-5.0, 0.0, 2.0], [5.0, 0.0, 2.0]);
    };
    assert_eq!(pick(&over, 70.0, 100.0), Some(4));
}

#[test]
fn a_transform_places_a_model_as_turning_and_stretching_it_does() {
    let axis = [0.3, 1.0, -0.2];
    let by = Transform::translate([1.0, 0.0, 0.5])
        .rotate(axis, 30.0)
        .scale3([1.0, 2.0, 0.5]);
    let model = Model3d::record(|d| {
        d.segment([0.0; 3], [1.0; 3]);
    });
    let mut view = View3d::new(Camera::orbit([0.0; 3], 0.0, 0.0, 9.0));
    view.record(|d| {
        d.model(&model).fade(0.5).placed(by);
        d.model(&model)
            .at([1.0, 0.0, 0.5])
            .stretch([1.0, 2.0, 0.5])
            .turn(axis, 30.0)
            .fade(0.5);
        // One that isn't finite leaves it where it was.
        d.model(&model).at([1.0; 3]).placed(Transform::translate([f32::NAN; 3]));
    });
    let places: Vec<Placement> = (view.shapes().iter())
        .filter_map(|s| match &s.geometry {
            Geometry::Model { place, .. } => Some(*place),
            _ => None,
        })
        .collect();
    for (a, b) in places[0].floats().iter().zip(places[1].floats()) {
        assert!((a - b).abs() < 1e-5, "{:?} and {:?}", places[0], places[1]);
    }
    assert_eq!(places[2].at, [1.0; 3]);
}

#[test]
fn whats_on_top_is_drawn_and_picked_over_what_is_in_front_of_it() {
    let red = Color::from_hex(0xff0000);
    let green = Color::from_hex(0x00ff00);
    let view = |on_top: bool| {
        let mut v = View3d::new(front());
        v.record(|d| {
            d.no_stroke().fill(red).pick(1).sphere([0.0; 3], World(2.0));
            if on_top {
                d.on_top();
            }
            d.fill(green).pick(2).sphere([0.0, 0.0, -5.0], World(1.0));
            // Behind the green one: it hides this, on top or not.
            d.fill(red).pick(3).sphere([0.0, 0.0, -9.0], World(0.5));
            // And back in the scene.
            d.in_scene().fill(green).pick(4).sphere([0.0, 0.0, -3.0], World(1.0));
        });
        v
    };
    let middle = [BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0];
    for (on_top, id, images) in [(false, 1, 1), (true, 2, 2)] {
        let v = view(on_top);
        assert_eq!(v.pick(BOX, middle, 0.0), Some(id));
        let mut cmds = Vec::new();
        v.draw(BOX, &mut cmds);
        assert_eq!(cmds.len(), images);
        // The last image drawn is the one seen in the middle.
        let last = if on_top { v.top_pieces() } else { v.pieces() };
        let [r, g, ..] = shot_of(&v, last, BOX).at(middle[0], middle[1]);
        assert_eq!((r > g, g > r), (!on_top, on_top));
    }
    assert_ne!(view(false), view(true));
}

#[test]
fn a_mesh_draws_in_its_own_colors_with_no_fill() {
    let corners = [[-3.0, -3.0, 0.0], [3.0, -3.0, 0.0], [0.0, 3.0, 0.0]];
    let plain = Arc::new(Mesh::new(corners.to_vec(), vec![[0, 1, 2]]));
    let colored = Arc::new(Mesh::new(corners.to_vec(), vec![[0, 1, 2]]).colors(vec![GREEN; 3]));
    let middle = [BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0 + 5.0];
    let seen = |mesh: &Arc<Mesh>, fill: Option<Color>| {
        let v = record(front(), |d| {
            d.no_stroke();
            if let Some(c) = fill {
                d.fill(c);
            }
            d.mesh(mesh);
            // What comes after has no fill still.
            if fill.is_none() {
                d.sphere([0.0, 0.0, 3.0], World(1.0));
            }
        });
        let [r, g, b, a] = shot(&v).at(middle[0], middle[1]);
        (r > 0.1, g > 0.1, b > 0.1, a > 0.5)
    };
    assert_eq!(seen(&colored, None), (false, true, false, true));
    assert_eq!(seen(&colored, Some(Color::WHITE)), (false, true, false, true));
    assert_eq!(seen(&plain, None), (false, false, false, false));
    assert_eq!(seen(&plain, Some(RED)), (true, false, false, true));
}

#[test]
fn a_grid_is_not_seen_through_what_stands_on_it() {
    let shown = |f: &dyn Fn(&mut Draw3d<'_>)| {
        let v = record(front(), |d| {
            d.no_stroke().fill(RED).sphere([0.0; 3], World(2.0));
            d.no_fill().stroke(Stroke::px(4.0).color(GREEN));
            f(d);
        });
        shot(&v).at(BOX.x + BOX.w / 2.0, BOX.y + BOX.h / 2.0)[1]
    };
    let grid = |d: &mut Draw3d<'_>| {
        d.grid([-4.0, -4.0, -4.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [2, 2]);
    };
    let none = shown(&|_| {});
    assert_eq!(shown(&grid), none, "hidden");
    assert!(
        shown(&|d| _ = d.segment([-4.0, 0.0, -4.0], [4.0, 0.0, -4.0])) > none + 0.05,
        "another line shows"
    );
    let through = |d: &mut Draw3d<'_>| {
        d.grid([-4.0, -4.0, -4.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [2, 2])
            .hidden(0.5);
    };
    assert!(shown(&through) > none + 0.05, "asked to");
}

#[test]
fn a_small_label_is_a_few_hundred_corners() {
    let corners = |text: &str, px: f32| {
        let size = |f: fn(&mut Draw3d<'_>)| {
            let v = with_text(front(), |d| {
                f(d);
                d.text([0.0; 3], text, Px(px));
            });
            let c = flat::chunk(&v.shapes()[0]);
            assert!(!c.index.is_empty() && c.index.len() <= c.verts.len() * 2, "{text}");
            c.verts.len()
        };
        [
            size(|d| _ = d.no_fill().stroke(Stroke::px(3.0).color(Color::BLACK))),
            size(|d| _ = d.no_stroke().fill(Color::WHITE)),
        ]
    };
    // Four a piece of its outline, and four a trapezoid of its inside, which are about as many. They were 22,000 when it was
    // cut across at every height a curve has a point at.
    for text in ["2.00", "12.5\u{b0}", "+0.25, 1.50"] {
        let [outline, inside] = corners(text, 13.0);
        assert!(
            outline < 200 * text.len() && inside < 200 * text.len(),
            "{text}: {outline} {inside}"
        );
    }
    // A large one is drawn finer.
    assert!(corners("2.00", 13.0)[0] < corners("2.00", 64.0)[0]);
}

#[test]
fn a_filled_region_is_covered_once_where_the_nonzero_rule_says() {
    // Any loops, over themselves and each other.
    let mut seed = 7u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as f32 / 65_536.0
    };
    for round in 0..200 {
        let loops: Vec<Vec<[f32; 2]>> = (0..1 + round % 3)
            .map(|_| (0..3 + round % 9).map(|_| [next(), next()]).collect())
            .collect();
        let mut tris = Vec::new();
        flat::nonzero(&loops, &mut tris);
        // Which side of the line from `a` to `b` is `p` on, and how far from it?
        let side = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            (x * (p[1] - a[1]) - y * (p[0] - a[0])) / x.hypot(y).max(1e-9)
        };
        for _ in 0..200 {
            let p = [next(), next()];
            let mut winding = 0;
            let mut near = false;
            for l in &loops {
                for (i, &a) in l.iter().enumerate() {
                    let b = l[(i + 1) % l.len()];
                    let s = side(a, b, p);
                    near |= s.abs() < 1e-3;
                    if (a[1] <= p[1]) != (b[1] <= p[1]) && (s > 0.0) == (b[1] > a[1]) {
                        winding += if b[1] > a[1] { 1 } else { -1 };
                    }
                }
            }
            let covered = tris.chunks(3).filter(|t| {
                let s = [side(t[0], t[1], p), side(t[1], t[2], p), side(t[2], t[0], p)];
                near |= s.iter().any(|s| s.abs() < 1e-5);
                s.iter().all(|s| *s > 0.0) || s.iter().all(|s| *s < 0.0)
            });
            let covered = covered.count();
            assert!(
                near || covered == usize::from(winding != 0),
                "{loops:?} at {p:?}: {covered}, {winding}"
            );
        }
    }
}
