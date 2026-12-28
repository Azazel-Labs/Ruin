use super::*;
use crate::document::{Input, Pointer, User, Viewport};

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("shapes", html);
    doc.update(PAGE);
    doc
}

const PAGE: Viewport = Viewport {
    width: 400.0,
    height: 200.0,
    auto_height: false,
};

/// An outline's points on the page: where each contour and each of its curves ends.
fn points(s: &Shape) -> Vec<Point> {
    let ends = s
        .outline()
        .contours
        .into_iter()
        .flat_map(|c| c.points.into_iter().step_by(3));
    ends.map(|p| s.on_page(p)).collect()
}

/// The smallest rectangle around them: x0, y0, x1, y1.
fn around(s: &Shape) -> [f32; 4] {
    points(s).iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, p| {
        [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
    })
}

fn of(shapes: &[Shape], kind: ShapeKind) -> Vec<&Shape> {
    shapes.iter().filter(|s| s.kind == kind).collect()
}

fn rgba(c: Color) -> [f32; 4] {
    [c.r, c.g, c.b, c.a]
}

fn near(a: [f32; 4], b: [f32; 4], by: f32) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() <= by)
}

/// The area inside a closed contour's points, positive one way around and negative the other.
fn area(c: &Contour) -> f32 {
    let p: Vec<Point> = c.points.iter().copied().step_by(3).collect();
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
        .sum::<f32>()
        / 2.0
}

#[test]
fn each_letter_is_a_shape_in_its_element() {
    let mut doc = page(
        r#"<style>button { position: absolute; left: 50px; top: 40px; width: 200px; height: 60px; border: 0; background: none;
           color: #f00; font-size: 40px; } button:hover { color: #0f0; scale: 2; }</style>
           <button id="go"><span class="word">Oi</span></button>"#,
    );
    let shapes = doc.shapes();
    let letters = of(&shapes, ShapeKind::Letter);
    assert_eq!(letters.len(), 2);
    assert_eq!(doc.selector(letters[0].element), "span.word");
    // An O has a hole, which goes around the other way, and lies in its button.
    let o = letters[0].outline();
    assert_eq!((o.stroke, o.rule, o.contours.len()), (0.0, FillRule::NonZero, 2));
    assert!(o.contours.iter().all(|c| c.closed));
    assert!(area(&o.contours[0]) * area(&o.contours[1]) < 0.0);
    let button = doc.drawn_rect(doc.element_by_id("go").unwrap()).unwrap();
    let [x0, y0, x1, y1] = around(letters[0]);
    assert!(x0 > button.x && x1 < button.right() && y0 > button.y && y1 < button.bottom());
    assert_eq!(rgba(letters[0].color), [1.0, 0.0, 0.0, 1.0]);

    // Its style makes it bigger: the letter is the same one, and its place on the page grows.
    doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(150.0, 70.0)));
    doc.update(PAGE);
    let after = doc.shapes();
    let first = of(&after, ShapeKind::Letter)[0];
    assert_eq!(first.key, letters[0].key);
    assert_ne!(first.key, letters[1].key);
    let [a0, _, a1, _] = around(first);
    assert!((a1 - a0 - (x1 - x0) * 2.0).abs() < 0.1);
    assert_eq!(first.color.g, 1.0);
}

#[test]
fn a_transition_is_seen_part_way() {
    let mut doc = page(
        r#"<style>p { color: #000; translate: 0 0; transition: all 1s linear } p.on { color: #f00; translate: 100px 0 }</style>
           <p id="p">I</p>"#,
    );
    let before = around(&doc.shapes()[0])[0];
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(PAGE);
    doc.set_time(0.5);
    doc.update(PAGE);
    let half = doc.shapes();
    assert!((half[0].color.r - 0.5).abs() < 0.01, "{:?}", half[0].color);
    assert!((around(&half[0])[0] - before - 50.0).abs() < 0.6);
}

