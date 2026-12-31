//! Markers moved with masks inside them (a map's player, its view cone faded by a mask), patched in place: the
//! mask's passes move with their clip, keeping their size, and the frame is what a fresh core draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; background: #102030 }
    .pin { position: absolute; left: 0; top: 0; width: 0; height: 0 }
    .cone { position: absolute; left: -46px; top: -46px; width: 92px; height: 92px; border-radius: 50%;
        background: conic-gradient(from -28deg, transparent, #fd5 28deg, transparent 56deg, transparent);
        mask-image: radial-gradient(circle, black 15%, transparent 70%) }
    .look { position: absolute; inset: 0; rotate: 215deg }
    .dot { position: absolute; left: -6px; top: -6px; width: 12px; height: 12px; border-radius: 50%; background: #eee }
    .ring { position: absolute; left: -20px; top: -20px; width: 40px; height: 40px; border-radius: 50%;
        background: #3a6; mask-image: linear-gradient(black, transparent) }
</style></head><body>
<div class="pin" id="you"><div class="look"><div class="cone"></div><div class="dot"></div></div></div>
<div class="pin" id="camp"><div class="ring"></div></div>
</body></html>"##;

/// The player's marker, its cone masked inside a turned box, and a camp's masked ring, moved by parts of a pixel
/// each frame as a map eases: every move patches, and draws, uploads and places its passes as a fresh core does.
/// Moved over the view's edge, its mask's passes keep their size and patch too; moved out of view and back, they
/// go and come again, and those build again, and draw as a fresh core does.
#[test]
fn markers_moved_with_masks_inside_patch_as_a_fresh_core_draws() {
    let mut doc = Document::from_html("moved-masks.html", PAGE);
    let you = doc.element_by_id("you").unwrap();
    let camp = doc.element_by_id("camp").unwrap();
    doc.set_translate(you, Some((120.0, 90.0)));
    doc.set_translate(camp, Some((260.0, 200.0)));
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    let mut replay = Replay::default();
    core.prepare(&list, doc.engine_mut());
    replay.apply(&mut core, "first");
    let masks = core.masks_through.len();
    assert_eq!(masks, 2, "both masks are placed to move");
    let moves = [
        (121.37, 90.5, 259.2, 201.75),
        (125.9, 93.11, 255.0, 204.4),
        (140.0, 101.6, 240.33, 190.0),
        (180.25, 140.0, 200.5, 160.125),
        (183.7, 142.9, 199.0, 158.6),
        (20.0, 140.0, 199.0, 158.6),
        (8.5, 141.25, 199.0, 158.6),
        (-300.0, 140.0, 199.5, 158.0),
        (183.0, 142.0, 199.5, 158.0),
    ];
    let mut paths = Vec::new();
    for (k, &(x, y, cx, cy)) in moves.iter().enumerate() {
        doc.set_translate(you, Some((x, y)));
        doc.set_translate(camp, Some((cx, cy)));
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
    // Out of view (move 7) the cone's passes go, and back (move 8) they come again, and those build again; every
    // other move patches, over the view's edge (moves 5 and 6) too.
    for (k, u) in paths.iter().enumerate() {
        if k == 7 || k == 8 {
            assert_eq!(u.fallback, Some(RenderFallback::MaskResized), "move {k}: {paths:?}");
        } else {
            assert_eq!(u.path, RenderPath::Patch, "move {k}: {u:?}");
        }
    }
}

/// A mask's passes cover its clip from the pixel it starts in, as many pixels as it's wide and one more: moved by
/// parts of a pixel, or over the edge of the pass they're drawn into, they keep their size.
#[test]
fn a_masks_passes_keep_their_size_as_its_clip_moves_by_parts_of_a_pixel() {
    let page = [-1000, -1000, 1000, 1000];
    let size = |b: [i32; 4]| [b[2] - b[0], b[3] - b[1]];
    let want = size(mask_bounds([10.0, 20.0, 102.0, 112.0], [10.0, 20.0, 102.0, 112.0], page).unwrap());
    for dx in [0.0, 0.1, 0.37, 0.5, 0.75, 0.999, 13.31, -7.6] {
        let c = [10.0 + dx, 20.0 - dx, 102.0 + dx, 112.0 - dx];
        let b = mask_bounds(c, c, page).unwrap();
        assert_eq!(size(b), want, "moved by {dx}");
        assert!(
            b[0] as f32 <= c[0] && b[1] as f32 <= c[1],
            "moved by {dx}: {b:?} covers {c:?}"
        );
        assert!(
            b[2] as f32 >= c[2] && b[3] as f32 >= c[3],
            "moved by {dx}: {b:?} covers {c:?}"
        );
    }
    assert_eq!(
        mask_bounds([5.0, 5.0, 5.0, 9.0], [5.0, 5.0, 5.0, 9.0], page),
        None,
        "an empty clip has no passes"
    );
    assert_eq!(
        mask_bounds([10.0, 10.0, 20.0, 20.0], [30.0, 30.0, 30.0, 30.0], [30, 30, 40, 40]),
        None,
        "nor one out of view"
    );
    let view = [0, 0, 400, 300];
    let over = mask_bounds([-30.5, 10.0, 61.5, 102.0], [0.0, 10.0, 61.5, 102.0], view);
    assert_eq!(over, Some([-31, 10, 62, 103]), "one over the edge keeps its size");
    let big = mask_bounds([-30.5, 10.0, 500.0, 102.0], [0.0, 10.0, 400.0, 102.0], view);
    assert_eq!(big, Some([0, 10, 400, 103]), "one bigger than the pass is cut to it");
}
