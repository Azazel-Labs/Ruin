//! What big opaque rectangles hide is left out of the draws, and patched cores leave out what fresh ones do as
//! the rectangles move, turn translucent or animate.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// A sky over the whole page, as a game's backdrop is, with a box under it and one over it, and a panel with a
/// box under it.
const SKY: &str = r##"<html><head><style>
    body { margin: 0; background: #888 }
    #app { position: absolute; inset: 0; overflow: hidden }
    #under { position: absolute; left: 20px; top: 20px; width: 60px; height: 40px; background: #c33 }
    #sky { position: absolute; inset: 0; background: linear-gradient(#124, #48c) }
    #sky.thin { background: linear-gradient(#124, #48c8) }
    #sky.solid { background: #246 }
    #sky.low { top: 30px }
    #low { position: absolute; left: 210px; top: 110px; width: 50px; height: 30px; background: #3c3 }
    #panel { position: absolute; left: 200px; top: 100px; width: 150px; height: 150px; background: #eee }
    #panel.away { left: 240px }
    #panel.glow { background: #fee; transition: background-color 1s }
    #over { position: absolute; left: 40px; top: 200px; width: 80px; height: 30px; background: #36c }
</style></head><body><div id="app">
    <div id="under"></div><div id="sky"></div><div id="low"></div><div id="panel"></div><div id="over"></div>
</div></body></html>"##;

/// [`drawn`] of what a backend draws: each pass's items without what's hidden.
pub(super) fn drawn_culled(core: &mut RenderCore) -> Vec<Vec<u32>> {
    let culled: Vec<Vec<PassItem>> = (0..core.passes.len()).map(|p| core.draw_items(p).collect()).collect();
    let kept: Vec<Vec<PassItem>> = culled
        .into_iter()
        .zip(core.passes.iter_mut())
        .map(|(c, p)| std::mem::replace(&mut p.items, c))
        .collect();
    let out = drawn(core);
    for (p, items) in core.passes.iter_mut().zip(kept) {
        p.items = items;
    }
    out
}

fn hidden_count(core: &RenderCore) -> usize {
    (0..core.passes.len())
        .flat_map(|p| core.hidden(p))
        .map(|r| r.len())
        .sum()
}

#[test]
fn what_a_sky_covers_is_left_out() {
    let mut doc = Document::from_html("sky.html", SKY);
    doc.update(VIEW);
    for scale in [1.0, 2.0, 1.5] {
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(4096);
        core.prepare(&list, doc.engine_mut());
        // The canvas color and the box under the sky; and the box under the panel.
        assert_eq!(hidden_count(&core), 3, "@{scale}x: {:?}", core.hidden(0));
        assert_eq!(core.hidden(0)[0].start, 0, "@{scale}x: the canvas color is hidden");
        // A view that shows less of the page hides what's under the sky there; the box under it is out of view.
        let px = |v: f32| v * scale;
        core.set_view(((200.0 * scale) as u32, (100.0 * scale) as u32), (px(100.0), px(50.0)));
        assert_eq!(hidden_count(&core), 2, "@{scale}x: in a view");
        let drawn: usize = core
            .draw_items(0)
            .map(|i| matches!(i, PassItem::Instances(_)) as usize)
            .sum();
        assert!(drawn > 0);
    }
}

/// The sky and the panel made translucent, solid, moved down, moved off what they covered and given a
/// running transition, and back, each a patch: what's left out is a fresh core's.
#[test]
fn occluders_that_change_leave_out_what_a_fresh_core_does() {
    let mut doc = Document::from_html("sky-changes.html", SKY);
    let sky = doc.element_by_id("sky").unwrap();
    let panel = doc.element_by_id("panel").unwrap();
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    type Step = (&'static str, usize, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("thin", 1, Box::new(move |d| _ = d.set_class(sky, "thin", true))),
        ("solid", 3, Box::new(move |d| _ = d.set_class(sky, "solid", true))),
        ("gradient", 1, Box::new(move |d| _ = d.set_class(sky, "solid", false))),
        ("thick", 3, Box::new(move |d| _ = d.set_class(sky, "thin", false))),
        ("moved", 1, Box::new(move |d| _ = d.set_class(sky, "low", true))),
        ("back", 3, Box::new(move |d| _ = d.set_class(sky, "low", false))),
        ("away", 2, Box::new(move |d| _ = d.set_class(panel, "away", true))),
        ("home", 3, Box::new(move |d| _ = d.set_class(panel, "away", false))),
        ("glow", 2, Box::new(move |d| _ = d.set_class(panel, "glow", true))),
    ];
    for (name, hidden, change) in steps {
        change(&mut doc);
        let damage = doc.update(VIEW);
        match &damage {
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, ranges, 1.0);
                assert!(core.patch(&list, ranges, doc.engine_mut()), "{name}: patched");
            }
            other => panic!("{name}: a paint-only change: {other:?}"),
        }
        doc.give_back_damage(damage);
        replay.apply(&mut core, name);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "{name}");
        assert_eq!(
            drawn_culled(&mut core),
            drawn_culled(&mut fresh),
            "{name}: what's left out"
        );
        assert_eq!(hidden_count(&core), hidden, "{name}: {:?}", core.hidden(0));
    }
}

