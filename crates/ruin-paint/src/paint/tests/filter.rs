//! `filter`, drawn on the CPU: its blur, color matrices and drop shadows, and redrawing a filter's insides.

use super::*;

fn near(v: u8, want: u8, by: u8) -> bool {
    v.abs_diff(want) <= by
}

#[test]
fn blur_spreads_past_the_box() {
    let css = format!("{BASE} div {{ margin: 20px; width: 20px; height: 20px; background: #000; filter: blur(3px) }}");
    let (list, img) = draw("<div></div>", &css, 60.0, 60.0);
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::PushFilter(_))));
    // The middle stays black; the edge is half; it reaches out past the box, and no farther than 3 sigma.
    assert!(img.pixel(30, 30)[0] < 4, "{:?}", img.pixel(30, 30));
    let edge = img.pixel(20, 30)[0];
    assert!(near(edge, 128, 24), "edge {edge}");
    let out = img.pixel(17, 30)[0];
    assert!(out > edge && out < 250, "out {out}");
    assert_eq!(img.pixel(10, 30), [255, 255, 255, 255]);
}

#[test]
fn color_filters_are_one_matrix() {
    let red = |f: &str| {
        let css = format!("{BASE} div {{ width: 10px; height: 10px; background: #ff0000; filter: {f} }}");
        draw("<div></div>", &css, 10.0, 10.0).1.pixel(5, 5)
    };
    let gray = red("grayscale(1)");
    assert!(
        gray[0] == gray[1] && gray[1] == gray[2] && near(gray[0], 54, 2),
        "{gray:?}"
    );
    assert_eq!(red("invert(1)"), [0, 255, 255, 255]);
    let half = red("opacity(0.5)");
    assert!(near(half[0], 255, 1) && near(half[1], 128, 2), "{half:?}");
    let dark = red("brightness(0.5)");
    assert!(near(dark[0], 128, 2) && dark[1] == 0, "{dark:?}");
    // Run one after another, as one matrix.
    assert_eq!(red("invert(1) invert(1)"), [255, 0, 0, 255]);
    assert_eq!(red("hue-rotate(0deg) saturate(1) contrast(1)"), [255, 0, 0, 255]);
    assert_eq!(red("none"), [255, 0, 0, 255]);
}

#[test]
fn drop_shadows_follow_the_shape_under_it() {
    let css = format!(
        "{BASE} div {{ margin: 10px; width: 10px; height: 10px; background: #ff0000; filter: drop-shadow(5px 5px 0 #0000ff) }}"
    );
    let (_, img) = draw("<div></div>", &css, 40.0, 40.0);
    assert_eq!(img.pixel(12, 12), [255, 0, 0, 255]);
    assert_eq!(img.pixel(17, 17), [255, 0, 0, 255]);
    assert_eq!(img.pixel(22, 22), [0, 0, 255, 255]);
    assert_eq!(img.pixel(12, 22), [255, 255, 255, 255]);
    // The filter after a shadow runs over both.
    let css = format!(
        "{BASE} div {{ margin: 10px; width: 10px; height: 10px; background: #ff0000; filter: drop-shadow(5px 5px 0 #0000ff) invert(1) }}"
    );
    let (_, img) = draw("<div></div>", &css, 40.0, 40.0);
    assert_eq!(img.pixel(12, 12), [0, 255, 255, 255]);
    assert_eq!(img.pixel(22, 22), [255, 255, 0, 255]);
}

/// A filter's insides aren't clipped by what clips the element, until they're composited: a blur inside an
/// `overflow: hidden` box spreads up to its edge.
#[test]
fn outer_clips_cut_the_result_not_its_insides() {
    let css = format!(
        "{BASE} #c {{ width: 30px; height: 30px; overflow: hidden }} #f {{ margin-left: 20px; width: 20px; height: 30px; background: #000; filter: blur(2px) }}"
    );
    let (_, img) = draw("<div id=\"c\"><div id=\"f\"></div></div>", &css, 40.0, 30.0);
    // Black past the clip is blurred in from beyond it, so just inside the clip's edge is near black.
    assert!(img.pixel(29, 15)[0] < 8, "{:?}", img.pixel(29, 15));
    assert_eq!(img.pixel(35, 15), [255, 255, 255, 255]);
}