#[test]
fn boxes_and_borders_have_outlines() {
    let mut doc = page(
        r#"<style>div { position: absolute; left: 10px; width: 100px; height: 50px; background: #00f; opacity: 0.5 }</style>
           <div id="a" style="top: 20px; border: 4px solid #fff; border-radius: 12px"></div>
           <div id="b" style="top: 120px"></div>
           <div id="c" style="top: 20px; left: 200px; border-radius: 50px / 25px"></div>
           <div id="d" style="top: 120px; left: 200px"></div>"#,
    );
    let shapes = doc.shapes();
    let rings = of(&shapes, ShapeKind::Border);
    let [ring] = rings[..] else {
        panic!("{} borders", rings.len())
    };
    assert!(near(around(ring), [10.0, 20.0, 118.0, 78.0], 0.01));
    assert_eq!(rgba(ring.color), [1.0, 1.0, 1.0, 0.5]);
    assert_eq!(doc.selector(ring.element), "div#a");
    // A border is what's between two lines that go around opposite ways, 4 pixels apart.
    let line = ring.outline();
    let [outer, hole] = &line.contours[..] else {
        panic!("{line:?}")
    };
    assert!(area(outer) * area(hole) < 0.0);
    let xs = hole.points.iter().map(|p| p[0]);
    assert_eq!(
        xs.fold((f32::MAX, f32::MIN), |(l, h), x| (l.min(x), h.max(x))),
        (4.0, 104.0)
    );

    // The same box somewhere else is the same shape, and an ellipse's corners are as long as they say.
    let boxes = of(&shapes, ShapeKind::Box);
    assert_eq!((boxes.len(), boxes[1].key == boxes[3].key), (4, true));
    assert_ne!(boxes[1].key, boxes[2].key);
    let ellipse = boxes[2].outline();
    assert_eq!(ellipse.contours[0].curves().count(), 4);
    assert!((area(&ellipse.contours[0]).abs() - 2500.0).abs() < 1.0, "{ellipse:?}");
}

#[test]
fn what_is_scrolled_away_is_no_shape_and_what_is_cut_has_a_clip() {
    let mut doc = page(
        r#"<style>body { margin: 0 } #list { height: 60px; width: 100px; overflow: hidden } p { margin: 0; height: 40px;
           background: #f00 }</style><div id="list"><p id="a"></p><p id="b"></p><p id="c">C</p></div><p id="d"></p>"#,
    );
    let shapes = doc.shapes();
    let seen: Vec<_> = shapes.iter().map(|s| (doc.selector(s.element), s.clip)).collect();
    let list = Some(Rect::new(0.0, 0.0, 100.0, 60.0));
    let want = [("p#a", list), ("p#b", list), ("p#d", None)];
    assert_eq!(seen, want.map(|(s, c)| (s.to_owned(), c)));
}

#[test]
fn a_gradient_and_text_that_shows_one_have_its_average() {
    let mut doc = page(
        r#"<style>p { font-size: 40px; background: linear-gradient(#f00, #00f) } h1 { background: linear-gradient(#0f0, #000);
           background-clip: text; color: transparent }</style><p>I</p><h1>Hi</h1>"#,
    );
    let shapes = doc.shapes();
    let [back, i, h, title_i] = &shapes[..] else {
        panic!("{shapes:#?}")
    };
    assert_eq!((back.kind, i.kind), (ShapeKind::Box, ShapeKind::Letter));
    assert_eq!(rgba(back.color), [0.5, 0.0, 0.5, 1.0]);
    for s in [h, title_i] {
        assert_eq!((s.kind, rgba(s.color)), (ShapeKind::Letter, [0.0, 0.5, 0.0, 1.0]));
        assert_eq!(doc.selector(s.element), "h1");
    }
}

