//! Clip paths of basic shapes, covered exactly: their programs in the stops, no masks in the atlas, and patches
//! that change them rewrite their records in place, drawing what a fresh core does.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// Boxes clipped by basic shapes, one turned and one scaled, with no text or svg, so nothing needs the atlas.
const SHAPES: &str = r##"<html><head><style>
    body { margin: 0; background: white }
    div { position: absolute; width: 80px; height: 60px; background: #c33 }
    #e { left: 10px; top: 10px; clip-path: ellipse(40% 30% at 50% 50%) }
    #p { left: 110px; top: 10px; clip-path: polygon(50% 0, 100% 40%, 80% 100%, 20% 100%, 0 40%) }
    #q { left: 210px; top: 10px; clip-path: polygon(evenodd, 0 0, 100% 0, 0 100%, 100% 100%); transform: rotate(25deg) }
    #c { left: 10px; top: 110px; clip-path: ellipse(25px 20px at 30px 30px); transform: scale(1.5, 0.75) }
</style></head><body>
    <div id="e"></div><div id="p"></div><div id="q"></div><div id="c"></div>
</body></html>"##;

/// Svg shapes clipped by basic shapes that classes change, in a viewport that scales them, one turned.
const SVG_SHAPES: &str = r##"<html><head><style>
    body { margin: 0; background: white }
    #e { clip-path: ellipse(15px 10px at 20px 20px) }
    #e.big { clip-path: ellipse(18px 14px at 21px 20px) }
    #p { clip-path: polygon(50% 0, 100% 40%, 80% 100%, 20% 100%, 0 40%) }
    #p.big { clip-path: polygon(50% 5%, 95% 40%, 80% 95%, 20% 95%, 5% 40%) }
    #r { clip-path: inset(4px round 6px) }
    #r.big { clip-path: inset(2px 3px round 3px 8px) }
</style></head><body>
    <svg width="240" height="80" viewBox="0 0 120 40">
        <rect id="e" width="40" height="40" fill="#36c"/>
        <rect id="p" x="40" width="40" height="40" fill="#c33"/>
        <g transform="rotate(10 100 20)"><rect id="r" x="80" width="40" height="40" fill="#3c3"/></g>
    </svg>
</body></html>"##;

fn exact_records(core: &RenderCore) -> usize {
    core.cpu_clips
        .iter()
        .filter(|c| c.flags & FADES == 0 && c.radii[3] == EXACT_CLIP)
        .count()
}

#[test]
fn clip_paths_of_basic_shapes_take_no_atlas_pages() {
    let mut doc = Document::from_html("exact-clips.html", SHAPES);
    doc.update(VIEW);
    for scale in [1.0, 2.0, 3.5] {
        let list = doc.current().unwrap().display_list.scaled(scale);
        let mut core = RenderCore::new(8192);
        core.prepare(&list, doc.engine_mut());
        assert_eq!(exact_records(&core), 4, "@{scale}x: every shape is exact");
        assert_eq!(core.atlas_stats().used_pages, 0, "@{scale}x: {:?}", core.atlas_stats());
        assert!(core.atlas.paths.is_empty(), "@{scale}x: no clip masks");
    }
    // A path() on a zoomed box is covered from its edges, with no mask either; drawn as it is, its mask, which
    // isn't stretched, is drawn instead; one too busy for its tiles is a mask, in the atlas, however it's drawn.
    let path = "path('M 0 0 L 80 0 Q 60 30 40 60 Z')";
    for (transform, exact) in [("rotate(5deg) scale(1.1)", 4), ("none", 3)] {
        let html = SHAPES.replace(
            "ellipse(40% 30% at 50% 50%)",
            &format!("{path}; transform: {transform}"),
        );
        let mut doc = Document::from_html("path-clip.html", &html);
        doc.update(VIEW);
        let mut core = RenderCore::new(8192);
        let list = doc.current().unwrap().display_list.clone();
        core.prepare(&list, doc.engine_mut());
        assert_eq!(exact_records(&core), exact, "{transform}");
        let pages = core.atlas_stats().used_pages;
        assert_eq!(pages > 0, exact == 3, "{transform}: {:?}", core.atlas_stats());
    }
    let mut busy = String::from("M 0 0");
    for i in 0..400 {
        busy.push_str(&format!(
            " L {} 60 L {} 0",
            10.0 + i as f32 * 0.05,
            10.02 + i as f32 * 0.05
        ));
    }
    let html = SHAPES.replace(
        "ellipse(40% 30% at 50% 50%)",
        &format!("path('{busy} Z'); transform: rotate(5deg) scale(1.1)"),
    );
    let mut doc = Document::from_html("mask-clip.html", &html);
    doc.update(VIEW);
    let mut core = RenderCore::new(8192);
    let list = doc.current().unwrap().display_list.clone();
    core.prepare(&list, doc.engine_mut());
    assert_eq!(exact_records(&core), 3);
    assert!(core.atlas_stats().used_pages > 0, "{:?}", core.atlas_stats());
}

/// Each svg shape's clip changed by a class, on and off: each change is a patch that adds nothing to the atlas
/// (whose only masks are the rects'), rewrites the programs where they were rather than growing the stops, and draws
/// what a fresh core does.
#[test]
fn changed_basic_shape_clips_patch_their_programs_in_place() {
    let mut doc = Document::from_html("exact-svg-clips.html", SVG_SHAPES);
    doc.update(VIEW);
    let ids: Vec<NodeId> = ["e", "p", "r"]
        .iter()
        .map(|id| doc.element_by_id(id).unwrap())
        .collect();
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    assert_eq!(exact_records(&core), 3, "each rect's clip");
    let (stops, masks) = (core.cpu_stops.len(), core.atlas.paths.len());
    let mut patched = 0;
    for step in 0..6 {
        let node = ids[step / 2];
        doc.set_class(node, "big", step % 2 == 0);
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("step {step} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        if core.patch(&list, &ranges, doc.engine_mut()) {
            patched += 1;
        }
        doc.give_back(ranges);
        replay.apply(&mut core, &format!("step {step}"));
        let mut fresh = RenderCore::new(8192);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "step {step}");
        assert_eq!(core.atlas.paths.len(), masks, "step {step}: no clip masks");
        assert_eq!(
            core.cpu_stops.len(),
            stops,
            "step {step}: the programs are rewritten where they were"
        );
    }
    assert_eq!(patched, 6, "every change patched");
}

