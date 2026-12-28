//! The planet sample, rebuilt on a scene, draws what it drew when its app drew each frame itself: the old drawing,
//! kept here, against the scene's, frame by frame, as the planet turns, a moon is hovered and another picked.

use ruin::view3d::{Color, Draw3d, Geometry, Px, Shape3d, Stroke, Vec3, View3d, World};

use crate::samples::orbits_demo::*;
use crate::samples3d_tests::Page;

/// The planet as the sample drew it each frame before it had a scene: at `time` as `eye` sees it, `hover` the
/// moon under the pointer, `picked` the one picked and `share` its hidden lines' share.
fn draw(d: &mut Draw3d<'_>, time: f32, eye: Vec3, hover: Option<usize>, picked: usize, share: f32) {
    // Stars, far off all round.
    d.no_stroke();
    for i in 0..90u32 {
        let h = |k: u32| {
            // A small integer hash, so the stars scatter rather than fall along a line.
            let mut x = i.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
            x ^= x >> 16;
            x = x.wrapping_mul(0x7feb_352d);
            x ^= x >> 15;
            x = x.wrapping_mul(0x846c_a68b);
            x ^= x >> 16;
            (x >> 8) as f32 / (1u32 << 24) as f32
        };
        let (a, z) = (h(1) * 360.0, h(2) * 2.0 - 1.0);
        let r = (1.0 - z * z).sqrt();
        let (s, c) = a.to_radians().sin_cos();
        d.fill(Color::WHITE.with_alpha(0.25 + 0.5 * h(3)))
            .disc(scale([r * c, z, r * s], 140.0), Px(0.6 + h(4)))
            .facing_camera();
    }
    // The planet and its moons, back to front; each moon's name over it.
    let mut solids: Vec<(f32, Option<usize>)> = vec![(dist(eye, [0.0; 3]), None)];
    for (i, m) in MOONS.iter().enumerate() {
        solids.push((dist(eye, m.at(time)), Some(i)));
    }
    solids.sort_by(|a, b| b.0.total_cmp(&a.0));
    let gold = Color::from_hex(0xf3c969);
    for (_, solid) in solids {
        let Some(i) = solid else {
            d.no_pick().no_stroke().fill(Color::from_hex(0x3f7fb8));
            d.sphere([0.0; 3], World(RADIUS));
            continue;
        };
        let m = &MOONS[i];
        let at = m.at(time);
        d.pick(i as u64).fill(Color::from_hex(m.color));
        if i == picked {
            d.stroke(Stroke::px(2.0).color(gold));
        } else if hover == Some(i) {
            d.stroke(Stroke::px(1.5).color(Color::WHITE.with_alpha(0.8)));
        } else {
            d.no_stroke();
        }
        d.sphere(at, World(m.size));
        let ink = if i == picked {
            gold
        } else {
            Color::WHITE.with_alpha(0.85)
        };
        d.no_stroke()
            .fill(ink)
            .text(add(at, [0.0, m.size + 0.35, 0.0]), m.name, Px(13.0));
        d.no_pick();
    }
    // The lines, after the solids, so their hidden parts are drawn faded over them.
    d.no_fill();
    let axis = [-TILT.to_radians().sin(), TILT.to_radians().cos(), 0.0];
    let e1 = [TILT.to_radians().cos(), TILT.to_radians().sin(), 0.0];
    let grid = |a: f32| Stroke::px(1.0).color(Color::WHITE.with_alpha(a)).hidden(share);
    // Latitudes every 30 degrees, and meridians every 30 turning with the planet.
    d.stroke(grid(0.3));
    for lat in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
        let (s, c) = lat.to_radians().sin_cos();
        d.ring(scale(axis, RADIUS * s), World(RADIUS * c)).normal(axis);
    }
    let spin = 360.0 * time / DAY;
    for k in 0..6 {
        let normal = turn(e1, axis, spin + k as f32 * 30.0);
        d.ring([0.0; 3], World(RADIUS)).normal(normal);
    }
    // The rings, in the planet's plane.
    for (r, w, a) in [(1.4, 2.5, 0.3), (1.55, 4.0, 0.55), (1.72, 3.0, 0.45), (1.86, 1.5, 0.3)] {
        d.stroke(
            Stroke::px(w)
                .color(Color::from_hex(0xe8d3a8).with_alpha(a))
                .hidden(share),
        )
        .ring([0.0; 3], World(RADIUS * r))
        .normal(axis);
    }
    // The orbits, the picked one brighter.
    for (i, m) in MOONS.iter().enumerate() {
        let (_, n) = m.plane();
        let stroke = if i == picked {
            Stroke::px(1.5).color(gold.with_alpha(0.9))
        } else {
            Stroke::px(1.0)
                .color(Color::from_hex(0x8fb8e8).with_alpha(0.45))
                .dash(Px(5.0), Px(4.0))
        };
        d.stroke(stroke.hidden(share))
            .ring([0.0; 3], World(m.orbit * RADIUS))
            .normal(n);
    }
}

