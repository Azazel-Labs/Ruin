use super::*;
use crate::dom::{SourceId, parse};
use crate::layout::Viewport;

mod cpu_ahead;
mod cpu_occlusion;
mod cpu_redrawn;
mod cpu_rows;
mod cpu_scroll;
mod cpu_spans;
mod fields;
mod filter;
mod game_art;
mod joins;
mod limits;
mod motion;
mod plain;
mod splices;
mod viewport;

/// A blurred mask keeps its coverage, spread three sigmas further each way, and is unchanged unblurred.
#[test]
fn blurred_masks_keep_their_coverage() {
    let mask = cpu::GlyphMask {
        x: -1,
        y: -3,
        w: 3,
        h: 2,
        cov: vec![1.0, 0.5, 0.0, 0.25, 1.0, 1.0],
    };
    assert_eq!(cpu::blur_mask(mask.clone(), 0.0), mask);
    let b = cpu::blur_mask(mask.clone(), 1.5);
    assert_eq!((b.x, b.y, b.w, b.h), (-6, -8, 13, 12));
    let (before, after) = (mask.cov.iter().sum::<f32>(), b.cov.iter().sum::<f32>());
    assert!((before - after).abs() < 1e-4, "{before} then {after}");
    assert!(b.cov.iter().all(|&c| (0.0..1.0).contains(&c)));
    let at = |x: usize, y: usize| b.cov[y * b.w + x];
    assert!(
        at(6, 5) > at(3, 5) && at(3, 5) > at(0, 5),
        "it falls off away from the glyph"
    );
    // No wider than a filter's blur, however big its deviation.
    for sigma in [1e6, 1e30, f32::MAX] {
        let b = cpu::blur_mask(mask.clone(), sigma);
        assert_eq!((b.x, b.w), (-1 - 512, 3 + 1024), "{sigma}");
    }
}

/// Compare each tap with separate horizontal and vertical masks, including disjoint runs of ink,
/// empty rows, and kernels much wider than a letter.
#[test]
fn glyph_shadows_match_two_separate_passes() {
    for (w, h) in [(1, 1), (1, 17), (37, 1), (29, 13)] {
        let cov = (0..w * h)
            .map(|i| {
                if i / w % 4 == 1 || (i % w > 4 && i % w < 20) {
                    0.0
                } else {
                    ((i * 7 + 3) % 17) as f32 / 16.0
                }
            })
            .collect();
        let mask = cpu::GlyphMask { x: -2, y: 7, w, h, cov };
        for sigma in [0.1, 0.625, 1.5, 5.0, 29.125] {
            let r = blur_reach(sigma) as usize;
            let mut weights: Vec<_> = (0..=2 * r).map(|k| blur_weight(k as i32 - r as i32, sigma)).collect();
            let total: f32 = weights.iter().sum();
            weights.iter_mut().for_each(|c| *c /= total);
            let width = w + 2 * r;
            let mut tmp = vec![0.0; width * h];
            for (i, &src) in mask.cov.iter().enumerate() {
                for (k, weight) in weights.iter().enumerate() {
                    tmp[i / w * width + i % w + k] += src * weight;
                }
            }
            let mut expected = vec![0.0; width * (h + 2 * r)];
            for (i, &src) in tmp.iter().enumerate() {
                for (k, weight) in weights.iter().enumerate() {
                    expected[i + k * width] += src * weight;
                }
            }
            let got = cpu::blur_mask(mask.clone(), sigma);
            assert_eq!(
                (got.x, got.y, got.w, got.h),
                (-2 - r as i32, 7 - r as i32, width, h + 2 * r)
            );
            assert_eq!(got.cov, expected, "{w} × {h}, sigma {sigma}");
        }
    }
}

