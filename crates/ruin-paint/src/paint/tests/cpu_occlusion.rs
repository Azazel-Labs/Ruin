//! What's under boxes that paint over it whole isn't drawn ([`cpu::Renderer`] in bands), and the pixels are the
//! same as drawing it.

use super::cpu_spans::{assert_same, banded};
use super::*;

fn solid(rect: Rect, radii: [f32; 4], color: Color) -> Cmd {
    Cmd::Fill {
        shape: RRect::new(rect, radii),
        paint: Paint::Solid(color),
        joins: [false; 4],
    }
}

/// A 400 by 300 page: a background, boxes, borders and see-through boxes, `over` (whose `at`th command is the box
/// that may hide what's under it), and boxes across its edges on top.
fn page(over: Vec<Cmd>) -> DisplayList {
    let blue = Color::rgba(0.2, 0.4, 0.9, 1.0);
    let mut cmds = vec![
        solid(
            Rect::new(0.0, 0.0, 400.0, 300.0),
            [0.0; 4],
            Color::rgba(0.95, 0.95, 0.96, 1.0),
        ),
        solid(
            Rect::new(20.0, 20.0, 200.0, 120.0),
            [6.0; 4],
            Color::rgba(0.8, 0.2, 0.2, 1.0),
        ),
        solid(
            Rect::new(150.5, 90.25, 180.0, 150.0),
            [0.0; 4],
            Color::rgba(0.1, 0.7, 0.3, 0.6),
        ),
        Cmd::Border {
            outer: RRect::new(Rect::new(60.0, 50.0, 250.0, 170.0), [10.0; 4]),
            widths: [3.0; 4],
            colors: Rgba8::pack4([blue; 4]),
            dash: [Dash::Solid; 4],
            light: None,
        },
        Cmd::PushClip(RRect::new(Rect::new(30.0, 160.0, 120.0, 100.0), [0.0; 4])),
        solid(
            Rect::new(0.0, 0.0, 400.0, 300.0),
            [0.0; 4],
            Color::rgba(0.9, 0.8, 0.1, 1.0),
        ),
        Cmd::PopClip,
    ];
    cmds.extend(over);
    // On top, across the edges of what's under.
    cmds.push(solid(
        Rect::new(35.0, 40.0, 60.0, 260.0),
        [4.0; 4],
        Color::rgba(0.3, 0.3, 0.3, 1.0),
    ));
    cmds.push(solid(
        Rect::new(250.25, 10.0, 100.0, 70.5),
        [0.0; 4],
        Color::rgba(0.0, 0.0, 0.0, 0.4),
    ));
    DisplayList {
        size: (400.0, 300.0),
        canvas: Color::WHITE,
        cmds,
        ..DisplayList::default()
    }
}

/// `list` drawn in bands on several threads, then on one, changed in place where `changes` change it.
fn check(list: &mut DisplayList, changes: &[usize], what: &str) -> cpu::Renderer {
    let mut engine = TextEngine::new();
    let mut reference = cpu::Renderer::new();
    reference.raster.per_pixel = true;
    let expected = reference.render(list, &mut engine, None).clone();
    assert_same(
        &expected,
        &cpu::render(list, &mut engine),
        &format!("{what}, drawn whole"),
    );
    let mut renderer = banded();
    let actual = renderer.render(list, &mut engine, None).clone();
    assert_same(&expected, &actual, &format!("{what}, drawn in bands"));
    assert_eq!(renderer.banded, 1, "{what} drawn in bands");
    let mut serial = cpu::Renderer::new();
    serial.render(list, &mut engine, None);
    for step in 0..3 {
        for &i in changes {
            match &mut list.cmds[i] {
                Cmd::Fill { shape, .. } | Cmd::Border { outer: shape, .. } => {
                    shape.rect.x += 7.25;
                    shape.rect.y += 3.5 - step as f32 * 4.0;
                }
                Cmd::PushTransform(t) => t[5] += 5.5,
                Cmd::PushOpacity { opacity } => *opacity = 0.5,
                _ => {}
            }
        }
        let changed: Vec<_> = changes.iter().map(|&i| i..i + 1).collect();
        let expected = cpu::render(list, &mut engine);
        let actual = renderer.render(list, &mut engine, Some(&changed)).clone();
        assert_same(&expected, &actual, &format!("{what}, step {step}, in bands"));
        let actual = serial.render(list, &mut engine, Some(&changed)).clone();
        assert_same(&expected, &actual, &format!("{what}, step {step}"));
    }
    renderer
}