/// Changing what's under a filter redraws as far as the filter carries it: the same as drawing the list anew.
#[test]
fn redrawing_inside_a_filter_matches_a_fresh_drawing() {
    for filter in [
        "blur(4px)",
        "drop-shadow(6px 2px 3px #00f)",
        "grayscale(1) blur(1px)",
        "sepia(0.5)",
    ] {
        let css = format!(
            "{BASE} #f {{ margin: 15px; width: 30px; height: 30px; filter: {filter} }} i {{ display: block; height: 10px; background: #f00 }} #b {{ background: #0a0 }}"
        );
        let (list, _) = draw(
            "<div id=\"f\"><i id=\"a\"></i><i id=\"b\"></i><i></i></div>",
            &css,
            64.0,
            64.0,
        );
        let mut engine = TextEngine::new();
        let mut live = cpu::Renderer::new();
        live.render(&list, &mut engine, None);
        // Recolor the middle stripe, in place.
        let mut changed = list.clone();
        let at = changed
            .cmds
            .iter()
            .position(|c| matches!(c, Cmd::Fill { paint: Paint::Solid(c), .. } if c.to_hex() == "#00aa00"))
            .expect("the green stripe");
        if let Cmd::Fill { paint, .. } = &mut changed.cmds[at] {
            *paint = Paint::Solid(Color::rgba(0.0, 0.0, 1.0, 1.0));
        }
        let redrawn = live
            .render(&changed, &mut engine, Some(std::slice::from_ref(&(at..at + 1))))
            .clone();
        let fresh = cpu::render(&changed, &mut engine);
        assert!(redrawn.pixels == fresh.pixels, "{filter}: redrawn differs from fresh");
        assert!(redrawn.pixels != cpu::render(&list, &mut engine).pixels, "{filter}");
    }
}

/// Blurs of filters, drop shadows and a backdrop draw the same on four threads as on one: kept on one at 1x, big
/// enough to share across them at 2x and 3x.
#[test]
fn big_blurs_on_several_threads_draw_as_on_one() {
    let css = format!(
        "{BASE} html {{ background: #fff }} div {{ margin: 12px; width: 300px; height: 90px; background: #c42 }}
        #b {{ filter: blur(9px) }} #s {{ filter: drop-shadow(5px 9px 7px #00f8) }}
        #m {{ filter: grayscale(1) drop-shadow(0 0 11px #0a0) }}
        #k {{ position: absolute; left: 40px; top: 30px; width: 260px; height: 200px; background: none;
            backdrop-filter: blur(6px) }}"
    );
    let (list, _, mut engine) = draw_with_engine(
        "<div id=\"b\"></div><div id=\"s\"></div><div id=\"m\"></div><div id=\"k\"></div>",
        &css,
        360.0,
        420.0,
    );
    for scale in [1.0, 2.0, 3.0] {
        let list = list.scaled(scale);
        let mut threaded = cpu::Renderer::new();
        threaded.set_jobs(crate::jobs::Pool::new(crate::jobs::Scoped(4)));
        let mut serial = cpu::Renderer::new();
        serial.set_jobs(crate::jobs::Pool::serial());
        let a = threaded.render(&list, &mut engine, None).clone();
        let b = serial.render(&list, &mut engine, None).clone();
        assert!(a.pixels == b.pixels, "@{scale}x: four threads differ from one");
        assert!(a.pixels == cpu::render(&list, &mut engine).pixels, "@{scale}x");
    }
}

