//! Hover cards with frosted glass backgrounds moved with the pointer, patched in place: the backdrop's passes move
//! with its clip, keeping their size, shrunk ones by whole pixels, and the frame is what a fresh core draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; background: #102030 }
    #under { position: absolute; width: 400px; height: 300px;
        background: repeating-linear-gradient(90deg, #e64 0px, #39e 9px, #e64 18px) }
    .card { position: absolute; left: 0; top: 0; border-radius: 12px; background: #fff3 }
    #glass { width: 90px; height: 60px; backdrop-filter: blur(10px) brightness(0.8) }
    #frost { width: 70px; height: 50px; backdrop-filter: blur(2px) drop-shadow(3px 2px 2px #0008) hue-rotate(90deg) }
</style></head><body>
<div id="under"></div><div class="card" id="glass"></div><div class="card" id="frost"></div>
</body></html>"##;

/// Two cards, one with a blur big enough to run shrunk, moved by parts of a pixel as a pointer moves them: every
/// move patches, and draws, uploads and places their passes as a fresh core does. Moved to where its blur reaches
/// past the page, a card builds again, and draws as a fresh core does there and after.
#[test]
fn cards_with_backdrops_moved_patch_as_a_fresh_core_draws() {
    let mut doc = Document::from_html("moved-backdrops.html", PAGE);
    let glass = doc.element_by_id("glass").unwrap();
    let frost = doc.element_by_id("frost").unwrap();
    doc.set_translate(glass, Some((120.0, 90.0)));
    doc.set_translate(frost, Some((260.0, 170.0)));
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    assert_eq!(core.backdrops_through.len(), 2, "both backdrops are placed to move");
    assert_eq!(
        core.backdrops_through.iter().map(|b| b.unit).collect::<Vec<_>>(),
        [2, 1],
        "the glass's blur runs shrunk by 2"
    );
    let moves = [
        (121.37, 90.5, 259.2, 171.75),
        (125.9, 93.11, 255.0, 174.4),
        (140.0, 101.6, 240.33, 160.0),
        (180.25, 140.0, 200.5, 130.125),
        (183.7, 142.9, 199.0, 128.6),
        (184.2, 143.4, 199.0, 128.6),
        (2.0, 142.9, 199.5, 128.0),
        (183.0, 142.0, 199.5, 128.0),
        (190.5, 150.25, 205.0, 133.0),
    ];
    let mut paths = Vec::new();
    for (k, &(x, y, fx, fy)) in moves.iter().enumerate() {
        doc.set_translate(glass, Some((x, y)));
        doc.set_translate(frost, Some((fx, fy)));
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("move {k} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        core.patch(&list, &ranges, doc.engine_mut());
        doc.give_back(ranges);
        replay.apply(&mut core, &format!("move {k}"));
        paths.push(core.last_update());
        let mut fresh = RenderCore::new(8192);
        fresh.follow(&core);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(drawn(&core), drawn(&fresh), "move {k}");
        let bounds = |c: &RenderCore| {
            c.passes
                .iter()
                .map(|p| (p.bounds, p.target, p.offset))
                .collect::<Vec<_>>()
        };
        assert_eq!(bounds(&core), bounds(&fresh), "move {k}: the passes");
        assert_eq!(core.cpu_globals, fresh.cpu_globals, "move {k}: the passes' uniforms");
    }
    // At the page's edge (move 6) the glass's blur reaches past it, and that builds again; every move before patches.
    for (k, u) in paths.iter().enumerate().take(7) {
        if k == 6 {
            assert_eq!(u.fallback, Some(RenderFallback::BackdropResized), "move {k}: {paths:?}");
        } else {
            assert_eq!(u.path, RenderPath::Patch, "move {k}: {u:?}");
        }
    }
}

/// A backdrop's passes are made for its clip from a multiple of how much its blur shrinks at or before it, as many
/// pixels as it's wide and that many more: moved by parts of a pixel, they keep their size, and they move by that
/// multiple.
#[test]
fn a_backdrops_passes_keep_their_size_and_move_by_its_unit() {
    let size = |b: [i32; 4]| [b[2] - b[0], b[3] - b[1]];
    for unit in [1, 2, 4, 8] {
        let c = [10.0, 20.0, 102.0, 112.0];
        let want = size(backdrop_view(c, c, unit).unwrap());
        for dx in [0.0, 0.1, 0.37, 0.5, 0.75, 0.999, 1.5, 3.2, 13.31, -7.6] {
            let c = [10.0 + dx, 20.0 - dx, 102.0 + dx, 112.0 - dx];
            let b = backdrop_view(c, c, unit).unwrap();
            assert_eq!(size(b), want, "unit {unit}, moved by {dx}");
            assert!(
                b[0] % unit == 0 && b[1] % unit == 0,
                "unit {unit}, moved by {dx}: {b:?}"
            );
            assert!(
                b[0] as f32 <= c[0] && b[1] as f32 <= c[1] && b[2] as f32 >= c[2] && b[3] as f32 >= c[3],
                "unit {unit}, moved by {dx}: {b:?} covers {c:?}"
            );
        }
    }
    assert_eq!(
        backdrop_view([5.0, 5.0, 5.0, 9.0], [5.0, 5.0, 5.0, 9.0], 2),
        None,
        "an empty clip has none"
    );
    assert_eq!(
        backdrop_view([10.0, 10.0, 20.0, 20.0], [30.0, 30.0, 30.0, 30.0], 1),
        None,
        "nor one out of view"
    );
}

const RESIZED: &str = r##"<html><head><style>
    body { margin: 0; background: #102030 }
    #under { position: absolute; width: 400px; height: 300px;
        background: repeating-linear-gradient(90deg, #e64 0px, #39e 9px, #e64 18px) }
    #glass { position: absolute; left: 0; top: 0; width: 90px; height: 80px; border-radius: 12px; background: #fff3;
        backdrop-filter: blur(10px) brightness(0.8) }
    #glass.h60 { height: 60px } #glass.h100 { height: 100px } #glass.h120 { height: 120px }
</style></head><body>
<div id="under"></div><div id="glass"></div>
</body></html>"##;

/// A hover card with frosted glass, filled for another place as it follows the pointer, is resized with each move
/// (the map's zone card): while its passes hold its clip it patches, its passes keep their size and its clip takes
/// the shape a fresh core gives it. Grown past them, it builds again with room to grow, and from then on patches.
#[test]
fn a_card_with_a_backdrop_resized_patches_while_its_passes_hold_it() {
    let mut doc = Document::from_html("resized-backdrop.html", RESIZED);
    let glass = doc.element_by_id("glass").unwrap();
    doc.set_translate(glass, Some((120.0, 70.0)));
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    assert_eq!(core.backdrops_through.len(), 1, "the backdrop is placed to move");
    let size = |c: &RenderCore| {
        let BackdropPasses { copy, end, .. } = c.backdrops[c.backdrops_through[0].backdrop as usize];
        c.passes[copy..end]
            .iter()
            .map(|p| [p.bounds[2] - p.bounds[0], p.bounds[3] - p.bounds[1]])
            .collect::<Vec<_>>()
    };
    let clip = |c: &RenderCore| {
        let k = c.backdrops_through[0].clip as usize;
        let r = c.cpu_clips[k];
        (r.rect, r.radii, r.bounds, r.flags)
    };
    // Each move resizes the card: shorter, as it was, past its passes (built again, with room), within the room,
    // shorter, and taller again.
    let steps = [
        ("h60", 121.37, 70.5, Some(RenderPath::Patch)),
        ("", 125.9, 73.11, Some(RenderPath::Patch)),
        ("h100", 130.25, 71.0, None),
        ("h120", 131.6, 72.4, Some(RenderPath::Patch)),
        ("h60", 140.0, 80.5, Some(RenderPath::Patch)),
        ("h100", 139.2, 79.75, Some(RenderPath::Patch)),
    ];
    let mut sizes = size(&core);
    for (k, &(class, x, y, path)) in steps.iter().enumerate() {
        for c in ["h60", "h100", "h120"] {
            doc.set_class(glass, c, c == class);
        }
        doc.set_translate(glass, Some((x, y)));
        let damage = doc.update(VIEW);
        let Damage::Paint(ranges) = damage else {
            panic!("move {k} repaints: {damage:?}");
        };
        list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
        core.patch(&list, &ranges, doc.engine_mut());
        doc.give_back(ranges);
        replay.apply(&mut core, &format!("move {k}"));
        let u = core.last_update();
        let mut fresh = RenderCore::new(8192);
        fresh.follow(&core);
        fresh.prepare(&list, doc.engine_mut());
        assert_eq!(clip(&core), clip(&fresh), "move {k}: the card's clip");
        match path {
            Some(path) => {
                assert_eq!(u.path, path, "move {k}: {u:?}");
                assert_eq!(size(&core), sizes, "move {k}: its passes keep their size");
            }
            None => {
                assert_eq!(u.fallback, Some(RenderFallback::BackdropResized), "move {k}: {u:?}");
                // Built again with room to grow: its passes are made for more than its clip needs.
                let p = &core.backdrops_through[0];
                let (c, shown) = mask_clip_box(&core.cpu_clips, &core.xf_info, p.clip);
                let need = backdrop_view(c, shown, p.unit).unwrap();
                assert!(
                    p.view[2] - p.view[0] > need[2] - need[0] && p.view[3] - p.view[1] > need[3] - need[1],
                    "move {k}: {:?} has room past {need:?}",
                    p.view
                );
                sizes = size(&core);
            }
        }
    }
}