/// An opaque box of one color hides what's under it, cut to where the clips around it are whole; one that's
/// see-through, joined, faded, turned, or in a rounded clip hides nothing, and every page is drawn as without.
#[test]
fn boxes_hide_what_is_under_them() {
    let gray = Color::rgba(0.5, 0.5, 0.55, 1.0);
    let panel = Rect::new(40.0, 30.0, 300.0, 200.0);
    let rect = |r: Rect| RRect::new(r, [0.0; 4]);
    // The commands over what's under, which of them is the box, and whether it hides anything.
    let cases: Vec<(&str, Vec<Cmd>, usize, bool)> = vec![
        ("a box", vec![solid(panel, [0.0; 4], gray)], 0, true),
        (
            "a box at fractions of pixels",
            vec![solid(Rect::new(40.3, 30.7, 299.6, 200.2), [0.0; 4], gray)],
            0,
            true,
        ),
        (
            "a rounded box",
            vec![solid(panel, [14.0, 3.0, 0.0, 22.0], gray)],
            0,
            true,
        ),
        (
            "a see-through box",
            vec![solid(panel, [0.0; 4], Color::rgba(0.5, 0.5, 0.5, 0.99))],
            0,
            false,
        ),
        (
            "a joined box",
            vec![Cmd::Fill {
                shape: rect(panel),
                paint: Paint::Solid(gray),
                joins: [true, false, false, false],
            }],
            0,
            false,
        ),
        (
            "a box in a clip",
            vec![
                Cmd::PushClip(rect(Rect::new(10.0, 60.5, 200.0, 400.0))),
                solid(panel, [0.0; 4], gray),
                Cmd::PopClip,
            ],
            1,
            true,
        ),
        (
            "a box in a rounded clip",
            vec![
                Cmd::PushClip(RRect::new(Rect::new(10.0, 60.0, 200.0, 400.0), [8.0; 4])),
                solid(panel, [0.0; 4], gray),
                Cmd::PopClip,
            ],
            1,
            false,
        ),
        (
            "a box moved",
            vec![
                Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 12.5, -7.25]),
                solid(panel, [0.0; 4], gray),
                Cmd::PopTransform,
            ],
            1,
            true,
        ),
        (
            "a box turned",
            vec![
                Cmd::PushTransform([0.99, 0.1, -0.1, 0.99, 12.0, 0.0]),
                solid(panel, [0.0; 4], gray),
                Cmd::PopTransform,
            ],
            1,
            false,
        ),
        (
            "a box faded",
            vec![
                Cmd::PushOpacity { opacity: 0.8 },
                solid(panel, [0.0; 4], gray),
                Cmd::PopOpacity,
            ],
            1,
            false,
        ),
        (
            "a border",
            vec![Cmd::Border {
                outer: rect(panel),
                widths: [100.0; 4],
                colors: Rgba8::pack4([gray; 4]),
                dash: [Dash::Solid; 4],
                light: None,
            }],
            0,
            false,
        ),
        (
            "boxes in a group under a box",
            vec![
                Cmd::PushClip(rect(Rect::new(60.0, 60.0, 100.0, 100.0))),
                solid(
                    Rect::new(50.0, 50.0, 50.0, 50.0),
                    [0.0; 4],
                    Color::rgba(1.0, 0.0, 1.0, 1.0),
                ),
                solid(
                    Rect::new(80.0, 80.0, 50.0, 50.0),
                    [0.0; 4],
                    Color::rgba(0.0, 1.0, 1.0, 0.5),
                ),
                Cmd::PopClip,
                solid(panel, [0.0; 4], gray),
            ],
            4,
            true,
        ),
        (
            "a box over boxes in its own group",
            vec![
                Cmd::PushClip(rect(Rect::new(20.0, 20.0, 360.0, 260.0))),
                solid(
                    Rect::new(50.0, 50.0, 50.0, 50.0),
                    [0.0; 4],
                    Color::rgba(1.0, 0.0, 1.0, 1.0),
                ),
                solid(panel, [0.0; 4], gray),
                solid(
                    Rect::new(80.0, 80.0, 50.0, 50.0),
                    [0.0; 4],
                    Color::rgba(0.0, 1.0, 1.0, 0.5),
                ),
                Cmd::PopClip,
            ],
            2,
            true,
        ),
    ];
    let under = 7;
    for (what, over, at, hides) in cases {
        let mut list = page(over);
        let box_at = under + at;
        // What's under it moves, and it moves.
        let changes = [1, 3, box_at];
        let renderer = check(&mut list, &changes, what);
        assert_eq!(renderer.covers[box_at].is_some(), hides, "{what} hides what's under it");
        if let Some(cover) = renderer.covers[box_at] {
            assert!(cover.area() > 100 * 100, "{what} hides {cover:?}");
        }
    }
}