/// Half black, half white, under a box at 10..50 by 10..50 that filters what's under it.
fn backdrop(filter: &str, extra: &str) -> (DisplayList, cpu::Image) {
    let css = format!(
        "{BASE} html {{ background: #fff }} #l {{ width: 30px; height: 60px; background: #000 }} #g {{ position: absolute; left: 10px; top: 10px; width: 40px; height: 40px; backdrop-filter: {filter} }} {extra}"
    );
    draw("<div id=\"l\"></div><div id=\"g\"></div>", &css, 60.0, 60.0)
}

#[test]
fn a_backdrop_filter_blurs_what_is_under_the_box_only() {
    let (list, img) = backdrop("blur(3px)", "");
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::Backdrop { .. })));
    // The edge between black and white is gray inside the box, and sharp outside it.
    let inside = img.pixel(30, 30)[0];
    assert!(near(inside, 128, 24), "inside {inside}");
    assert!(img.pixel(28, 30)[0] < inside && img.pixel(32, 30)[0] > inside);
    assert_eq!(img.pixel(29, 5), [0, 0, 0, 255]);
    assert_eq!(img.pixel(30, 5), [255, 255, 255, 255]);
    // Far from the edge, it's what it was.
    assert_eq!(img.pixel(15, 30), [0, 0, 0, 255]);
    assert_eq!(img.pixel(45, 30), [255, 255, 255, 255]);
}

#[test]
fn a_backdrop_filter_is_cut_to_the_rounded_box_and_under_its_background() {
    let (_, img) = backdrop(
        "invert(1)",
        "#g { border-radius: 20px; background: rgba(255, 0, 0, 0.5) } #l { background: #00f }",
    );
    // Inverted blue is yellow, under half red: orange; white inverted is black, under half red.
    let p = img.pixel(20, 30);
    assert!(near(p[0], 255, 2) && near(p[1], 128, 2) && p[2] < 2, "{p:?}");
    let p = img.pixel(40, 30);
    assert!(near(p[0], 128, 2) && p[1] < 2 && p[2] < 2, "{p:?}");
    // Past the rounded corner, nothing changed.
    assert_eq!(img.pixel(11, 11), [0, 0, 255, 255]);
}

#[test]
fn what_draws_after_a_backdrop_is_not_in_it() {
    let (_, img) = backdrop(
        "invert(1)",
        "#t { position: absolute; left: 35px; top: 35px; width: 10px; height: 10px; background: #f00 }",
    );
    assert_eq!(img.pixel(40, 20), [0, 0, 0, 255]);
    let css = format!(
        "{BASE} html {{ background: #fff }} #g {{ position: absolute; left: 10px; top: 10px; width: 40px; height: 40px; backdrop-filter: invert(1) }} #t {{ position: absolute; left: 35px; top: 35px; width: 10px; height: 10px; background: #f00 }}"
    );
    let (_, img) = draw("<div id=\"g\"></div><div id=\"t\"></div>", &css, 60.0, 60.0);
    assert_eq!(img.pixel(40, 40), [255, 0, 0, 255]);
    assert_eq!(img.pixel(20, 20), [0, 0, 0, 255]);
}

/// The ways an element draws in layers of its own, each with what makes it one.
const OWN_LAYERS: [&str; 8] = [
    "mask: linear-gradient(#000, #000)",
    "mask: linear-gradient(90deg, #000, transparent)",
    "filter: blur(1px)",
    "mix-blend-mode: difference",
    "isolation: isolate; opacity: 0.5",
    "mask: linear-gradient(#000, transparent); filter: invert(1)",
    "mask: linear-gradient(#000, transparent); mix-blend-mode: difference",
    "mask: linear-gradient(#000, transparent); filter: hue-rotate(90deg) blur(1px); mix-blend-mode: multiply",
];

