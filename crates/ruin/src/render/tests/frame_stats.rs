use super::*;
use crate::render::capture::FrameCapture;

const STACKED: &str = r#"<html><head><style>
    body { margin: 0; background: white }
    #a { position: absolute; left: 10px; top: 10px; width: 50px; height: 40px; background: rgb(255 0 0 / 0.5) }
    #b { position: absolute; left: 30px; top: 20px; width: 50px; height: 40px; background: rgb(0 0 255 / 0.5) }
    #c { position: absolute; left: 100px; top: 0; width: 60px; height: 60px; overflow: hidden; border-radius: 8px }
    #c div { width: 200px; height: 200px; background: green }
    #d { position: absolute; left: 0; top: 70px; width: 30px; height: 20px; background: black; opacity: 0 }
    </style></head><body><div id="a"></div><div id="b"></div><div id="c"><div></div></div><div id="d"></div>
    </body></html>"#;

fn prepared(html: &str) -> RenderCore {
    let mut doc = Document::from_html("stats.html", html);
    let frame = doc.frame(Viewport {
        width: 200.0,
        height: 100.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    core
}

#[test]
fn frame_stats_count_the_fragments_each_quad_shades_in_its_clips() {
    let core = prepared(STACKED);
    let s = core.frame_stats();
    assert_eq!(s.pixels, 200 * 100);
    assert_eq!(s.render_passes, 1);
    assert!(s.draws >= 1);
    // The canvas, both boxes, and the green box cut to its 60 by 60 clip; the faded-out box shades nothing.
    let want = 200 * 100 + 50 * 40 + 50 * 40 + 60 * 60;
    assert_eq!(s.fragments, want, "{s}");
    assert_eq!(s.kinds[FILL as usize].fragments, want);
    assert_eq!(s.passes.len(), 1);
    assert_eq!(s.passes[0].fragments, want);
    // Only the green box is drawn in a clip.
    assert_eq!(s.clip_tests, 60 * 60, "{s}");
    assert!((s.overdraw() - want as f64 / 20_000.0).abs() < 1e-9);
    assert!(s.to_string().contains("fill"));
}

#[test]
fn overdraw_counts_each_pixels_fragments() {
    let core = prepared(STACKED);
    let map = core.overdraw();
    assert_eq!(map.size, (200, 100));
    let at = |x: usize, y: usize| map.counts[y * 200 + x];
    assert_eq!(at(5, 5), 1);
    assert_eq!(at(35, 25), 3);
    assert_eq!(at(130, 30), 2);
    assert_eq!(at(170, 30), 1);
    assert_eq!(at(10, 80), 1);
    assert_eq!(map.max(), 3);
    let total: u64 = map.counts.iter().map(|&n| u64::from(n)).sum();
    assert_eq!(total, core.frame_stats().fragments);
    let heat = map.heat_map();
    assert_eq!(heat.len(), 200 * 100 * 4);
    assert_ne!(heat[..4], heat[(25 * 200 + 35) * 4..][..4]);
}

#[test]
fn layers_count_their_own_pass_and_composite() {
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0 }
        #l { position: absolute; left: 20px; top: 20px; width: 40px; height: 30px; opacity: 0.5; isolation: isolate }
        #l div { width: 40px; height: 30px; background: red }
        </style></head><body><div id="l"><div></div></div></body></html>"#,
    );
    let s = core.frame_stats();
    // The layer's texture, then the frame: the box into the layer, and the layer composited.
    assert_eq!(s.render_passes, 2, "{s}");
    assert_eq!(s.passes.len(), 2);
    assert_eq!(s.layer_pixels, 40 * 30);
    assert_eq!(s.kinds[LAYER as usize].fragments, 40 * 30);
    assert_eq!(s.kinds[FILL as usize].fragments, 40 * 30);
    let map = core.overdraw();
    assert_eq!(map.counts[30 * 200 + 30], 2);
    assert_eq!(map.counts[5 * 200 + 5], 0);
}