/// Whether the shapes match, their points to rounding: the scene turns the meridians by a transform where the old
/// drawing turned each, so they agree to the last few bits, not every bit. Picks are the scene's nodes, not the
/// moons' numbers, so only which shapes are picked is compared.
fn same(a: &[Shape3d], b: &[Shape3d]) -> Result<(), String> {
    if a.len() != b.len() {
        return Err(format!("{} shapes, not {}", a.len(), b.len()));
    }
    for (i, (a, b)) in a.iter().zip(b).enumerate() {
        let (sa, sb) = (format!("{:?}", start(a)), format!("{:?}", start(b)));
        let near = numbers(&sa)
            .zip(numbers(&sb))
            .all(|(x, y)| (x - y).abs() <= 1e-4 * (1.0 + x.abs()));
        let shape = numbers(&sa).count() == numbers(&sb).count() && words(&sa) == words(&sb);
        if !(near && shape) || a.fill != b.fill || a.stroke != b.stroke || a.pick.is_some() != b.pick.is_some() {
            return Err(format!("shape {i}:\n{a:?}\n{b:?}"));
        }
    }
    Ok(())
}

/// Its geometry, a whole solid ring's start taken out: the scene's meridians start where their group's turn takes
/// them, the old ones always from +x, and where a whole ring with no dashes starts doesn't show.
fn start(s: &Shape3d) -> Geometry {
    match (&s.geometry, s.stroke) {
        (Geometry::Ring(r), Some(Stroke { dash: None, .. })) if r.sweep.abs() >= std::f32::consts::TAU => {
            Geometry::Ring(ruin::view3d::Round { from: [0.0; 3], ..*r })
        }
        (g, _) => g.clone(),
    }
}

fn numbers(s: &str) -> impl Iterator<Item = f32> + '_ {
    s.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
        .filter_map(|t| t.parse::<f32>().ok())
}

fn words(s: &str) -> String {
    s.chars().filter(|c| c.is_alphabetic()).collect()
}

fn hidden_share(page: &Page) -> f32 {
    let view = page.doc.view3d(page.id("stage")).unwrap();
    view.shapes()
        .iter()
        .filter(|s| matches!(s.geometry, Geometry::Ring(_)))
        .find_map(|s| s.stroke)
        .unwrap()
        .hidden
}

#[test]
fn the_planet_on_a_scene_draws_what_the_app_drew_each_frame() {
    let mut page = Page::open("orbits.html");
    let stage = page.id("stage");
    let check = |page: &Page, hover: Option<usize>, picked: usize| {
        let view = page.doc.view3d(stage).unwrap();
        let mut old = View3d::new(view.camera);
        old.add(|d| {
            d.light([-1.0, 0.3, 0.55]);
            draw(d, page.time as f32, view.camera.eye, hover, picked, hidden_share(page));
        });
        // Text isn't set without a text engine: the old drawing leaves its names out, so the scene's are taken out.
        let drawn: Vec<Shape3d> = view
            .shapes()
            .iter()
            .filter(|s| !matches!(s.geometry, Geometry::Flat { .. }))
            .cloned()
            .collect();
        assert_eq!(drawn.len() + 4, view.shapes().len(), "the moons' names");
        if let Err(e) = same(&drawn, old.shapes()) {
            panic!("at {}: {e}", page.time);
        }
    };
    check(&page, None, 1);
    page.steps(40);
    check(&page, None, 1);
    // Hovering Corvo outlines it; clicking Pell picks it.
    let scene = page.doc.scene3d(stage).unwrap();
    let (corvo, pell) = (scene.find("Corvo").unwrap(), scene.find("Pell").unwrap());
    let at = page.aim(corvo);
    page.input(at.0, at.1, None);
    page.step(|_| ());
    check(&page, Some(2), 1);
    let at = page.aim(pell);
    page.click(at);
    page.step(|_| ());
    check(&page, Some(3), 3);
}