/// Glass on an element that draws in layers of its own shows what's under them all, and its mask, filter and blend mode
/// are done to it too.
#[test]
fn a_backdrop_filter_reads_what_is_under_the_elements_own_layers() {
    let (_, plain) = backdrop("invert(1)", "");
    let (_, same) = backdrop("invert(1)", "#g { mask: linear-gradient(#000, #000) }");
    assert!(plain.pixels == same.pixels, "a mask that hides nothing changes nothing");
    let (_, same) = backdrop("invert(1)", "#g { isolation: isolate }");
    assert!(plain.pixels == same.pixels, "a group of its own changes nothing");
    // Black, inverted, then inverted by the element's own filter: black again.
    let (list, twice) = backdrop("invert(1)", "#g { filter: invert(1) }");
    assert!(list.cmds.iter().any(|c| matches!(c, Cmd::Backdrop { own: 1, .. })));
    assert_eq!(twice.pixel(20, 30), [0, 0, 0, 255]);
    assert_eq!(twice.pixel(40, 30), [255, 255, 255, 255]);
    // White glass over black, half there.
    let (_, half) = backdrop(
        "invert(1)",
        "#g { mask: linear-gradient(rgb(0 0 0 / 0.5), rgb(0 0 0 / 0.5)) }",
    );
    let p = half.pixel(20, 30);
    assert!(near(p[0], 128, 2) && p[3] == 255, "{p:?}");
    // The difference of white glass and the black under it is white, and of black glass and white white too.
    let (_, blended) = backdrop("invert(1)", "#g { mix-blend-mode: difference }");
    assert_eq!(blended.pixel(20, 30), [255, 255, 255, 255]);
    assert_eq!(blended.pixel(40, 30), [255, 255, 255, 255]);
    // What the element holds is over its glass, and masked with it.
    let css = format!(
        "{BASE} html {{ background: #000 }} #g {{ width: 40px; height: 40px; backdrop-filter: invert(1); mask: linear-gradient(90deg, #000 50%, transparent 50%) }} #i {{ width: 40px; height: 20px; background: #f00 }}"
    );
    let (_, img) = draw("<div id=\"g\"><div id=\"i\"></div></div>", &css, 60.0, 60.0);
    assert_eq!(img.pixel(10, 10), [255, 0, 0, 255]);
    assert_eq!(img.pixel(10, 30), [255, 255, 255, 255]);
    assert_eq!(img.pixel(30, 10), [0, 0, 0, 255]);
    assert_eq!(img.pixel(30, 30), [0, 0, 0, 255]);
}

/// Glass on an element that draws in layers of its own redraws in parts, and on several threads, as it does whole.
#[test]
fn redrawing_under_glass_in_its_own_layers_matches_a_fresh_drawing() {
    for own in OWN_LAYERS {
        let css = format!(
            "{BASE} html {{ background: #fff }} i {{ display: block; height: 10px; background: #f00 }} #b {{ background: #0a0 }} #g {{ position: absolute; left: 6px; top: 4px; width: 30px; height: 20px; backdrop-filter: blur(2px) invert(1); {own} }} #h {{ width: 12px; height: 9px; background: #08f }}"
        );
        let html = "<i id=\"a\"></i><i id=\"b\"></i><i></i><div id=\"g\"><div id=\"h\"></div></div>";
        let (list, _) = draw(html, &css, 64.0, 64.0);
        for (old, new) in [("#00aa00", 0x0000ff), ("#0088ff", 0xffee00)] {
            let mut engine = TextEngine::new();
            let mut live = cpu::Renderer::new();
            live.render(&list, &mut engine, None);
            let mut changed = list.clone();
            let at = changed
                .cmds
                .iter()
                .position(|c| matches!(c, Cmd::Fill { paint: Paint::Solid(c), .. } if c.to_hex() == old))
                .expect("the box recolored");
            if let Cmd::Fill { paint, .. } = &mut changed.cmds[at] {
                *paint = Paint::Solid(Color::from_hex(new));
            }
            let redrawn = live
                .render(&changed, &mut engine, Some(std::slice::from_ref(&(at..at + 1))))
                .clone();
            let fresh = cpu::render(&changed, &mut engine);
            assert!(
                redrawn.pixels == fresh.pixels,
                "{own}: {old} redrawn differs from fresh"
            );
            let mut threaded = cpu::Renderer::new();
            threaded.set_jobs(crate::jobs::Pool::new(crate::jobs::Scoped(4)));
            let threaded = threaded.render(&changed, &mut engine, None).clone();
            assert!(threaded.pixels == fresh.pixels, "{own}: four threads differ from one");
        }
    }
}