#[test]
fn borders_and_shadows_count_only_their_ring() {
    // A 100 by 60 border box with 2px sides, and a shadow around an 80 by 40 box: neither shades its inside.
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0 }
        #b { position: absolute; left: 10px; top: 10px; width: 96px; height: 56px; border: 2px solid red }
        #s { position: absolute; left: 140px; top: 20px; width: 40px; height: 40px; box-shadow: 0 0 4px black }
        </style></head><body><div id="b"></div><div id="s"></div></body></html>"#,
    );
    let s = core.frame_stats();
    // The border's hollow is its inside a pixel in from each side: 100x60 less 94x54.
    assert_eq!(s.kinds[BORDER as usize].fragments, 100 * 60 - 94 * 54, "{s}");
    // The shadow's quad reaches 3 sigma (6px) and a pixel past its box; its hollow is the box a pixel in.
    assert_eq!(s.kinds[SHADOW as usize].fragments, 54 * 54 - 38 * 38, "{s}");
    let map = core.overdraw();
    assert_eq!(map.counts[40 * 200 + 50], 0);
    assert_eq!(map.counts[11 * 200 + 50], 1);
    let total: u64 = map.counts.iter().map(|&n| u64::from(n)).sum();
    assert_eq!(total, s.fragments);
}

#[test]
fn scaled_flipped_and_turned_shadows_count_only_their_ring() {
    // The same 20 by 20 box with a 4px shadow (2px sigma: its quad reaches 7px past it), doubled from its corner,
    // flipped and turned a quarter about its middle: each still leaves its inside out, its hollow scaled with it;
    // turned slightly, only when the largest level box inside it is big enough.
    let shadow = |transform: &str| {
        let core = prepared(&format!(
            r#"<html><head><style>
            body {{ margin: 0 }}
            #s {{ position: absolute; left: 30px; top: 30px; width: 20px; height: 20px;
                 box-shadow: 0 0 4px black; transform: {transform} }}
            </style></head><body><div id="s"></div></body></html>"#
        ));
        core.frame_stats().kinds[SHADOW as usize].fragments
    };
    // Untransformed: a 34px quad less the box a pixel in, 18px.
    assert_eq!(shadow("none"), 34 * 34 - 18 * 18);
    // Doubled: a 68px quad and a pixel more each way, less the 40px box a pixel in.
    assert_eq!(shadow("scale(2)"), 70 * 70 - 38 * 38);
    assert_eq!(shadow("scale(-1, 1)"), 36 * 36 - 18 * 18);
    let quarter = shadow("rotate(90deg)");
    assert!(quarter <= 37 * 37 - 17 * 17, "{quarter}");
    // Turned 10 degrees, the level box inside it is too small to be worth a ring.
    let turned = shadow("rotate(10deg)");
    assert!(turned > 40 * 40, "{turned}");
    // Turned 10 degrees and six times the size about its middle, its quad (34px, six times, turned) is about 236px
    // across, about 158 by 100 of it in the 200 by 100 view; it leaves out the level box inside its hollow, about
    // 93px across, a pixel in.
    let big = shadow("rotate(10deg) scale(6)");
    assert!(big < 158 * 100 - 80 * 80, "{big}");
    assert!(big > 158 * 100 - 100 * 100, "{big}");
}

#[test]
fn long_runs_of_plain_items_draw_plain() {
    // The canvas and a big fill are plain; a repeating linear gradient isn't; a clipped fill isn't; small plain
    // fills stay with the whole shader.
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0; background: white }
        #big { position: absolute; width: 200px; height: 100px; background: #abc; border-radius: 6px }
        #g { position: absolute; width: 20px; height: 20px; background: repeating-linear-gradient(red, blue 5px) }
        #s { position: absolute; left: 30px; width: 10px; height: 10px; background: red }
        #c { position: absolute; left: 50px; width: 40px; height: 40px; overflow: hidden; border-radius: 9px }
        #c div { width: 80px; height: 80px; background: green }
        </style></head><body><div id="big"></div><div id="g"></div><div id="s"></div><div id="c"><div></div></div>
        </body></html>"#,
    );
    let n = core.instance_count();
    let mut runs = Vec::new();
    core.runs(0..n, &mut runs);
    // In order, all of them, alternating.
    assert_eq!(runs.first().map(|r| r.0.start), Some(0), "{runs:?}");
    assert_eq!(runs.last().map(|r| r.0.end), Some(n), "{runs:?}");
    assert!(
        runs.windows(2).all(|w| w[0].0.end == w[1].0.start && w[0].1 != w[1].1),
        "{runs:?}"
    );
    // The canvas and the big fill draw plain; the rest (the repeating gradient, the small fill, the clipped one)
    // don't.
    assert_eq!(runs[0], (0..2, Shading::Plain), "{runs:?}");
    assert_eq!(runs[1], (2..n, Shading::Page), "{runs:?}");
    assert!((2..n).all(|k| !core.plain(k as usize) || core.quad(k as usize).is_some_and(|q| area(q) < PLAIN_RUN)));
}

