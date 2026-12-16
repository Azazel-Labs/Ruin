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