/// Changing what's under a backdrop redraws it as far as it carries the change: the same as drawing anew.
#[test]
fn redrawing_under_a_backdrop_matches_a_fresh_drawing() {
    for filter in ["blur(4px)", "invert(1) blur(1px)", "drop-shadow(3px 3px 2px #00f)"] {
        let css = format!(
            "{BASE} html {{ background: #fff }} i {{ display: block; height: 10px; background: #f00 }} #b {{ background: #0a0 }} #g {{ position: absolute; left: 6px; top: 4px; width: 30px; height: 20px; backdrop-filter: {filter} }}"
        );
        let (list, _) = draw(
            "<i id=\"a\"></i><i id=\"b\"></i><i></i><div id=\"g\"></div>",
            &css,
            64.0,
            64.0,
        );
        let mut engine = TextEngine::new();
        let mut live = cpu::Renderer::new();
        live.render(&list, &mut engine, None);
        let mut changed = list.clone();
        let at = changed
            .cmds
            .iter()
            .position(|c| matches!(c, Cmd::Fill { paint: Paint::Solid(c), .. } if c.to_hex() == "#00aa00"))
            .expect("the green stripe");
        if let Cmd::Fill { paint, .. } = &mut changed.cmds[at] {
            *paint = Paint::Solid(Color::rgba(0.0, 0.0, 1.0, 1.0));
        }
        let redrawn = live
            .render(&changed, &mut engine, Some(std::slice::from_ref(&(at..at + 1))))
            .clone();
        let fresh = cpu::render(&changed, &mut engine);
        assert!(redrawn.pixels == fresh.pixels, "{filter}: redrawn differs from fresh");
    }
}

/// Glass at the page's edges reads nothing past them, as the GPU's copy of its target does: what the page's
/// canvas is (the root's background), or what's drawn past the edges, doesn't show through it.
#[test]
fn a_backdrop_at_the_page_edges_reads_nothing_past_them() {
    let glass = |canvas: &str, (at, size): (i32, i32), past: &str| {
        let css = format!(
            "{BASE} html {{ background: {canvas} }} #l {{ position: absolute; left: {at}px; top: {at}px; width: {size}px; height: {size}px; background: linear-gradient(90deg, #f00 50%, #00f 50%) }} #p {{ position: absolute; left: 60px; top: 0; width: 30px; height: 60px; background: {past} }} #g {{ position: absolute; left: 0; top: 0; width: 60px; height: 60px; backdrop-filter: blur(4px) }} #h {{ position: absolute; left: 36px; top: 36px; width: 24px; height: 24px; backdrop-filter: blur(3px) invert(1) }}"
        );
        let body = "<div id=\"l\"></div><div id=\"p\"></div><div id=\"g\"></div><div id=\"h\"></div>";
        draw(body, &css, 60.0, 60.0)
    };
    let page = (0, 60);
    let (list, white) = glass("#fff", page, "#fff");
    assert!(list.canvas.a > 0.0, "the root's background is the canvas's");
    let (_, black) = glass("#000", page, "#fff");
    assert!(
        white.pixels == black.pixels,
        "the canvas shows through the glass at the edges"
    );
    // What's drawn past the edges is past them too: a box beyond the right edge, or the page's own drawing
    // reaching past all four.
    let (_, green) = glass("#fff", page, "#0f0");
    assert!(
        white.pixels == green.pixels,
        "a box past the edge shows through the glass"
    );
    let (_, wide) = glass("#fff", (-30, 120), "#fff");
    let (_, wide_black) = glass("#000", (-30, 120), "#0f0");
    assert!(wide.pixels == wide_black.pixels);
    // At the edges the blur fades into what's past them, so what's under the glass shows more there: the page's
    // blue under the inverted glass at the bottom-right corner is yellow, partly.
    let corner = white.pixel(59, 59);
    let middle = white.pixel(48, 48);
    assert!(corner[2] > middle[2], "{corner:?} {middle:?}");
}