/// Rows scrolled under a header that covers the list: splices leave out what a fresh core does.
#[test]
fn spliced_rows_under_an_opaque_header_are_left_out_as_fresh() {
    let mut html = rows_page(300, "");
    html = html.replace(
        "</style>",
        ".cover { position: absolute; left: 0; top: 0; width: 240px; height: 260px; background: #eee }</style>",
    );
    html = html.replace("<p>Below</p>", "<p>Below</p><div class=\"cover\"></div>");
    let doc = Document::from_html("covered-rows.html", &html);
    let list = doc.element_by_id("l").unwrap();
    let mut cores_checked = 0;
    let (spliced, _) = splice_steps(doc, (0..30).map(|k| k as f32 * 41.0), |doc, &y| {
        _ = doc.scroll_to(list, (0.0, y));
        cores_checked += 1;
    });
    assert!(spliced > 5 && cores_checked == 30, "{spliced} spliced");
}

/// An editor's panels over the page, 4 pixels apart, a document in one with a tab bar over its top, and a panel
/// in a layer of its own, mostly covered.
pub(super) const PANELS: &str = r##"<html><head><style>
    body { margin: 0; background: #456 }
    div { position: absolute }
    #top { left: 0; top: 0; right: 0; height: 36px; background: #223 }
    #left { left: 0; top: 40px; width: 150px; bottom: 44px; background: #eee }
    #left.narrow { width: 120px }
    #main { left: 154px; top: 40px; right: 104px; bottom: 44px; background: #fff; overflow: hidden }
    #tabs { left: 0; top: 0; right: 0; height: 22px; background: #ddd }
    #page { left: 6px; top: 26px; right: 6px; bottom: 6px; background: #fafafa }
    #right { right: 0; top: 40px; width: 100px; bottom: 44px; background: #ccd }
    #right.see { background: #ccd8 }
    #bottom { left: 0; right: 0; bottom: 0; height: 40px; background: #ccc }
    #group { left: 10px; top: 60px; width: 130px; height: 200px; isolation: isolate; opacity: 0.9;
        background: #a33 }
    #fill { left: 0; right: 0; top: 30px; bottom: 0; background: #3a3 }
    #cover { left: 0; top: 0; right: 0; bottom: 0; background: #111; display: none }
    #cover.on { display: block }
</style></head><body>
    <div id="top">Menu</div><div id="left">Files</div>
    <div id="main"><div id="tabs">Tab</div><div id="page">Text</div></div>
    <div id="right">Tools</div><div id="bottom">Log</div>
    <div id="group"><div id="fill"></div></div><div id="cover"></div>
</body></html>"##;

/// The page's background shows only between the panels, the document's around its page, the layer's panel above
/// what covers it: each is drawn scissored to what shows, and a patched core trims what a fresh one does as the
/// panels change, and hides what a cover over them all hides.
#[test]
fn what_panels_leave_showing_is_all_that_is_drawn() {
    let view = Viewport {
        width: 480.0,
        height: 320.0,
        auto_height: false,
    };
    let trims = |core: &RenderCore, p: usize| {
        let mut ids: Vec<u32> = core.trimmed(p).iter().map(|t| t.0).collect();
        let pieces = ids.len();
        ids.dedup();
        (ids.len(), pieces)
    };
    for scale in [1.0, 1.5, 1.25] {
        let mut doc = Document::from_html("panels.html", PANELS);
        doc.update(view);
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(8192);
        core.prepare(&list, doc.engine_mut());
        // The canvas color between the five panels (four strips), and the document around its page and its tabs
        // (between the two, its sides and its bottom; between pixels, the column at its left edge beside the tabs
        // too).
        let pieces = if scale == 1.25 { 9 } else { 8 };
        assert_eq!(trims(&core, 0), (2, pieces), "@{scale}x: {:?}", core.trimmed(0));
        assert_eq!(core.trimmed(0)[0].0, 0, "@{scale}x: the canvas color is trimmed");
        // In the layer, the panel above what covers it (and, between pixels, the column at its left edge too).
        let layer = (1..core.passes.len()).find(|&p| !core.trimmed(p).is_empty());
        let layer = layer.expect("a layer with a trimmed panel");
        let px = |v: f32| (v * scale).round() as u32;
        if scale != 1.25 {
            assert_eq!(trims(&core, layer), (1, 1), "@{scale}x");
            let [x, y, w, h] = core.trimmed(layer)[0].1;
            let [ox, oy] = core.passes[layer].offset;
            assert_eq!([x - ox, y - oy, w, h], [0, 0, px(130.0), px(30.0)], "@{scale}x");
        }
        // What's drawn is what's left of what was: the fragments the frame shades.
        let stats = core.frame_stats();
        let whole = (px(480.0) * px(320.0)) as u64;
        assert!(stats.fragments < 2 * whole, "@{scale}x: {} fragments", stats.fragments);
    }
    let mut doc = Document::from_html("panels-change.html", PANELS);
    doc.update(view);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let [left, right, cover] = ["left", "right", "cover"].map(|id| doc.element_by_id(id).unwrap());
    type Step = (&'static str, Box<dyn Fn(&mut Document)>);
    let steps: [Step; 6] = [
        ("see", Box::new(move |d| _ = d.set_class(right, "see", true))),
        ("narrow", Box::new(move |d| _ = d.set_class(left, "narrow", true))),
        ("solid", Box::new(move |d| _ = d.set_class(right, "see", false))),
        ("cover", Box::new(move |d| _ = d.set_class(cover, "on", true))),
        ("uncover", Box::new(move |d| _ = d.set_class(cover, "on", false))),
        ("wide", Box::new(move |d| _ = d.set_class(left, "narrow", false))),
    ];
    for (name, change) in steps {
        change(&mut doc);
        match doc.update(view) {
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
                if !core.patch(&list, &ranges, doc.engine_mut()) {
                    core.prepare(&list, doc.engine_mut());
                }
                doc.give_back(ranges);
            }
            _ => {
                list = doc.current().unwrap().display_list.clone();
                core.prepare(&list, doc.engine_mut());
            }
        }
        replay.apply(&mut core, name);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(
            drawn_culled(&mut core),
            drawn_culled(&mut fresh),
            "{name}: what's left out and trimmed"
        );
        // Under the cover, the panels and the canvas color are hidden, each under several or one.
        if name == "cover" {
            assert!(core.trimmed(0).is_empty(), "{name}: {:?}", core.trimmed(0));
            assert!(hidden_count(&core) >= 7, "{name}: {:?}", core.hidden(0));
        } else {
            assert!(!core.trimmed(0).is_empty(), "{name}");
        }
    }
}

/// Opaque gradients with many stops, tiled without gaps, tiled down only, and turned, each over a box: what they
/// cover is left out, and a tiled one with gaps, or one tiled down only where its tile doesn't reach, hides
/// nothing.
const GRADIENTS: &str = r##"<html><head><style>
    body { margin: 0; background: #888 }
    div { position: absolute; width: 100px; height: 80px }
    .box { width: 40px; height: 30px; background: #c33 }
    #ramp { left: 10px; top: 10px; background: linear-gradient(#124, #48c, #c84, #4c8, #84c, #124) }
    #tiles { left: 130px; top: 10px; background: repeating-linear-gradient(90deg, #124, #48c 10px);
        background-size: 20px 20px }
    #gaps { left: 250px; top: 10px; background: linear-gradient(#124, #48c); background-size: 30px 30px;
        background-repeat: space }
    #down { left: 10px; top: 120px; background: linear-gradient(#124, #48c); background-size: 100px 30px;
        background-repeat: repeat-y }
    #across { left: 130px; top: 120px; background: linear-gradient(#124, #48c); background-size: 100px 30px;
        background-repeat: repeat-x }
    #turned { left: 250px; top: 120px; width: 120px; height: 120px; background: radial-gradient(#124, #48c);
        transform: rotate(20deg) }