/// A box in a clip path covered from its edges draws with the clipped shader, a big blur in one with the clipped
/// filter's, and the same outside it with the page's and the filter's.
#[test]
fn clip_paths_covered_from_their_edges_draw_with_shaders_of_their_own() {
    let page = |clip: &str| {
        prepared(&format!(
            r#"<html><head><style>
            body {{ margin: 0 }}
            #c {{ position: absolute; width: 80px; height: 60px; transform: rotate(5deg) scale(1.1); clip-path: {clip} }}
            #a {{ width: 40px; height: 30px; background: red }}
            #b {{ width: 40px; height: 30px; background: blue; filter: blur(12px) }}
            </style></head><body><div id="c"><div id="a"></div><div id="b"></div></div></body></html>"#
        ))
    };
    let shadings = |core: &RenderCore| {
        (0..core.instance_count())
            .map(|k| core.shading(k as usize))
            .collect::<Vec<_>>()
    };
    let clipped = shadings(&page("path('M 0 0 L 80 0 Q 60 30 40 60 Z')"));
    assert!(clipped.contains(&Shading::Clipped), "{clipped:?}");
    assert!(clipped.contains(&Shading::ClippedFilter), "{clipped:?}");
    let open = shadings(&page("none"));
    assert!(
        open.contains(&Shading::Page) && open.contains(&Shading::Filter),
        "{open:?}"
    );
    assert!(
        !open.contains(&Shading::Clipped) && !open.contains(&Shading::ClippedFilter),
        "{open:?}"
    );
}

/// With the page shader's parts in its place, each run draws with the part that has its items' kinds, in order and
/// joined; what other shaders draw, and long plain runs, stay as they are.
#[test]
fn page_parts_draw_the_page_shaders_runs() {
    let mut core = prepared(
        r#"<html><head><style>
        body { margin: 0; background: white }
        div { position: absolute; width: 40px; height: 40px; left: 10px; top: 10px }
        #big { width: 200px; height: 100px; background: #abc }
        .b { border: 1px solid red }
        .g { background: repeating-linear-gradient(red, blue 5px) }
        #l { opacity: 0.5; isolation: isolate; background: red }
        #blur { filter: blur(12px); background: red }
        </style></head><body><div id="big"></div><div class="b"></div><div class="b"></div><div class="g"></div>
        <div class="b"></div><div id="l"><div class="b"></div></div><div id="blur"></div></body></html>"#,
    );
    let n = core.instance_count();
    let cut = |core: &RenderCore| {
        let mut runs = Vec::new();
        core.runs(0..n, &mut runs);
        assert!(
            runs.windows(2).all(|w| w[0].0.end == w[1].0.start && w[0].1 != w[1].1),
            "{runs:?}"
        );
        assert_eq!((runs[0].0.start, runs.last().unwrap().0.end), (0, n), "{runs:?}");
        runs
    };
    let whole = cut(&core);
    core.set_page_parts(true);
    let parts = cut(&core);
    let of = |runs: &[(Range<u32>, Shading)], k: u32| runs.iter().find(|r| r.0.contains(&k)).unwrap().1;
    let mut seen = Vec::new();
    for k in 0..n {
        match (of(&whole, k), of(&parts, k)) {
            (Shading::Page, part) => {
                assert_eq!(part, core.shading(k as usize), "instance {k} alone");
                seen.push(part);
            }
            (other, same) => assert_eq!(other, same, "instance {k}"),
        }
    }
    for part in [Shading::Boxes, Shading::Gradients, Shading::Pictures] {
        assert!(seen.contains(&part), "{part:?} in {parts:?}");
    }
    assert!(
        parts.iter().any(|r| r.1 == Shading::Plain) && parts.iter().any(|r| r.1 == Shading::Filter),
        "{parts:?}"
    );
    core.set_page_parts(false);
    assert_eq!(cut(&core), whole);
}