#[test]
fn what_masks_is_not_drawn() {
    let mut doc = page(
        r#"<div style="width: 50px; height: 50px; background: #f00; mask: linear-gradient(#000, transparent)"></div>"#,
    );
    let shapes = doc.shapes();
    assert_eq!(shapes.len(), 1);
    assert_eq!(rgba(shapes[0].color), [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn paths_have_their_curves_line_and_rule() {
    let mut doc = page(
        r##"<body style="margin: 0"><svg width="100" height="100" viewBox="0 0 10 10">
           <path id="star" fill-rule="evenodd" fill="#0f0" d="M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z"/>
           <path id="line" fill="none" stroke="#fff" stroke-width="0.5" d="M1 1 Q5 9 9 1"/></svg>"##,
    );
    let shapes = doc.shapes();
    let paths = of(&shapes, ShapeKind::Path);
    let [star, line] = paths[..] else { panic!("{shapes:#?}") };
    let o = star.outline();
    assert_eq!((o.rule, o.contours.len(), o.stroke), (FillRule::EvenOdd, 2, 0.0));
    assert!(near(around(star), [0.0, 0.0, 100.0, 100.0], 0.01));
    let o = line.outline();
    assert_eq!((o.contours.len(), o.contours[0].closed, o.stroke), (1, false, 0.5));
    assert!(near(around(line), [10.0, 10.0, 90.0, 10.0], 0.01));
    assert_eq!(o.contours[0].points.len(), 4);
}

#[test]
fn there_are_none_before_the_first_update_and_asking_changes_nothing() {
    let mut doc = Document::from_html("t", "<p>Hi</p>");
    assert!(doc.shapes().is_empty());
    doc.update(PAGE);
    let list = doc.current().unwrap().display_list.clone();
    assert_eq!(doc.shapes().len(), 2);
    assert_eq!(doc.shapes().len(), 2);
    assert!(doc.current().unwrap().display_list == list);
    assert!(matches!(doc.update(PAGE), crate::document::Damage::None));
}

/// Twice the area of a triangle as it's seen from the front.
fn twice(s: &Solid, t: [u32; 3]) -> f64 {
    let [a, b, c] = t.map(|k| s.places[k as usize].map(f64::from));
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The area of its front, or of its back.
fn face(s: &Solid, z: f32) -> f64 {
    let on = |t: &&[u32; 3]| t.iter().all(|&k| s.places[k as usize][2] == z);
    s.triangles.iter().filter(on).map(|&t| twice(s, t).abs()).sum::<f64>() / 2.0
}

/// Checks that a solid has no hole in it and is the right way out: each edge has as many triangles going one way along
/// it as the other, and its corners' normals point the way its triangles face.
fn whole(s: &Solid, what: &str) {
    let mut edges = std::collections::HashMap::<_, i32>::new();
    let place = |k: u32| s.places[k as usize].map(f32::to_bits);
    for t in &s.triangles {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (a, b) = (place(a), place(b));
            *edges.entry((a.min(b), a.max(b))).or_default() += a.cmp(&b) as i32;
        }
        let [a, b, c] = t.map(|k| s.places[k as usize]);
        let side = |p: [f32; 3]| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
        let (u, v) = (side(b), side(c));
        let way = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        for k in t {
            let n = s.normals[*k as usize];
            let toward: f32 = (0..3).map(|i| way[i] * n[i]).sum();
            assert!(toward >= -1e-6, "{what}: a triangle faces in");
        }
    }
    let open = edges.values().filter(|&&n| n != 0).count();
    assert_eq!(open, 0, "{what}: {open} edges have a triangle on one side only");
}

#[test]
fn letters_are_whole_solids() {
    let text = "BCGMRSWaegkx48&@%?øÆ";
    let mut doc = page(&format!(
        r#"<p style="font-size: 12px">{}</p>"#,
        text.replace('&', "&amp;")
    ));
    let shapes = doc.shapes();
    let letters = of(&shapes, ShapeKind::Letter);
    assert!(letters.len() > 15, "{} letters", letters.len());
    for (i, letter) in letters.iter().enumerate() {
        let outline = letter.outline();
        for bevel in [0.0, 0.01, 0.03, 0.2] {
            let solid = outline.solid(bevel);
            let what = format!("letter {i}, bevel {bevel}");
            whole(&solid, &what);
            let (front, back) = (face(&solid, 1.0), face(&solid, 0.0));
            assert!(back > 0.0, "{what} has no back");
            assert!(
                front <= back + 1e-6,
                "{what}: its front, {front}, is bigger than its back, {back}"
            );
            if bevel == 0.0 {
                assert!((front - back).abs() < 1e-6, "{what}: {front} against {back}");
            }
        }
    }
}

#[test]
fn a_borders_solid_has_a_hole() {
    let mut doc = page(
        r#"<div style="position: absolute; width: 100px; height: 60px; box-sizing: border-box; border: 10px solid red;
           border-radius: 20px"></div>"#,
    );
    let shapes = doc.shapes();
    let solid = of(&shapes, ShapeKind::Border)[0].outline().solid(2.0);
    whole(&solid, "a border");
    // Two rounded boxes, one in the other: each corner cuts (4 - pi) / 4 of its radius' square off.
    let cut = 4.0 - std::f64::consts::PI;
    let ring = |by: f64| {
        let boxed = |w: f64, h: f64, r: f64| w * h - cut * r * r;
        boxed(100.0 - 2.0 * by, 60.0 - 2.0 * by, 20.0 - by) - boxed(80.0 + 2.0 * by, 40.0 + 2.0 * by, 10.0 + by)
    };
    assert!(
        (face(&solid, 0.0) - ring(0.0)).abs() < 5.0,
        "{} against {}",
        face(&solid, 0.0),
        ring(0.0)
    );
    assert!(
        (face(&solid, 1.0) - ring(2.0)).abs() < 5.0,
        "{} against {}",
        face(&solid, 1.0),
        ring(2.0)
    );
}

#[test]
fn lines_that_cross_fill_by_their_rule() {
    // Two squares, 10 a side, overlapping by 5 each way.
    let square = |x: f32| {
        let p = [[x, x], [x + 10.0, x], [x + 10.0, x + 10.0], [x, x + 10.0], [x, x]];
        let mut points = vec![p[0]];
        for s in p.windows(2) {
            let at = |t: f32| [s[0][0] + (s[1][0] - s[0][0]) * t, s[0][1] + (s[1][1] - s[0][1]) * t];
            points.extend([at(1.0 / 3.0), at(2.0 / 3.0), s[1]]);
        }
        Contour { points, closed: true }
    };
    for (rule, area) in [(FillRule::NonZero, 175.0), (FillRule::EvenOdd, 150.0)] {
        let outline = Outline {
            contours: vec![square(0.0), square(5.0)],
            stroke: 0.0,
            rule,
        };
        let solid = outline.solid(0.5);
        whole(&solid, "two squares");
        assert!(
            (face(&solid, 0.0) - area).abs() < 1e-3,
            "{rule:?}: {}",
            face(&solid, 0.0)
        );
    }
    // A line around one, 2 wide.
    let outline = Outline {
        contours: vec![square(0.0)],
        stroke: 2.0,
        rule: FillRule::NonZero,
    };
    let solid = outline.solid(0.0);
    whole(&solid, "a line");
    assert!((face(&solid, 0.0) - 80.0).abs() < 1e-2, "{}", face(&solid, 0.0));
}

#[test]
fn nothing_to_fill_makes_no_solid() {
    let outline = Outline {
        contours: vec![
            Contour::default(),
            Contour {
                points: vec![[1.0, 1.0]],
                closed: true,
            },
        ],
        stroke: 0.0,
        rule: FillRule::NonZero,
    };
    assert_eq!(outline.solid(1.0), Solid::default());
}

/// A closed outline of straight lines.
fn straight(points: &[[f32; 2]]) -> Contour {
    let mut contour = Contour {
        points: vec![points[0]],
        closed: true,
    };
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let at = |t: f32| [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        contour.points.extend([at(1.0 / 3.0), at(2.0 / 3.0), b]);
    }
    contour
}

/// A round outline of `n` bumps, a curve each, that touches itself nowhere.
fn bumps(n: usize, middle: [f32; 2], size: f32) -> Contour {
    let at = |i: f32, r: f32| {
        let (y, x) = (i / n as f32 * std::f32::consts::TAU).sin_cos();
        [middle[0] + size * r * x, middle[1] + size * r * y]
    };
    let mut contour = Contour {
        points: vec![at(0.0, 0.8)],
        closed: true,
    };
    for i in 0..n {
        let end = ((i + 1) % n) as f32;
        let i = i as f32;
        contour
            .points
            .extend([at(i + 0.33, 0.9), at(i + 0.67, 0.9), at(end, 0.8)]);
    }
    contour
}

/// A line that goes `n` times across and `n` times down, over itself.
fn woven(n: usize) -> Contour {
    let far = |odd: bool| if odd { 0.0 } else { 100.0 };
    let step = |i: usize| i as f32 * 100.0 / n as f32;
    let mut points = vec![[0.0, 0.0]];
    points.extend((0..n).map(|i| [far(i % 2 == 1), step(i)]));
    points.extend((0..n).map(|i| [step(i), far(i % 2 == 0)]));
    straight(&points)
}

fn filled(contours: Vec<Contour>) -> Outline {
    Outline {
        contours,
        stroke: 0.0,
        rule: FillRule::NonZero,
    }
}

/// The solid of an outline, and how many steps of work it took.
fn counted(outline: &Outline, bevel: f32) -> (Solid, usize) {
    let mut work = solid::Work::new();
    let solid = outline.solid_in(bevel, &mut work).unwrap_or_default();
    (solid, work.spent())
}

#[test]
fn holes_and_lines_that_cross_often_are_whole_solids() {
    let mut contours = vec![bumps(12, [50.0, 50.0], 60.0)];
    for i in 0..9 {
        let at = [35.0 + (i % 3) as f32 * 15.0, 35.0 + (i / 3) as f32 * 15.0];
        contours.push(bumps(6, at, 5.0));
    }
    let area = |outline: &Outline| face(&outline.solid(0.0), 0.0);
    let (whole_one, dot) = (
        area(&filled(vec![contours[0].clone()])),
        area(&filled(vec![contours[1].clone()])),
    );
    let mut outline = filled(contours);
    outline.rule = FillRule::EvenOdd;
    for bevel in [0.0, 0.5, 4.0] {
        whole(&outline.solid(bevel), "nine holes");
    }
    let with_holes = area(&outline);
    assert!(
        (with_holes - (whole_one - 9.0 * dot)).abs() < 0.01,
        "{with_holes} of {whole_one} with nine of {dot} cut out"
    );
    // Rings in rings: each cut out goes to the one right around it.
    let rings = (1..=40).map(|i| bumps(5, [0.5, 0.5], i as f32 / 80.0));
    let mut rings = filled(rings.collect());
    rings.rule = FillRule::EvenOdd;
    whole(&rings.solid(0.001), "rings in rings");
    // As big as a letter, which `whole` measures by.
    let mut line = woven(12);
    line.points.iter_mut().flatten().for_each(|v| *v /= 100.0);
    whole(&filled(vec![line]).solid(0.005), "a woven line");
}

#[test]
fn a_wide_line_along_fine_curves_keeps_its_hole() {
    for n in [40, 96, 100] {
        for width in [0.01, 0.02] {
            let mut ring = filled(vec![bumps(n, [0.5, 0.5], 0.5)]);
            let inside = face(&ring.solid(0.0), 0.0);
            ring.stroke = width;
            for bevel in [0.0, 0.002] {
                let solid = ring.solid(bevel);
                whole(&solid, &format!("{n} curves, {width} wide"));
                let area = face(&solid, 0.0);
                assert!(area < inside / 4.0, "{n} curves, {width} wide: {area} of {inside}");
            }
        }
    }
}

/// Counted in steps, as they're the same on every computer.
#[test]
fn a_solids_work_has_a_limit() {
    let mut doc = page(r#"<p style="font-size: 12px">BGRSaegkx48&amp;@%?øÆ</p>"#);
    for (i, letter) in doc.shapes().iter().enumerate() {
        let (_, steps) = counted(&letter.outline(), 0.02);
        assert!(steps < 1_000_000, "letter {i} takes {steps} steps");
    }
    let round = |n: usize, stroke: f32| Outline {
        stroke,
        ..filled(vec![bumps(n, [50.0, 50.0], 50.0)])
    };
    for (n, stroke, most) in [(100, 0.0, 1_000_000), (400, 0.0, 15_000_000), (100, 2.0, 12_000_000)] {
        let (solid, steps) = counted(&round(n, stroke), 0.5);
        assert!(!solid.triangles.is_empty(), "{n} curves, {stroke} wide, make none");
        assert!(steps < most, "{n} curves, {stroke} wide, take {steps} steps");
    }
    // Too much: it ends, and there's nothing.
    assert_eq!(filled(vec![woven(80)]).solid(0.5), Solid::default());
    for n in [80, 1000, 20_000] {
        let outline = filled(vec![woven(n)]);
        assert_eq!(outline.solid_in(0.5, &mut solid::Work::of(1_000_000)), None, "{n}");
    }
}