</style></head><body>
    <div class="box" style="left: 40px; top: 30px"></div><div id="ramp"></div>
    <div class="box" style="left: 160px; top: 30px"></div><div id="tiles"></div>
    <div class="box" style="left: 280px; top: 30px"></div><div id="gaps"></div>
    <div class="box" style="left: 40px; top: 150px"></div><div id="down"></div>
    <div class="box" style="left: 160px; top: 160px"></div><div id="across"></div>
    <div class="box" style="left: 290px; top: 165px"></div><div id="turned"></div>
</body></html>"##;

#[test]
fn opaque_gradients_tiled_and_turned_hide_what_they_cover() {
    let mut doc = Document::from_html("gradients.html", GRADIENTS);
    doc.update(VIEW);
    for scale in [1.0, 1.5] {
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(4096);
        core.prepare(&list, doc.engine_mut());
        let hidden: Vec<u32> = (0..core.passes.len())
            .flat_map(|p| core.hidden(p))
            .flat_map(|r| r.clone())
            .collect();
        let boxes: Vec<u32> = (0..core.instance_count())
            .filter(|&i| core.cpu_hot[i as usize].kind & KIND == FILL && core.cpu_colors[i as usize] == 0xff33_33cc)
            .collect();
        assert_eq!(boxes.len(), 6, "@{scale}x");
        // Under the many stops, the gapless tiles, the tiles down (which reach its whole height) and the turned
        // one; not under the tiles with gaps, nor the tiles across, 30px high, over a box 40px down.
        let under: Vec<bool> = boxes.iter().map(|b| hidden.contains(b)).collect();
        assert_eq!(under, [true, true, false, true, false, true], "@{scale}x: {hidden:?}");
    }
}

