//! `filter` as passes: a blur's two, a drop shadow's, the matrix its last composite carries, and patching inside;
//! and `backdrop-filter`'s pass, which draws again what was drawn under it.

use super::*;

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 200.0,
    auto_height: false,
};

fn page(filter: &str) -> String {
    format!(
        r##"<html><head><style>
        body {{ margin: 0; background: white }}
        #f {{ margin: 40px; width: 60px; height: 60px; filter: {filter} }}
        i {{ display: block; height: 20px; background: #36c }}
        i:hover {{ background: #c63 }}
    </style></head><body><div id="f"><i id="a"></i><i></i></div></body></html>"##
    )
}

fn core_for(doc: &mut Document, list: &DisplayList) -> RenderCore {
    let mut core = RenderCore::new(8192);
    core.prepare(list, doc.engine_mut());
    core
}

/// Every composite, as (the pass it's in, the pass it reads, its instance's kind and cold record).
fn composites(core: &RenderCore) -> Vec<(usize, usize, u32, Cold)> {
    let mut out = Vec::new();
    for (p, pass) in core.passes.iter().enumerate() {
        for item in &pass.items {
            if let PassItem::Layer(c, i) = *item {
                let h = core.cpu_hot[i as usize];
                out.push((p, c, h.kind & KIND, core.cpu_colds[h.more as usize]));
            }
        }
    }
    out
}

/// A pass never reads the texture it draws into, and what it reads is drawn first.
fn check_order(core: &RenderCore) {
    for (p, c, ..) in composites(core) {
        let (reader, read) = (&core.passes[p], &core.passes[c]);
        assert_ne!(reader.target, read.target, "pass {p} reads {c}, in its own texture");
    }
}

#[test]
fn a_blur_animation_keeps_targets_and_uploads_only_the_clock() {
    let html = page("none")
        .replace("filter: none", "animation:blur 1s linear infinite alternate")
        .replace(
            "</style>",
            "@keyframes blur { from {filter:none} to {filter:blur(6px)} }</style>",
        );
    let mut doc = Document::from_html("animated-blur.html", &html);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.scaled(1.5);
    let mut core = core_for(&mut doc, &list);
    let targets = core.targets.clone();
    let mut replay = Replay::default();
    replay.apply(&mut core, "animated blur initial");
    for time in [0.25, 0.5, 0.75, 1.25] {
        core.set_time(time);
        assert_eq!(core.uploaded(), 4, "blur geometry stays on the GPU");
        assert_eq!(core.targets, targets);
        replay.apply(&mut core, "animated blur clock");
    }
    assert!(core.cpu_hot.iter().any(|h| h.kind & KIND == BLUR && h.kind >> 16 != 0));
    check_order(&core);
    // Changing only a child color must preserve the generated pass tracks through a patch.
    doc.set_time(1.25);
    doc.set_hovered(User::FIRST, Some(doc.element_by_id("a").unwrap()));
    let Damage::Paint(ranges) = doc.update(VIEW) else {
        panic!("child recolor should patch")
    };
    let list = doc.current().unwrap().display_list.scaled(1.5);
    assert!(core.patch(&list, &ranges, doc.engine_mut()));
    replay.apply(&mut core, "child color inside animated blur");
    core.set_time(1.5);
    assert_eq!(core.uploaded(), 4);
    replay.apply(&mut core, "clock after child patch");
}

#[test]
fn an_animated_big_blur_runs_a_chain_for_each_level_it_reaches() {
    let html = page("none")
        .replace("filter: none", "animation:blur 1s linear infinite alternate")
        .replace(
            "</style>",
            "@keyframes blur { from {filter:blur(1px)} to {filter:blur(20px)} }</style>",
        );
    let mut doc = Document::from_html("animated-big-blur.html", &html);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.scaled(2.0);
    let core = core_for(&mut doc, &list);
    // From 2 to 40 device pixels: full size, and shrunk by 2, 4 and 8. Each chain's passes are gated to its level,
    // the first also below it and the last above; the full-size chain blurs across and then down, the others
    // shrink across and down, blur across and down, and grow back.
    let gated: Vec<u32> = composites(&core)
        .iter()
        .filter(|c| c.2 == BLUR)
        .map(|c| c.3.flags)
        .collect();
    let level = |f: u32, ends: u32| BLUR_GATED | f << BLUR_LEVEL_SHIFT | ends;
    let shrunk = |f: u32, ends: u32| {
        [
            level(f, ends) | BLUR_SHRINK,
            level(f, ends) | BLUR_SHRINK | BLUR_DOWN,
            level(f, ends),
            level(f, ends) | BLUR_DOWN,
        ]
    };
    let mut want = vec![level(1, BLUR_FLOOR)];
    want.extend(shrunk(2, 0));
    want.extend(shrunk(4, 0));
    want.extend(shrunk(8, BLUR_CEIL));
    want.extend([
        level(1, BLUR_FLOOR) | BLUR_DOWN,
        level(2, 0) | BLUR_GROW,
        level(4, 0) | BLUR_GROW,
        level(8, BLUR_CEIL) | BLUR_GROW,
    ]);
    assert_eq!(gated, want);
    // Each draws only at its level, with the param its pass needs.
    let at = |flags: u32, sigma: f32| {
        gated_blur(&Cold {
            param: sigma,
            flags,
            ..Cold::default()
        })
    };
    assert_eq!(at(level(1, BLUR_FLOOR), 3.0), Some(3.0));
    assert_eq!(at(level(1, BLUR_FLOOR), 4.0), None);
    assert_eq!(at(level(2, 0) | BLUR_SHRINK, 4.0), Some(2.0));
    assert_eq!(at(level(2, 0), 4.0), Some(shrunk_sigma(4.0, 2)));
    assert_eq!(at(level(2, 0), 14.0), None);
    assert_eq!(at(level(4, 0) | BLUR_GROW, 14.0), Some(4.0));
    assert_eq!(at(level(8, BLUR_CEIL), 31.9), None);
    assert_eq!(at(level(8, BLUR_CEIL), 50.0), Some(shrunk_sigma(50.0, 8)));
    check_order(&core);
}

#[test]
fn backdrop_blur_retains_late_passes_and_uploads_only_the_clock() {
    let html = glass("none")
        .replace("backdrop-filter: none", "animation:glass 1s linear infinite alternate")
        .replace(
            "</style>",
            "@keyframes glass {from {backdrop-filter:none} to {backdrop-filter:blur(6px)}} </style>",
        );
    let mut doc = Document::from_html("animated-glass.html", &html);
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.scaled(1.5);
    let mut core = core_for(&mut doc, &list);
    assert_eq!(core.animated_filters.len(), 1);
    let targets = core.targets.clone();
    let passes: Vec<_> = core.passes.iter().map(|p| (p.bounds, p.target, p.late)).collect();
    let mut replay = Replay::default();
    replay.apply(&mut core, "initial animated backdrop");
    for time in [0.25, 0.5, 0.75, 1.25] {
        core.set_time(time);
        assert_eq!(core.uploaded(), 4);
        assert_eq!(core.targets, targets);
        assert_eq!(
            core.passes
                .iter()
                .map(|p| (p.bounds, p.target, p.late))
                .collect::<Vec<_>>(),
            passes
        );
        replay.apply(&mut core, "backdrop clock");
    }
    assert!(core.passes[1..].iter().all(|p| p.late));
    let items = &core.passes[0].items;
    let backdrop = items.iter().position(|p| matches!(p, PassItem::Backdrop(_))).unwrap();
    let composite = items.iter().position(|p| matches!(p, PassItem::Layer(..))).unwrap();
    assert!(backdrop < composite);
    check_order(&core);
    doc.set_time(1.25);
    doc.set_hovered(User::FIRST, Some(doc.element_by_id("a").unwrap()));
    let Damage::Paint(ranges) = doc.update(VIEW) else {
        panic!("source recolor should patch")
    };
    let list = doc.current().unwrap().display_list.scaled(1.5);
    assert!(core.patch(&list, &ranges, doc.engine_mut()));
    replay.apply(&mut core, "patch below backdrop");
    core.set_time(1.5);
    assert_eq!(core.uploaded(), 4);
    replay.apply(&mut core, "backdrop clock after patch");
}

#[test]
fn text_shadow_animation_changes_only_the_clock_and_reuses_its_glyphs() {
    let mut doc = Document::from_html(
        "text-shadow.html",
        r#"<style>
        body {margin:20px;font-size:22px}
        #p {animation:shadow 2s linear infinite alternate}
        @keyframes shadow {from {text-shadow:none} to {text-shadow:8px -4px 6px #0088,-3px 2px 2px #f008}}
    </style><div id="p">Shadow <b>text</b></div>"#,
    );
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.scaled(1.5);
    let mut core = core_for(&mut doc, &list);
    assert!(!core.animated_filters.is_empty());
    let targets = core.targets.clone();
    let mut replay = Replay::default();
    replay.apply(&mut core, "shadow initial");
    for time in [0.25, 0.5, 1.5, 2.25] {
        core.set_time(time);
        assert_eq!(core.uploaded(), 4, "shadow blur, offset and color stay on the GPU");
        assert_eq!(core.targets, targets);
        replay.apply(&mut core, "shadow clock");
    }
    check_order(&core);
}

#[test]
fn a_blur_is_two_passes_the_size_of_what_it_blurs() {
    let mut doc = Document::from_html("blur.html", &page("blur(2px)"));
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let core = core_for(&mut doc, &list);
    let c = composites(&core);
    // The page composites the y pass, which blurs the x pass, which blurs what's drawn.
    let kinds: Vec<_> = c.iter().map(|&(p, r, k, cold)| (p, r, k, cold.flags)).collect();
    assert_eq!(
        kinds,
        [(0, 3, LAYER, 0), (2, 1, BLUR, 0), (3, 2, BLUR, BLUR_DOWN)],
        "{c:?}"
    );
    // What's drawn (the two stripes), then grown by the blur's reach (6 pixels) along x, then along y.
    let bounds = |p: usize| core.passes[p].bounds;
    assert_eq!(
        [bounds(1), bounds(2), bounds(3)],
        [[40, 40, 100, 80], [34, 40, 106, 80], [34, 34, 106, 86]]
    );
    assert_eq!(c[1].3.aux0, [40.0, 40.0, 60.0, 40.0], "what the x pass reads");
    assert_eq!(c[1].3.param, 2.0, "sigma");
    check_order(&core);
}

#[test]
fn a_big_blur_runs_at_a_fraction_of_the_size() {
    let mut doc = Document::from_html("blur.html", &page("blur(4px)"));
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let core = core_for(&mut doc, &list);
    let c = composites(&core);
    // The page composites the y pass, growing it back as it reads it; that blurs the x pass, which blurs what
    // shrinking by 2 across and then down made of what's drawn.
    let kinds: Vec<_> = c.iter().map(|&(p, r, k, cold)| (p, r, k, cold.flags)).collect();
    assert_eq!(
        kinds,
        [
            (0, 5, LAYER, LAYER_GROW),
            (2, 1, BLUR, BLUR_SHRINK),
            (3, 2, BLUR, BLUR_SHRINK | BLUR_DOWN),
            (4, 3, BLUR, 0),
            (5, 4, BLUR, BLUR_DOWN)
        ],
        "{c:?}"
    );
    // Shrunk pixel i covers page pixels 2i to 2i + 2. What's drawn shrinks across to the columns its tents reach,
    // on the rows shrinking down reads, then down; the shrunk blur (of reach 6) grows that along x and y as far as
    // growing back reads, and what grows back covers what's drawn grown by the whole blur's reach (12 pixels).
    let bounds = |p: usize| core.passes[p].bounds;
    assert_eq!(
        [bounds(1), bounds(2), bounds(3), bounds(4), bounds(5)],
        [
            [40, 40, 100, 80],
            [19, 40, 51, 80],
            [19, 19, 51, 41],
            [13, 19, 57, 41],
            [13, 13, 57, 47]
        ]
    );
    assert_eq!(c[1].3.aux0, [40.0, 40.0, 60.0, 40.0], "what shrinking across reads");
    assert_eq!(c[2].3.aux0, [19.0, 40.0, 32.0, 40.0], "what shrinking down reads");
    assert_eq!((c[1].3.param, c[2].3.param), (2.0, 2.0), "the factor");
    // Growing back: the shrunk pixels it reads, the factor, and the page pixel its corner shows.
    assert_eq!(c[0].3.aux0, [13.0, 13.0, 44.0, 34.0]);
    assert_eq!(c[0].3.aux1, [2, 28.0f32.to_bits(), 28.0f32.to_bits(), 0]);
    let grow = core.passes[0].items.iter().find_map(|item| match *item {
        PassItem::Layer(5, k) => Some(k as usize),
        _ => None,
    });
    assert_eq!(core.cpu_hot[grow.unwrap()].rect, [28.0, 28.0, 84.0, 64.0]);
    // Shrinking and growing back blur as much as 2² / 6 + 1 / 12 each, so the shrunk blur is what's left.
    let low = (16.0f32 / 4.0 - 1.0 / 3.0 - 1.0 / 24.0).sqrt();
    assert!(
        (c[3].3.param - low).abs() < 1e-6 && c[4].3.param == c[3].3.param,
        "{c:?}"
    );
    check_order(&core);
}

#[test]
fn color_filters_ride_on_the_last_composite() {
    let mut doc = Document::from_html("matrix.html", &page("grayscale(1) opacity(0.5)"));
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let core = core_for(&mut doc, &list);
    let c = composites(&core);
    assert_eq!(c.len(), 1, "{c:?}");
    let (_, _, kind, cold) = c[0];
    assert_eq!((kind, cold.flags), (LAYER, LAYER_MATRIX));
    let m = core.cpu_colds[cold.stops as usize];
    // Grayscale's first row, halved with the alpha.
    assert!((m.radii[0] - 0.2126 * 0.5).abs() < 1e-4, "{:?}", m.radii);
    assert_eq!(f32::from_bits(m.flags), 0.5, "alpha by alpha");
}

#[test]
fn a_drop_shadow_reads_its_content_twice() {
    let mut doc = Document::from_html("shadow.html", &page("drop-shadow(4px 6px 2px #000) invert(1)"));
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let core = core_for(&mut doc, &list);
    let c = composites(&core);
    let content = c.iter().find(|x| x.2 == BLUR).unwrap().1;
    for blur in c.iter().filter(|x| x.2 == BLUR) {
        assert_eq!(
            blur.3.param, 2.0,
            "drop-shadow's third length is the Gaussian standard deviation"
        );
    }
    // Blurred x then y, then the shadow and the content composited over it, then the result into the page.
    assert_eq!(c.iter().filter(|x| x.1 == content).count(), 2, "{c:?}");
    let last = c[0];
    assert_eq!((last.0, last.2, last.3.flags), (0, LAYER, LAYER_MATRIX));
    check_order(&core);
}

/// Restyling what's inside a filter patches what a fresh core builds.
#[test]
fn patched_inside_a_filter_is_what_a_fresh_core_draws() {
    for filter in [
        "blur(3px)",
        "drop-shadow(2px 2px 4px #0008)",
        "sepia(1)",
        "blur(2px) hue-rotate(90deg)",
    ] {
        let mut doc = Document::from_html("patch.html", &page(filter));
        doc.update(VIEW);
        let mut list = doc.current().unwrap().display_list.clone();
        let mut core = core_for(&mut doc, &list);
        let node = doc.element_by_id("a").unwrap();
        doc.set_hovered(User::FIRST, Some(node));
        let Damage::Paint(ranges) = doc.update(VIEW) else {
            panic!("{filter}: hovering repaints");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if !core.patch(&list, &ranges, doc.engine_mut()) {
            core.prepare(&list, doc.engine_mut());
        }
        let fresh = core_for(&mut doc, &list);
        assert_eq!(drawn(&core), drawn(&fresh), "{filter}");
        check_order(&core);
    }
}

fn glass(filter: &str) -> String {
    format!(
        r##"<html><head><style>
        body {{ margin: 0; background: white }}
        i {{ display: block; height: 20px; background: #36c }}
        i:hover {{ background: #c63 }}
        #g {{ position: absolute; left: 40px; top: 10px; width: 60px; height: 30px; border-radius: 8px; backdrop-filter: {filter} }}
    </style></head><body><i id="a"></i><i></i><div id="g"></div></body></html>"##
    )
}

#[test]
fn a_backdrop_copies_what_its_pass_holds_and_filters_that() {
    let mut doc = Document::from_html("glass.html", &glass("blur(2px)"));
    doc.update(VIEW);
    let list = doc.current().unwrap().display_list.clone();
    let core = core_for(&mut doc, &list);
    let c = composites(&core);
    let kinds: Vec<_> = c.iter().map(|&(p, r, k, cold)| (p, r, k, cold.flags)).collect();
    assert_eq!(
        kinds,
        [(0, 3, LAYER, 0), (2, 1, BLUR, 0), (3, 2, BLUR, BLUR_DOWN)],
        "{c:?}"
    );
    // The pass under it is a copy of what the root holds then, over the box as far as the blur reaches (6
    // pixels): it draws nothing itself. It and the blur's passes draw when the root gets to the backdrop, which
    // comes before the blur's composite.
    let copy = &core.passes[1];
    assert_eq!(copy.bounds, [34, 4, 106, 46]);
    assert!(copy.items.is_empty());
    assert!(core.passes[1..4].iter().all(|p| p.late));
    let at = core.passes[0]
        .items
        .iter()
        .position(|item| matches!(item, PassItem::Backdrop(0)));
    let layer = core.passes[0]
        .items
        .iter()
        .position(|item| matches!(item, PassItem::Layer(3, _)));
    assert!(at.is_some() && at < layer, "{:?}", core.passes[0].items);
    let b = core.backdrop_copy(0, 0).expect("a copy");
    assert_eq!((b.src, b.pass, b.passes), ([34, 4, 72, 42], 1, 2..4));
    check_order(&core);
}

/// Restyling what's under a backdrop patches what a fresh core builds: its pass draws the same instances.
#[test]
fn patched_under_a_backdrop_is_what_a_fresh_core_draws() {
    for filter in ["blur(3px)", "invert(1)", "drop-shadow(2px 2px 4px #0008) grayscale(1)"] {
        let mut doc = Document::from_html("patch.html", &glass(filter));
        doc.update(VIEW);
        let mut list = doc.current().unwrap().display_list.clone();
        let mut core = core_for(&mut doc, &list);
        let node = doc.element_by_id("a").unwrap();
        doc.set_hovered(User::FIRST, Some(node));
        let Damage::Paint(ranges) = doc.update(VIEW) else {
            panic!("{filter}: hovering repaints");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if !core.patch(&list, &ranges, doc.engine_mut()) {
            core.prepare(&list, doc.engine_mut());
        }
        let fresh = core_for(&mut doc, &list);
        assert_eq!(drawn(&core), drawn(&fresh), "{filter}");
        assert_eq!(core.passes.len(), fresh.passes.len(), "{filter}");
        check_order(&core);
    }
}