/// The box found inside a polygon covers only pixels the polygon covers whole: a star, a pentagram by the nonzero
/// rule, and a concave L, each with a box of some size. By even-odd the pentagram's middle is a hole, where no box
/// is looked for.
#[test]
fn polygon_boxes_hold_only_covered_pixels() {
    use crate::paint::cpu::{inscribed_box, polygon_coverage};
    use crate::paint::vector::FillRule;
    let star: Vec<[f32; 2]> = (0..10)
        .map(|i| {
            let (a, r) = (
                i as f32 * std::f32::consts::PI / 5.0,
                if i % 2 == 0 { 60.0 } else { 26.0 },
            );
            [64.0 + r * a.sin(), 64.0 - r * a.cos()]
        })
        .collect();
    let pentagram = vec![[50.0, 2.0], [79.0, 98.0], [2.0, 38.0], [98.0, 38.0], [21.0, 98.0]];
    let ell = vec![
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 80.0],
        [100.0, 80.0],
        [100.0, 120.0],
        [0.0, 120.0],
    ];
    for (name, points, rule) in [
        ("star", &star, FillRule::NonZero),
        ("pentagram", &pentagram, FillRule::NonZero),
        ("pentagram even-odd", &pentagram, FillRule::EvenOdd),
        ("ell", &ell, FillRule::NonZero),
    ] {
        let Some(b) = inscribed_box(points, rule) else {
            assert_eq!(rule, FillRule::EvenOdd, "{name}: no box");
            continue;
        };
        assert!((b[2] - b[0]) * (b[3] - b[1]) > 100.0, "{name}: a small box {b:?}");
        for y in b[1].ceil() as i32..b[3].floor() as i32 {
            for x in b[0].ceil() as i32..b[2].floor() as i32 {
                let c = polygon_coverage(points, rule, x as f32, y as f32);
                assert!(c > 0.999, "{name}: pixel ({x}, {y}) in {b:?} covered {c}");
            }
        }
    }
}