#[test]
fn a_tiny_glyph_shadow_keeps_the_center_pixel() {
    let mask = cpu::GlyphMask {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
        cov: vec![0.75],
    };
    let got = cpu::blur_mask(mask, f32::MIN_POSITIVE);
    assert_eq!(got.cov, [0.0, 0.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn path_gradients_spread_past_their_ends() {
    let stops: Arc<[Stop]> = Arc::from([]);
    let mut g = PathGradient {
        // x from 10 to 30 is 0 to 1.
        to_unit: [0.05, 0.0, 0.0, 0.05, -0.5, 0.0],
        focal: None,
        spread: Spread::Pad,
        stops,
    };
    assert_eq!(g.t([20.0, 7.0]), 0.5);
    assert_eq!(g.t([50.0, 0.0]), 2.0);
    g.spread = Spread::Repeat;
    assert!((g.t([35.0, 0.0]) - 0.25).abs() < 1e-5);
    g.spread = Spread::Reflect;
    assert!((g.t([35.0, 0.0]) - 0.75).abs() < 1e-5);
    assert!((g.t([5.0, 0.0]) - 0.25).abs() < 1e-5);
    // Radial: out from the focal point to the unit circle.
    g.spread = Spread::Pad;
    g.to_unit = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    g.focal = Some([0.0, 0.0]);
    assert!((g.t([0.6, 0.8]) - 1.0).abs() < 1e-5);
    assert!((g.t([0.3, 0.0]) - 0.3).abs() < 1e-5);
    g.focal = Some([0.5, 0.0]);
    assert_eq!(g.t([0.5, 0.0]), 0.0);
    // Halfway from the focal point to the circle, either way.
    assert!((g.t([0.75, 0.0]) - 0.5).abs() < 1e-5);
    assert!((g.t([-0.25, 0.0]) - 0.5).abs() < 1e-5);
}
use crate::style::{CascadeInput, GRID_CSS, Origin, RuleIndex, USER_AGENT_CSS, compute, parse_sheet};

pub(super) fn draw(body: &str, css: &str, w: f32, h: f32) -> (DisplayList, cpu::Image) {
    let (list, image, _) = draw_with_engine(body, css, w, h);
    (list, image)
}

/// [`draw`], with the text engine it drew with (holding the page's fonts).
fn draw_with_engine(body: &str, css: &str, w: f32, h: f32) -> (DisplayList, cpu::Image, TextEngine) {
    draw_on(body, css, (w, h).into())
}

/// [`draw_with_engine`] on the screen `environment` says.
pub(super) fn draw_on(
    body: &str,
    css: &str,
    environment: crate::style::media::Environment,
) -> (DisplayList, cpu::Image, TextEngine) {
    draw_in(body, css, environment, TextEngine::new())
}

/// [`draw_on`] with the fonts `engine` has.
fn draw_in(
    body: &str,
    css: &str,
    environment: crate::style::media::Environment,
    mut engine: TextEngine,
) -> (DisplayList, cpu::Image, TextEngine) {
    let (w, h) = environment.viewport;
    let mut atoms = Atoms::default();
    let html = format!("<html><body>{body}</body></html>");
    let m = parse(SourceId(0), &html, &mut atoms);
    let mut diags = m.diagnostics.clone();
    let ua = parse_sheet(
        USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    );
    let author = parse_sheet(css, SourceId(2), 0, Origin::Author, &mut atoms, &mut diags);
    let mut sheets = vec![ua, author];
    if environment.screen.grid {
        let grid = parse_sheet(GRID_CSS, SourceId(3), 0, Origin::UserAgent, &mut atoms, &mut diags);
        sheets.insert(1, grid);
    }
    let index = RuleIndex::new(&sheets, environment);
    let styles = compute(
        CascadeInput {
            tree: &m.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (w, h),
            fonts: None,
        },
        &mut diags,
    );
    assert!(diags.is_empty(), "{diags:?}");
    if environment.screen.grid {
        engine.add_cells();
    }
    let viewport = Viewport {
        width: w,
        height: h,
        auto_height: false,
    };
    let layout = crate::layout::layout(&m.tree, &atoms, &styles, &mut engine, viewport);
    let list = build(&m.tree, &atoms, &styles, &layout, &mut engine, (w, h));
    // On white, as a browser draws a page.
    let mut cpu = cpu::Renderer::new();
    cpu.set_backdrop(Color::WHITE);
    let image = cpu.render(&list, &mut engine, None).clone();
    (list, image, engine)
}

#[test]
fn a_page_without_a_background_is_see_through() {
    let css = format!("{BASE} div {{ width: 10px; height: 10px; background: #ff0000 }}");
    let (list, _) = draw("<div></div>", &css, 20.0, 20.0);
    assert!(list.canvas.is_transparent());
    let mut engine = TextEngine::new();
    let img = cpu::render(&list, &mut engine);
    assert_eq!(img.pixel(5, 5), [255, 0, 0, 255]);
    assert_eq!(img.pixel(15, 15), [0, 0, 0, 0]);
    // A canvas color half see-through is drawn as it is, over what's under the page.
    let (list, _) = draw(
        "",
        &format!("{BASE} body {{ background: rgba(0, 0, 255, 0.5) }}"),
        4.0,
        4.0,
    );
    assert_eq!(list.canvas.to_hex(), "#0000ff80");
    let img = cpu::render(&list, &mut engine);
    assert_eq!(img.pixel(1, 1), [0, 0, 255, 128]);
    let mut on_red = cpu::Renderer::new();
    on_red.set_backdrop(Color::rgba(1.0, 0.0, 0.0, 1.0));
    assert_eq!(on_red.render(&list, &mut engine, None).pixel(1, 1), [128, 0, 128, 255]);
    // Afterward, from eight bits a channel: the half is 128 of 255, a little more.
    let mut over = img.clone();
    over.over(Color::rgba(1.0, 0.0, 0.0, 1.0));
    assert_eq!(over.pixel(1, 1), [127, 0, 128, 255]);
}

const BASE: &str = "body { margin: 0 } ";

/// A rebuild moves the glyph runs of text that only moved, and its list is the one a fresh build makes, as
/// the page is resized and restyled.
#[test]
fn rebuilt_lists_match_a_fresh_build() {
    let mut atoms = Atoms::default();
    let cards: String = (0..9)
        .map(|i| format!("<div class=card><p>Card {i} <span class=s>bold</span></p><p class=c>Middle</p></div>"))
        .collect();
    let html = format!("<html><body><div class=grid>{cards}</div><p class=i>Slanted</p></body></html>");
    let m = parse(SourceId(0), &html, &mut atoms);
    let mut diags = Vec::new();
    let ua = parse_sheet(
        USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    );
    let mut engine = TextEngine::new();
    let mut list_index: Option<(DisplayList, PaintIndex)> = None;
    let mut moved = Vec::new();
    let base = ".grid { display: grid; grid-template-columns: repeat(3, 1fr) } .c { text-align: center } \
                    .i { font-style: italic }";
    let steps = [
        (300.0, ""),
        (320.0, ""),
        (321.5, ".s { color: red }"),
        (321.5, ".s { visibility: hidden }"),
        (300.0, ".s { background: yellow }"),
        (300.0, ""),
        (280.0, ".c { text-align: right }"),
    ];
    for (w, css) in steps {
        let author = parse_sheet(
            &format!("{BASE}{base} {css}"),
            SourceId(2),
            0,
            Origin::Author,
            &mut atoms,
            &mut diags,
        );
        let sheets = vec![ua.clone(), author];
        let index = RuleIndex::new(&sheets, (w, 400.0));
        let styles = compute(
            CascadeInput {
                tree: &m.tree,
                atoms: &mut atoms,
                sheets: &sheets,
                index: &index,
                source: SourceId(0),
                viewport: (w, 400.0),
                fonts: None,
            },
            &mut diags,
        );
        assert!(diags.is_empty(), "{diags:?}");
        let viewport = Viewport {
            width: w,
            height: 400.0,
            auto_height: false,
        };
        let layout = crate::layout::layout(&m.tree, &atoms, &styles, &mut engine, viewport);
        let fresh = build(&m.tree, &atoms, &styles, &layout, &mut engine, (w, 400.0));
        match &mut list_index {
            None => {
                list_index = Some(build_indexed(
                    &m.tree,
                    &atoms,
                    &styles,
                    &layout,
                    &mut engine,
                    (w, 400.0),
                    &NO_MEDIA,
                ))
            }
            Some((list, index)) => {
                rebuild(
                    list,
                    index,
                    &m.tree,
                    &atoms,
                    &styles,
                    &layout,
                    &mut engine,
                    (w, 400.0),
                    &NO_MEDIA,
                );
                assert_eq!(list.cmds, fresh.cmds, "rebuilt at {w} with {css:?}");
                assert_eq!(list.glyphs, fresh.glyphs, "rebuilt at {w} with {css:?}");
                moved.push(index.moved);
            }
        }
    }
    // The same text drawn again moves its runs rather than make new ones: all of it but what's restyled or
    // aligned in another width.
    assert_eq!(moved, [19, 19, 10, 1, 10, 19], "runs moved by each rebuild");
}

/// Many changes, marked, merge as few do, sorted.
#[test]
fn many_changes_merge_as_few_do() {
    let len = 1000;
    let mut changed: Vec<Range<usize>> = (0..len)
        .filter(|i| i % 7 < 3 || (60..200).contains(i) || i % 64 == 63 || i % 64 == 0)
        .map(|i| i..i + 1)
        .rev()
        .collect();
    changed.push(999..1000);
    assert!(changed.len() >= SORTED_CHANGES);
    let mut want: Vec<Range<usize>> = Vec::new();
    let mut sorted = changed.clone();
    sorted.sort_unstable_by_key(|r| r.start);
    for r in sorted {
        match want.last_mut() {
            Some(m) if m.end >= r.start => m.end = m.end.max(r.end),
            _ => want.push(r),
        }
    }
    let cmds = vec![Cmd::PopLayer; len];
    let got = merge_changes(&mut changed, &mut Vec::new(), &cmds, vec![0..1, 2..3]);
    assert_eq!(got, want);
    assert!(changed.is_empty());
    // Few are sorted, and merge the same.
    let mut few = vec![5..6, 1..2, 2..3, 9..10, 6..7];
    assert_eq!(
        merge_changes(&mut few, &mut Vec::new(), &cmds, Vec::new()),
        vec![1..3, 5..7, 9..10]
    );
    // Only transforms between two (groups side by side) join them, both ways; a gap with anything else, or
    // a longer one, doesn't.
    let mut grouped = cmds.clone();
    for i in [3, 4, 20, 21] {
        grouped[i] = if i % 2 == 1 {
            Cmd::PopTransform
        } else {
            Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 1.0, 2.0])
        };
    }
    grouped[30..30 + JOINED_GAP + 1].fill(Cmd::PopTransform);
    let mut few = vec![1..3, 5..7, 19..20, 22..23, 29..30, 30 + JOINED_GAP + 1..40];
    let want = vec![1..7, 19..23, 29..30, 30 + JOINED_GAP + 1..40];
    assert_eq!(merge_changes(&mut few, &mut Vec::new(), &grouped, Vec::new()), want);
    let mut many: Vec<Range<usize>> = want
        .iter()
        .flat_map(|r| r.clone())
        .filter(|&i| !matches!(grouped[i], Cmd::PushTransform(_) | Cmd::PopTransform))
        .map(|i| i..i + 1)
        .collect();
    many.extend((100..100 + SORTED_CHANGES).step_by(2).map(|i| i..i + 1));
    // Out of order, so they're marked; in order, they merge as they come.
    let mut in_order = many.clone();
    many.reverse();
    assert_eq!(
        merge_changes(&mut in_order, &mut Vec::new(), &grouped, Vec::new())[..4],
        want[..]
    );
    let got = merge_changes(&mut many, &mut Vec::new(), &grouped, Vec::new());
    assert_eq!(got[..4], want[..]);
}

#[test]
fn floor_px_is_floor() {
    for x in [
        0.0f32,
        -0.0,
        0.5,
        -0.5,
        1.0,
        -1.0,
        2.999,
        -2.001,
        1e7 + 0.5,
        -1e7,
        8_388_608.0,
        3e9,
        -3e9,
        1e-9,
    ] {
        // (Minus zero comes back as zero, the same to `==`.)
        assert_eq!(floor_px(x), x.floor(), "{x}");
    }
    assert!(floor_px(f32::NAN).is_nan());
}

#[test]
fn fills_boxes_over_a_white_canvas() {
    let (_, img) = draw(
        "<div></div>",
        &format!("{BASE} div {{ width: 10px; height: 10px; background: #ff0000 }}"),
        20.0,
        20.0,
    );
    assert_eq!(img.pixel(5, 5), [255, 0, 0, 255]);
    assert_eq!(img.pixel(15, 15), [255, 255, 255, 255]);
}

#[test]
fn rounded_corners_leave_the_corner_out() {
    let css = format!("{BASE} div {{ width: 40px; height: 40px; background: #000; border-radius: 20px }}");
    let (_, img) = draw("<div></div>", &css, 40.0, 40.0);
    assert_eq!(img.pixel(1, 1), [255, 255, 255, 255]);
    assert_eq!(img.pixel(20, 20), [0, 0, 0, 255]);
    // The edge of the circle is antialiased.
    let edge = img.pixel(20, 0)[0];
    assert!(edge > 0 && edge < 255, "{edge}");
}

#[test]
fn opacity_fades_what_it_draws() {
    let css = format!("{BASE} div {{ width: 10px; height: 10px; background: #000; opacity: 0.5 }}");
    let (list, img) = draw("<div></div>", &css, 10.0, 10.0);
    assert!(matches!(list.cmds[0], Cmd::PushOpacity { opacity: 0.5 }));
    assert!(!list.cmds.iter().any(|c| matches!(c, Cmd::PushLayer { .. })));
    let v = img.pixel(5, 5)[0];
    assert!((126..=129).contains(&v), "{v}");
}

#[test]
fn opacity_fades_each_child_but_isolate_composites_them_once() {
    // Two overlapping black squares at half opacity: faded one by one, the overlap shows both (75% black);
    // isolated, the group is drawn whole and then faded (50% black).
    let base = format!(
        "{BASE} #g {{ position: relative; width: 20px; height: 10px; opacity: 0.5 }}              i {{ position: absolute; top: 0; width: 10px; height: 10px; background: #000 }}              #a {{ left: 0 }} #b {{ left: 5px }}"
    );
    let html = r#"<div id="g"><i id="a"></i><i id="b"></i></div>"#;
    let (_, img) = draw(html, &base, 20.0, 10.0);
    let (one, both) = (img.pixel(2, 5)[0], img.pixel(7, 5)[0]);
    assert!((126..=129).contains(&one), "{one}");
    assert!((62..=65).contains(&both), "{both}");
    let (list, img) = draw(html, &format!("{base} #g {{ isolation: isolate }}"), 20.0, 10.0);
    assert!(matches!(list.cmds[0], Cmd::PushLayer { opacity: 0.5, .. }));
    let both = img.pixel(7, 5)[0];
    assert!((126..=129).contains(&both), "{both}");
}

#[test]
fn overflow_hidden_clips_children() {
    let css = format!(
        "{BASE} #o {{ width: 10px; height: 10px; overflow: hidden }} #i {{ width: 30px; height: 30px; background: #00f }}"
    );
    let (_, img) = draw(r#"<div id="o"><div id="i"></div></div>"#, &css, 30.0, 30.0);
    assert_eq!(img.pixel(5, 5), [0, 0, 255, 255]);
    assert_eq!(img.pixel(20, 5), [255, 255, 255, 255]);
}

#[test]
fn body_background_becomes_the_canvas() {
    let (list, img) = draw("", "body { background: #102030; height: 5px }", 20.0, 20.0);
    assert_eq!(list.canvas.to_hex(), "#102030");
    assert!(list.cmds.is_empty(), "{:?}", list.cmds);
    assert_eq!(img.pixel(19, 19), [0x10, 0x20, 0x30, 255]);
}

#[test]
fn borders_take_their_side_colors() {
    let css = format!("{BASE} div {{ width: 20px; height: 20px; border: 4px solid #f00; border-left-color: #0f0 }}");
    let (_, img) = draw("<div></div>", &css, 40.0, 40.0);
    assert_eq!(img.pixel(14, 1), [255, 0, 0, 255]);
    assert_eq!(img.pixel(1, 14), [0, 255, 0, 255]);
    assert_eq!(img.pixel(14, 14), [255, 255, 255, 255]);
}

#[test]
fn column_rules_are_drawn_down_the_middle_of_the_gaps() {
    let css = format!(
        "{BASE} #m {{ width: 60px; columns: 2; column-gap: 10px; column-rule: 4px solid #00f }}
         #m > div {{ height: 20px }}"
    );
    let (_, img) = draw(r#"<div id="m"><div></div><div></div></div>"#, &css, 80.0, 40.0);
    // Columns 25 wide; the gap from 25 to 35, its rule from 28 to 32.
    assert_eq!(img.pixel(30, 10), [0, 0, 255, 255]);
    assert_eq!(img.pixel(27, 10), [255, 255, 255, 255]);
    assert_eq!(img.pixel(33, 10), [255, 255, 255, 255]);
    assert_eq!(img.pixel(30, 25), [255, 255, 255, 255]);
}

#[test]
fn text_puts_ink_inside_its_box() {
    let css = format!("{BASE} p {{ margin: 0; font-size: 20px; color: #000 }}");
    let (list, img) = draw("<p>Hello</p>", &css, 80.0, 30.0);
    assert!(
        list.cmds
            .iter()
            .any(|c| matches!(c, Cmd::Glyphs { glyphs, .. } if glyphs.len() == 5))
    );
    assert_eq!(
        list.cmds
            .iter()
            .map(|c| match c {
                Cmd::Glyphs { glyphs, .. } => glyphs.len(),
                _ => 0,
            })
            .sum::<usize>(),
        list.glyphs.len(),
        "every glyph in a run"
    );
    let dark = (0..30)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .filter(|&(x, y)| img.pixel(x, y)[0] < 100)
        .count();
    assert!(dark > 40, "{dark} dark pixels");
    assert!(
        (60..80).all(|x| (0..30).all(|y| img.pixel(x, y)[0] > 200)),
        "ink past the word"
    );
}

#[test]
fn shadows_darken_outside_the_box() {
    let css =
        format!("{BASE} div {{ margin: 20px; width: 20px; height: 20px; background: #fff; box-shadow: 0 0 8px #000 }}");
    let (_, img) = draw("<div></div>", &css, 60.0, 60.0);
    assert_eq!(img.pixel(30, 30), [255, 255, 255, 255]);
    let near = img.pixel(18, 30)[0];
    let far = img.pixel(5, 30)[0];
    assert!(near < far && far > 240 && near < 200, "near {near} far {far}");
}

#[test]
fn scaling_doubles_geometry() {
    let css = format!("{BASE} div {{ width: 10px; height: 10px; background: #f00 }}");
    let (list, _) = draw("<div></div>", &css, 20.0, 20.0);
    let s = list.scaled(2.0);
    assert_eq!(s.size, (40.0, 40.0));
    let Cmd::Fill { shape, .. } = &s.cmds[0] else { panic!() };
    assert_eq!(shape.rect, Rect::new(0.0, 0.0, 20.0, 20.0));
}

#[test]
fn gradient_stops_spread_evenly() {
    let ctx = LengthCtx {
        font_size: 16.0,
        line_height: 19.2,
        root_font_size: 16.0,
        root_line_height: 19.2,
        viewport: (100.0, 100.0),
        container: (100.0, 100.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    };
    let g = Gradient {
        kind: GradientKind::Linear {
            keyword: false,
            angle: 90.0,
            to_corner: false,
        },
        stops: vec![
            crate::style::values::GradientStop {
                color: crate::style::values::ColorValue::Color(Color::BLACK),
                position: None,
            },
            crate::style::values::GradientStop {
                color: crate::style::values::ColorValue::Color(Color::WHITE),
                position: None,
            },
            crate::style::values::GradientStop {
                color: crate::style::values::ColorValue::Color(Color::BLACK),
                position: None,
            },
        ],
        repeating: false,
        mixing: None,
    };
    let s = stops(&g, 100.0, Color::BLACK, &ctx);
    assert_eq!(s.iter().map(|s| s.offset).collect::<Vec<_>>(), [0.0, 0.5, 1.0]);
}

/// A repeat too fine to draw is one color: its stops' average, each stretch counted by its length, blended
/// premultiplied as the stops are.
#[test]
fn too_fine_repeats_average_their_stops() {
    let stop = |offset, color| Stop { offset, color };
    let (red, blue) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff));
    assert_eq!(
        average(&[stop(0.0, red), stop(1.0, blue)]),
        Color::rgba(0.5, 0.0, 0.5, 1.0)
    );
    // Red for three quarters, then red to blue.
    let a = average(&[stop(0.0, red), stop(0.75, red), stop(1.0, blue)]);
    assert_eq!(a, Color::rgba(0.875, 0.0, 0.125, 1.0));
    // All at one place: every stop the same.
    assert_eq!(
        average(&[stop(0.5, red), stop(0.5, blue)]),
        Color::rgba(0.5, 0.0, 0.5, 1.0)
    );
    // Fading out keeps its color and halves its alpha.
    assert_eq!(
        average(&[stop(0.0, red), stop(1.0, Color::TRANSPARENT)]),
        Color::rgba(1.0, 0.0, 0.0, 0.5)
    );
}