#[test]
fn gradients_sampled_once_are_plain() {
    // Linear, radial and conic gradients, tiled or not, and repeating radial ones are plain, sampled once a pixel; a repeating
    // linear one (filtered), one with gaps between its tiles, a transformed one and a clipped one aren't.
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0; background: white }
        div { position: absolute; width: 20px; height: 20px }
        #l { background: linear-gradient(red, blue) }
        #r { left: 20px; background: radial-gradient(red, blue) }
        #c { left: 40px; background: conic-gradient(red, blue) }
        #t { left: 60px; background: linear-gradient(red, blue) 0 0 / 5px 5px }
        #rr { left: 80px; background: repeating-radial-gradient(red, transparent 2px, blue 4px) }
        #rl { left: 100px; background: repeating-linear-gradient(red, blue 4px) }
        #g { left: 120px; background: linear-gradient(red, blue) space; background-size: 6px 6px }
        #x { left: 140px; background: linear-gradient(red, blue); transform: rotate(10deg) }
        #k { left: 160px; overflow: hidden; border-radius: 5px }
        #k p { margin: 0; width: 40px; height: 40px; background: linear-gradient(red, blue) }
        </style></head><body><div id="l"></div><div id="r"></div><div id="c"></div><div id="t"></div>
        <div id="rr"></div><div id="rl"></div><div id="g"></div><div id="x"></div><div id="k"><p></p></div>
        </body></html>"#,
    );
    let plain: Vec<bool> = (0..core.instance_count() as usize)
        .filter(|&k| matches!(core.cpu_hot[k].kind & KIND, LINEAR | RADIAL | CONIC))
        .map(|k| core.plain(k))
        .collect();
    assert_eq!(plain, [true, true, true, true, true, false, false, false, false]);
}

/// A gradient that turns transparent before its box's edges shades only the box around what it colors, as the
/// vertex stage cuts its quad (paint.wgsl `gradient_reach`): a circle's glow its circle's box, a fade down the top
/// of its box; a repeating one all of its box.
#[test]
fn fading_gradients_shade_only_the_box_around_what_they_color() {
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0 }
        div { position: absolute; top: 0; width: 100px; height: 100px }
        #glow { left: 0; background: radial-gradient(circle 20px at 30px 40px, red, transparent) }
        #fade { left: 100px; background: linear-gradient(red, transparent 25%) }
        #ring { left: 0; background: repeating-radial-gradient(circle 20px at 30px 40px, red, transparent) }
        </style></head><body><div id="glow"></div><div id="fade"></div><div id="ring"></div></body></html>"#,
    );
    let s = core.frame_stats();
    // The glow's 40 by 40 box and the fade's top 25 rows, each a unit around; the rings all of their box.
    let glow = 42 * 42;
    let fade = 100 * 26;
    assert_eq!(s.kinds[RADIAL as usize].fragments, glow + 100 * 100, "{s}");
    assert_eq!(s.kinds[LINEAR as usize].fragments, fade, "{s}");
}