/// A box that's faded only after it's drawn first hides nothing then; one moved by a transform that changes
/// hides what's under it where it is now.
#[test]
fn changes_around_boxes_change_what_they_hide() {
    let gray = Color::rgba(0.5, 0.5, 0.55, 1.0);
    let panel = Rect::new(40.0, 30.0, 300.0, 200.0);
    let mut list = page(vec![
        Cmd::PushOpacity { opacity: 1.0 },
        solid(panel, [0.0; 4], gray),
        Cmd::PopOpacity,
    ]);
    let renderer = check(&mut list, &[7], "a box faded later");
    assert_eq!(renderer.covers[8], None, "a faded box hides nothing");
    let mut list = page(vec![
        Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]),
        solid(panel, [0.0; 4], gray),
        Cmd::PopTransform,
    ]);
    let renderer = check(&mut list, &[7], "a box moved later");
    let cover = renderer.covers[8].expect("a moved box hides what's under it");
    // Moved down 16.5 pixels, rows 46.5 to 246.5: those it covers whole.
    assert_eq!((cover.y0, cover.y1), (47, 246), "where it's moved to");
}

/// Pages of panels over panels, drawn in bands, as on one thread.
#[test]
fn panels_over_panels_draw_as_one() {
    let css = "body{margin:0;background:#f4f5f7;font-family:Inter;font-size:14px}
        .p{position:absolute;background:#fff;border:1px solid #ccd;border-radius:6px}
        .q{position:absolute;background:#345;opacity:0.7}
        .r{position:absolute;background:#e83;transform:rotate(3deg)}
        .c{position:absolute;background:#2a6;clip-path:circle(40%)}";
    let body = r#"<div class="p" style="left:10px;top:10px;width:300px;height:200px">Under</div>
        <div class="p" style="left:40.5px;top:30.25px;width:250px;height:150px">Over</div>
        <div class="q" style="left:60px;top:60px;width:100px;height:100px"></div>
        <div class="r" style="left:30px;top:160px;width:200px;height:60px"></div>
        <div class="c" style="left:200px;top:20px;width:120px;height:120px"></div>
        <div class="p" style="left:0;top:0;width:330px;height:240px;border-radius:0">Over all</div>
        <div class="p" style="left:20px;top:200px;width:200px;height:30px">Last</div>"#;
    let (list, _, mut engine) = draw_with_engine(body, css, 330.0, 240.0);
    for scale in [1.0, 1.5, 2.0] {
        let list = list.scaled(scale);
        let expected = cpu::render(&list, &mut engine);
        let mut renderer = banded();
        let actual = renderer.render(&list, &mut engine, None).clone();
        assert_same(&expected, &actual, &format!("at {scale}x"));
        assert_eq!(renderer.banded, 1, "drawn in bands at {scale}x");
        assert!(
            renderer.covers.iter().flatten().count() >= 3,
            "panels hide what's under them"
        );
    }
}

/// Borders leave their holes as they were, whatever their widths, corners, dashes and colors, at fractions of
/// pixels: a box under one is stored there as its color, drawn in bands, as drawn pixel by pixel.
#[test]
fn borders_leave_their_holes_alone() {
    let mut x = 0x9e37_79b9u32;
    let mut next = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    let mut engine = TextEngine::new();
    let gray = Color::rgba(0.9, 0.91, 0.93, 1.0);
    let mut holes = 0;
    for round in 0..120 {
        let mut f = |n: u32| next(n * 4) as f32 / 4.0;
        let rect = Rect::new(f(150), f(100), 20.0 + f(220), 20.0 + f(180));
        let radii = [f(30), f(30), f(30), f(30)];
        let widths = [f(9), f(9), f(9), f(9)];
        let dashes = [Dash::Solid, Dash::Solid, Dash::Dashed, Dash::Dotted];
        let dash = match next(3) {
            0 => [dashes[next(4) as usize]; 4],
            _ => [Dash::Solid; 4],
        };
        let (r, b) = (next(256) as f32 / 255.0, next(256) as f32 / 255.0);
        let color = |a: f32| Color::rgba(r, 0.3, b, a);
        let colors = match next(3) {
            0 => [color(1.0), Color::rgba(b, r, 0.5, 1.0), color(0.6), color(1.0)],
            _ => [color(1.0); 4],
        };
        let mut list = DisplayList {
            size: (400.0, 300.0),
            canvas: Color::WHITE,
            cmds: vec![
                solid(Rect::new(0.0, 0.0, 400.0, 300.0), [0.0; 4], gray),
                Cmd::Border {
                    outer: RRect::new(rect, radii),
                    widths,
                    colors: Rgba8::pack4(colors),
                    dash,
                    light: None,
                },
            ],
            ..DisplayList::default()
        };
        let renderer = check(
            &mut list,
            &[],
            &format!("round {round}, {rect:?} {radii:?} {widths:?} {dash:?}"),
        );
        let mut serial = cpu::Renderer::new();
        let image = serial.render(&list, &mut engine, None).clone();
        let Some(hole) = serial.holes.get(1) else { continue };
        assert_eq!(
            renderer.holes.get(1),
            Some(hole),
            "round {round}: the hole drawn in bands"
        );
        let want = image.pixel(0, 0);
        for y in hole.y0..hole.y1 {
            for x in hole.x0..hole.x1 {
                assert_eq!(
                    image.pixel(x as u32, y as u32),
                    want,
                    "round {round}: ({x}, {y}) in {hole:?}"
                );
            }
        }
        holes += 1;
    }
    assert!(holes > 60, "{holes} borders with holes");
}

/// A page of buttons hovered one after another, each recolored and then back: every frame drawn again where they
/// changed, in bands and on one thread, is as the page drawn fresh, at each scale.
#[test]
fn hovered_buttons_draw_as_fresh() {
    let css = "body{margin:0;background:#f4f5f7;font-family:Inter;font-size:13px}
        .b{display:inline-block;width:150.5px;height:30px;margin:2.25px;background:#fff;border:1px solid #c8ccd6;border-radius:4px}";
    let mut body = String::new();
    for i in 0..24 {
        body.push_str(&format!("<div class=\"b\">Button {i}</div>"));
    }
    let (list, _, mut engine) = draw_with_engine(&body, css, 640.0, 200.0);
    let hover = Color::rgba(0.86, 0.9, 0.98, 1.0);
    for scale in [1.0, 1.5, 2.0] {
        let mut list = list.scaled(scale);
        let buttons: Vec<usize> = (1..list.cmds.len())
            .filter(|&i| matches!(list.cmds[i], Cmd::Fill { paint: Paint::Solid(c), .. } if c == Color::WHITE))
            .collect();
        assert_eq!(buttons.len(), 24, "buttons at {scale}x");
        let (mut banded, mut serial) = (banded(), cpu::Renderer::new());
        banded.render(&list, &mut engine, None);
        serial.render(&list, &mut engine, None);
        assert!(
            serial.holes.get(buttons[0] + 1).is_some(),
            "a button's border has a hole"
        );
        let mut last: Option<usize> = None;
        for &k in buttons.iter().step_by(3).chain([buttons[1], buttons[23]].iter()) {
            let mut changed = Vec::new();
            changed.push(k..k + 1);
            if let Cmd::Fill { paint, .. } = &mut list.cmds[k] {
                *paint = Paint::Solid(hover);
            }
            if let Some(l) = last.replace(k) {
                if let Cmd::Fill { paint, .. } = &mut list.cmds[l] {
                    *paint = Paint::Solid(Color::WHITE);
                }
                changed.push(l..l + 1);
            }
            changed.sort_by_key(|r| r.start);
            let expected = cpu::render(&list, &mut engine);
            let what = format!("button {k} hovered at {scale}x");
            assert_same(
                &expected,
                &banded.render(&list, &mut engine, Some(&changed)).clone(),
                &format!("{what}, in bands"),
            );
            assert_same(
                &expected,
                &serial.render(&list, &mut engine, Some(&changed)).clone(),
                &what,
            );
        }
    }
}

/// A list with nothing opening or closing in it, changed in place, as the clock moves its transitions, and turned
/// into one with a group and back: each frame drawn again, in bands and on one thread, is as the list drawn fresh.
#[test]
fn flat_lists_changed_in_place_draw_as_fresh() {
    use crate::style::transition::{AnimatedValue, Easing};
    let mut engine = TextEngine::new();
    let track = Track {
        node: NodeId::from_bits(1 << 32).unwrap(),
        property: Animatable::BackgroundColor,
        from: AnimatedValue::Colors([Color::rgba(1.0, 0.0, 0.0, 1.0); 4]),
        to: AnimatedValue::Colors([Color::rgba(0.0, 0.0, 1.0, 0.4); 4]),
        start: 0.0,
        duration: 1.0,
        easing: Easing::LINEAR,
        pivot: [0.0; 4],
        perspective: [0.0; 3],
        radii_mask: 15,
        scale: 1.0,
        animation: None,
    };
    let gray = Color::rgba(0.5, 0.5, 0.55, 1.0);
    let mut cmds = vec![solid(Rect::new(0.0, 0.0, 400.0, 300.0), [0.0; 4], Color::WHITE)];
    for k in 0..12 {
        let (x, y) = ((k % 4) as f32 * 95.5 + 5.0, (k / 4) as f32 * 90.25 + 8.0);
        cmds.push(solid(Rect::new(x, y, 160.0, 60.0), [k as f32; 4], gray));
        cmds.push(Cmd::Border {
            outer: RRect::new(Rect::new(x, y, 160.0, 60.0), [k as f32; 4]),
            widths: [1.0 + k as f32 / 4.0; 4],
            colors: Rgba8::pack4([Color::BLACK; 4]),
            dash: [Dash::Solid; 4],
            light: None,
        });
    }
    let mut list = DisplayList {
        size: (400.0, 300.0),
        canvas: Color::WHITE,
        cmds,
        tracks: vec![track],
        animated: vec![(3, 0), (9, 0), (15, 0)],
        ..DisplayList::default()
    };
    let (mut banded, mut serial) = (banded(), cpu::Renderer::new());
    banded.render(&list, &mut engine, None);
    serial.render(&list, &mut engine, None);
    let fill = |list: &DisplayList, i: usize| list.cmds[i].clone();
    let (opened, closed) = (fill(&list, 5), fill(&list, 8));
    for step in 0..8 {
        list.time = f64::from(step) * 0.15;
        let changed: Vec<Range<usize>> = match step % 4 {
            // Boxes moved.
            0 => {
                for i in [1, 11, 13] {
                    if let Cmd::Fill { shape, .. } = &mut list.cmds[i] {
                        shape.rect.x += 7.25;
                        shape.rect.y -= 3.5;
                    }
                }
                [1..2, 11..12, 13..14].into()
            }
            // Only the clock moved.
            1 => Vec::new(),
            // Two boxes became a group, faded.
            2 => {
                list.cmds[5] = Cmd::PushOpacity { opacity: 0.5 };
                list.cmds[8] = Cmd::PopOpacity;
                [5..6, 8..9].into()
            }
            // And boxes again.
            _ => {
                list.cmds[5] = opened.clone();
                list.cmds[8] = closed.clone();
                [5..6, 8..9].into()
            }
        };
        let expected = cpu::render(&list, &mut engine);
        let what = format!("step {step}");
        let actual = banded.render(&list, &mut engine, Some(&changed)).clone();
        assert_same(&expected, &actual, &format!("{what}, in bands"));
        let actual = serial.render(&list, &mut engine, Some(&changed)).clone();
        assert_same(&expected, &actual, &what);
    }
}

/// Changes in place inside clips, clip paths, transforms and opacity, which are opened again around each change
/// alone, draw as a fresh drawing does: in bands and not, at two scales, as the clock moves a transform around
/// changed boxes and colors with it, and as the clips, transforms and opacity themselves change.
#[test]
fn nested_lists_changed_in_place_draw_as_fresh() {
    use crate::style::transition::{AnimatedValue, Easing, Ops};
    let css = "body{margin:7.5px;font-size:13px}
        .b{display:inline-block;width:70px;height:24px;margin:3px;background:#dde;border:1px solid #889;border-radius:4px}
        .o{opacity:0.6} .t{transform:translate(5.5px,2px) scale(1.25)}
        .x{overflow:hidden;width:200px;height:70px;border-radius:9px;background:#eef}
        .c{clip-path:polygon(0 0,100% 20%,60% 100%);width:150px;height:60px;background:#c42}
        .y{background:#cdf;width:180px;height:20px}";
    let body = r#"<div class="b">One</div><div class="o"><div class="y"></div><div class="b">Two</div></div><div class="x"><div class="b">Two</div><div class="b o">Three</div>
        <div class="t"><div class="b">Four</div><div class="b">Five</div></div></div>
        <div class="c"><div class="b">Six</div></div><div class="o t"><div class="x"><div class="b">Seven</div></div></div>"#;
    let (page, _, mut engine) = draw_with_engine(body, css, 330.0, 400.0);
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 19.2,
        root_font_size: 16.0,
        root_line_height: 19.2,
        viewport: (400.0, 400.0),
        container: (400.0, 400.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let matrix = |m| AnimatedValue::Transform(Ops::of(&[TransformFn::Matrix(m)], (0.0, 0.0), &ctx).value());
    let track = |property, from, to| Track {
        node: NodeId::from_bits(1 << 32).unwrap(),
        property,
        from,
        to,
        start: 0.0,
        duration: 1.0,
        easing: Easing::LINEAR,
        pivot: [0.0; 4],
        perspective: [0.0; 3],
        radii_mask: 15,
        scale: 1.0,
        animation: None,
    };
    let mut x = 0x510e_527fu32;
    let mut next = move |n: u32| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        x % n
    };
    let (mut plain, mut drawn) = (0, 0);
    for scale in [1.0, 1.5] {
        let mut list = page.scaled(scale);
        let is = |c: &Cmd, k: u32| match k {
            0 => matches!(c, Cmd::Fill { .. } | Cmd::Border { .. } | Cmd::Glyphs { .. }),
            1 => matches!(c, Cmd::PushTransform(_)),
            _ => matches!(c, Cmd::PushClip(_) | Cmd::PushClipPath(_) | Cmd::PushOpacity { .. }),
        };
        let of = |list: &DisplayList, k| {
            (0..list.cmds.len())
                .filter(|&i| is(&list.cmds[i], k))
                .collect::<Vec<_>>()
        };
        let (draws, moves, others) = (of(&list, 0), of(&list, 1), of(&list, 2));
        assert!(moves.len() >= 3 && others.len() >= 4, "{moves:?} {others:?}");
        // What draws inside the group command `o` opens.
        let inside = |o: usize| {
            let mut depth = 0;
            let end = (o..list.cmds.len()).find(|&i| {
                depth += i32::from(is(&list.cmds[i], 1) || is(&list.cmds[i], 2));
                depth -= i32::from(matches!(
                    list.cmds[i],
                    Cmd::PopClip | Cmd::PopTransform | Cmd::PopOpacity
                ));
                depth == 0
            });
            draws
                .iter()
                .copied()
                .filter(|&i| i > o && i < end.unwrap_or(usize::MAX))
                .collect::<Vec<_>>()
        };
        let faded = others
            .iter()
            .find(|&&o| matches!(list.cmds[o], Cmd::PushOpacity { .. }));
        // Boxes in the transform that moves with the clock, and in one faded, change at each step, and others.
        let (moved, faded) = (inside(moves[1]), inside(*faded.expect("an opacity group")));
        assert!(!moved.is_empty() && !faded.is_empty());
        let first = draws
            .iter()
            .copied()
            .find(|&i| matches!(list.cmds[i], Cmd::Fill { .. }))
            .unwrap();
        assert!(list.cmds.iter().any(|c| matches!(c, Cmd::PushClipPath(_))));
        // The transform of the boxes in the clip moves with the clock, and some boxes' colors do.
        let Cmd::PushTransform(t) = list.cmds[moves[1]] else {
            unreachable!()
        };
        let mut far = t;
        far[4] += 9.5;
        list.tracks.push(track(Animatable::Transform, matrix(t), matrix(far)));
        list.tracks.push(track(
            Animatable::BackgroundColor,
            AnimatedValue::Colors([Color::rgba(1.0, 0.0, 0.0, 1.0); 4]),
            AnimatedValue::Colors([Color::rgba(0.0, 0.0, 1.0, 0.4); 4]),
        ));
        let mut animated = vec![(moves[1] as u32, 0)];
        // Not those faded, which are each then a box of one color, to paint over what's under it whole if it weren't.
        let fills = draws
            .iter()
            .filter(|&&i| matches!(list.cmds[i], Cmd::Fill { .. }) && !faded.contains(&i));
        animated.extend(fills.step_by(3).map(|&i| (i as u32, 1)));
        animated.sort_unstable();
        list.animated = animated;
        let (mut banded, mut serial) = (banded(), cpu::Renderer::new());
        banded.render(&list, &mut engine, None);
        serial.render(&list, &mut engine, None);
        for step in 0..24 {
            let mut changed: Vec<Range<usize>> = Vec::new();
            match step % 4 {
                // Boxes and text recolored and moved, wherever they are, with the clock still.
                0 | 2 => {
                    // The first box, outside all but the page's transform, goes past all else on the page, and back.
                    let Cmd::Fill { shape, .. } = &mut list.cmds[first] else {
                        unreachable!()
                    };
                    shape.rect.y += if step % 8 == 0 { 300.0 } else { -300.0 };
                    changed.push(first..first + 1);
                    for k in 0..3 + next(2) {
                        let i = match k {
                            0 => moved[next(moved.len() as u32) as usize],
                            1 => faded[next(faded.len() as u32) as usize],
                            _ => draws[next(draws.len() as u32) as usize],
                        };
                        let gray = Color::rgba(next(256) as f32 / 255.0, 0.5, 0.6, 1.0);
                        match &mut list.cmds[i] {
                            Cmd::Fill { shape, paint, .. } => {
                                *paint = Paint::Solid(gray);
                                shape.rect.x += next(5) as f32 * 0.75 - 1.5;
                            }
                            Cmd::Border { colors, .. } => *colors = Rgba8::pack4([gray; 4]),
                            Cmd::Glyphs { color, .. } => *color = gray,
                            _ => unreachable!(),
                        }
                        changed.push(i..i + 1);
                    }
                }
                // Only the clock moved.
                1 => list.time += 0.15,
                // A clip, clip path, opacity or transform changed.
                _ => {
                    let i = match next(2) {
                        0 => others[next(others.len() as u32) as usize],
                        _ => moves[2 * next(2) as usize],
                    };
                    match &mut list.cmds[i] {
                        Cmd::PushClip(c) => c.rect.w -= 2.5,
                        Cmd::PushClipPath(c) => c.transform[4] += 1.25,
                        Cmd::PushOpacity { opacity } => *opacity *= 0.8,
                        Cmd::PushTransform(t) => t[5] += 0.5,
                        _ => unreachable!(),
                    }
                    changed.push(i..i + 1);
                }
            }
            let expected = cpu::render(&list, &mut engine);
            let what = format!("at {scale}x, step {step}");
            let actual = banded.render(&list, &mut engine, Some(&changed)).clone();
            assert_same(&expected, &actual, &format!("{what}, in bands"));
            let actual = serial.render(&list, &mut engine, Some(&changed)).clone();
            assert_same(&expected, &actual, &what);
            drawn += 2;
        }
        plain += banded.plain + serial.plain;
    }
    // Boxes changed with the clock still, half the steps: those not after a clip or transform changed.
    assert!(
        plain >= drawn / 4,
        "{plain} of {drawn} drawn changing what's around them alone"
    );
}