/// Boxes under panels, around a pane of frosted glass that reads what's drawn before it: one drawn with its panel
/// before the glass is hidden, and one drawn with its panel after it, but not one before it whose panel comes after,
/// which the glass shows. The page's background is left out under the first panel alone.
const FROSTED: &str = r##"<html><head><style>
    body { margin: 0; background: #888 }
    div { position: absolute }
    .box { width: 40px; height: 30px; background: #c33 }
    .panel { width: 100px; height: 80px; background: #eee }
    #glass { left: 0; top: 100px; width: 400px; height: 200px; backdrop-filter: blur(4px); background: #fff2 }
</style></head><body>
    <div class="box" style="left: 30px; top: 30px"></div><div class="panel" style="left: 0; top: 0; width: 400px; height: 90px"></div>
    <div class="box" style="left: 160px; top: 150px"></div>
    <div id="glass"></div>
    <div class="panel" style="left: 130px; top: 130px"></div>
    <div class="box" style="left: 290px; top: 150px"></div><div class="panel" style="left: 260px; top: 130px"></div>
</body></html>"##;

#[test]
fn what_a_backdrop_reads_is_drawn_and_the_rest_left_out() {
    let mut doc = Document::from_html("frosted.html", FROSTED);
    doc.update(VIEW);
    for scale in [1.0, 1.5] {
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(4096);
        core.prepare(&list, doc.engine_mut());
        let boxes: Vec<u32> = (0..core.instance_count())
            .filter(|&i| core.cpu_hot[i as usize].kind & KIND == FILL && core.cpu_colors[i as usize] == 0xff33_33cc)
            .collect();
        let hidden: Vec<bool> = boxes
            .iter()
            .map(|b| core.hidden(0).iter().any(|r| r.contains(b)))
            .collect();
        assert_eq!(hidden, [true, false, true], "@{scale}x: {:?}", core.hidden(0));
        let mut trimmed: Vec<u32> = core.trimmed(0).iter().map(|t| t.0).collect();
        trimmed.dedup();
        assert_eq!(trimmed[0], 0, "@{scale}x: the canvas color is trimmed");
        // Around the first panel and the box the glass shows, not the panels over the glass.
        let around: u64 = (core.trimmed(0).iter().filter(|t| t.0 == 0))
            .map(|&(_, [_, _, w, h])| u64::from(w) * u64::from(h))
            .sum();
        let px = |v: f32| (v * scale) as u64;
        let shown = px(400.0) * px(90.0) + px(40.0) * px(30.0);
        assert_eq!(around, px(400.0) * px(300.0) - shown, "@{scale}x");
        // Looked at one by one, the same.
        let quick = (core.hidden.clone(), core.trims.clone());
        core.occlusion.plainly = true;
        core.occlude();
        assert_eq!(quick, (core.hidden.clone(), core.trims.clone()), "@{scale}x");
    }
}

/// Cards over a page, as a dashboard is, switched to a dark theme and back, and one turned translucent: a patch that
/// only recolors leaves what's hidden as it was without working it out again, and one that turns an occluder
/// translucent works it out again. Either way what's left out is a fresh core's.
#[test]
fn a_theme_switch_keeps_what_is_hidden() {
    let mut html = String::from(
        r##"<html id="root"><head><style>
        :root { --bg: #f4f5f7; --panel: #ffffff; --line: #dde0e8 }
        .dark { --bg: #12141a; --panel: #1b1e27; --line: #2a2f3c }
        body { margin: 0; background: var(--bg) }
        .card { position: absolute; width: 120px; height: 80px; background: var(--panel); border: 1px solid var(--line) }
        .under { position: absolute; width: 40px; height: 40px; background: #c33 }
        .see { background: #fff8 }
        </style></head><body>"##,
    );
    for i in 0..6 {
        let (x, y) = (10 + (i % 3) * 130, 10 + (i / 3) * 100);
        html += &format!(
            r#"<div class="under" style="left: {}px; top: {}px"></div>"#,
            x + 20,
            y + 20
        );
        html += &format!(r#"<div class="card" id="c{i}" style="left: {x}px; top: {y}px"></div>"#);
    }
    html += "</body></html>";
    let mut doc = Document::from_html("theme.html", &html);
    let root = doc.element_by_id("root").unwrap();
    let card = doc.element_by_id("c4").unwrap();
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    core.prepare(&list, doc.engine_mut());
    assert_eq!(hidden_count(&core), 6, "every red box is under its card");
    type Step = (&'static str, bool, usize, Box<dyn Fn(&mut Document)>);
    let steps: Vec<Step> = vec![
        ("dark", false, 6, Box::new(move |d| _ = d.set_class(root, "dark", true))),
        (
            "light",
            false,
            6,
            Box::new(move |d| _ = d.set_class(root, "dark", false)),
        ),
        (
            "translucent",
            true,
            5,
            Box::new(move |d| _ = d.set_class(card, "see", true)),
        ),
        (
            "dark again",
            false,
            5,
            Box::new(move |d| _ = d.set_class(root, "dark", true)),
        ),
        (
            "opaque",
            true,
            6,
            Box::new(move |d| _ = d.set_class(card, "see", false)),
        ),
    ];
    for (name, again, hidden, change) in steps {
        change(&mut doc);
        let damage = doc.update(VIEW);
        let was = core.occlusions;
        match &damage {
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, ranges, 1.0);
                assert!(core.patch(&list, ranges, doc.engine_mut()), "{name}: patched");
            }
            other => panic!("{name}: a paint-only change: {other:?}"),
        }
        doc.give_back_damage(damage);
        assert_eq!(core.occlusions > was, again, "{name}: worked out again");
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(
            drawn_culled(&mut core),
            drawn_culled(&mut fresh),
            "{name}: what's left out"
        );
        assert_eq!(hidden_count(&core), hidden, "{name}");
    }
}

/// What's hidden and what shows of the rest, found by the grid, the runs passed over whole and what's known to be
/// clear, is what looking at each instance against every occluder finds: on examples, on a grid of cards, and on
/// boxes strewn over one another, more of them than are kept.
#[test]
fn what_is_hidden_is_what_looking_at_each_against_all_finds() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<(String, Document)> = ["dashboard", "loadout", "settings", "newspaper", "map"]
        .map(|name| {
            (
                name.to_owned(),
                Document::open(dir.join(name).with_extension("html")).unwrap(),
            )
        })
        .into();
    let head = "<html><head><style>body { margin: 0; background: #eee } b { background: #ddd }
        .cards { display: grid; grid-template-columns: repeat(10, 1fr); gap: 8px }
        .cards div { background: #fff; border: 1px solid #888; border-radius: 6px; padding: 8px; font-size: 11px }
        .strewn div { position: absolute; background: #468 } .strewn .thin { background: #4688 }
        </style></head><body>";
    let cards = "<div>Orders <b>pending</b><br>1,204<br><button>Open</button></div>".repeat(150);
    pages.push((
        "cards".into(),
        Document::from_html("cards.html", &format!("{head}<div class=cards>{cards}")),
    ));
    let (mut strewn, mut seed) = (String::new(), 7u32);
    let mut next = |n: u32| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) % n
    };
    for _ in 0..1500 {
        let (x, y, w, h) = (next(980), next(730), 8 + next(90), 8 + next(90));
        let class = if next(3) == 0 { " class=thin" } else { "" };
        strewn += &format!("<div{class} style=\"left:{x}px;top:{y}px;width:{w}px;height:{h}px\"></div>");
    }
    pages.push((
        "strewn".into(),
        Document::from_html("strewn.html", &format!("{head}<div class=strewn>{strewn}")),
    ));
    let (mut hidden, mut trimmed) = (0, 0);
    for (name, mut doc) in pages {
        doc.update(Viewport {
            width: 1000.0,
            height: 750.0,
            auto_height: false,
        });
        for scale in [1.0, 1.5] {
            let list = doc.current().unwrap().display_list.scaled(scale);
            let mut core = RenderCore::new(8192);
            core.prepare(&list, doc.engine_mut());
            let quick = (core.hidden.clone(), core.trims.clone());
            core.occlusion.plainly = true;
            core.occlude();
            assert_eq!(quick.0, core.hidden, "{name} @{scale}x: hidden");
            assert_eq!(quick.1, core.trims, "{name} @{scale}x: what shows");
            hidden += hidden_count(&core);
            trimmed += core.trims.iter().map(Vec::len).sum::<usize>();
        }
    }
    assert!(hidden > 200 && trimmed > 100, "{hidden} hidden, {trimmed} trimmed");
}

/// On a page of many boxes that hide nothing, what's hidden is worked out less and less often while they're only moved:
/// what's drawn is what a fresh core draws, one of them moved over the others hides them within a few frames, and one
/// that's added does at once.
#[test]
fn many_boxes_that_hide_nothing_are_looked_at_less_often() {
    let cards: String = (0..400)
        .map(|i| {
            let (x, y) = (i % 20 * 50, i / 20 * 50);
            format!("<div class=card style='left:{x}px;top:{y}px'>Card number {i}</div>")
        })
        .collect();
    let html = format!(
        "<html><head><style>body {{ margin: 0 }}
        #all {{ position: relative; height: 1000px; transform: translateX(0) }}
        #all.on {{ transform: translateX(1px) }} #all.off {{ transform: translateX(2px) }}
        .card {{ position: absolute; width: 44px; height: 44px; background: #ddd; font-size: 9px }}
        #big {{ position: absolute; left: 0; top: 1000px; width: 1000px; height: 500px; background: #48c }}
        #big.over {{ top: 0 }}
        #more {{ opacity: 0; position: absolute; left: 0; top: 0; width: 1000px; height: 1000px; background: #4c8 }}
        #more.shown {{ opacity: 1 }}
        </style></head><body><div id=all>{cards}</div><div id=big></div><div id=more></div></body></html>"
    );
    let view = Viewport {
        width: 1000.0,
        height: 1500.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("many.html", &html);
    doc.update(view);
    let [all, big, more] = ["all", "big", "more"].map(|id| doc.element_by_id(id).unwrap());
    let mut core = RenderCore::new(8192);
    core.prepare(&doc.current().unwrap().display_list.clone(), doc.engine_mut());
    assert!(core.cpu_hot.len() >= 4096, "{} instances", core.cpu_hot.len());
    assert_eq!(hidden_count(&core), 0);
    // Draws a change, and says how many instances are hidden and whether that was worked out.
    let mut change = |to: &dyn Fn(&mut Document)| {
        to(&mut doc);
        let damage = doc.update(view);
        let was = core.occlusions;
        let list = doc.current().unwrap().display_list.clone();
        match &damage {
            Damage::Paint(ranges) => _ = core.patch(&list, ranges, doc.engine_mut()),
            Damage::Splice(edit) => _ = core.splice(&list, edit, doc.engine_mut()),
            other => panic!("not a rebuild: {other:?}"),
        }
        doc.give_back_damage(damage);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh));
        (hidden_count(&core), hidden_count(&fresh), core.occlusions > was)
    };
    let shift = |d: &mut Document, i: usize| {
        d.set_class(all, "on", i.is_multiple_of(2));
        d.set_class(all, "off", !i.is_multiple_of(2));
    };
    let looked: Vec<bool> = (0..46)
        .map(|i| {
            let (hidden, fresh, looked) = change(&|d| shift(d, i));
            assert_eq!((hidden, fresh), (0, 0));
            looked
        })
        .collect();
    let gaps: Vec<usize> = looked.split(|&l| l).map(<[bool]>::len).collect();
    assert_eq!(gaps[..5], [1, 3, 7, 15, 15], "{looked:?}");
    // The big one moved over the cards hides them once that's looked at, and from then on each time.
    let (_, fresh, _) = change(&|d| _ = d.set_class(big, "over", true));
    assert!(fresh > 1000, "{fresh}");
    let hidden: Vec<usize> = (0..20).map(|i| change(&|d| shift(d, i)).0).collect();
    let from = hidden.iter().position(|&h| h == fresh).expect("found");
    assert!(from < 16 && hidden[from..].iter().all(|&h| h == fresh), "{hidden:?}");
    // One that's added is looked at at once, whenever that is.
    change(&|d| _ = d.set_class(big, "over", false));
    for i in 0..6 {
        assert_eq!(change(&|d| shift(d, i)).0, 0);
    }
    let (hidden, fresh, _) = change(&|d| _ = d.set_class(more, "shown", true));
    assert!(hidden == fresh && fresh > 1000, "{hidden} of {fresh}");
}

/// While the pointer goes over buttons that fade, which stop hiding what's under them as they start to and hide it again
/// once done, what they hide isn't looked for each time. One that turns opaque over much of the page is looked at at once.
#[test]
fn small_boxes_that_come_and_go_are_not_looked_at_each_time() {
    let cards: String = (0..400)
        .map(|i| {
            let (x, y) = (i % 20 * 50, i / 20 * 50);
            format!("<div class=card id=c{i} style='left:{x}px;top:{y}px'>Card number {i}</div>")
        })
        .collect();
    let html = format!(
        "<html><head><style>body {{ margin: 0; background: #fff }}
        .card {{ position: absolute; width: 44px; height: 44px; background: #ddd; font-size: 9px;
          transition: background-color 100ms linear }}
        .card.lit {{ background: #48c }}
        #sheet {{ position: absolute; left: 0; top: 0; width: 1000px; height: 900px; background: #4c84 }}
        #sheet.on {{ background: #4c8 }}
        </style></head><body>{cards}<div id=sheet></div></body></html>"
    );
    let view = Viewport {
        width: 1000.0,
        height: 1000.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("fades.html", &html);
    doc.update(view);
    let cards = (0..60)
        .map(|i| doc.element_by_id(&format!("c{i}")).unwrap())
        .collect::<Vec<_>>();
    let sheet = doc.element_by_id("sheet").unwrap();
    let mut core = RenderCore::new(8192);
    core.prepare(&doc.current().unwrap().display_list.clone(), doc.engine_mut());
    assert!(core.cpu_hot.len() >= 4096, "{} instances", core.cpu_hot.len());
    let mut frame = 0;
    // Draws a change a sixtieth of a second later, and says how many instances are hidden and whether that was worked out.
    let mut change = |to: &dyn Fn(&mut Document)| {
        to(&mut doc);
        frame += 1;
        doc.set_time(f64::from(frame) / 60.0);
        let damage = doc.update(view);
        let was = core.occlusions;
        let list = doc.current().unwrap().display_list.clone();
        match &damage {
            Damage::Paint(ranges) => assert!(core.patch(&list, ranges, doc.engine_mut())),
            other => panic!("not a repaint: {other:?}"),
        }
        doc.give_back_damage(damage);
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh));
        (hidden_count(&core), hidden_count(&fresh), core.occlusions > was)
    };
    let looked = (0..60)
        .filter(|&i| {
            let (hidden, fresh, looked) = change(&|d| {
                _ = d.set_class(cards[i], "lit", true);
                if i > 0 {
                    _ = d.set_class(cards[i - 1], "lit", false);
                }
            });
            assert_eq!((hidden, fresh), (0, 0));
            looked
        })
        .count();
    assert!(looked <= 6, "{looked} times");
    let (hidden, fresh, looked) = change(&|d| _ = d.set_class(sheet, "on", true));
    assert!(looked && hidden == fresh && fresh > 1000, "{hidden} of {fresh}");
}

/// A big page of small cards, which hide next to nothing of its background, is drawn whole, and while it's resized
/// what they hide isn't looked for each time.
#[test]
fn small_cards_on_a_big_page_leave_it_drawn_whole() {
    let cards: String = (0..400)
        .map(|i| format!("<div class=card><p>Metric {i}</p><button>Open</button></div>"))
        .collect();
    let html = format!(
        "<html><head><style>body {{ margin: 0; background: #f4f4f4 }}
        .grid {{ display: grid; grid-template-columns: repeat(10, 1fr); gap: 8px }}
        .card {{ background: #fff; border: 1px solid #ccc; border-radius: 6px; padding: 8px }}
        </style></head><body><div class=grid>{cards}</div></body></html>"
    );
    let view = |width| Viewport {
        width,
        height: 12000.0,
        auto_height: false,
    };
    let mut doc = Document::from_html("cards.html", &html);
    doc.update(view(1600.0));
    let mut core = RenderCore::new(8192);
    core.prepare(&doc.current().unwrap().display_list.clone(), doc.engine_mut());
    let whole = |core: &RenderCore| hidden_count(core) == 0 && core.trims.iter().all(Vec::is_empty);
    assert!(core.cpu_hot.len() >= 4096 && whole(&core));
    let was = core.occlusions;
    for i in 0..12 {
        let damage = doc.update(view(if i % 2 == 0 { 1500.0 } else { 1600.0 }));
        let Damage::Paint(ranges) = &damage else {
            panic!("{damage:?}")
        };
        let list = doc.current().unwrap().display_list.clone();
        assert!(core.patch(&list, ranges, doc.engine_mut()) && whole(&core), "{i}");
    }
    assert_eq!(core.occlusions - was, 2);
}

/// The candidates come out sorted, each once, whether they were in order, two runs that are, or neither.
#[test]
fn candidates_are_put_in_order() {
    let mut spare = vec![9; 3];
    for list in [
        vec![],
        vec![4],
        vec![1, 2, 2, 5],
        vec![3, 5, 8, 1, 4, 5, 9],
        vec![5, 6, 1, 2],
        vec![5, 5, 5, 1, 1],
        vec![7, 3, 9, 2, 2, 8, 0],
        (0..3000).rev().collect(),
        (500..2000).chain(0..900).collect(),
    ] {
        let mut want = list.clone();
        want.sort_unstable();
        want.dedup();
        let mut got = list;
        crate::render::occlusion::in_order(&mut got, &mut spare);
        assert_eq!(got, want);
    }
}

/// A background under small panels is drawn whole, as each piece of what shows around them would be a draw that saves
/// little, and one under a big panel only where it shows.
#[test]
fn a_background_is_cut_only_where_each_piece_saves_enough() {
    let page = |panels: &str| {
        let html = format!(
            "<style>body {{ margin: 0; background: #888 }} div {{ position: absolute; background: #eee }}</style><body>{panels}</body>"
        );
        let mut doc = Document::from_html("pieces.html", &html);
        doc.update(VIEW);
        let mut core = RenderCore::new(4096);
        core.prepare(&doc.current().unwrap().display_list.clone(), doc.engine_mut());
        core.trimmed(0).len()
    };
    // Four pieces around each: 100x80 is less than 4,096 pixels for each of them, and 200x100 more.
    assert_eq!(
        page(r#"<div style="left: 50px; top: 50px; width: 100px; height: 80px"></div>"#),
        0
    );
    assert_eq!(
        page(r#"<div style="left: 50px; top: 50px; width: 200px; height: 100px"></div>"#),
        4
    );
}