/// A round dial's shadow leaves out the square inside its circle, a unit in from where the circle's curve is at 45
/// degrees, rather than only the band between its corners, which a circle hasn't got (paint.wgsl `hollow_round`).
#[test]
fn a_round_boxs_shadow_skips_the_square_inside_its_circle() {
    let core = prepared(
        r#"<html><head><style>
        body { margin: 0 }
        div { position: absolute; left: 20px; top: 20px; width: 60px; height: 60px; border-radius: 50%;
            box-shadow: 0 0 10px #000 }
        </style></head><body><div></div></body></html>"#,
    );
    let s = core.frame_stats();
    // The quad reaches three blurs (sigma 5) and a unit past the box: 4 to 96. The circle's curve is at 45 degrees
    // 8.79 in from its sides, so its hollow is 30 to 70.
    assert_eq!(s.kinds[SHADOW as usize].fragments, 92 * 92 - 40 * 40, "{s}");
}

#[test]
fn a_paths_fragments_count_the_edges_their_tiles_list() {
    // A triangle too big for a mask, the page showing its top: its fragments read the edges near them, a few
    // each, and a page with no path reads none.
    let core = prepared(
        r#"<html><body style="margin: 0"><svg width="1500" height="1000" viewBox="0 0 1500 1000">
        <path d="M10 990 L100 5 L1490 990 Z" fill="teal"/></svg></body></html>"#,
    );
    let s = core.frame_stats();
    let frags = s.kinds[PATH as usize].fragments;
    assert!(frags > 0, "{s}");
    assert!(s.path_edges > 0 && s.path_edges <= frags * 3, "{s}");
    assert_eq!(prepared(STACKED).frame_stats().path_edges, 0);
}

#[test]
fn each_path_reads_its_edges_from_its_own_program() {
    // Two paths too big for masks: each is counted from its own program, whatever follows it in the stops, so
    // together they read what each reads alone.
    let svg = |left: u32, d: &str| {
        format!(
            r#"<svg style="position: absolute; left: {left}px; top: 0" width="1500" height="1000"
            viewBox="0 0 1500 1000"><path d="{d}" fill="teal"/></svg>"#
        )
    };
    let a = svg(0, "M10 990 L100 5 L1490 990 Z");
    let b = svg(60, "M5 5 L1400 40 L700 990 Z");
    let edges = |body: String| {
        let s = prepared(&format!(r#"<html><body style="margin: 0">{body}</body></html>"#)).frame_stats();
        (s.path_edges, s.kinds[PATH as usize].instances)
    };
    let (alone_a, n_a) = edges(a.clone());
    let (alone_b, n_b) = edges(b.clone());
    let (both, n) = edges(a + &b);
    assert!(alone_a > 0 && alone_b > 0);
    assert_eq!(n, n_a + n_b);
    assert_eq!(both, alone_a + alone_b);
}

/// What a page draws in its groups (a box with two or more in-flow children, the body's too, draws them in
/// coordinates of its own, moved there by a translation) is plain as it is drawn untransformed: fills, gradients
/// and text, which the groups move by whole pixels. Moved by part of a pixel, a fill is still plain, and text isn't
/// (the whole shader filters it); turned, neither is.
#[test]
fn what_groups_and_moves_hold_is_plain() {
    let mut doc = Document::from_html(
        "groups.html",
        r#"<html><head><style>
        body { margin: 0; background: white; font-size: 16px }
        main { height: 200px; margin: 10px 0 0 20px }
        .f { width: 200px; height: 60px; background: #abc }
        .g { width: 200px; height: 60px; background: linear-gradient(red, blue) }
        p { margin: 0; height: 20px; line-height: 20px }
        section { height: 90px }
        #half { translate: 3.5px 2px }
        #turn { rotate: 10deg }
        </style></head><body>
        <main><div class="f"></div><p>Moved text</p><div class="g"></div></main>
        <section id="half"><div class="f"></div><p>Half moved</p></section>
        <section id="turn"><div class="f"></div><p>Turned</p></section>
        </body></html>"#,
    );
    let frame = doc.frame(Viewport {
        width: 400.0,
        height: 420.0,
        auto_height: false,
    });
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    // The instances drawn through a transform, of `kinds`, whose quads' middles are between `top` and `bottom`.
    let within = |kinds: &[u32], top: f32, bottom: f32| -> Vec<usize> {
        (0..core.instance_count() as usize)
            .filter(|&k| {
                let hot = &core.cpu_hot[k];
                let y = core.quad(k).map_or(-1.0, |q| (q[1] + q[3]) * 0.5);
                hot.transform != 0 && kinds.contains(&(hot.kind & KIND)) && (top..bottom).contains(&y)
            })
            .collect()
    };
    let text = [GLYPH, BARE_GLYPH];
    let plain = |ks: &[usize]| ks.iter().map(|&k| core.plain(k)).collect::<Vec<_>>();
    // In the body's group and main's, moved by whole pixels: the fill, the text and the gradient.
    let (fill, words) = (within(&[FILL], 10.0, 70.0), within(&text, 70.0, 90.0));
    let gradient = within(&[LINEAR], 90.0, 150.0);
    assert_eq!(plain(&fill), [true], "main's fill");
    assert!(
        !words.is_empty() && plain(&words).iter().all(|&p| p),
        "main's text: {words:?}"
    );
    assert_eq!(plain(&gradient), [true], "main's gradient");
    // Moved by half a pixel across: the fill, but not its text.
    let (fill, words) = (within(&[FILL], 212.0, 272.0), within(&text, 272.0, 292.0));
    assert_eq!(plain(&fill), [true], "the fill moved by half a pixel");
    assert!(
        !words.is_empty() && plain(&words).iter().all(|&p| !p),
        "text moved by half a pixel: {words:?}"
    );
    // Turned: neither.
    let turned = within(&[FILL, GLYPH, BARE_GLYPH], 300.0, 420.0);
    assert!(
        !turned.is_empty() && plain(&turned).iter().all(|&p| !p),
        "turned: {turned:?}"
    );
}

/// A page of 640 by 480 with one 80 by 60 box at (400, 300), styled with `css`: its core, just built, and a capture.
fn one_box(css: &str) -> (RenderCore, FrameCapture) {
    let mut doc = Document::from_html(
        "box.html",
        &format!(
            r#"<html><head><style>
            body {{ margin: 0 }}
            @keyframes blurs {{ from {{ filter: blur(16px) }} to {{ filter: blur(40px) }} }}
            #b {{ position: absolute; left: 400px; top: 300px; width: 80px; height: 60px; {css} }}
            </style></head><body><div id="b"></div></body></html>"#
        ),
    );
    let viewport = Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    };
    let frame = doc.frame(viewport);
    let mut core = RenderCore::new(4096);
    core.prepare(&frame.display_list, doc.engine_mut());
    (core, FrameCapture::next_frame(&mut doc, viewport, 1.0))
}

#[test]
fn a_blurs_shrunk_passes_count_where_the_blurred_box_is() {
    // A blur of 8px shrinks what it blurs by 2, one of 16px by 4 and one of 32px by 8, into passes whose pixels
    // aren't the page's: nothing is shaded but the blurred box, and around it as far as the blur reaches. An animated
    // blur has a chain of passes for each factor.
    let mut wrong = Vec::new();
    for (css, sigma) in [
        ("background: teal; filter: blur(2px)", 2),
        ("background: teal; filter: blur(8px)", 8),
        ("background: teal; filter: blur(16px)", 16),
        ("background: teal; filter: blur(32px)", 32),
        ("background: rgb(0 128 128 / 0.5); backdrop-filter: blur(8px)", 8),
        ("background: rgb(0 128 128 / 0.5); backdrop-filter: blur(32px)", 32),
        ("background: teal; animation: blurs 1s infinite", 40),
    ] {
        let (core, capture) = one_box(css);
        // Three sigma for the blur of the box and as much for what it reads, and a few shrunk pixels for its edges.
        let reach = 2 * (3 * sigma + 16);
        let near = |x: i32, y: i32| (400 - reach..480 + reach).contains(&x) && (300 - reach..360 + reach).contains(&y);
        for (of, map) in [("the core", core.overdraw()), ("a capture", capture.overdraw())] {
            let stray = (0..640 * 480).find(|&i| !near(i % 640, i / 640) && map.counts[i as usize] > 0);
            if let Some(i) = stray {
                wrong.push(format!(
                    "{css}: {of} counts {} at {}, {}",
                    map.counts[i as usize],
                    i % 640,
                    i / 640
                ));
            }
        }
        // Nor does a pixel's stack list them where the box, shrunk, would be on the page.
        for f in [2, 4, 8] {
            let (x, y) = (440 / f, 330 / f);
            if !near(x, y) && !capture.pixel_stack(x as u32, y as u32).is_empty() {
                wrong.push(format!("{css}: the stack at {x}, {y}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_blurs_shrunk_passes_count_their_part_of_a_fragment() {
    // In the middle of the box: its fill, the blur's passes and the blurred box's composite. At full size the passes
    // are two. Shrunk by `f`, they're four: across, a fragment for each `f` pixels; down and then the blur's two, one
    // for each `f * f`. That's 1.25 in all by 2, 0.44 by 4 and 0.17 by 8.
    let at = |css: &str| one_box(css).0.overdraw().counts[330 * 640 + 440];
    assert_eq!(at("background: teal; filter: blur(2px)"), 1 + 2 + 1);
    assert_eq!(at("background: teal; filter: blur(8px)"), 1 + 1 + 1);
    assert_eq!(at("background: teal; filter: blur(16px)"), 1 + 1);
    assert_eq!(at("background: teal; filter: blur(32px)"), 1 + 1);
}