/// A filter's steps work out only what comes to show, from what isn't empty: cut by the page's edge or by a clip, or
/// moved in from past the edge, what's left is what the whole of it is there.
#[test]
fn a_filter_cut_by_an_edge_is_the_whole_one_there() {
    // Each with how much rounding it's off by: none, but where the sums slide (`Slide`).
    for (filter, off) in [
        ("blur(5px)", 0),
        ("blur(90px)", 1),
        ("blur(1000000px)", 1),
        ("drop-shadow(-26px 9px 4px #00f) blur(3px)", 0),
        ("blur(2px) invert(1) drop-shadow(12px -30px 0 #0a0)", 0),
        ("drop-shadow(40px 0 100px #f0f)", 1),
    ] {
        // The same boxes on a page of 40 by 40 whose corner is at (20, 20) of the bigger one's, and there in a clip.
        let boxes = |at: i32, size: i32, clip: &str| {
            let css = format!(
                "{BASE} #c {{ position: absolute; left: {at}px; top: {at}px; {clip} }}
                i {{ position: absolute; filter: {filter} }}
                #a {{ left: -12px; top: 6px; width: 20px; height: 11px; background: #c42 }}
                #b {{ left: 44px; top: 25px; width: 9px; height: 30px; background: #28f }}"
            );
            draw(
                "<div id=\"c\"><i id=\"a\"></i><i id=\"b\"></i></div>",
                &css,
                size as f32,
                size as f32,
            )
            .1
        };
        let whole = boxes(20, 80, "");
        let page = boxes(0, 40, "");
        let clipped = boxes(20, 80, "width: 40px; height: 40px; overflow: hidden");
        for (x, y) in (0..40).flat_map(|x| (0..40).map(move |y| (x, y))) {
            let want = whole.pixel(x + 20, y + 20);
            let same = |got: [u8; 4]| got.iter().zip(want).all(|(a, b)| near(*a, b, off));
            assert!(
                same(page.pixel(x, y)),
                "{filter}: the page at ({x}, {y}): {:?} for {want:?}",
                page.pixel(x, y)
            );
            let cut = clipped.pixel(x + 20, y + 20);
            assert!(same(cut), "{filter}: the clip at ({x}, {y}): {cut:?} for {want:?}");
        }
    }
}

/// A picture has room past its edges for what filters bring in from there: as far as nested ones reach together, and none
/// for a backdrop, which reads the page alone, unless a filter around it reads further.
#[test]
fn a_picture_has_room_for_its_filters_and_not_for_its_backdrops() {
    let margin = |body: &str| {
        let css = format!(
            "{BASE} .f {{ filter: blur(2px) }} .g {{ filter: blur(3px) }} .b {{ backdrop-filter: blur(20px) }}"
        );
        cpu::viewport::filter_margin(&draw(body, &css, 50.0, 50.0).0)
    };
    let cards = "<div class=\"b\">a</div>".repeat(40);
    assert_eq!(margin(&cards), 0);
    assert_eq!(margin("<div class=\"f\">a</div><div class=\"g\">b</div>"), 9);
    assert_eq!(
        margin("<div class=\"f\"><div class=\"g\">b</div></div><div class=\"g\">c</div>"),
        15
    );
    assert_eq!(
        margin(&format!(
            "{cards}<div class=\"f\"><div class=\"b\">b</div></div>{cards}"
        )),
        66
    );
}
